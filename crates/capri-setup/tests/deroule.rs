//! Le déroulé de l'installeur par ses **vrais** exécutants (le disque, le réseau par
//! `capri_net::update`, et, sous Windows, le système), dans ce processus, contre un faux serveur de
//! cette machine, vers des dossiers temporaires. Sur les trois systèmes de la CI : ailleurs que
//! sous Windows, le renommage, le verrou et le raccourci sont ceux de repli (pas le produit).
//! Jamais GitHub, jamais le vrai dossier des programmes ni le vrai menu Démarrer, jamais une vraie
//! Capri (le programme témoin est lancé à sa place).
//!
//! En version de débogage seulement : le témoin est le binaire `capri-setup`, qui ne le devient
//! qu'en version de débogage (la version livrée ne reconnaît aucun mode d'essai).

#![cfg(debug_assertions)]

mod common;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use capri_chat::update::Failure;
use capri_chat::update::setup::{How, Outcome, Piece, Refusal};
use common::*;

fn installer_bundle() -> u32 {
    capri_setup::installer().bundle
}

/// Aucun arrêt demandé.
static NO: AtomicBool = AtomicBool::new(false);

fn installed(version: &str) -> Outcome {
    let version = capri_chat::update::Version::parse(version).unwrap();
    Outcome::Installed { version, how: How::Fresh, shortcut: true, launched: false }
}

#[test]
fn installs_then_repairs_only_what_is_damaged_then_uninstalls() {
    let places = Places::new("cycle");
    let server = Server::publishing(installer_bundle());

    // installer, sans la lancer
    let (outcome, said) = run(&places, &server, "1\n2\n", &NO);
    assert_eq!(outcome, installed(VERSION), "{said}");
    assert!(said.contains("Capri n'est pas encore installée sur ce PC."), "{said}");
    assert_eq!(tree(&places.install()), complete());
    assert_eq!(places.beside(), ["Capri"], "aucun dossier de préparation ne reste");
    assert!(places.shortcut());
    assert!(places.witnessed().is_empty(), "rien de lancé : ni hook (première installation), ni Capri");
    assert_eq!(server.hits(MANIFEST_PATH), 1);
    for path in [PROGRAM_PATH, HOOK_PATH] {
        assert_eq!(server.hits(path), 1, "{path}");
    }
    for (_, name) in APP_IMAGES {
        assert_eq!(server.hits(&image_path(name)), 1, "{name}");
    }
    assert_eq!(server.hits(&image_path("pas-lue.png")), 0, "une image que l'app ne lit pas");
    let log = std::fs::read_to_string(places.log()).unwrap();
    assert!(log.contains("conclusion : 0.4.0 installée"), "{log}");

    // relancé : intacte, rien n'est téléchargé, le hook suit
    let before = server.all_hits();
    let (outcome, said) = run(&places, &server, "1\n2\n", &NO);
    assert!(matches!(outcome, Outcome::Installed { how: How::Intact, .. }), "{outcome:?} {said}");
    assert!(said.contains("Capri 0.4.0 est installée sur ce PC."), "{said}");
    assert_eq!(server.hits(MANIFEST_PATH), 2);
    for (path, count) in &before {
        if path != MANIFEST_PATH {
            assert_eq!(server.hits(path), *count, "{path} retéléchargé");
        }
    }
    assert_eq!(places.witnessed(), ["capri.exe hook install --if-plugged"]);
    assert_eq!(tree(&places.install()), complete());

    // une image abîmée : seule elle est retéléchargée
    std::fs::write(
        places.install().join("assets").join("capri").join("perch").join("perch_blink.png"),
        b"abime",
    )
    .unwrap();
    let before = server.all_hits();
    let (outcome, said) = run(&places, &server, "1\n2\n", &NO);
    assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?} {said}");
    for (path, count) in &before {
        let expected =
            if path == MANIFEST_PATH || *path == image_path("perch_blink.png") { count + 1 } else { *count };
        assert_eq!(server.hits(path), expected, "{path}");
    }
    assert_eq!(tree(&places.install()), complete());
    assert_eq!(places.beside(), ["Capri"], "ni dossier de préparation, ni installation mise de côté");

    // désinstaller : aucun réseau, le hook débranché par le témoin, tout part
    let before = server.all_hits();
    let (outcome, said) = run(&places, &server, "2\n", &NO);
    assert_eq!(outcome, Outcome::Uninstalled { asides: false }, "{said}");
    assert_eq!(server.all_hits(), before, "rien de réseau pour désinstaller");
    assert!(!places.install().exists());
    assert!(places.beside().is_empty());
    assert!(!places.shortcut());
    assert_eq!(places.witnessed().last().map(String::as_str), Some("capri.exe hook uninstall"));
    assert!(places.config.join("logs").join("setup.log").is_file(), "le journal reste");
}

