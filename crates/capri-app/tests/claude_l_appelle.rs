//! Ce que Claude Code fait d'elle, dans la vraie app (le lot 14) : par son canal d'essai, comme le
//! ferait `capri-hook`, une commande qui échoue dans la session principale, puis une demande de
//! permission. Le journal de la vraie app dit qu'elle encaisse, puis ce qu'elle fait de l'appel (elle
//! vient près du curseur, y est déjà, ou autre chose selon où est le vrai curseur), et rien de plus :
//! ni l'erreur, ni la question, ni l'outil (de faux textes propres à ce lancement, cherchés partout,
//! sortie d'erreur et fichiers du journal compris). Une commande interrompue par l'utilisateur, ou
//! qui échoue dans un sous-agent, ne la fait pas encaisser.
//!
//! Tous ses lieux sont d'essai : ses réglages, son journal et son dossier d'ouverture de session
//! (`CAPRI_CONFIG_DIR`), le trousseau (`CAPRI_KEYCHAIN_SERVICE`), le canal (`CAPRI_SOCKET`) et
//! Claude Code (`CLAUDE_CONFIG_DIR`) ; ni intro ni bonjour (`CAPRI_CONFIG_DIR`). Elle a besoin de ses
//! images : `CAPRI_ASSETS=/chemin/vers/assets` dans un worktree qui n'en a pas. Capri apparaît à
//! l'écran une trentaine de secondes au plus, peut se téléporter près du vrai curseur, puis l'essai
//! l'arrête (ce processus-là seulement, le sien).
//!
//! `cargo test -p capri-app --test claude_l_appelle -- --ignored`

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use capri_claude::protocol::{Event, Message, VERSION};
use capri_ipc::Endpoint;

