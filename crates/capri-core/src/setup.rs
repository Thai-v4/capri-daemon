//! Ce que l'installeur de Windows sait des noms et des textes de son installation, sans rien
//! toucher : où va chaque fichier dans le dossier d'installation, la marque qui dit qu'un dossier
//! est à nous, les noms de ce qu'il fabrique à côté, et la reconnaissance d'un reste d'une
//! installation interrompue. Le pendant, pour Windows, de [`crate::bundle`].
//!
//! **Le dossier d'installation** ([`FOLDER`], `Capri`, dans le dossier des programmes de
//! l'utilisateur, que le système donne) contient exactement : [`PROGRAM`], [`HOOK_PROGRAM`],
//! [`CREDITS`], la marque de l'installation ([`INSTALL_MARK`], au texte de [`install_mark`] : elle
//! dit que le dossier est à nous, sa version et son numéro de bundle), puis, sous [`ASSETS`], les
//! images que l'app lit, chacune à son chemin local de la liste ([`image_path`]).
//!
//! **À côté du dossier d'installation**, l'installeur ne fabrique qu'un dossier de préparation
//! ([`staging_name`] : `.Capri.capri-setup-<processus>`), où tout est téléchargé et vérifié, et qui
//! porte sa propre marque ([`STAGING_MARK`], au texte exact [`STAGING_MARK_TEXT`]) ; puis, le temps
//! du remplacement, l'installation précédente mise de côté ([`previous_name`]). Rien d'autre n'est
//! écrit à côté. Un reste ([`leftover`]) n'est reconnu que par son nom, au chiffre près ; c'est sa
//! marque, lue à part, qui dit s'il est à nous sans doute possible. Le dossier de préparation
//! **n'est pas caché** sous Windows (un point devant le nom n'y suffit pas), et l'installeur ne
//! lui pose pas l'attribut « caché » : il ne vit que le temps d'une installation.
//!
//! **Une seule instance** : l'installeur tient, du début à la fin, le verrou [`INSTANCE_LOCK`].
//! C'est lui qui permet de tenir pour abandonné un dossier de préparation trouvé au lancement :
//! aucun autre installeur ne peut être en train de s'en servir.
//!
//! Une marque est toujours **retirée en dernier** quand un dossier est retiré : un dossier à moitié
//! retiré la garde, et reste reconnu.

/// Le nom du dossier d'installation, dans le dossier des programmes de l'utilisateur.
pub const FOLDER: &str = "Capri";
/// Le programme de l'app.
pub const PROGRAM: &str = "capri.exe";
/// Le programme des hooks de Claude Code, à côté du premier.
pub const HOOK_PROGRAM: &str = "capri-hook.exe";
/// Les mentions des images et de leurs auteurs, à côté des programmes.
pub const CREDITS: &str = "CREDITS.md";
/// Le dossier des images, à côté des programmes : l'app les y cherche (à côté de l'exécutable).
pub const ASSETS: &str = "assets";

/// La marque d'une installation, dans son dossier.
pub const INSTALL_MARK: &str = "capri-installation";
/// La première ligne de la marque d'une installation.
pub const INSTALL_MARK_HEADER: &str = "capri-managed : Capri, installée par son installeur";
/// La taille d'une marque, au plus : elle est lue en entier.
pub const MAX_MARK_BYTES: usize = 1024;

/// Le début du nom du dossier de préparation d'une installation, à côté du dossier d'installation ; le
/// numéro du processus de l'installeur suit.
pub const STAGING_PREFIX: &str = ".Capri.capri-setup-";
/// Ajouté au nom du dossier de préparation : l'installation précédente, mise de côté le temps du
/// remplacement (un renommage dans le même dossier).
pub const PREVIOUS_SUFFIX: &str = "-previous";
/// La marque du dossier de préparation, dans ce dossier.
pub const STAGING_MARK: &str = "capri-setup";
/// Le texte de la marque du dossier de préparation : rien d'autre que cette ligne.
pub const STAGING_MARK_TEXT: &str = "capri-managed : une installation de Capri, faite par son installeur\n";

