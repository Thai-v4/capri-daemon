//! Ce que l'installeur de Windows demande au système, et rien d'autre : où installer, où est le
//! menu Démarrer de l'utilisateur, si un programme est en cours d'utilisation, le raccourci du
//! menu Démarrer, et lancer un programme sans console.
//!
//! Ce module ne décide ni quoi installer, ni où, ni sous quel nom : c'est le cœur pur de
//! l'installeur, un autre lot. Il reçoit des chemins et des noms. Ses règles :
//! - **seules [`programs_dir`] et [`start_menu_dir`] désignent les vrais dossiers** (des dossiers
//!   connus de Windows, par `SHGetKnownFolderPath`) ; tout le reste reçoit ses dossiers en
//!   paramètre, et les essais travaillent dans un dossier temporaire ;
//! - **un raccourci qui ne mène pas dans notre dossier d'installation n'est jamais écrit par-dessus
//!   ni retiré** (ni un lien, ni un dossier qui porte son nom, ni un fichier illisible comme
//!   raccourci) : sa cible est lue d'abord ([`find_shortcut`]), et comparée par [`points_into`] ;
//! - un raccourci s'écrit sous un nom temporaire du même dossier, se relit, puis est renommé :
//!   jamais un raccourci à moitié écrit sous son vrai nom ; et rien n'est renommé si celui qui
//!   était là a changé entre-temps ;
//! - savoir si un programme est en cours d'utilisation ([`usage`]) ne le modifie jamais, et **on
//!   ne tue ni ne signale jamais aucun processus** ; aucun processus n'est énuméré ;
//! - rien n'est écrit dans le journal ici, aucun titre de fenêtre ni nom d'app n'est lu.
//!
//! Et ce que le programme de l'installeur (`capri-setup`) doit garantir au cœur
//! (`capri_chat::update::setup::World`), et que seul le système sait faire :
//! - **renommer sans jamais remplacer** ([`rename_no_replace`] : `MoveFileExW` sans
//!   `MOVEFILE_REPLACE_EXISTING` ; jamais `std::fs::rename`, qui remplace un fichier) ;
//! - **le verrou d'instance unique** ([`lock_instance`] : un mutex nommé `Local\<nom>`, que le
//!   système détruit quand son dernier descripteur est fermé, mort du processus comprise ; il ne
//!   dépend d'aucun dossier) ;
//! - **l'arrêt demandé** ([`watch_interrupts`] : Ctrl+C et Ctrl+Pause lèvent [`interrupted`] et
//!   comptent dans [`interruptions`], et **rien d'autre** : le gestionnaire ne quitte jamais
//!   lui-même ; fermer la console tue le processus, comme avant).
//!
//! **Écrit et compilé depuis un Mac, jamais exécuté sur un vrai PC.** Ses essais Windows tournent
//! dans la CI (windows-latest) : les douze premiers y sont passés le 9 décembre 2026 ; ceux du
//! renommage, du verrou et de l'arrêt (écrits le 10 décembre 2026) y sont passés le 11 décembre
//! 2026, sur les trois systèmes.
//! Ce qui reste supposé est écrit « supposé » à sa place ; ce que la documentation ne dit pas et
//! que ces essais vérifient est dit « vérifié dans la CI ».
//!
//! Ailleurs que sous Windows : [`SetupError::Unavailable`].

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[cfg(windows)]
#[path = "windows/setup.rs"]
mod imp;

