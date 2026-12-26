//! `capri-hook --answer`, lancé pour de vrai comme le ferait Claude Code : ici, l'essai joue à la
//! fois Claude Code (l'entrée du hook, et le fichier où la session note son état) et Capri.
//!
//! En version de débogage seulement : le hook n'écoute que la `capri` rangée à côté de lui, et seule
//! cette version-là accepte que l'essai en tienne lieu.
#![cfg(all(target_os = "macos", debug_assertions))]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use capri_claude::answer::{Ask, MAX_ASK_BYTES, Verdict};
use capri_ipc::{AskLine, AskListener, Endpoint, answers_endpoint};

const REQUEST: &str = r#"{"session_id":"s1","cwd":"/Users/moi/projet","hook_event_name":"PermissionRequest",
    "tool_name":"Bash","tool_input":{"command":"touch secret.txt","description":"d"}}"#;
const QUESTION: &str = r#"{"session_id":"s1","cwd":"/Users/moi/projet","hook_event_name":"PermissionRequest",
    "tool_name":"AskUserQuestion","tool_input":{"questions":[{"question":"Ville ?","header":"Ville",
    "options":[{"label":"Paris","description":"p"},{"label":"Lyon","description":"l"}],"multiSelect":false}]}}"#;

/// Un dossier à l'essai : celui de Capri, sa socket, et celui de Claude Code. Retiré à la fin.
struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Place {
    fn new(enabled: bool) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let name = format!("capri-answer-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed));
        let dir = Path::new("/tmp").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("claude/sessions")).unwrap();
        let place = Self(dir);
        std::fs::write(place.0.join("answers.json"), format!("{{\"enabled\":{enabled}}}")).unwrap();
        place.state("waiting");
        place
    }

    /// Ce que la session note de son état : la nôtre, celle du processus qui lance le hook.
    fn state(&self, status: &str) {
        let file = self.0.join(format!("claude/sessions/{}.json", std::process::id()));
        std::fs::write(file, format!(r#"{{"sessionId":"s1","status":"{status}"}}"#)).unwrap();
    }

    fn socket(&self) -> Endpoint {
        Endpoint::at(self.0.join("hook.sock"))
    }

    fn capri(&self) -> AskListener {
        AskListener::bind(
            &answers_endpoint(&self.socket()),
            env!("CARGO_BIN_EXE_capri-hook").into(),
            MAX_ASK_BYTES,
        )
        .unwrap()
    }

    fn hook(&self, entry: &str) -> Child {
        self.hook_trusting(entry, &std::env::current_exe().unwrap())
    }

    fn hook_trusting(&self, entry: &str, capri: &Path) -> Child {
        let mut child = Command::new(env!("CARGO_BIN_EXE_capri-hook"))
            .args(["--capri-managed", "--answer"])
            .env("CAPRI_SOCKET", self.socket().path())
            .env("CAPRI_CONFIG_DIR", &self.0)
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("CAPRI_ANSWER_PEER", capri)
            .env("CAPRI_HOOK_DEBUG", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(entry.as_bytes()).unwrap();
        child
    }
}

/// La demande reçue par Capri, sans attendre pour toujours.
fn asked(mut listener: AskListener) -> (Ask, AskLine) {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(listener.next_ask().unwrap());
    });
    let (line, answer) = receiver.recv_timeout(Duration::from_secs(10)).expect("le hook n'a rien demandé");
    (Ask::decode(&line).expect("une demande"), answer)
}

/// La fin du hook, bornée : il sort toujours avec le code 0.
fn finished(child: Child) -> (String, String) {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(child.wait_with_output().unwrap());
    });
    let Output { status, stdout, stderr } =
        receiver.recv_timeout(Duration::from_secs(10)).expect("le hook ne sort pas");
    assert_eq!(status.code(), Some(0));
    let stderr = String::from_utf8(stderr).unwrap();
    assert!(!stderr.contains("secret"), "jamais ce qu'il transmet : {stderr}");
    (String::from_utf8(stdout).unwrap(), stderr)
}

fn stays_in_claude(child: Child, why: &str) {
    let (stdout, stderr) = finished(child);
    assert_eq!(stdout, "", "rien n'est décidé à la place de l'utilisateur");
    assert!(stderr.contains(why), "{stderr}");
}

#[test]
fn the_users_answer_reaches_claude_and_nothing_else_does() {
    for (verdict, behavior) in [(Verdict::Allow, "\"allow\""), (Verdict::Deny, "\"deny\"")] {
        let place = Place::new(true);
        let capri = place.capri();
        let hook = place.hook(REQUEST);
        let (ask, answer) = asked(capri);
        assert_eq!(ask.input["command"], "touch secret.txt");
        answer.reply(&verdict.encode()).unwrap();
        let (stdout, _) = finished(hook);
        assert!(stdout.contains(&format!("\"behavior\":{behavior}")), "{stdout}");
        assert!(!stdout.contains("updatedInput") && !stdout.contains("updatedPermissions"), "{stdout}");
        assert_eq!(stdout.lines().count(), 1);
    }
}

