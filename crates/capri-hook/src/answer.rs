//! `capri-hook --answer` : le hook que Claude Code attend, pour répondre depuis Capri.
//!
//! Branché sur `PermissionRequest` seulement si l'utilisateur l'a demandé, et sans effet si le
//! réglage est éteint. La demande s'affiche dans Claude en même temps : ce hook n'est qu'une seconde
//! façon d'y répondre, et la première réponse l'emporte.
//!
//! Il n'écrit sur la sortie standard que la réponse de l'utilisateur, reçue de Capri. Dans tous les
//! autres cas (Capri fermée, réglage éteint, demande qu'elle ne sait pas montrer, réponse illisible,
//! délai passé, doute), il sort sans un mot : la demande reste dans Claude, comme sans lui.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use capri_claude::answer::{
    self, ANSWER_FOR_SECS, AnswerSettings, Ask, MAX_ASK_BYTES, MAX_VERDICT_BYTES, Verdict,
};
use capri_claude::places;
use capri_ipc::{AskClient, Endpoint, Heard, IpcError};

/// Quoi qu'il arrive, ce hook ne vit pas plus longtemps. Claude Code l'arrêterait un peu après.
pub const LIFETIME: Duration = Duration::from_secs(ANSWER_FOR_SECS);
/// L'état de la session passe à « attend l'utilisateur » en même temps que ce hook est lancé
/// (mesuré : 20 ms d'écart). Passé ce délai, personne n'attend : on ne dérange pas Capri.
const WAITING_WITHIN: Duration = Duration::from_millis(500);
/// Pour un sous-agent en arrière-plan, Claude Code **n'affiche rien tant qu'un hook attend**
/// (essayé, 2.1.358) : ce hook ferait disparaître la demande au lieu de la doubler. L'état ne passe
/// alors pas à « attend », et on s'en va presque aussitôt : la demande s'affiche dans Claude.
const AGENT_WAITING_WITHIN: Duration = Duration::from_millis(100);
const _: () = assert!(AGENT_WAITING_WITHIN.as_millis() * 4 < WAITING_WITHIN.as_millis());
const SEND_TIMEOUT: Duration = Duration::from_secs(1);
/// Entre deux lectures de cet état, pendant qu'on attend la réponse.
const LOOK_EVERY: Duration = Duration::from_millis(200);
/// Un fichier d'état mesure quelques centaines d'octets.
const MAX_STATE_BYTES: u64 = 64 * 1024;
/// En version de débogage seulement : le programme que ce hook accepte d'écouter, à la place de la
/// `capri` rangée à côté de lui (les essais jouent Capri eux-mêmes).
#[cfg(debug_assertions)]
const TEST_PEER_ENV: &str = "CAPRI_ANSWER_PEER";

pub fn run() -> Result<&'static str, String> {
    let enabled = crate::setting(answer::SETTINGS_FILE, answer::MAX_SETTINGS_BYTES)
        .is_some_and(|text| AnswerSettings::from_json(&text).is_ok_and(|settings| settings.enabled));
    if !enabled {
        return Ok("les réponses depuis Capri sont désactivées");
    }
    let mut entry = String::new();
    // de quoi lire la plus grande demande transmise, et ce qui l'entoure
    let limit = 2 * MAX_ASK_BYTES as u64;
    let read = std::io::stdin().lock().take(limit).read_to_string(&mut entry);
    read.map_err(|err| format!("entrée illisible ({err})"))?;
    let at_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
    // l'app d'où la session a été lancée, telle que macOS la nomme à ses descendants
    let app = std::env::var("__CFBundleIdentifier").ok();
    let Some(ask) = Ask::from_hook(&entry, at_ms, app) else { return Ok("demande laissée à Claude") };
    let Some(line) = ask.encode() else { return Ok("demande trop longue, laissée à Claude") };

    let session = Session::parent(&ask.session)?;
    let within = if ask.agent_id.is_some() { AGENT_WAITING_WITHIN } else { WAITING_WITHIN };
    let started = Instant::now();
    while session.awaits() != Some(true) {
        if started.elapsed() > within {
            return Ok("Claude n'attend personne : demande laissée à Claude");
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    let events = Endpoint::for_current_user().map_err(|err| err.to_string())?;
    let endpoint = capri_ipc::answers_endpoint(&events);
    let mut capri = match AskClient::send(&endpoint, &capri_program()?, &line, SEND_TIMEOUT) {
        Ok(capri) => capri,
        Err(IpcError::NotRunning) => return Ok("Capri n'écoute pas"),
        Err(err) => return Err(err.to_string()),
    };
    loop {
        match capri.hear(LOOK_EVERY, MAX_VERDICT_BYTES) {
            Heard::Line(line) => {
                let output = Verdict::decode(&line).and_then(|verdict| answer::hook_output(&ask, &verdict));
                let Some(output) = output else { return Err("réponse illisible".to_owned()) };
                let mut stdout = std::io::stdout().lock();
                writeln!(stdout, "{output}").and_then(|()| stdout.flush()).map_err(|err| err.to_string())?;
                return Ok("réponse de l'utilisateur transmise");
            }
            Heard::Gone => return Ok("Capri a rendu la main"),
            Heard::Nothing => {}
        }
        // un état illisible (écrit à moitié) ne dit rien : seul un autre état fait partir
        if session.awaits() == Some(false) || !session.is_running() {
            return Ok("on a répondu dans Claude");
        }
    }
}

/// La `capri` rangée à côté de ce hook : la seule qu'il croit.
fn capri_program() -> Result<PathBuf, String> {
    #[cfg(debug_assertions)]
    if let Some(program) = std::env::var_os(TEST_PEER_ENV).filter(|program| !program.is_empty()) {
        return Ok(PathBuf::from(program));
    }
    let hook = std::env::current_exe().and_then(|hook| hook.canonicalize()).map_err(|err| err.to_string())?;
    Ok(hook.with_file_name(format!("capri{}", std::env::consts::EXE_SUFFIX)))
}

/// La session Claude Code qui a lancé ce hook, et le fichier où elle note son état.
struct Session {
    id: String,
    state: PathBuf,
    parent: u32,
}

impl Session {
    fn parent(id: &str) -> Result<Self, String> {
        let parent = parent_id().ok_or("pas de processus parent")?;
        let directory = places::claude_dir(|name| std::env::var_os(name), places::System::CURRENT)
            .map_err(|err| err.to_string())?;
        let state = directory.join("sessions").join(format!("{parent}.json"));
        Ok(Self { id: id.to_owned(), state, parent })
    }

    /// Attend-elle l'utilisateur ? `None` : on ne sait pas.
    fn awaits(&self) -> Option<bool> {
        let text = crate::read_small(Path::new(&self.state), MAX_STATE_BYTES)?;
        answer::awaits(&text, &self.id)
    }

    /// Le processus qui a lancé ce hook est-il toujours son parent ? Sinon, il s'est arrêté.
    fn is_running(&self) -> bool {
        parent_id() == Some(self.parent)
    }
}

#[cfg(unix)]
fn parent_id() -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

#[cfg(not(unix))]
fn parent_id() -> Option<u32> {
    None
}
