//! D'où part l'installeur : où regarder (GitHub, ou un faux serveur de cette machine), les deux
//! dossiers (le dossier des programmes de l'utilisateur et son menu Démarrer), et son journal.
//!
//! **En vrai** (la version livrée, toujours ; la version de débogage sans aucune variable
//! d'essai) : GitHub, les deux dossiers connus de Windows (`capri_platform::setup::programs_dir`
//! et `start_menu_dir`, les seules fonctions qui les désignent), le journal
//! `%LOCALAPPDATA%\Capri\logs\setup.log`. Ailleurs que sous Windows, ces dossiers n'existent pas :
//! il le dit et s'arrête. Et, comme l'app, **jamais GitHub depuis un essai** : `CAPRI_CONFIG_DIR`
//! posée sans répétition, il refuse (`capri_chat::update::source`, `Offline::Rehearsal`).
//!
//! **Une répétition** (version de débogage seulement ; la version livrée ne lit aucune de ces
//! variables) : [`URL_ENV`] (un faux serveur de cette machine, `http://127.0.0.1:<port>/…`, de la
//! forme de GitHub : toute autre adresse est refusée, **jamais remplacée par GitHub**),
//! [`PROGRAMS_ENV`] et [`START_MENU_ENV`] (les dossiers d'essai, absolus) et `CAPRI_CONFIG_DIR`
//! (le journal y va : `<CAPRI_CONFIG_DIR>/logs/setup.log`). **Les quatre ensemble, ou rien** : une
//! répétition à moitié posée est refusée (jamais un faux serveur vers les vrais dossiers, ni GitHub
//! vers des dossiers d'essai). En plus, facultatifs : [`WITNESS_ENV`], un fichier où le programme
//! témoin note ce qu'on lui demande (sans lui, pendant une répétition, l'installeur **ne lance
//! jamais** le programme installé : le hook de Claude Code et « Lancer Capri » échouent sans rien
//! exécuter) ; et [`CATALOG_ENV`], une autre liste d'images (le texte de `tools/images.list`),
//! pour installer de fausses images servies par le faux serveur. Le verrou d'instance d'une
//! répétition porte un nom à elle, tiré de `CAPRI_CONFIG_DIR` : deux répétitions du même dossier
//! d'essai se gênent, comme deux vrais installeurs, mais jamais un vrai installeur.

use std::ffi::OsString;
use std::path::PathBuf;

use capri_chat::update::{self, Offline, Source, digest};
use capri_claude::places::{self, CAPRI_DIR_ENV, System};

/// L'adresse du faux serveur d'une répétition (version de débogage).
pub const URL_ENV: &str = "CAPRI_SETUP_URL";
/// Le dossier des programmes d'une répétition.
pub const PROGRAMS_ENV: &str = "CAPRI_SETUP_PROGRAMS";
/// Le menu Démarrer d'une répétition.
pub const START_MENU_ENV: &str = "CAPRI_SETUP_START_MENU";
/// Le fichier du programme témoin d'une répétition, qui note ce qu'on lui demande.
pub const WITNESS_ENV: &str = "CAPRI_SETUP_WITNESS";
/// Une autre liste d'images pour une répétition.
pub const CATALOG_ENV: &str = "CAPRI_SETUP_CATALOG";

/// D'où il part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub source: Source,
    pub programs: PathBuf,
    pub start_menu: PathBuf,
    /// Le journal ; `None` si sa place est inconnue (il n'y en a pas).
    pub log: Option<PathBuf>,
    pub rehearsal: Option<Rehearsal>,
}

/// Ce qu'une répétition change de plus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rehearsal {
    /// Ajouté au nom du verrou d'instance.
    pub lock_tag: String,
    /// Où ranger le fichier de verrou de repli (ailleurs que sous Windows) : `CAPRI_CONFIG_DIR`.
    pub lock_dir: PathBuf,
    /// Le fichier du programme témoin.
    pub witness: Option<PathBuf>,
    /// Une autre liste d'images.
    pub catalog: Option<PathBuf>,
}