#[test]
fn a_question_is_answered_by_the_rank_of_the_choice() {
    let place = Place::new(true);
    let capri = place.capri();
    let hook = place.hook(QUESTION);
    let (_, answer) = asked(capri);
    answer.reply(&Verdict::Answer { picks: vec![vec![1]] }.encode()).unwrap();
    assert!(finished(hook).0.contains(r#""answers":{"Ville ?":"Lyon"}"#));
}

#[test]
fn turned_off_or_closed_or_answering_nonsense_leaves_it_to_claude() {
    let off = Place::new(false);
    stays_in_claude(off.hook(REQUEST), "désactivées");
    std::fs::write(off.0.join("answers.json"), "{\"enabled\":").unwrap();
    stays_in_claude(off.hook(REQUEST), "désactivées");
    std::fs::remove_file(off.0.join("answers.json")).unwrap();
    stays_in_claude(off.hook(REQUEST), "désactivées");

    let closed = Place::new(true);
    let started = Instant::now();
    stays_in_claude(closed.hook(REQUEST), "n'écoute pas");
    assert!(started.elapsed() < Duration::from_millis(1500), "{:?}", started.elapsed());

    for line in ["{\"reply\":\"always\"}\n", "oui\n", "{\"reply\":\"answer\",\"picks\":[[0]]}\n"] {
        let place = Place::new(true);
        let capri = place.capri();
        let hook = place.hook(REQUEST);
        asked(capri).1.reply(line).unwrap();
        stays_in_claude(hook, "illisible");
    }
}

#[test]
fn capri_letting_go_leaves_it_to_claude() {
    let place = Place::new(true);
    let capri = place.capri();
    let hook = place.hook(REQUEST);
    drop(asked(capri));
    stays_in_claude(hook, "rendu la main");
}

#[test]
fn answering_in_claude_frees_the_hook_and_the_bubble() {
    let place = Place::new(true);
    let capri = place.capri();
    let hook = place.hook(REQUEST);
    let (_, mut answer) = asked(capri);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!answer.is_gone(), "tant que Claude attend, elle peut répondre");
    // un fichier écrit à moitié ne dit rien
    std::fs::write(place.0.join(format!("claude/sessions/{}.json", std::process::id())), "{\"sess").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert!(!answer.is_gone());
    place.state("busy");
    stays_in_claude(hook, "répondu dans Claude");
    assert!(answer.is_gone());
    assert!(answer.reply(&Verdict::Allow.encode()).is_err(), "trop tard");
}

#[test]
fn when_nobody_waits_capri_is_never_asked() {
    // `claude -p` : la session travaille, personne ne répondra
    let place = Place::new(true);
    place.state("busy");
    let _capri = place.capri();
    stays_in_claude(place.hook(REQUEST), "n'attend personne");
    // et sans ce fichier, ou d'une autre session, non plus
    std::fs::remove_dir_all(place.0.join("claude/sessions")).unwrap();
    stays_in_claude(place.hook(REQUEST), "n'attend personne");
}

#[test]
fn the_command_is_never_given_to_someone_who_is_not_capri() {
    let place = Place::new(true);
    let _fake = place.capri();
    stays_in_claude(place.hook_trusting(REQUEST, Path::new("/bin/cat")), "pas Capri");
}

#[test]
fn what_it_cannot_show_is_left_to_claude() {
    let place = Place::new(true);
    let _capri = place.capri();
    let plan = REQUEST.replace("Bash", "ExitPlanMode");
    stays_in_claude(place.hook(&plan), "laissée à Claude");
    stays_in_claude(place.hook(&REQUEST.replace("PermissionRequest", "PreToolUse")), "laissée à Claude");
    stays_in_claude(place.hook("{"), "laissée à Claude");
    let huge = REQUEST.replace("touch", &"x".repeat(MAX_ASK_BYTES));
    stays_in_claude(place.hook(&huge), "laissée à Claude");
}

/// Claude n'affiche la demande d'un sous-agent qu'une fois ce hook parti. Il s'en va donc aussitôt,
/// même quand la conversation principale attend de son côté (l'état lu vaut pour toute la session).
#[test]
fn what_a_subagent_asks_is_left_to_claude_even_while_the_session_waits() {
    let place = Place::new(true);
    let _capri = place.capri();
    let in_agent = REQUEST.replace(r#""session_id":"s1""#, r#""session_id":"s1","agent_id":"a1""#);
    let started = Instant::now();
    stays_in_claude(place.hook(&in_agent), "laissée à Claude");
    assert!(started.elapsed() < Duration::from_millis(1500), "{:?}", started.elapsed());
}