#[cfg(not(windows))]
mod imp {
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};

    use super::{Found, Removed, SetupError, Shortcut, Usage, Written};

    pub fn programs_dir() -> Result<PathBuf, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn start_menu_dir() -> Result<PathBuf, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn usage(_program: &Path) -> Result<Usage, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn find_shortcut(_file: &Path, _ours: &Path) -> Result<Found, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn write_shortcut(_file: &Path, _shortcut: &Shortcut, _ours: &Path) -> Result<Written, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn remove_shortcut(_file: &Path, _ours: &Path) -> Result<Removed, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn start_detached(_program: &Path, _args: &[&OsStr]) -> Result<u32, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn rename_no_replace(_from: &Path, _to: &Path) -> Result<(), SetupError> {
        Err(SetupError::Unavailable)
    }

    /// Jamais construit ici : [`lock_instance`] refuse.
    pub enum Held {}

    pub fn lock_instance(_name: &str) -> Result<Option<Held>, SetupError> {
        Err(SetupError::Unavailable)
    }

    pub fn watch_interrupts() -> Result<(), SetupError> {
        Err(SetupError::Unavailable)
    }
}

/// Ce système a-t-il un menu Démarrer et des dossiers connus de Windows ?
pub const AVAILABLE: bool = cfg!(windows);

/// L'extension d'un raccourci.
pub const SHORTCUT_EXTENSION: &str = "lnk";

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("ce système n'a ni menu Démarrer ni dossiers connus de Windows")]
    Unavailable,
    #[error("{} n'est pas un chemin absolu", .0.display())]
    NotAbsolute(PathBuf),
    #[error("« {0} » n'est pas un nom de raccourci permis")]
    BadName(String),
    #[error("{} ne mène pas dans {}", target.display(), folder.display())]
    Outside { target: PathBuf, folder: PathBuf },
    #[error("{} existe déjà et ne mène pas dans notre dossier : on n'y touche pas", .0.display())]
    Foreign(PathBuf),
    #[error("{} a changé pendant l'opération : rien n'a été fait, réessaie", .0.display())]
    Changed(PathBuf),
    #[error("{0:?} contient un caractère nul : il ne passe pas au système")]
    Nul(String),
    #[error("le raccourci {} n'a pas été écrit comme demandé", .0.display())]
    Unverified(PathBuf),
    #[error("{what} : le système a refusé (code {code:#010x})")]
    System { what: &'static str, code: u32 },
    #[error("{what} de {} : {source}", path.display())]
    Io { what: &'static str, path: PathBuf, source: std::io::Error },
}

/// Un programme est-il en cours d'utilisation ? (voir [`usage`])
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// Personne ne le tient ouvert : on peut le remplacer.
    Free,
    /// Le système refuse de l'ouvrir en écriture sans partage (`ERROR_SHARING_VIOLATION`) : un
    /// processus le tient ouvert, ou il tourne (pour un `.exe` qui tourne : pas documenté, vérifié
    /// dans la CI sur le programme d'essai, voir [`usage`]).
    InUse,
    /// Il n'y a rien à ce chemin.
    Absent,
    /// Il y a là autre chose qu'un fichier ordinaire (un dossier, un lien) : il n'est pas ouvert.
    NotAFile,
    /// Un autre refus du système ; son code d'erreur (`ERROR_ACCESS_DENIED`, 5, pour un fichier en
    /// lecture seule, par exemple).
    Failed(u32),
}

/// Le raccourci à écrire : sa cible, son dossier de travail et sa description (que Windows ne
/// montre pas : « Shortcuts have descriptions, but the user never sees them », d'après « Shell
/// Links »). Tous deux des chemins absolus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub target: PathBuf,
    pub working_dir: PathBuf,
    pub description: String,
}

/// Ce qu'il y a à la place d'un raccourci.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Absent,
    /// Un raccourci qui mène dans notre dossier d'installation : sa cible et son dossier de travail,
    /// tels que Windows les relit.
    Ours {
        target: PathBuf,
        working_dir: PathBuf,
    },
    /// Autre chose : un raccourci qui mène ailleurs, un fichier qui n'est pas un raccourci lisible,
    /// un lien, un dossier. On n'y touche pas.
    Foreign,
}

/// Ce qu'une écriture de raccourci a fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// Il n'y avait rien : il est écrit.
    Created,
    /// Le nôtre est remplacé.
    Replaced,
}

/// Ce qu'un retrait de raccourci a fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removed {
    Removed,
    /// Il n'y avait rien.
    NothingThere,
}

