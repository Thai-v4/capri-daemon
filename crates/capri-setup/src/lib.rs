//! L'installeur de Capri pour Windows : **il exécute, il ne décide rien.**
//!
//! Tout ce qui se décide (quoi télécharger et d'où, dans quel ordre créer, vérifier, renommer, quoi
//! défaire, ce qui se dit) est dans le cœur pur, `capri_chat::update::setup`, essayé de bout en
//! bout dans un faux monde. Ici, ce qui agit, derrière ses deux traits :
//! - [`front::Console`] : la façade `Front`, une console en français ; lecture et écriture
//!   injectables, pour des questions et réponses simulées ;
//! - [`world::Executor`] : l'exécutant `World` : le vrai disque (std), le vrai réseau
//!   (`capri_net::update`), le système (`capri_platform::setup`), le journal ([`journal`]) ;
//! - [`setting`] : d'où il part (les deux dossiers du système, ou ceux d'une répétition) ;
//! - [`tree`] : retirer un dossier sans suivre un lien ni une jonction, sa marque en dernier.
//!
//! **Aucun `unsafe` ici** : ce que seul le système sait faire (renommer sans remplacer, le verrou
//! d'instance, le gestionnaire de Ctrl+C, les dossiers connus, le raccourci) vit dans
//! `capri-platform`.
//!
//! **Ailleurs que sous Windows**, il n'installe rien pour de vrai (`programs_dir` refuse : il le
//! dit et s'arrête). Ses répétitions y tournent pourtant, pour les essais : des exécutants de
//! repli en std sûr (`world::elsewhere`), **qui ne sont pas le produit** (le renommage y regarde
//! la place puis renomme, sans la garantie de Windows ; le verrou est un fichier verrouillé ; le
//! raccourci, un fichier texte).
//!
//! **« Installer Detection » de Windows, et le manifeste `asInvoker`.** D'après « User Account
//! Control settings and configuration » (Microsoft Learn), le réglage « Detect application
//! installations and prompt for elevation » est **activé par défaut sur l'édition Famille
//! seulement**. Microsoft ne documente plus à quels programmes il s'applique (l'ancienne
//! restriction aux programmes 32 bits sans `requestedExecutionLevel` n'est plus sur son site). Un
//! cas est rapporté (openai/codex, rapport 24050) : un programme Rust 64 bits sans manifeste, nommé
//! `…-setup.exe`, refusé par l'erreur 740 (« requires elevation ») sous Windows 11 Famille, réparé
//! chez son auteur par un manifeste `asInvoker` ; que le nom du fichier en soit la cause y est une
//! hypothèse de l'auteur, pas une certitude. Sans manifeste, la conséquence serait : un
//! utilisateur administrateur garde son compte, mais **tout tourne élevé**, Capri lancée à la fin
//! comprise ; un utilisateur ordinaire devrait donner les identifiants d'un autre compte, et
//! l'installation irait **dans les dossiers de ce compte-là**. D'où le manifeste `asInvoker`
//! embarqué par l'éditeur de liens (`build.rs`, sans compilateur de ressources ni crate), sans
//! changer le nom. Qu'il soit dans le programme construit, un essai et une étape de la CI le
//! vérifient sous Windows (passés dans la CI le 11 décembre 2026). **Reste à voir sur un vrai
//! PC** : que Windows Famille ne demande plus rien.

#![forbid(unsafe_code)]

pub mod front;
pub mod journal;
pub mod setting;
pub mod tree;
pub mod witness;
pub mod world;

use capri_chat::update::setup::Installer;
use capri_chat::update::{self, Version};

/// Les mentions des images et de leurs auteurs, que l'installeur porte et écrit à côté des
/// programmes (`CREDITS.md`), comme `Capri.app`.
pub const CREDITS: &str = include_str!("../../../CREDITS.md");

/// Le numéro de bundle de sa liste d'images : celui que publie la version (le même fichier que
/// pour `Capri.app`).
const BUNDLE_FORMAT: &str = include_str!("../../../tools/macos/bundle-format");

/// Ce que porte l'installeur : sa version (celle du dépôt), et le numéro de bundle de sa liste
/// d'images.
pub fn installer() -> Installer {
    Installer {
        version: Version::parse(env!("CARGO_PKG_VERSION")).expect("la version du Cargo.toml est lisible"),
        bundle: update::bundle_format(BUNDLE_FORMAT).expect("tools/macos/bundle-format est lisible"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installer_knows_its_version_and_its_bundle() {
        let installer = installer();
        assert_eq!(installer.version.to_string(), env!("CARGO_PKG_VERSION"));
        assert!(installer.bundle >= 1);
        assert!(CREDITS.contains("Capri"));
    }

    /// Sous Windows : ce programme d'essais (`capri_setup-<empreinte>.exe`) porte lui aussi le
    /// manifeste `asInvoker` de `build.rs` (`rustc-link-arg` vaut pour les essais).
    #[cfg(windows)]
    #[test]
    fn the_test_program_carries_an_as_invoker_manifest_too() {
        let bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        // écrits à l'envers : ce programme ne doit pas les trouver dans ses propres textes
        let forward = |reversed: &str| reversed.chars().rev().collect::<String>();
        let (level, invoker) = (forward("leveLnoitucexEdetseuqer"), forward("rekovnIsa"));
        assert!(text.contains(&level) && text.contains(&invoker));
    }
}
