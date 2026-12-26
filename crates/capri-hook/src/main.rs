//! `capri-hook` : appelé par les hooks de Claude Code, il transmet l'événement à Capri.
//!
//! Il lit le JSON que Claude Code écrit sur son entrée standard, en tire une ligne (voir
//! `capri_claude::protocol`) et l'envoie sur le canal local (voir `capri_ipc`).
//!
//! Règle d'or : ne jamais gêner la session qu'il observe.
//! - Rien sur la sortie standard : sur `SessionStart` et `UserPromptSubmit`, Claude Code
//!   l'ajouterait au contexte de Claude. Une seule exception : la réponse de l'utilisateur à une
//!   demande de Claude Code, avec `--answer` (voir `answer.rs`, éteint par défaut).
//! - Toujours le code de sortie 0 : tout autre code afficherait une erreur dans la session.
//! - Une durée de vie bornée, même si l'entrée ne se ferme jamais ou si Capri est figée.
//!
//! Pour comprendre ce qu'il fait : `CAPRI_HOOK_DEBUG=1` lui fait écrire une ligne sur la sortie
//! d'erreur, que Claude Code ne montre que dans son journal de débogage. Elle ne cite jamais ce
//! qu'il transmet.
//!
//! Le miroir (`capri_claude::mirror`, désactivé par défaut) : s'il est activé dans le dossier de
//! Capri, la fin de tour de la session principale porte la ligne que Claude a écrite pour Capri,
//! et rien d'autre de sa réponse. Désactivé, ou au moindre doute sur son réglage, la réponse de
//! Claude n'est même pas lue.

use std::io::{Read, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use capri_claude::mirror::{self, MirrorSettings};
use capri_claude::places;
use capri_claude::protocol::Event;
use capri_ipc::{Endpoint, IpcError};

/// Temps laissé à l'envoi quand Capri écoute.
const SEND_TIMEOUT: Duration = Duration::from_millis(150);
/// Passé ce délai, le processus s'arrête quoi qu'il soit en train d'attendre.
const LIFETIME: Duration = Duration::from_secs(2);
const DEBUG_ENV: &str = "CAPRI_HOOK_DEBUG";

mod answer;

fn main() {
    // Une panique écrirait sur la sortie d'erreur et sortirait avec le code 101.
    std::panic::set_hook(Box::new(|_| {}));
    let answering = std::env::args().any(|arg| arg == capri_claude::answer::ANSWER_ARG);
    std::thread::spawn(move || {
        std::thread::sleep(if answering { answer::LIFETIME } else { LIFETIME });
        std::process::exit(0);
    });

    let outcome = std::panic::catch_unwind(if answering { answer::run } else { run });
    if std::env::var_os(DEBUG_ENV).is_some() {
        let report = match outcome {
            Ok(Ok(done)) => done.to_owned(),
            Ok(Err(problem)) => format!("échec : {problem}"),
            Err(_) => "panique".to_owned(),
        };
        let _ = writeln!(std::io::stderr(), "capri-hook : {report}");
    }
    std::process::exit(0);
}

fn run() -> Result<&'static str, String> {
    let at_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
    let stdin = std::io::stdin().lock();
    let message = if mirror_enabled() {
        capri_claude::hook_input::read_mirrored(stdin, at_ms)
    } else {
        capri_claude::hook_input::read(stdin, at_ms)
    }
    .map_err(|err| format!("entrée illisible ({err})"))?;
    let Some(mut message) = message else { return Ok("événement non suivi") };
    let line = message.encode_or_shed().map_err(|err| err.to_string())?;
    let sent = match &message.event {
        Event::TurnEnd { said: Some(_) } => "fin de tour transmise, avec une phrase pour Capri",
        _ => "événement transmis",
    };
    let endpoint = Endpoint::for_current_user().map_err(|err| err.to_string())?;
    match capri_ipc::send_line(&endpoint, &line, SEND_TIMEOUT) {
        Ok(()) => Ok(sent),
        Err(IpcError::NotRunning) => Ok("Capri n'écoute pas"),
        Err(err) => Err(err.to_string()),
    }
}

/// Le miroir est-il activé ? Relu dans le dossier de Capri à chaque appel, le même que celui de
/// l'app (`capri_claude::places`). Au moindre doute (dossier introuvable, fichier absent, qui
/// n'est pas un fichier ordinaire, trop gros ou illisible), non.
fn mirror_enabled() -> bool {
    setting(mirror::SETTINGS_FILE, mirror::MAX_SETTINGS_BYTES)
        .is_some_and(|text| MirrorSettings::from_json(&text).is_ok_and(|settings| settings.enabled))
}

/// Le texte de ce réglage de Capri, s'il se lit sans aucun doute.
fn setting(name: &str, max: u64) -> Option<String> {
    let directory = places::capri_dir(|name| std::env::var_os(name), places::System::CURRENT).ok()?;
    read_small(&directory.join(name), max)
}

/// Le texte d'un petit fichier ordinaire. Un tube nommé à sa place bloquerait la lecture.
fn read_small(file: &std::path::Path, max: u64) -> Option<String> {
    let meta = std::fs::metadata(file).ok()?;
    if !meta.is_file() || meta.len() > max {
        return None;
    }
    let mut text = String::new();
    std::fs::File::open(file).and_then(|handle| handle.take(max + 1).read_to_string(&mut text)).ok()?;
    Some(text)
}