/// Le dossier où installer pour cet utilisateur seul, sans droits d'administrateur :
/// `FOLDERID_UserProgramFiles` (par défaut `%LOCALAPPDATA%\Programs`, d'après « KNOWNFOLDERID »).
/// Il n'est ni créé ni vérifié (`KF_FLAG_DONT_VERIFY`) : sur un compte où aucun programme ne s'est
/// encore installé ainsi, il peut ne pas exister, et c'est à l'installeur de le créer. Ailleurs que
/// sous Windows, [`SetupError::Unavailable`].
pub fn programs_dir() -> Result<PathBuf, SetupError> {
    imp::programs_dir()
}

/// Le dossier des programmes du menu Démarrer de cet utilisateur : `FOLDERID_Programs` (par défaut
/// `%APPDATA%\Microsoft\Windows\Start Menu\Programs`, même page). Ni créé ni vérifié non plus.
/// Ailleurs que sous Windows, [`SetupError::Unavailable`].
pub fn start_menu_dir() -> Result<PathBuf, SetupError> {
    imp::start_menu_dir()
}

/// Le programme `program` (chemin absolu) est-il en cours d'utilisation ? Ouvert en écriture sans
/// aucun partage, puis refermé aussitôt, sans rien y écrire : un refus pour violation de partage
/// dit qu'un autre le tient. Rien n'est attendu : l'appelant réessaie s'il le veut.
pub fn usage(program: &Path) -> Result<Usage, SetupError> {
    absolute(program)?;
    imp::usage(program)
}

/// Le fichier du raccourci nommé `name` dans `folder` : `<folder>\<name>.lnk`. Le nom est refusé
/// s'il n'est pas un nom de fichier permis ([`name_is_allowed`]).
pub fn shortcut_file(folder: &Path, name: &str) -> Result<PathBuf, SetupError> {
    if !name_is_allowed(name) {
        return Err(SetupError::BadName(name.to_owned()));
    }
    Ok(folder.join(format!("{name}.{SHORTCUT_EXTENSION}")))
}

/// Ce qu'il y a à la place du raccourci `name` de `folder`, au regard de notre dossier
/// d'installation `ours`. Ne change rien.
pub fn find_shortcut(folder: &Path, name: &str, ours: &Path) -> Result<Found, SetupError> {
    let file = checked(folder, name, ours)?;
    imp::find_shortcut(&file, ours)
}

/// Écrit le raccourci `name` dans `folder`, ou remplace le nôtre. Refuse si sa cible ne mène pas
/// dans `ours`, ou s'il y a là autre chose que notre raccourci. Le dossier `folder` doit exister.
pub fn write_shortcut(
    folder: &Path,
    name: &str,
    shortcut: &Shortcut,
    ours: &Path,
) -> Result<Written, SetupError> {
    let file = checked(folder, name, ours)?;
    absolute(&shortcut.target)?;
    absolute(&shortcut.working_dir)?;
    if !points_into(ours, &shortcut.target) {
        return Err(SetupError::Outside { target: shortcut.target.clone(), folder: ours.to_owned() });
    }
    imp::write_shortcut(&file, shortcut, ours)
}

/// Retire le raccourci `name` de `folder` s'il mène dans `ours`, et rien d'autre. Refuse s'il y a là
/// autre chose que notre raccourci.
pub fn remove_shortcut(folder: &Path, name: &str, ours: &Path) -> Result<Removed, SetupError> {
    let file = checked(folder, name, ours)?;
    imp::remove_shortcut(&file, ours)
}

/// Lance `program` (chemin absolu) avec `args`, sans console et sans l'attendre : il n'hérite
/// d'aucune console (`DETACHED_PROCESS`), son entrée et ses sorties sont nulles, son dossier de
/// travail est celui du programme. Rend son numéro de processus. C'est ainsi qu'un lanceur doit
/// lancer Capri (voir `console`).
pub fn start_detached(program: &Path, args: &[&OsStr]) -> Result<u32, SetupError> {
    absolute(program)?;
    imp::start_detached(program, args)
}