#[test]
fn answering_yes_launches_the_installed_program_never_waited_for() {
    let places = Places::new("lance");
    let server = Server::publishing(installer_bundle());
    let (outcome, said) = run(&places, &server, "1\n1\n", &NO);
    assert!(matches!(outcome, Outcome::Installed { launched: true, .. }), "{outcome:?} {said}");
    // le témoin, lancé sans être attendu, note le nom du programme qu'il remplace
    let deadline = Instant::now() + Duration::from_secs(20);
    while places.witnessed().is_empty() {
        assert!(Instant::now() < deadline, "le témoin n'a rien noté");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(places.witnessed(), ["capri.exe"]);
}

#[test]
fn a_damaged_download_installs_nothing_and_leaves_nothing() {
    let places = Places::new("abime");
    let server = Server::publishing(installer_bundle());
    let mut wrong = HOOK.to_vec();
    wrong[3] ^= 1;
    server.set(HOOK_PATH, Reply::Body(wrong));
    let (outcome, said) = run(&places, &server, "1\n", &NO);
    match &outcome {
        Outcome::Refused(Refusal::Download {
            piece: Piece::Program(name),
            failure: Failure::WrongDigest,
            ..
        }) => {
            assert_eq!(name, "capri-hook.exe");
        }
        other => panic!("{other:?} {said}"),
    }
    assert!(said.contains("le fichier reçu est abîmé"), "{said}");
    assert!(places.beside().is_empty(), "ni installation, ni dossier de préparation : {:?}", places.beside());
    assert!(!places.shortcut());
}

#[test]
fn a_redirected_image_is_refused_and_its_target_never_contacted() {
    let places = Places::new("redirection");
    let server = Server::publishing(installer_bundle());
    let elsewhere = "/ailleurs/perch.png";
    server.set(elsewhere, Reply::Body(image_bytes("perch.png")));
    server.set(&image_path("perch.png"), Reply::Redirect(elsewhere.to_owned()));
    let (outcome, said) = run(&places, &server, "1\n", &NO);
    assert!(
        matches!(
            &outcome,
            Outcome::Refused(Refusal::Download {
                piece: Piece::Image(_),
                failure: Failure::TooManyRedirects,
                ..
            })
        ),
        "{outcome:?} {said}"
    );
    assert_eq!(server.hits(elsewhere), 0, "jamais suivie");
    assert!(places.beside().is_empty());
}

#[test]
fn a_capri_folder_that_is_not_ours_is_never_touched() {
    let places = Places::new("etranger");
    let server = Server::publishing(installer_bundle());
    let foreign = places.install();
    std::fs::create_dir_all(foreign.join("dedans")).unwrap();
    std::fs::write(foreign.join("a-moi.txt"), b"pas a Capri").unwrap();
    std::fs::write(foreign.join("capri-installation"), b"une marque qui n'est pas la notre").unwrap();
    let before = tree(&foreign);
    let (outcome, said) = run(&places, &server, "1\n1\n", &NO);
    assert_eq!(outcome, Outcome::Refused(Refusal::Foreign), "{said}");
    assert!(!said.contains("Que veux-tu faire"), "aucune question : {said}");
    assert_eq!(tree(&foreign), before, "intact");
    assert_eq!(places.beside(), ["Capri"]);
    assert!(server.all_hits().is_empty(), "aucun réseau");
}

#[test]
fn a_stop_during_the_download_removes_the_preparation_folder() {
    let places = Places::new("arret");
    let server = Server::publishing(installer_bundle());
    let stop = Arc::new(AtomicBool::new(false));
    // le Ctrl+C arrive pendant que le programme se télécharge
    server.set(PROGRAM_PATH, Reply::RaiseThen(Arc::clone(&stop), PROGRAM.to_vec()));
    let (outcome, said) = run(&places, &server, "1\n", &stop);
    assert!(matches!(outcome, Outcome::Stopped { .. }), "{outcome:?} {said}");
    assert!(said.contains("Arrêté"), "{said}");
    assert!(places.beside().is_empty(), "le dossier de préparation est retiré : {:?}", places.beside());
    assert_eq!(server.hits(HOOK_PATH), 0, "rien d'autre n'est demandé");
    let log = std::fs::read_to_string(places.log()).unwrap();
    assert!(log.contains("dossier de préparation retiré"), "{log}");
}

#[test]
fn a_version_for_another_bundle_is_refused_before_any_download() {
    let places = Places::new("bundle");
    let server = Server::publishing(installer_bundle() + 1);
    let (outcome, said) = run(&places, &server, "1\n", &NO);
    assert!(matches!(outcome, Outcome::Refused(Refusal::NotInstallable { .. })), "{outcome:?}");
    assert!(said.contains("demande un installeur plus récent"), "{said}");
    assert_eq!(server.hits(PROGRAM_PATH), 0);
    assert!(places.beside().is_empty());
}

/// Sous Windows seulement : un programme de l'installation tenu ouvert (comme une Capri qui
/// tourne) fait attendre quelques secondes, puis refuser, sans rien changer.
#[cfg(windows)]
#[test]
fn a_program_in_use_is_waited_for_then_refused() {
    let places = Places::new("en-cours");
    let server = Server::publishing(installer_bundle());
    let (outcome, _) = run(&places, &server, "1\n2\n", &NO);
    assert_eq!(outcome, installed(VERSION));
    let before = tree(&places.install());
    let held = std::fs::File::open(places.install().join("capri.exe")).unwrap();
    let started = Instant::now();
    let (outcome, said) = run(&places, &server, "1\n2\n", &NO);
    assert_eq!(outcome, Outcome::Refused(Refusal::Running), "{said}");
    assert!(said.contains("Capri est en cours d'utilisation : j'attends quelques secondes"), "{said}");
    assert!(started.elapsed() >= Duration::from_secs(3), "il a attendu : {:?}", started.elapsed());
    drop(held);
    assert_eq!(tree(&places.install()), before, "rien n'a changé");
    assert_eq!(places.beside(), ["Capri"]);
}

/// Sous Windows seulement : un refus passager (un fichier tenu ouvert sans partage, par un autre
/// fil, relâché une demi-seconde plus tard, comme un antivirus) est retenté ; le renommage et le
/// retrait finissent par réussir, et le journal dit qu'il a fallu s'y reprendre.
#[cfg(windows)]
#[test]
fn a_passing_refusal_is_tried_again() {
    use std::os::windows::fs::OpenOptionsExt;

    use capri_chat::update::setup::World;
    use capri_setup::world::Executor;

    let places = Places::new("passager");
    let stop = AtomicBool::new(false);
    let mut world = Executor::new(&stop, Some(places.log()));
    let hold = |path: &std::path::Path| {
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            drop(held);
        })
    };
    // un renommage
    let from = places.base.join("a");
    std::fs::write(&from, b"a").unwrap();
    let released = hold(&from);
    assert!(world.rename(&from, &places.base.join("b")).is_ok());
    released.join().unwrap();
    assert!(!from.exists() && places.base.join("b").is_file());
    // un retrait de dossier : la marque reste jusqu'au bout, puis part
    let folder = places.base.join("dossier");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("marque"), b"m").unwrap();
    std::fs::write(folder.join("tenu"), b"x").unwrap();
    let released = hold(&folder.join("tenu"));
    assert!(world.remove_folder(&folder, "marque").is_ok());
    released.join().unwrap();
    assert!(!folder.exists());
    drop(world);
    let log = std::fs::read_to_string(places.log()).unwrap();
    assert!(log.contains("exécutant : renommage réussi après"), "{log}");
    assert!(log.contains("exécutant : retrait d'un dossier réussi après"), "{log}");
    check_journal(&places);
}
