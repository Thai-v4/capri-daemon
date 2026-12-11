//! Le vrai binaire `capri-setup` (version de débogage), lancé de bout en bout : une répétition,
//! son entrée par un tube, contre un faux serveur de cette machine, vers des dossiers temporaires.
//! Chaque lancement pose `CAPRI_CONFIG_DIR` (son journal y va) et `CLAUDE_CONFIG_DIR` d'essai, et
//! retire de son environnement toute autre variable de l'installeur ; le programme installé n'est
//! jamais lancé (le témoin l'est à sa place). Jamais GitHub.
//!
//! Les répétitions n'existent qu'en version de débogage : leurs essais aussi (la version livrée
//! ignore leurs variables, et refuse alors à cause de `CAPRI_CONFIG_DIR`).

mod common;

use std::io::Write;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use capri_setup::setting::{CATALOG_ENV, PROGRAMS_ENV, START_MENU_ENV, URL_ENV, WITNESS_ENV};
use common::*;

/// Le binaire, avec un environnement d'essai : rien de l'installeur hérité du lanceur.
fn setup(places: &Places) -> Command {
    let mut command = Command::new(WITNESS);
    for name in [URL_ENV, PROGRAMS_ENV, START_MENU_ENV, WITNESS_ENV, CATALOG_ENV, "CAPRI_CONFIG_DIR"] {
        command.env_remove(name);
    }
    command.env("CLAUDE_CONFIG_DIR", places.base.join("claude"));
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // sous Windows : sans console à lui (sinon le système lui en ouvrirait une s'il n'en hérite pas)
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW, « Process Creation Flags »
    }
    command
}

/// Une répétition complète, avec le témoin et la petite liste d'images.
#[cfg(debug_assertions)]
fn rehearsal(places: &Places, server: &Server) -> Command {
    let catalog = places.base.join("images.list");
    std::fs::write(&catalog, catalog_text()).unwrap();
    let mut command = setup(places);
    command
        .env(URL_ENV, server.manifest_url())
        .env(PROGRAMS_ENV, &places.programs)
        .env(START_MENU_ENV, &places.menu)
        .env("CAPRI_CONFIG_DIR", &places.config)
        .env(WITNESS_ENV, &places.witness)
        .env(CATALOG_ENV, &catalog);
    command
}

/// Lance, écrit `answers` sur son entrée, la ferme, attend sa fin (bornée).
fn answer(mut command: Command, answers: &str) -> Output {
    let mut child = command.spawn().expect("lancé");
    // Un programme refusé d'emblée (un autre installeur, une répétition à moitié posée) sort sans
    // lire son entrée : s'il est déjà sorti, l'écriture rend « tube rompu », et ce n'est pas une
    // erreur de l'essai. Ce qu'il a dit et son code de sortie sont vérifiés par l'appelant.
    let _ = child.stdin.take().unwrap().write_all(answers.as_bytes());
    finish(child)
}

fn finish(child: Child) -> Output {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let _ = sender.send(child.wait_with_output());
    });
    receiver.recv_timeout(Duration::from_secs(60)).expect("fini à temps").expect("sa sortie")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(debug_assertions)]
#[test]
fn the_program_installs_from_end_to_end() {
    let places = Places::new("binaire");
    let server = Server::publishing(capri_setup::installer().bundle);
    let output = answer(rehearsal(&places, &server), "1\n2\n");
    let said = text(&output.stdout);
    assert!(output.status.success(), "{said}\n{}", text(&output.stderr));
    assert!(said.starts_with(&format!("Installeur de Capri {}", env!("CARGO_PKG_VERSION"))), "{said}");
    assert!(said.contains("Je télécharge Capri 0.4.0…"), "{said}");
    assert!(said.contains("Capri 0.4.0 est installée. Tu la trouveras dans le menu Démarrer."), "{said}");
    assert_eq!(tree(&places.install()), complete());
    assert_eq!(places.beside(), ["Capri"]);
    let log = std::fs::read_to_string(places.log()).expect("son journal");
    assert!(log.lines().next().is_some_and(|line| line.contains("installeur ")), "{log}");
    assert!(log.contains("conclusion : 0.4.0 installée"), "{log}");
    check_journal(&places);

    // relancé : « Désinstaller », par le même binaire
    let output = answer(rehearsal(&places, &server), "2\n");
    assert!(output.status.success(), "{}", text(&output.stdout));
    assert!(!places.install().exists());
    assert_eq!(places.witnessed(), ["capri.exe hook uninstall"]);
}