/// Pourquoi il ne part pas.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// Pas sous Windows (ou ses dossiers connus refusés) : il n'installe rien ici.
    Folders,
    /// Un dossier d'essai posé sans répétition : jamais GitHub depuis un essai.
    TestFolder,
    /// Une répétition à moitié posée : ce qui manque.
    Half(Vec<&'static str>),
    /// L'adresse d'essai n'est pas un serveur de cette machine.
    NotThisMachine,
    /// Un dossier d'essai qui n'est pas un chemin absolu.
    NotAbsolute(&'static str),
}

impl Refused {
    /// Ce qu'il dit (dans la console). Une répétition parle de ses variables : seul un développeur
    /// la pose.
    pub fn say(&self) -> String {
        match self {
            Self::Folders => {
                if cfg!(windows) {
                    "Je ne trouve pas les dossiers de ce PC où installer Capri : je n'installe rien."
                        .to_owned()
                } else {
                    "Cet installeur ne sert que sous Windows : je n'installe rien ici.".to_owned()
                }
            }
            Self::TestFolder => format!(
                "{CAPRI_DIR_ENV} est posée : depuis un essai, je ne joins jamais GitHub. Je n'installe rien."
            ),
            Self::Half(missing) => format!(
                "Une répétition pose ensemble {URL_ENV}, {PROGRAMS_ENV}, {START_MENU_ENV} et {CAPRI_DIR_ENV} : \
                 il manque {}. Je n'installe rien.",
                missing.join(", ")
            ),
            Self::NotThisMachine => format!(
                "{URL_ENV} ne désigne pas un serveur de cette machine (http://127.0.0.1:<port>/…) : je n'installe \
                 rien, et GitHub ne la remplace pas."
            ),
            Self::NotAbsolute(name) => format!("{name} n'est pas un chemin absolu : je n'installe rien."),
        }
    }
}

/// D'où il part, d'après l'environnement (`env` : `std::env::var_os` en vrai, une table dans les
/// essais), la version (`debug` : la version de débogage,
/// seule à lire les variables d'une répétition) et, en vrai seulement, les deux dossiers du
/// système (`folders`, jamais appelée pendant une répétition).
pub fn resolve(
    env: impl Fn(&str) -> Option<OsString>,
    debug: bool,
    folders: impl FnOnce() -> Option<(PathBuf, PathBuf)>,
) -> Result<Setting, Refused> {
    // une valeur vide est inutilisable ; mais une répétition se reconnaît à sa variable **posée,
    // vide ou non** (la règle du dépôt, `update_setup::rehearsing` dans l'app) : une répétition
    // posée vide est refusée, jamais prise pour le vrai
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    let config = set(CAPRI_DIR_ENV);
    if debug {
        let url = set(URL_ENV);
        let programs = set(PROGRAMS_ENV);
        let start_menu = set(START_MENU_ENV);
        let posed = [URL_ENV, PROGRAMS_ENV, START_MENU_ENV, WITNESS_ENV, CATALOG_ENV]
            .iter()
            .any(|name| env(name).is_some());
        if posed {
            let missing: Vec<&'static str> = [
                (URL_ENV, url.is_some()),
                (PROGRAMS_ENV, programs.is_some()),
                (START_MENU_ENV, start_menu.is_some()),
                (CAPRI_DIR_ENV, config.is_some()),
            ]
            .into_iter()
            .filter(|(_, present)| !present)
            .map(|(name, _)| name)
            .collect();
            let (Some(url), Some(programs), Some(start_menu), Some(config)) =
                (url, programs, start_menu, config)
            else {
                return Err(Refused::Half(missing));
            };
            let url = url.to_string_lossy().into_owned();
            let source = match update::source(true, Some(&url)) {
                Ok(source @ Source::ThisMachine { .. }) => source,
                Ok(Source::GitHub) | Err(Offline::NotThisMachine(_) | Offline::Rehearsal) => {
                    return Err(Refused::NotThisMachine);
                }
            };
            let (programs, start_menu) = (PathBuf::from(programs), PathBuf::from(start_menu));
            for (name, path) in [(PROGRAMS_ENV, &programs), (START_MENU_ENV, &start_menu)] {
                if !path.is_absolute() {
                    return Err(Refused::NotAbsolute(name));
                }
            }
            let digest = digest::hex(&digest::sha256(config.as_encoded_bytes()));
            let rehearsal = Rehearsal {
                lock_tag: digest[..16].to_owned(),
                lock_dir: PathBuf::from(&config),
                witness: set(WITNESS_ENV).map(PathBuf::from),
                catalog: set(CATALOG_ENV).map(PathBuf::from),
            };
            let log = places::setup_log_file(&env, System::CURRENT).ok();
            return Ok(Setting { source, programs, start_menu, log, rehearsal: Some(rehearsal) });
        }
    }
    if config.is_some() {
        return Err(Refused::TestFolder);
    }
    let (programs, start_menu) = folders().ok_or(Refused::Folders)?;
    let log = places::setup_log_file(&env, System::CURRENT).ok();
    Ok(Setting { source: Source::GitHub, programs, start_menu, log, rehearsal: None })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use capri_chat::update::Route;

    use super::*;

    fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let vars: HashMap<String, OsString> =
            vars.iter().map(|(name, value)| ((*name).to_owned(), OsString::from(value))).collect();
        move |name| vars.get(name).cloned()
    }

    /// Un chemin absolu sur ce système.
    fn absolute(name: &str) -> String {
        std::env::temp_dir().join(name).to_string_lossy().into_owned()
    }

    fn real() -> Option<(PathBuf, PathBuf)> {
        Some((PathBuf::from("C:\\Users\\moi\\AppData\\Local\\Programs"), PathBuf::from("C:\\Menu")))
    }

    const LOCAL: &str = "http://127.0.0.1:8123/releases/latest/download/latest.json";

    #[test]
    fn for_real_it_takes_github_and_the_system_folders() {
        for debug in [false, true] {
            let found = resolve(env(&[("LOCALAPPDATA", "C:\\L"), ("HOME", "/h")]), debug, real).unwrap();
            assert_eq!(found.source, Source::GitHub);
            assert_eq!(found.programs, real().unwrap().0);
            assert_eq!(found.rehearsal, None);
            assert!(found.log.is_some_and(|log| log.ends_with(Path::new("logs").join("setup.log"))));
            // sans les dossiers du système (ailleurs que sous Windows) : rien
            assert_eq!(resolve(env(&[]), debug, || None), Err(Refused::Folders));
        }
    }

    #[test]
    fn a_test_folder_alone_never_reaches_github() {
        for debug in [false, true] {
            let refused = resolve(env(&[(CAPRI_DIR_ENV, "/tmp/essai")]), debug, || panic!("pas les vrais"));
            assert_eq!(refused, Err(Refused::TestFolder));
        }
    }

    #[test]
    fn a_rehearsal_sets_its_four_places_together_or_is_refused() {
        let (programs, menu) = (absolute("programmes"), absolute("menu"));
        let full = [
            (URL_ENV, LOCAL),
            (PROGRAMS_ENV, programs.as_str()),
            (START_MENU_ENV, menu.as_str()),
            (CAPRI_DIR_ENV, "/tmp/essai-setup"),
        ];
        let found = resolve(env(&full), true, || panic!("jamais les vrais dossiers")).unwrap();
        assert_eq!(
            found.source,
            Source::ThisMachine { url: LOCAL.to_owned(), route: Route::this_machine(8123).unwrap() }
        );
        assert_eq!(found.programs, PathBuf::from(&programs));
        assert_eq!(found.log, Some(Path::new("/tmp/essai-setup").join("logs").join("setup.log")));
        let rehearsal = found.rehearsal.unwrap();
        assert_eq!(rehearsal.lock_tag.len(), 16);
        assert_eq!(rehearsal.witness, None);
        // chacune qui manque (ou vide) : refusée, et dite
        for skipped in 0..full.len() {
            for empty in [false, true] {
                let vars: Vec<(&str, &str)> = full
                    .iter()
                    .enumerate()
                    .filter_map(|(at, var)| match (at == skipped, empty) {
                        (false, _) => Some(*var),
                        (true, true) => Some((var.0, "")),
                        (true, false) => None,
                    })
                    .collect();
                let refused = resolve(env(&vars), true, || panic!("jamais les vrais dossiers"));
                assert_eq!(refused, Err(Refused::Half(vec![full[skipped].0])), "{vars:?}");
            }
        }
        // les quatre posées mais vides : une répétition, refusée (jamais le vrai, jamais GitHub)
        let empty = [(URL_ENV, ""), (PROGRAMS_ENV, ""), (START_MENU_ENV, ""), (CAPRI_DIR_ENV, "")];
        let refused = resolve(env(&empty), true, || panic!("jamais les vrais dossiers"));
        assert!(matches!(&refused, Err(Refused::Half(missing)) if missing.len() == 4), "{refused:?}");
        for alone in [URL_ENV, PROGRAMS_ENV, START_MENU_ENV, WITNESS_ENV, CATALOG_ENV] {
            let refused = resolve(env(&[(alone, "")]), true, || panic!("jamais les vrais dossiers"));
            assert!(matches!(refused, Err(Refused::Half(_))), "{alone} posée vide");
        }
        // le témoin seul suffit à en faire une répétition, refusée
        let refused = resolve(env(&[(WITNESS_ENV, "/tmp/temoin")]), true, || panic!("jamais"));
        assert!(matches!(refused, Err(Refused::Half(missing)) if missing.len() == 4));
        // un autre dossier d'essai, un autre verrou
        let mut other = full;
        other[3] = (CAPRI_DIR_ENV, "/tmp/essai-autre");
        assert_ne!(
            resolve(env(&other), true, || None).unwrap().rehearsal.unwrap().lock_tag,
            rehearsal.lock_tag
        );
    }

    #[test]
    fn a_test_address_must_be_this_machine_and_is_never_replaced_by_github() {
        let (programs, menu) = (absolute("programmes"), absolute("menu"));
        for url in [
            "https://github.com/Thai-v4/capri-daemon/releases/latest/download/latest.json",
            "http://192.168.1.2:8123/latest.json",
            "http://localhost:8123/latest.json",
            "pas une adresse",
        ] {
            let vars = [
                (URL_ENV, url),
                (PROGRAMS_ENV, programs.as_str()),
                (START_MENU_ENV, menu.as_str()),
                (CAPRI_DIR_ENV, "/tmp/essai"),
            ];
            assert_eq!(resolve(env(&vars), true, || panic!("jamais")), Err(Refused::NotThisMachine), "{url}");
        }
        let vars = [
            (URL_ENV, LOCAL),
            (PROGRAMS_ENV, "programmes"),
            (START_MENU_ENV, menu.as_str()),
            (CAPRI_DIR_ENV, "/tmp/essai"),
        ];
        assert_eq!(resolve(env(&vars), true, || panic!("jamais")), Err(Refused::NotAbsolute(PROGRAMS_ENV)));
    }

    #[test]
    fn the_shipped_version_reads_no_rehearsal_variable() {
        let (programs, menu) = (absolute("programmes"), absolute("menu"));
        let vars = [(URL_ENV, LOCAL), (PROGRAMS_ENV, programs.as_str()), (START_MENU_ENV, menu.as_str())];
        let found = resolve(env(&vars), false, real).unwrap();
        assert_eq!(found.source, Source::GitHub, "ignorées");
        assert_eq!(found.programs, real().unwrap().0);
        // mais un dossier d'essai l'arrête toujours
        let mut with_config = vars.to_vec();
        with_config.push((CAPRI_DIR_ENV, "/tmp/essai"));
        assert_eq!(resolve(env(&with_config), false, real), Err(Refused::TestFolder));
    }

    #[test]
    fn every_refusal_is_one_sentence_without_a_command() {
        for refused in [
            Refused::Folders,
            Refused::TestFolder,
            Refused::Half(vec![URL_ENV]),
            Refused::NotThisMachine,
            Refused::NotAbsolute(PROGRAMS_ENV),
        ] {
            let said = refused.say();
            assert!(
                said.ends_with('.') && !said.contains("cargo") && !said.contains("capri-setup"),
                "{said}"
            );
        }
    }
}
