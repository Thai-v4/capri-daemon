//! La bulle où l'on répond à Claude Code, vérifiée dans sa vraie fenêtre AppKit, jamais montrée :
//! `capri answers shots` rend ses images dans un dossier temporaire, puis joue le clavier, ce que
//! VoiceOver y trouve, les clics que la garde doit refuser (en retard, fenêtre invisible ou déplacée),
//! et compare les images de commandes voisines.
//!
//! Ignoré : il demande une session graphique. À relancer après tout changement de la bulle :
//! `cargo test -p capri-app --test bulle_de_reponse -- --ignored`.

#![cfg(all(target_os = "macos", debug_assertions))]

use std::process::Command;

#[test]
#[ignore = "demande une session graphique"]
fn the_bubble_refuses_what_it_must_and_never_shows_two_commands_alike() {
    let folder = std::env::temp_dir().join(format!("capri-bulle-{}", std::process::id()));
    let output = Command::new(env!("CARGO_BIN_EXE_capri"))
        .args(["answers", "shots"])
        .arg(folder.join("images"))
        .env("CAPRI_CONFIG_DIR", folder.join("capri"))
        .output()
        .expect("capri se lance");
    let _ = std::fs::remove_dir_all(&folder);
    let said = String::from_utf8_lossy(&output.stdout);
    let failed: Vec<&str> = said.lines().filter(|line| line.starts_with("ÉCHEC")).collect();
    assert!(
        output.status.success() && failed.is_empty(),
        "{failed:#?}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(said.lines().filter(|line| line.starts_with("ok")).count() >= 25, "{said}");
}