/// Renomme `from` en `to` **sans jamais rien remplacer** : s'il y a quoi que ce soit à `to`
/// (fichier, dossier vide ou plein, lien), le renommage échoue et rien ne change. Sous Windows,
/// `MoveFileExW` **sans** `MOVEFILE_REPLACE_EXISTING` ni `MOVEFILE_COPY_ALLOWED` : d'un seul coup,
/// sur le même volume (un dossier « must be on the same drive », dit sa page). Ailleurs,
/// [`SetupError::Unavailable`].
///
/// D'après « MoveFileExW » : `MOVEFILE_REPLACE_EXISTING` est ce qui permet de remplacer un fichier
/// existant (« If a file named lpNewFileName exists, the function replaces its contents… ») et,
/// même avec lui, « If lpNewFileName names an existing directory, an error is reported ». Qu'un
/// fichier existant fasse échouer l'appel **sans** ce drapeau n'y est dit qu'en creux : **vérifié
/// dans la CI** (`renaming_never_replaces_anything`).
pub fn rename_no_replace(from: &Path, to: &Path) -> Result<(), SetupError> {
    imp::rename_no_replace(from, to)
}

/// Le verrou d'instance unique, tenu : rendu quand il est lâché (ou par le système, à la mort du
/// processus).
pub struct InstanceLock {
    _held: imp::Held,
}

/// Prend le verrou d'instance unique `name` (des lettres, des chiffres et `-`), sans attendre :
/// `Ok(Some(…))` s'il est à nous, `Ok(None)` si un autre processus le tient.
///
/// Sous Windows, un mutex nommé `Local\<name>`, de la session de l'utilisateur. D'après
/// « CreateMutexW » : « If the mutex is a named mutex and the object existed before this function
/// call, the return value is a handle to the existing object, and the GetLastError function
/// returns ERROR_ALREADY_EXISTS » ; et « The system closes the handle automatically when the
/// process terminates. The mutex object is destroyed when its last handle has been closed. » C'est
/// donc l'**existence** de l'objet qui tient lieu de verrou (on ne le possède jamais : aucune
/// attente, aucun mutex « abandonné »), et rien ne reste sur le disque. La même page prévient
/// qu'un autre programme de la session peut créer ce nom avant nous et nous empêcher de démarrer :
/// l'installeur refuse alors (« un autre installeur est ouvert »), sans rien toucher. Un nom qui
/// existe mais qu'on n'a pas le droit d'ouvrir (`ERROR_ACCESS_DENIED` : un installeur lancé élevé
/// le tient) vaut aussi « pris ». Ailleurs, [`SetupError::Unavailable`].
pub fn lock_instance(name: &str) -> Result<Option<InstanceLock>, SetupError> {
    let allowed =
        !name.is_empty() && name.len() <= 200 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !allowed {
        return Err(SetupError::BadName(name.to_owned()));
    }
    Ok(imp::lock_instance(name)?.map(|held| InstanceLock { _held: held }))
}

/// Ctrl+C ou Ctrl+Pause a-t-il été demandé depuis le lancement ? Levé par le gestionnaire que pose
/// [`watch_interrupts`], jamais baissé.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
/// Combien de Ctrl+C ou Ctrl+Pause depuis le lancement.
static INTERRUPTIONS: AtomicU32 = AtomicU32::new(0);

/// Le drapeau de l'arrêt demandé : celui que lit `World::stop_requested` et que reçoit le
/// téléchargement (`cancel`).
pub fn interrupted() -> &'static AtomicBool {
    &INTERRUPTED
}

/// Le nombre d'arrêts demandés : une question posée le regarde changer, pour rendre « pas de
/// réponse » à un Ctrl+C tapé pendant qu'elle attend (la lecture de la console, elle, ne
/// s'interrompt pas : voir `capri-setup`).
pub fn interruptions() -> &'static AtomicU32 {
    &INTERRUPTIONS
}