/// Le nom du verrou d'instance unique de l'installeur : un mutex nommé (`Local\capri-setup-instance`)
/// ou un fichier verrouillé de ce nom, au choix du programme de l'installeur, pourvu que le système
/// le libère si le processus meurt. Il ne ressemble à aucun reste ([`leftover`]).
pub const INSTANCE_LOCK: &str = "capri-setup-instance";

/// Le nom du raccourci du menu Démarrer (`Capri.lnk`).
pub const SHORTCUT: &str = "Capri";
/// Sa description (que Windows ne montre pas).
pub const SHORTCUT_DESCRIPTION: &str = "Capri, ta compagne de bureau";

/// Ce que l'installeur demande à `capri.exe` de l'installation après une mise à jour : que le hook
/// de Claude Code suive, s'il était branché (`settings::follow` ne branche jamais).
pub const HOOK_FOLLOW: [&str; 3] = ["hook", "install", "--if-plugged"];
/// … et avant de la désinstaller : que le hook soit débranché.
pub const HOOK_UNINSTALL: [&str; 2] = ["hook", "uninstall"];

/// Combien de noms l'installeur essaie, au plus, pour son dossier de préparation et pour
/// l'installation mise de côté : le premier ([`staging_name`], [`previous_name`]), puis ceux de
/// [`staging_name_at`] et [`previous_name_at`] de 1 à `NAME_ATTEMPTS - 1`. Windows réutilise les
/// numéros de processus : un reste gardé (une installation mise de côté, ou un dossier qui n'est
/// pas à nous) peut porter le nom que ce processus aurait pris.
pub const NAME_ATTEMPTS: u32 = 100;

/// Le dossier de préparation d'une installation faite par le processus `pid`.
pub fn staging_name(pid: u32) -> String {
    staging_name_at(pid, 0)
}

/// L'installation précédente mise de côté pendant le remplacement, par l'installation `pid`.
pub fn previous_name(pid: u32) -> String {
    previous_name_at(pid, 0)
}

/// Le dossier de préparation du processus `pid`, au nom d'essai `attempt` : `…-<pid>` pour 0,
/// `…-<pid>-<attempt>` ensuite.
pub fn staging_name_at(pid: u32, attempt: u32) -> String {
    if attempt == 0 { format!("{STAGING_PREFIX}{pid}") } else { format!("{STAGING_PREFIX}{pid}-{attempt}") }
}

/// L'installation mise de côté par le processus `pid`, au nom d'essai `attempt`.
pub fn previous_name_at(pid: u32, attempt: u32) -> String {
    format!("{}{PREVIOUS_SUFFIX}", staging_name_at(pid, attempt))
}

/// Ce que peut être un nom trouvé à côté du dossier d'installation : le numéro du processus, et
/// le nom d'essai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leftover {
    /// Le dossier de préparation d'une installation.
    Staging(u32, u32),
    /// Une installation mise de côté.
    Previous(u32, u32),
}

impl Leftover {
    /// Le nom de ce reste.
    pub fn name(self) -> String {
        match self {
            Self::Staging(pid, attempt) => staging_name_at(pid, attempt),
            Self::Previous(pid, attempt) => previous_name_at(pid, attempt),
        }
    }

    /// Le nom de la marque qui dit qu'il est à nous (et qui est retirée en dernier).
    pub fn mark(self) -> &'static str {
        match self {
            Self::Staging(_, _) => STAGING_MARK,
            Self::Previous(_, _) => INSTALL_MARK,
        }
    }
}