#[cfg(debug_assertions)]
#[test]
fn a_second_installer_is_refused_while_the_first_waits_at_its_question() {
    use std::io::{BufRead, BufReader};
    use std::time::Instant;

    let places = Places::new("deux");
    let server = Server::publishing(capri_setup::installer().bundle);
    let mut first = rehearsal(&places, &server).spawn().expect("lancé");
    // la première attend à sa question
    let stdout = first.stdout.take().unwrap();
    let (sender, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = sender.send(line);
        }
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let line =
            lines.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("la question");
        if line.contains("Que veux-tu faire ?") {
            break;
        }
    }
    let log_before = std::fs::read_to_string(places.log()).expect("le journal de la première");
    // la seconde : refusée, sans rien toucher ni écrire au journal
    let output = answer(rehearsal(&places, &server), "1\n");
    let said = text(&output.stdout);
    assert!(!output.status.success());
    assert!(said.contains("Un autre installeur de Capri est déjà ouvert"), "{said}");
    assert!(!said.contains("Que veux-tu faire"), "{said}");
    assert_eq!(std::fs::read_to_string(places.log()).unwrap(), log_before, "pas même une ligne de journal");
    // la première répond « Quitter », et finit
    first.stdin.take().unwrap().write_all(b"2\n").unwrap();
    let output = finish(first);
    assert!(output.status.success());
    assert!(places.beside().is_empty(), "rien installé : {:?}", places.beside());
    assert_eq!(server.hits(MANIFEST_PATH), 0, "aucun réseau");
}

#[cfg(debug_assertions)]
#[test]
fn a_half_set_rehearsal_is_refused_before_anything() {
    let places = Places::new("moitie");
    let server = Server::publishing(capri_setup::installer().bundle);
    // une adresse d'essai, sans les dossiers d'essai
    let mut command = setup(&places);
    command.env(URL_ENV, server.manifest_url()).env("CAPRI_CONFIG_DIR", &places.config);
    let output = answer(command, "1\n");
    let said = text(&output.stdout);
    assert!(!output.status.success());
    assert!(said.contains("il manque CAPRI_SETUP_PROGRAMS, CAPRI_SETUP_START_MENU"), "{said}");
    // une adresse qui n'est pas de cette machine
    let mut command = rehearsal(&places, &server);
    command.env(URL_ENV, "https://github.com/Thai-v4/capri-daemon/releases/latest/download/latest.json");
    let output = answer(command, "1\n");
    assert!(text(&output.stdout).contains("GitHub ne la remplace pas"));
    // un dossier d'essai seul : jamais GitHub
    let mut command = setup(&places);
    command.env("CAPRI_CONFIG_DIR", &places.config);
    let output = answer(command, "1\n");
    assert!(text(&output.stdout).contains("je ne joins jamais GitHub"), "{}", text(&output.stdout));
    assert!(server.all_hits().is_empty());
    assert!(!places.programs.exists() && !places.config.exists(), "rien de créé, pas même le journal");
}

/// Sous Windows : le programme construit porte son manifeste `asInvoker` (`build.rs`), qui s'y lit
/// en texte ; et le programme d'essais de la bibliothèque (`capri_setup-<empreinte>.exe`, « setup »
/// dans son nom lui aussi) est vérifié par l'essai de `lib.rs`.
#[cfg(windows)]
#[test]
fn the_program_carries_an_as_invoker_manifest() {
    let bytes = std::fs::read(WITNESS).expect("le programme construit");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("requestedExecutionLevel") && text.contains("asInvoker"),
        "pas de manifeste asInvoker"
    );
}

/// Ailleurs que sous Windows, sans répétition : il le dit et s'arrête (sous Windows, ce lancement
/// installerait pour de bon : jamais dans un essai).
#[cfg(not(windows))]
#[test]
fn off_windows_it_installs_nothing_for_real() {
    let places = Places::new("ailleurs");
    let output = answer(setup(&places), "1\n");
    assert!(!output.status.success());
    assert!(text(&output.stdout).contains("Cet installeur ne sert que sous Windows"));
}