/// Ce que fait le gestionnaire, et rien d'autre : lever le drapeau et compter.
#[cfg_attr(not(windows), allow(dead_code))]
fn raise_interrupt() {
    INTERRUPTED.store(true, Ordering::SeqCst);
    INTERRUPTIONS.fetch_add(1, Ordering::SeqCst);
}

/// Pose le gestionnaire de Ctrl+C et de Ctrl+Pause du processus : il lève [`interrupted`] et
/// **ne quitte jamais lui-même** (il dit au système que le signal est traité). Les autres
/// signaux (la console fermée, la session fermée) gardent le gestionnaire par défaut, qui
/// termine le processus. Ailleurs, [`SetupError::Unavailable`].
pub fn watch_interrupts() -> Result<(), SetupError> {
    imp::watch_interrupts()
}

/// Un chemin absolu, ou le refus. Sous Windows, `is_absolute` exige une lettre de lecteur (ou un
/// chemin réseau) : `\Programs` n'en est pas un.
fn absolute(path: &Path) -> Result<(), SetupError> {
    if !AVAILABLE {
        return Err(SetupError::Unavailable);
    }
    if path.is_absolute() { Ok(()) } else { Err(SetupError::NotAbsolute(path.to_owned())) }
}

/// Les vérifications communes aux trois opérations sur un raccourci, et son fichier.
fn checked(folder: &Path, name: &str, ours: &Path) -> Result<PathBuf, SetupError> {
    absolute(folder)?;
    absolute(ours)?;
    shortcut_file(folder, name)
}

/// Un nom de raccourci permis : un nom de fichier de Windows, sans dossier, d'après « Naming Files,
/// Paths, and Namespaces » de Microsoft : aucun des caractères réservés (`< > : " / \ | ? *`), aucun
/// caractère de contrôle, ni espace ni point au début ou à la fin (« Do not end a file or directory
/// name with a space or a period »), ni un nom réservé (`CON`, `PRN`, `AUX`, `NUL`, `COM0` à `COM9`,
/// `LPT0` à `LPT9`, avec ou sans extension, quelle que soit la casse ; et ces mêmes noms suivis
/// d'un chiffre en exposant). 100 caractères au plus, bien sous la limite d'un chemin.
pub fn name_is_allowed(name: &str) -> bool {
    const RESERVED_CHARS: &str = "<>:\"/\\|?*";
    if name.is_empty() || name.chars().count() > 100 {
        return false;
    }
    if name.starts_with([' ', '.']) || name.ends_with([' ', '.']) {
        return false;
    }
    if name.chars().any(|c| c.is_control() || RESERVED_CHARS.contains(c)) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or(name).trim_end().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|rest| {
                let mut digits = rest.chars();
                matches!((digits.next(), digits.next()), (Some('0'..='9' | '¹' | '²' | '³'), None))
            })
        });
    !reserved
}

/// La cible `target` est-elle **dans** le dossier `folder` (strictement : pas le dossier lui-même) ?
/// Comparés comme des chemins de Windows, sur leur texte, sans toucher au disque :
/// - les deux doivent commencer par une lettre de lecteur (`C:\…`), éventuellement précédée de
///   `\\?\` ; un chemin réseau ou relatif n'est jamais dans notre dossier ;
/// - `/` vaut `\`, et les séparateurs répétés ou finaux ne comptent pas ;
/// - un composant `.` ou `..` rend la réponse « non » : on ne suit pas un détour ;
/// - la casse ne compte pas pour les lettres ASCII seulement : deux noms qui ne diffèrent que par
///   la casse d'une lettre non ASCII sont tenus pour différents. NTFS les tiendrait peut-être pour
///   égaux : l'erreur possible est un « non » de trop, jamais un « oui » ;
/// - `folder` doit avoir au moins un dossier sous la racine du lecteur.
///
/// Limite : Windows retire les espaces et points finaux d'un composant (`Capri.` vaut `Capri`) ;
/// ici ils comptent, ce qui ne peut donner qu'un « non » de trop.
pub fn points_into(folder: &Path, target: &Path) -> bool {
    match (folder.to_str().and_then(components), target.to_str().and_then(components)) {
        (Some(folder), Some(target)) => {
            folder.len() >= 2 && target.len() > folder.len() && target.starts_with(&folder)
        }
        _ => false,
    }
}