/// Le nom `name` est-il un des nôtres ? Seulement ceux de [`staging_name_at`] et
/// [`previous_name_at`], au chiffre près (des numéros écrits en chiffres, sans zéro en tête ; un
/// nom d'essai de 1 à `NAME_ATTEMPTS - 1`, jamais `-0`) et à la casse près : ce sont les noms que
/// l'installeur crée lui-même, et Windows les rend tels quels.
pub fn leftover(name: &str) -> Option<Leftover> {
    let rest = name.strip_prefix(STAGING_PREFIX)?;
    let (rest, previous) = match rest.strip_suffix(PREVIOUS_SUFFIX) {
        Some(rest) => (rest, true),
        None => (rest, false),
    };
    let (pid, attempt) = match rest.split_once('-') {
        Some((pid, attempt)) => {
            let attempt = canonical(attempt).filter(|&attempt| (1..NAME_ATTEMPTS).contains(&attempt))?;
            (canonical(pid)?, attempt)
        }
        None => (canonical(rest)?, 0),
    };
    Some(if previous { Leftover::Previous(pid, attempt) } else { Leftover::Staging(pid, attempt) })
}

/// Un nombre écrit en chiffres, sans zéro en tête (sauf « 0 »), qui tient dans un `u32`.
fn canonical(digits: &str) -> Option<u32> {
    let canonical = !digits.is_empty()
        && digits.len() <= 10
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    canonical.then(|| digits.parse::<u32>().ok()).flatten()
}

/// La marque du dossier de préparation est-elle exactement la nôtre ?
pub fn is_staging_mark(bytes: &[u8]) -> bool {
    bytes == STAGING_MARK_TEXT.as_bytes()
}

/// Le texte de la marque d'une installation de la version `version` (écrite
/// `MAJEUR.MINEUR.CORRECTIF`) au numéro de bundle `bundle` : trois lignes, rien d'autre.
pub fn install_mark(version: &str, bundle: u32) -> String {
    format!("{INSTALL_MARK_HEADER}\nversion {version}\nbundle {bundle}\n")
}

/// Ce que dit la marque d'une installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// La version, telle qu'écrite : trois nombres séparés par des points (celui qui la lit la
    /// relit comme une version).
    pub version: String,
    pub bundle: u32,
}

/// Lit la marque d'une installation, strictement : les trois lignes de [`install_mark`], des `\n`
/// seulement (l'installeur l'écrit ainsi, sous Windows aussi), une version faite de trois nombres
/// canoniques, un bundle d'au moins 1 ; puis, pour qu'un installeur plus récent puisse y ajouter
/// un champ sans que les anciens prennent notre dossier pour un dossier étranger, des lignes
/// inconnues **de la même forme stricte** ([`is_extra_line`]), ignorées, chacune une fois. Tout le
/// reste : pas notre marque.
///
/// **Le jour où un champ y sera ajouté** : un installeur qui ne le connaît pas, en réparant, récrit
/// la marque avec ses trois lignes seulement (une installation dont la marque diffère n'est pas
/// « intacte », et la marque est réécrite comme le reste) ; le champ est alors perdu.
pub fn read_install_mark(bytes: &[u8]) -> Option<Mark> {
    if bytes.len() > MAX_MARK_BYTES {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let rest = text.strip_prefix(INSTALL_MARK_HEADER)?.strip_prefix('\n')?;
    let (version, rest) = rest.strip_prefix("version ")?.split_once('\n')?;
    let (bundle, mut rest) = rest.strip_prefix("bundle ")?.split_once('\n')?;
    let mut keys: Vec<&str> = vec!["version", "bundle"];
    while !rest.is_empty() {
        let (line, after) = rest.split_once('\n')?;
        let key = is_extra_line(line)?;
        if keys.contains(&key) {
            return None;
        }
        keys.push(key);
        rest = after;
    }
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 || !parts.iter().all(|part| is_number(part)) {
        return None;
    }
    if !is_number(bundle) {
        return None;
    }
    let bundle = bundle.parse::<u32>().ok().filter(|&bundle| bundle >= 1)?;
    Some(Mark { version: version.to_owned(), bundle })
}

/// Une ligne de plus de la marque : `<clé> <valeur>`, une seule espace, une clé de 1 à 32
/// caractères `a-z 0-9 -` commençant par une lettre, une valeur de 1 à 128 caractères
/// `A-Z a-z 0-9 . _ : + -`. Rend la clé.
pub fn is_extra_line(line: &str) -> Option<&str> {
    let (key, value) = line.split_once(' ')?;
    let key_ok = (1..=32).contains(&key.len())
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let value_ok = (1..=128).contains(&value.len())
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'+' | b'-'));
    (key_ok && value_ok).then_some(key)
}