/// Un dossier d'essai, retiré quand l'essai le lâche, même en cas d'échec.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let directory = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        Self(directory)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// La vraie app, arrêtée quand l'essai la lâche, même en cas d'échec.
struct Running(std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Un faux texte propre à ce lancement, collé à un préfixe qu'aucun code de Capri ne contient.
fn fake(salt: u64) -> String {
    let seed = u64::from(std::process::id())
        ^ std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
    let mut n = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(salt);
    let letters: String = (0..10)
        .map(|_| {
            n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            char::from(b'a' + ((n >> 33) % 26) as u8)
        })
        .collect();
    format!("Zqclaude{letters}")
}

/// Son journal en fichier, ses deux fichiers.
fn journal(logs: &Path) -> String {
    let old = std::fs::read_to_string(logs.join("capri.old.log")).unwrap_or_default();
    old + &std::fs::read_to_string(logs.join("capri.log")).unwrap_or_default()
}

/// Envoie cet événement sur le canal, comme `capri-hook` (la session principale, ou un sous-agent).
fn send(endpoint: &Endpoint, agent: Option<&str>, event: Event) {
    let message = Message {
        v: VERSION,
        session: "session-d-essai".into(),
        cwd: None,
        at_ms: 1,
        agent: agent.map(str::to_owned),
        event,
    };
    let line = message.encode().expect("une ligne");
    // pas encore à l'écoute : l'essai réessaie
    let _ = capri_ipc::send_line(endpoint, &line, Duration::from_secs(2));
}

/// Attend que son journal contienne `wanted` (en envoyant `again` toutes les deux secondes, au cas où
/// elle n'était pas encore libre), `within` au plus ; rend le journal.
fn until(logs: &Path, wanted: &str, within: Duration, again: &dyn Fn()) -> Result<String, String> {
    let started = Instant::now();
    let mut sent: Option<Instant> = None;
    loop {
        let text = journal(logs);
        if text.contains(wanted) {
            return Ok(text);
        }
        if started.elapsed() > within {
            return Err(text);
        }
        if sent.is_none_or(|at| at.elapsed() > Duration::from_secs(2)) {
            again();
            sent = Some(Instant::now());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
#[ignore = "lance la vraie app une trentaine de secondes (macOS, avec ses images) ; à lancer à la main"]
fn the_real_app_jolts_on_a_failed_command_and_answers_a_call_without_logging_their_text() {
    if !cfg!(target_os = "macos") {
        return;
    }
    let directory = Scratch::new("capri-test-claude-app");
    // le canal à part, pour garder son chemin court
    let sockets = Scratch::new("capri-test-claude-sock");
    let claude = Scratch::new("capri-test-claude-app-claude");
    std::fs::create_dir_all(&sockets.0).expect("le dossier du canal");
    let socket = sockets.0.join("capri.sock");
    let endpoint = Endpoint::at(&socket);
    let (error, question, interrupted) = (fake(1), fake(2), fake(3));
    let mut child = Command::new(env!("CARGO_BIN_EXE_capri"))
        .env("CAPRI_CONFIG_DIR", &directory.0)
        .env("CAPRI_KEYCHAIN_SERVICE", "capri-test-claude")
        .env("CAPRI_SOCKET", &socket)
        .env("CLAUDE_CONFIG_DIR", &claude.0)
        .env("RUST_LOG", "debug")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("capri se lance");
    let stderr = child.stderr.take().expect("sortie d'erreur");
    let stderr = std::thread::spawn(move || {
        let mut text = Vec::new();
        let mut pipe = stderr;
        let _ = std::io::Read::read_to_end(&mut pipe, &mut text);
        String::from_utf8_lossy(&text).into_owned()
    });
    let running = Running(child);
    let logs = directory.0.join("logs");

    // à l'écoute de Claude Code
    let listening = until(&logs, "à l'écoute de Claude Code", Duration::from_secs(60), &|| {});
    assert!(listening.is_ok(), "elle n'écoute pas Claude Code : {}", listening.unwrap_err());
    // une commande interrompue par l'utilisateur, une autre qui échoue dans un sous-agent : rien
    let failed = |text: &str, interrupted: bool| Event::ToolFailed {
        tool: "Bash".into(),
        id: Some("toolu_essai".into()),
        error: Some(text.to_owned()),
        interrupted,
        duration_ms: Some(12),
    };
    send(&endpoint, None, failed(&interrupted, true));
    send(&endpoint, Some("Explore"), failed(&interrupted, false));
    std::thread::sleep(Duration::from_secs(3));
    assert!(!journal(&logs).contains("elle encaisse"), "ni interrompue, ni dans un sous-agent");
    // une commande qui échoue dans la session principale : elle encaisse (une fois libre)
    let jolted = until(&logs, "une commande a échoué : elle encaisse", Duration::from_secs(40), &|| {
        send(&endpoint, None, failed(&error, false))
    });
    assert!(jolted.is_ok(), "elle n'encaisse pas : {}", jolted.unwrap_err());
    // une demande de permission : ce qu'elle en fait (le vrai curseur est où il est)
    let permission = || {
        send(&endpoint, None, Event::NeedsPermission { tool: "Bash".into(), summary: Some(question.clone()) })
    };
    let called = until(&logs, "Claude Code attend : ", Duration::from_secs(20), &permission);
    assert!(called.is_ok(), "aucune réponse à l'appel : {}", called.unwrap_err());
    let text = called.unwrap();
    let answer = text.lines().find(|line| line.contains("Claude Code attend : ")).unwrap_or_default();
    println!("{answer}");
    // venue (ou déjà là) : la permission accordée, l'outil fini, elle reprend sa vie
    if answer.contains("elle vient près du curseur") || answer.contains("déjà près du curseur") {
        send(&endpoint, None, Event::ToolStart { tool: "Bash".into(), id: Some("t".into()), summary: None });
        let resumed =
            until(&logs, "Claude Code n'attend plus : elle reprend sa vie", Duration::from_secs(10), &|| {
                send(
                    &endpoint,
                    None,
                    Event::ToolEnd { tool: "Bash".into(), id: Some("t".into()), duration_ms: None },
                )
            });
        assert!(resumed.is_ok(), "elle ne reprend pas sa vie : {}", resumed.unwrap_err());
    }
    drop(running);
    let stderr = stderr.join().unwrap_or_default();
    let journal = journal(&logs);
    // rien de l'événement : ni l'erreur, ni la question, ni ce qui a été interrompu, nulle part
    for text in [&stderr, &journal] {
        for secret in [&error, &question, &interrupted] {
            assert!(!text.contains(secret.as_str()), "un texte de Claude Code est sorti : {secret}");
        }
        assert!(!text.to_lowercase().contains("zqclaude"));
    }
    assert!(journal.contains("une commande a échoué : elle encaisse"), "le journal en fichier aussi");
    assert!(!claude.0.exists(), "rien d'écrit pour Claude Code");
}