/// Les deux chemins désignent-ils le même endroit, comparés comme [`points_into`] (sur leur texte,
/// la casse ASCII seule ne comptant pas) ? Sert à vérifier un raccourci relu.
pub fn same_path(a: &Path, b: &Path) -> bool {
    match (a.to_str().and_then(components), b.to_str().and_then(components)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Les composants d'un chemin absolu de Windows à lettre de lecteur, la lettre d'abord, en
/// minuscules ASCII. `None` : pas un tel chemin, ou un `.`/`..`.
fn components(path: &str) -> Option<Vec<String>> {
    let path = path.replace('/', "\\");
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    let mut chars = path.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    if chars.next() != Some(':') || chars.next() != Some('\\') {
        return None;
    }
    let mut parts = vec![letter.to_ascii_lowercase().to_string()];
    for part in chars.as_str().split('\\') {
        match part {
            "" => {}
            "." | ".." => return None,
            part => parts.push(part.to_ascii_lowercase()),
        }
    }
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_name_is_a_plain_windows_file_name() {
        for good in ["Capri", "Capri 2", "Capri (essai)", "Élodie", "CONSOLE", "COM10", "nul-pas"] {
            assert!(name_is_allowed(good), "{good}");
        }
        for bad in [
            "",
            " Capri",
            "Capri ",
            "Capri.",
            ".Capri",
            "Ca/pri",
            "Ca\\pri",
            "Ca:pri",
            "Ca*pri",
            "Ca?pri",
            "Ca\"pri",
            "Ca<pri",
            "Ca>pri",
            "Ca|pri",
            "Ca\npri",
            "Ca\u{0}pri",
            "CON",
            "con",
            "Con.txt",
            "NUL",
            "aux",
            "PRN",
            "COM1",
            "com9",
            "LPT0",
            "LPT³",
            "..",
            ".",
        ] {
            assert!(!name_is_allowed(bad), "{bad:?}");
        }
        assert!(!name_is_allowed(&"a".repeat(101)) && name_is_allowed(&"a".repeat(100)));
    }

    #[test]
    fn an_instance_lock_name_is_plain() {
        for bad in ["", "Local\\capri", "capri setup", "capri/setup", "capri.setup", &"a".repeat(201)] {
            assert!(matches!(lock_instance(bad), Err(SetupError::BadName(_))), "{bad:?}");
        }
    }

    #[test]
    fn the_shortcut_file_is_the_name_with_its_extension() {
        let folder = Path::new("menu");
        assert_eq!(shortcut_file(folder, "Capri").unwrap(), folder.join("Capri.lnk"));
        assert!(matches!(shortcut_file(folder, "..\\Capri"), Err(SetupError::BadName(_))));
    }

    fn inside(folder: &str, target: &str) -> bool {
        points_into(Path::new(folder), Path::new(target))
    }

    #[test]
    fn a_target_is_ours_only_strictly_inside_our_folder() {
        let ours = r"C:\Users\moi\AppData\Local\Programs\Capri";
        assert!(inside(ours, r"C:\Users\moi\AppData\Local\Programs\Capri\capri.exe"));
        assert!(inside(ours, r"c:\users\MOI\appdata\local\programs\CAPRI\capri.exe"), "casse ASCII");
        assert!(inside(ours, r"C:/Users/moi/AppData/Local/Programs/Capri/capri.exe"), "barres obliques");
        assert!(inside(ours, r"\\?\C:\Users\moi\AppData\Local\Programs\Capri\bin\capri.exe"));
        assert!(inside(&format!("{ours}\\"), r"C:\Users\moi\AppData\Local\Programs\Capri\\capri.exe"));

        assert!(!inside(ours, ours), "le dossier lui-même n'est pas dedans");
        assert!(
            !inside(ours, r"C:\Users\moi\AppData\Local\Programs\Capri2\capri.exe"),
            "un voisin au nom proche"
        );
        assert!(!inside(ours, r"C:\Users\moi\AppData\Local\Programs\capri.exe"));
        assert!(!inside(ours, r"D:\Users\moi\AppData\Local\Programs\Capri\capri.exe"), "un autre lecteur");
        assert!(!inside(ours, r"C:\Users\moi\AppData\Local\Programs\Capri\..\Autre\x.exe"), "un détour");
        assert!(!inside(ours, r"C:\Users\moi\AppData\Local\Programs\Capri\.\capri.exe"));
        assert!(!inside(ours, r"\\serveur\partage\Capri\capri.exe"), "un chemin réseau");
        assert!(!inside(ours, r"Capri\capri.exe"), "un chemin relatif");
        assert!(!inside(ours, ""));
        assert!(!inside(r"C:\", r"C:\Windows\explorer.exe"), "jamais la racine d'un lecteur");
        assert!(!inside(r"C:\Programmes\Élodie", r"C:\Programmes\élodie\x.exe"), "casse non ASCII : non");
        assert!(
            inside(r"C:\Programmes\Élodie", r"C:\PROGRAMMES\ÉLODIE\x.exe"),
            "seule la casse ASCII change"
        );
        assert!(inside(r"C:\Programmes\Élodie", r"C:\Programmes\Élodie\x.exe"));
    }

    #[test]
    fn the_same_place_is_told_apart_from_a_neighbour() {
        let same = |a: &str, b: &str| same_path(Path::new(a), Path::new(b));
        assert!(same(r"C:\Programmes\Capri\capri.exe", r"c:/programmes/capri/CAPRI.EXE"));
        assert!(same(r"\\?\C:\Programmes\Capri", r"C:\Programmes\Capri\"));
        assert!(!same(r"C:\Programmes\Capri\capri.exe", r"C:\Programmes\Capri\capri-hook.exe"));
        assert!(!same(r"C:\Programmes\Capri\..\Capri", r"C:\Programmes\Capri"), "un détour : non");
        assert!(!same("", ""), "rien n'est un endroit");
    }

    #[cfg(not(windows))]
    #[test]
    fn elsewhere_nothing_is_done() {
        let folder = Path::new("/tmp/capri-jamais-cree");
        let shortcut = Shortcut {
            target: folder.join("capri.exe"),
            working_dir: folder.to_owned(),
            description: "Capri".to_owned(),
        };
        assert!(matches!(programs_dir(), Err(SetupError::Unavailable)));
        assert!(matches!(start_menu_dir(), Err(SetupError::Unavailable)));
        assert!(matches!(usage(Path::new("/bin/sh")), Err(SetupError::Unavailable)));
        assert!(matches!(find_shortcut(folder, "Capri", folder), Err(SetupError::Unavailable)));
        assert!(matches!(write_shortcut(folder, "Capri", &shortcut, folder), Err(SetupError::Unavailable)));
        assert!(matches!(remove_shortcut(folder, "Capri", folder), Err(SetupError::Unavailable)));
        assert!(matches!(start_detached(Path::new("/bin/true"), &[]), Err(SetupError::Unavailable)));
        assert!(matches!(rename_no_replace(folder, &folder.join("b")), Err(SetupError::Unavailable)));
        assert!(matches!(lock_instance("capri-essai"), Err(SetupError::Unavailable)));
        assert!(matches!(watch_interrupts(), Err(SetupError::Unavailable)));
        assert!(!interrupted().load(Ordering::SeqCst), "rien ne l'a levé");
        assert!(!folder.exists(), "rien n'est créé");
    }
}
