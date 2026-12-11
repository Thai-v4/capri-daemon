//! `capri-setup` : l'installeur de Capri pour Windows. Voir la bibliothèque du même crate, et le
//! cœur qui décide de tout, `capri_chat::update::setup`.
//!
//! Le déroulé de ce programme : le gestionnaire de Ctrl+C posé avant tout ; d'où il part
//! (`setting::resolve` : les vrais dossiers et GitHub, ou une répétition en version de débogage) ;
//! la console et l'exécutant ; le cœur (`run`), qui prend le verrou d'instance avant de rien
//! regarder ni écrire au journal. Lancé par un double-clic (sa console n'est qu'à lui, et son
//! entrée est cette console), il attend Entrée avant de laisser sa fenêtre se fermer, refus et
//! panique compris : sinon sa conclusion disparaîtrait avec elle. Depuis un terminal, ou l'entrée
//! par un tube, non. Une panique : son emplacement et son fil dans `setup.log` (jamais son
//! message), une phrase à l'écran. Le code de sortie : 0 si tout s'est bien passé (installée,
//! désinstallée, ou rien demandé), 1 sinon.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::{BufReader, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use capri_chat::update::setup::{self as core, Context};
use capri_core::images::Catalog;
use capri_setup::front::Console;
use capri_setup::setting::{self, Setting};
use capri_setup::world::{Executor, Rehearsing, Witness};
use capri_setup::{CREDITS, installer};

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    #[cfg(debug_assertions)]
    if args.get(1).is_some_and(|arg| arg == capri_setup::witness::ARG) {
        return ExitCode::from(u8::try_from(capri_setup::witness::run(&args[2..])).unwrap_or(1));
    }
    drop(args);
    // avant tout : un Ctrl+C ne fait plus que lever le drapeau (sans console, ou ailleurs que sous
    // Windows, il garde son effet par défaut)
    let _ = capri_platform::setup::watch_interrupts();
    // une vraie console : jeter ce qui est tapé d'avance ; et, si elle n'est qu'à lui (un
    // double-clic), attendre Entrée à la fin. Jamais quand l'entrée est un tube.
    let interactive = std::io::stdin().is_terminal();
    let alone = interactive && capri_platform::console::is_alone() == Some(true);
    let mut front = Console::new(
        BufReader::new(std::io::stdin()),
        std::io::stdout(),
        capri_platform::setup::interruptions(),
    )
    .discarding_typed_ahead(interactive);
    front.say(&format!("Installeur de Capri {}", installer().version));
    let installed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        install(&mut front, capri_platform::setup::interrupted())
    }));
    let succeeded = installed.unwrap_or_else(|_| {
        // le journal n'est cité que s'il a vraiment reçu la ligne de la panique (pas avant
        // `watch_panics`, ni avant son ouverture, ni éteint)
        front.say(if capri_setup::journal::panic_noted() {
            "Je me suis arrêté sur une erreur imprévue : son emplacement est noté dans mon journal \
             (setup.log, à côté de celui de Capri). Relance-moi : je reprendrai proprement ce qui a été \
             interrompu."
        } else {
            "Je me suis arrêté sur une erreur imprévue. Relance-moi : je reprendrai proprement ce qui a \
             été interrompu."
        });
        false
    });
    if alone {
        front.wait_to_close();
    }
    if succeeded { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// D'où il part, puis le cœur. Rend si tout s'est bien passé.
fn install(front: &mut Console<'_, std::io::Stdout>, stop: &AtomicBool) -> bool {
    let setting =
        match setting::resolve(|name| std::env::var_os(name), cfg!(debug_assertions), system_folders) {
            Ok(setting) => setting,
            Err(refused) => {
                front.say(&refused.say());
                return false;
            }
        };
    let Setting { source, programs, start_menu, log, rehearsal } = setting;
    let catalog = match rehearsal.as_ref().and_then(|rehearsal| rehearsal.catalog.as_ref()) {
        None => Catalog::bundled(),
        Some(file) => match std::fs::read_to_string(file) {
            Ok(text) => Catalog::parse(&text),
            Err(_) => {
                front.say("La liste d'images d'essai est illisible : je n'installe rien.");
                return false;
            }
        },
    };
    let Ok(catalog) = catalog else {
        front.say("Ma liste d'images est illisible : je n'installe rien.");
        return false;
    };
    let mut world = match rehearsal {
        None => Executor::new(stop, log),
        Some(rehearsal) => {
            let witness = rehearsal
                .witness
                .and_then(|journal| std::env::current_exe().ok().map(|program| Witness { program, journal }));
            let rehearsing =
                Rehearsing { lock_tag: rehearsal.lock_tag, lock_dir: rehearsal.lock_dir, witness };
            Executor::rehearsal(stop, log, rehearsing)
        }
    };
    // une panique : son emplacement dans le journal, s'il est ouvert (jamais avant le verrou)
    capri_setup::journal::watch_panics(world.journal());
    let context = Context {
        installer: installer(),
        catalog: &catalog,
        source,
        programs,
        start_menu,
        pid: std::process::id(),
        credits: CREDITS,
    };
    core::run(&context, front, &mut world).succeeded()
}

/// Les deux dossiers du système : ceux de Windows, seules fonctions qui les désignent ; ailleurs,
/// aucun.
fn system_folders() -> Option<(PathBuf, PathBuf)> {
    Some((capri_platform::setup::programs_dir().ok()?, capri_platform::setup::start_menu_dir().ok()?))
}