/// Un nombre canonique : des chiffres, au plus neuf, sans zéro en tête (sauf « 0 »).
fn is_number(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 9
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'))
}

/// Le chemin d'une image dans le dossier d'installation, morceau par morceau : [`ASSETS`], puis
/// son chemin local de la liste (`capri/perch/perch.png`), coupé à chaque `/`. Celui qui s'en sert
/// assemble un chemin de son système, morceau par morceau.
pub fn image_path(local_path: &str) -> Vec<String> {
    std::iter::once(ASSETS).chain(local_path.split('/')).map(str::to_owned).collect()
}

/// Les dossiers à créer pour ces fichiers (des chemins morceau par morceau), chacun une fois,
/// chaque dossier avant ceux qu'il contient, dans l'ordre où ils apparaissent.
pub fn folders<'a>(files: impl IntoIterator<Item = &'a [String]>) -> Vec<Vec<String>> {
    let mut found: Vec<Vec<String>> = Vec::new();
    for file in files {
        for end in 1..file.len() {
            let folder = &file[..end];
            if !found.iter().any(|known| known.as_slice() == folder) {
                found.push(folder.to_vec());
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_own_names_are_recognized() {
        assert_eq!(staging_name(4321), ".Capri.capri-setup-4321");
        assert_eq!(previous_name(4321), ".Capri.capri-setup-4321-previous");
        assert_eq!(leftover(&staging_name(4321)), Some(Leftover::Staging(4321, 0)));
        assert_eq!(leftover(&previous_name(4321)), Some(Leftover::Previous(4321, 0)));
        assert_eq!(leftover(&staging_name(0)), Some(Leftover::Staging(0, 0)));
        assert_eq!(leftover(&staging_name(u32::MAX)), Some(Leftover::Staging(u32::MAX, 0)));
        // les noms d'essai
        assert_eq!(staging_name_at(4321, 7), ".Capri.capri-setup-4321-7");
        assert_eq!(previous_name_at(4321, 7), ".Capri.capri-setup-4321-7-previous");
        assert_eq!(staging_name_at(4321, 0), staging_name(4321));
        assert_eq!(leftover(&staging_name_at(4321, 7)), Some(Leftover::Staging(4321, 7)));
        assert_eq!(leftover(&previous_name_at(4321, 99)), Some(Leftover::Previous(4321, 99)));
        for pid in [0, 7, 4321, u32::MAX] {
            for attempt in [0, 1, 2, NAME_ATTEMPTS - 1] {
                for found in [Leftover::Staging(pid, attempt), Leftover::Previous(pid, attempt)] {
                    assert_eq!(leftover(&found.name()), Some(found));
                }
            }
        }
        for name in [
            "Capri",
            ".Capri",
            ".Capri.capri-setup-",
            ".Capri.capri-setup--previous",
            ".Capri.capri-setup-012",
            ".Capri.capri-setup-00",
            ".Capri.capri-setup-12x",
            ".Capri.capri-setup-+12",
            ".Capri.capri-setup- 12",
            ".Capri.capri-setup-12 ",
            ".Capri.capri-setup-12.",
            ".Capri.capri-setup-١٢",
            ".Capri.capri-setup-12-previous-previous",
            ".Capri.capri-setup-12-Previous",
            ".Capri.capri-setup-99999999999",
            ".Capri.capri-setup-4294967296",
            ".Capri.capri-update-12",
            ".Capri.app.capri-update-12",
            ".capri.capri-setup-12",
            ".CAPRI.CAPRI-SETUP-12",
            "Capri.capri-setup-12",
            // les noms d'essai, au chiffre près
            ".Capri.capri-setup-12-0",
            ".Capri.capri-setup-12-01",
            ".Capri.capri-setup-12-100",
            ".Capri.capri-setup-12-",
            ".Capri.capri-setup--3",
            ".Capri.capri-setup-012-3",
            ".Capri.capri-setup-12-3-4",
            ".Capri.capri-setup-12-3x",
            ".Capri.capri-setup-12-+3",
            ".Capri.capri-setup-12-0-previous",
            ".Capri.capri-setup-12-3-previous-previous",
            ".Capri.capri-setup-12-previous-3",
        ] {
            assert_eq!(leftover(name), None, "{name}");
        }
        assert_eq!(Leftover::Staging(1, 0).mark(), STAGING_MARK);
        assert_eq!(Leftover::Previous(1, 2).mark(), INSTALL_MARK);
    }

    #[test]
    fn the_staging_mark_is_exactly_its_text() {
        assert!(is_staging_mark(STAGING_MARK_TEXT.as_bytes()));
        assert!(STAGING_MARK_TEXT.starts_with("capri-managed") && STAGING_MARK_TEXT.ends_with('\n'));
        for other in [
            String::new(),
            STAGING_MARK_TEXT.trim_end().to_owned(),
            STAGING_MARK_TEXT.replace('\n', "\r\n"),
            format!("{STAGING_MARK_TEXT}\n"),
            format!(" {STAGING_MARK_TEXT}"),
            STAGING_MARK_TEXT.to_uppercase(),
            format!("\u{feff}{STAGING_MARK_TEXT}"),
            crate::bundle::MARKER_TEXT.to_owned(),
            install_mark("0.4.0", 3),
        ] {
            assert!(!is_staging_mark(other.as_bytes()), "{other:?}");
        }
    }

    #[test]
    fn the_install_mark_says_ours_its_version_and_its_bundle() {
        let text = install_mark("0.4.0", 3);
        assert_eq!(text, format!("{INSTALL_MARK_HEADER}\nversion 0.4.0\nbundle 3\n"));
        assert!(text.starts_with("capri-managed"));
        assert_eq!(read_install_mark(text.as_bytes()), Some(Mark { version: "0.4.0".to_owned(), bundle: 3 }));
        let big = install_mark("999999999.0.10", 999_999_999);
        assert_eq!(read_install_mark(big.as_bytes()).map(|mark| mark.bundle), Some(999_999_999));
        for other in [
            String::new(),
            "capri-managed".to_owned(),
            text.replace('\n', "\r\n"),
            text.trim_end().to_owned(),
            format!("{text}\n"),
            format!("{text}autre chose !\n"),
            format!("{text}canal\n"),
            format!("{text}canal stable"),
            format!("{text}canal  stable\n"),
            format!("{text}Canal stable\n"),
            format!("{text}1canal stable\n"),
            format!("{text}canal stable \n"),
            format!("{text}canal sta ble\n"),
            format!("{text}canal stablé\n"),
            format!("{text}canal stable\r\n"),
            format!("{text}canal stable\ncanal autre\n"),
            format!("{text}version 0.5.0\n"),
            format!("{text}bundle 4\n"),
            format!("{text}{} x\n", "k".repeat(33)),
            format!("{text}canal {}\n", "v".repeat(129)),
            format!(" {text}"),
            format!("\u{feff}{text}"),
            text.replace("Capri, installée", "Capri installée"),
            text.replace("version 0.4.0", "version 0.4"),
            text.replace("version 0.4.0", "version 0.4.0.1"),
            text.replace("version 0.4.0", "version 0.04.0"),
            text.replace("version 0.4.0", "version v0.4.0"),
            text.replace("version 0.4.0", "version  0.4.0"),
            text.replace("version 0.4.0", "version 0.4.0 "),
            text.replace("version 0.4.0", "version -1.4.0"),
            text.replace("version 0.4.0", "version 1234567890.0.0"),
            text.replace("bundle 3", "bundle 0"),
            text.replace("bundle 3", "bundle 03"),
            text.replace("bundle 3", "bundle 3x"),
            text.replace("bundle 3", "bundle"),
            text.replace("bundle 3", "bundle 4294967296"),
            format!("version 0.4.0\nbundle 3\n{INSTALL_MARK_HEADER}\n"),
            STAGING_MARK_TEXT.to_owned(),
            "x".repeat(MAX_MARK_BYTES + 1),
        ] {
            assert_eq!(read_install_mark(other.as_bytes()), None, "{other:?}");
        }
        assert_eq!(read_install_mark(b"\xff\xfe"), None);
    }

    /// Un installeur plus récent qui ajouterait un champ à la marque : les anciens la lisent encore
    /// comme la nôtre, et ignorent ce champ.
    #[test]
    fn a_newer_mark_with_more_lines_of_the_same_form_is_still_ours() {
        let text = install_mark("0.4.0", 3);
        let ours = Some(Mark { version: "0.4.0".to_owned(), bundle: 3 });
        for more in [
            "canal stable\n",
            "canal stable\nsigne-le 2026-12-10T10:00:00+01:00\n",
            "a 1\n",
            "x9-y v.1_2:3+4-5\n",
        ] {
            assert_eq!(read_install_mark(format!("{text}{more}").as_bytes()), ours, "{more:?}");
        }
        let key = "k".repeat(32);
        let value = "v".repeat(128);
        assert_eq!(read_install_mark(format!("{text}{key} {value}\n").as_bytes()), ours);
        assert_eq!(is_extra_line("canal stable"), Some("canal"));
        assert_eq!(is_extra_line("canal"), None);
    }

    #[test]
    fn an_image_goes_under_assets_at_its_local_path() {
        assert_eq!(image_path("capri/perch/perch.png"), ["assets", "capri", "perch", "perch.png"]);
        assert_eq!(image_path("capri/capri-cutout.png"), ["assets", "capri", "capri-cutout.png"]);
        let files = [
            vec![PROGRAM.to_owned()],
            image_path("capri/perch/a.png"),
            image_path("capri/perch/b.png"),
            image_path("capri/b.png"),
            image_path("capri/stand/c.png"),
        ];
        let made = folders(files.iter().map(Vec::as_slice));
        let expected: Vec<Vec<String>> = [
            &["assets"][..],
            &["assets", "capri"],
            &["assets", "capri", "perch"],
            &["assets", "capri", "stand"],
        ]
        .iter()
        .map(|folder| folder.iter().map(|name| (*name).to_owned()).collect())
        .collect();
        assert_eq!(made, expected);
        assert!(folders(std::iter::empty()).is_empty());
    }

    #[test]
    fn the_layout_is_made_of_plain_windows_names() {
        // ni le dossier caché, ni sa marque, ni rien d'autre ne finit par une espace ou un point,
        // ni ne contient un caractère que Windows refuse
        let names = [
            FOLDER.to_owned(),
            PROGRAM.to_owned(),
            HOOK_PROGRAM.to_owned(),
            CREDITS.to_owned(),
            ASSETS.to_owned(),
            INSTALL_MARK.to_owned(),
            STAGING_MARK.to_owned(),
            SHORTCUT.to_owned(),
            staging_name(12),
            previous_name(12),
        ];
        for name in names {
            assert!(!name.is_empty() && !name.ends_with(['.', ' ']), "{name}");
            assert!(!name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*']), "{name}");
        }
        assert!(PROGRAM.ends_with(".exe") && HOOK_PROGRAM.ends_with(".exe"));
        assert_eq!(HOOK_FOLLOW, ["hook", "install", "--if-plugged"]);
        assert_eq!(HOOK_UNINSTALL, ["hook", "uninstall"]);
        // le verrou d'instance ne ressemble à aucun reste
        assert_eq!(leftover(INSTANCE_LOCK), None);
        assert!(
            !INSTANCE_LOCK.is_empty() && INSTANCE_LOCK.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        );
    }
}
