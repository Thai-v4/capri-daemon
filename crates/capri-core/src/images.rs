//! La liste des images de Capri : d'où chacune vient, à quelle révision, ce qu'elle pèse et son
//! empreinte SHA-256. Les images ne sont jamais dans le dépôt ; cette liste, si
//! (`tools/images.list`), et elle est **la seule source de vérité** : `tools/fetch-assets.sh` et
//! `tools/fetch-assets.ps1` en recopient encore les valeurs à la main, et des essais de
//! `capri-app` vérifient qu'ils sont d'accord avec elle, avec la liste `IMAGES` de
//! `tools/bundle-macos.sh` et avec ce que le code lit.
//!
//! Ici, seulement la lecture, stricte et pure : aucune adresse réseau (savoir où télécharger, et
//! comment, est une autre affaire, qui prendra les chemins d'origine d'ici), aucun fichier lu
//! (le texte est pris à la compilation, [`LIST`], ou donné à [`Catalog::parse`]).
//!
//! Le format est décrit en tête du fichier. La lecture n'en tolère rien d'autre : une ligne
//! `source <dépôt> <révision> <dossier d'origine> <dossier local>`, puis une ligne par fichier
//! `<sha256> <taille> <app|extra> <nom>`, des champs séparés par une seule espace, des noms de
//! `A-Z a-z 0-9 . _ -` (jamais finis par un point : sous Windows, `a.` et `a` sont le même nom), des
//! dossiers faits de tels noms séparés par `/`, aucun chemin local en double (sans tenir compte de la
//! casse : macOS et Windows n'y en tiennent pas), aucun fichier qui soit aussi un dossier d'un autre.
//! Les lignes vides et celles qui commencent par `#` sont ignorées ; toute autre ligne qui n'est
//! pas au format fait refuser **toute** la liste. Les fins de ligne `\n` et `\r\n` se lisent
//! pareil (le dépôt n'a pas de `.gitattributes` : une extraction sous Windows peut donner l'une ou
//! l'autre) ; un `\r` seul, lui, est un caractère de contrôle, refusé comme les autres.

use std::collections::HashSet;
use std::fmt;

/// La liste telle que le dépôt la porte (`tools/images.list`).
pub const LIST: &str = include_str!("../../../tools/images.list");

/// La taille la plus grande qu'un fichier de la liste peut annoncer : 64 Mio. La plus grande
/// image réelle fait un peu moins de 1,4 Mio ; cette borne n'est pas un réglage, elle empêche
/// seulement qu'une faute de frappe (un chiffre de trop) n'autorise un téléchargement énorme.
pub const MAX_SIZE: u64 = 64 * 1024 * 1024;

/// Une empreinte SHA-256 : 64 chiffres hexadécimaux minuscules, comme `shasum -a 256` les écrit
/// et comme `capri_chat::update::digest::hex` les rend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sha256(String);

impl Sha256 {
    /// L'empreinte écrite dans `text`, ou rien si ce n'est pas exactement 64 chiffres
    /// hexadécimaux minuscules.
    pub fn parse(text: &str) -> Option<Self> {
        is_hex(text, 64).then(|| Self(text.to_owned()))
    }

    /// Ses 64 chiffres.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Ce que l'app fait d'un fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// L'app le lit (c'est un fichier de `tools/bundle-macos.sh`, `IMAGES`).
    App,
    /// Les scripts le téléchargent, mais l'app ne le lit pas.
    Extra,
}

/// Un dépôt, à une révision figée, et où y prendre des fichiers pour les ranger où.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    repository: String,
    revision: String,
    origin: String,
    local: String,
    // la ligne de la liste, pour dire d'où vient un refus
    line: usize,
}

impl Source {
    /// Le dépôt, `propriétaire/nom` (sur GitHub).
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// Le commit figé, 40 chiffres hexadécimaux minuscules.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Le dossier des fichiers dans ce dépôt à cette révision, noms séparés par `/`.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Le dossier où ils sont rangés, relatif à `assets/`, noms séparés par `/`
    /// (`capri/perch` : `assets/capri/perch/`).
    pub fn local(&self) -> &str {
        &self.local
    }
}

/// Une ligne de fichier, telle que lue.
#[derive(Clone, Debug, PartialEq, Eq)]
struct File {
    source: usize,
    name: String,
    size: u64,
    sha256: Sha256,
    role: Use,
}

/// Un fichier de la liste, avec la source dont il vient.
#[derive(Clone, Copy, Debug)]
pub struct Image<'a> {
    source: &'a Source,
    file: &'a File,
}

impl<'a> Image<'a> {
    /// La source dont il vient.
    pub fn source(&self) -> &'a Source {
        self.source
    }

    /// Son nom, sans dossier.
    pub fn name(&self) -> &'a str {
        &self.file.name
    }

    /// Son chemin dans le dépôt d'origine, à la révision de sa source : le dossier d'origine puis
    /// son nom, séparés par `/`.
    pub fn origin_path(&self) -> String {
        format!("{}/{}", self.source.origin, self.file.name)
    }

    /// Son chemin local, relatif à `assets/` : le dossier local puis son nom, séparés par `/`
    /// quel que soit le système (celui qui s'en sert assemble un chemin de son système, nom par
    /// nom : `split('/')`). C'est celui de la liste `IMAGES` de `tools/bundle-macos.sh`.
    pub fn local_path(&self) -> String {
        format!("{}/{}", self.source.local, self.file.name)
    }

    /// Sa taille en octets : de 1 à [`MAX_SIZE`].
    pub fn size(&self) -> u64 {
        self.file.size
    }

    /// Son empreinte SHA-256.
    pub fn sha256(&self) -> &'a Sha256 {
        &self.file.sha256
    }

    /// Ce que l'app en fait.
    pub fn role(&self) -> Use {
        self.file.role
    }

    /// L'app le lit-elle ?
    pub fn is_read_by_app(&self) -> bool {
        self.file.role == Use::App
    }
}

/// La liste lue : au moins une source, chacune avec au moins un fichier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    sources: Vec<Source>,
    files: Vec<File>,
}

impl Catalog {
    /// La liste du dépôt, [`LIST`]. Un fichier qui ne se lit pas est une faute du dépôt, que
    /// l'essai `the_list_of_the_repository_is_read` attrape avant tout.
    pub fn bundled() -> Result<Self, Error> {
        Self::parse(LIST)
    }

    /// Lit `text`, en entier ou pas du tout : la première ligne qui n'est pas au format donne
    /// l'erreur.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut sources: Vec<Source> = Vec::new();
        let mut files: Vec<File> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut in_section = 0usize;
        for (index, text) in text.lines().enumerate() {
            let line = index + 1;
            let fail = |fault| Error { line, fault };
            if text.chars().any(char::is_control) {
                return Err(fail(Fault::Control));
            }
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = text.split(' ').collect();
            if fields[0] == "source" {
                if !sources.is_empty() && in_section == 0 {
                    return Err(Error { line: sources[sources.len() - 1].line, fault: Fault::EmptySource });
                }
                if fields.len() != 5 {
                    return Err(fail(Fault::Fields { expected: 5, found: fields.len() }));
                }
                if !is_repository(fields[1]) {
                    return Err(fail(Fault::Repository));
                }
                if !is_hex(fields[2], 40) {
                    return Err(fail(Fault::Revision));
                }
                if !is_folder(fields[3]) || !is_folder(fields[4]) {
                    return Err(fail(Fault::Folder));
                }
                sources.push(Source {
                    repository: fields[1].to_owned(),
                    revision: fields[2].to_owned(),
                    origin: fields[3].to_owned(),
                    local: fields[4].to_owned(),
                    line,
                });
                in_section = 0;
                continue;
            }
            if fields.len() != 4 {
                return Err(fail(Fault::Fields { expected: 4, found: fields.len() }));
            }
            let Some(source) = sources.len().checked_sub(1) else {
                return Err(fail(Fault::NoSource));
            };
            let sha256 = Sha256::parse(fields[0]).ok_or_else(|| fail(Fault::Digest))?;
            let size = parse_size(fields[1]).ok_or_else(|| fail(Fault::Size))?;
            let role = match fields[2] {
                "app" => Use::App,
                "extra" => Use::Extra,
                _ => return Err(fail(Fault::Use)),
            };
            if !is_name(fields[3]) {
                return Err(fail(Fault::Name));
            }
            let path = format!("{}/{}", sources[source].local, fields[3]);
            if !seen.insert(path.to_ascii_lowercase()) {
                return Err(fail(Fault::Duplicate));
            }
            files.push(File { source, name: fields[3].to_owned(), size, sha256, role });
            in_section += 1;
        }
        if sources.is_empty() {
            return Err(Error { line: 0, fault: Fault::Empty });
        }
        if in_section == 0 {
            return Err(Error { line: sources[sources.len() - 1].line, fault: Fault::EmptySource });
        }
        // un fichier ne peut pas être aussi un dossier (le sien ou celui d'un autre)
        for source in &sources {
            let mut folder = String::new();
            for name in source.local.split('/') {
                if !folder.is_empty() {
                    folder.push('/');
                }
                folder.push_str(name);
                if seen.contains(&folder.to_ascii_lowercase()) {
                    return Err(Error { line: source.line, fault: Fault::Clash });
                }
            }
        }
        Ok(Self { sources, files })
    }

    /// Les sources, dans l'ordre de la liste.
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }

    /// Tous les fichiers, dans l'ordre de la liste.
    pub fn images(&self) -> impl Iterator<Item = Image<'_>> {
        self.files.iter().map(|file| Image { source: &self.sources[file.source], file })
    }

    /// Ceux que l'app lit, dans l'ordre de la liste.
    pub fn app_images(&self) -> impl Iterator<Item = Image<'_>> {
        self.images().filter(Image::is_read_by_app)
    }

    /// Combien de fichiers.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Une liste lue n'est jamais vide : au moins une source avec au moins un fichier.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Ce que pèsent ensemble les fichiers de `role`, en octets.
    pub fn bytes(&self, role: Use) -> u64 {
        self.files.iter().filter(|file| file.role == role).map(|file| file.size).sum()
    }
}

/// Pourquoi une liste est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Un caractère de contrôle (une tabulation, un `\r` resté seul…).
    Control,
    /// Pas le bon nombre de champs (séparés par une seule espace).
    Fields { expected: usize, found: usize },
    /// Un dépôt qui n'est pas `propriétaire/nom`.
    Repository,
    /// Une révision qui n'est pas 40 chiffres hexadécimaux minuscules.
    Revision,
    /// Un dossier (d'origine ou local) mal écrit.
    Folder,
    /// Une empreinte qui n'est pas 64 chiffres hexadécimaux minuscules.
    Digest,
    /// Une taille qui n'est pas un entier canonique de 1 à [`MAX_SIZE`].
    Size,
    /// Ni `app` ni `extra`.
    Use,
    /// Un nom de fichier mal écrit.
    Name,
    /// Un chemin local déjà pris (la casse ne compte pas).
    Duplicate,
    /// Un fichier avant toute ligne `source`.
    NoSource,
    /// Une source sans fichier.
    EmptySource,
    /// Un fichier qui est aussi un dossier.
    Clash,
    /// Pas une seule source.
    Empty,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Control => f.write_str("caractère de contrôle"),
            Self::Fields { expected, found } => {
                write!(f, "{found} champs au lieu de {expected} (séparés par une seule espace)")
            }
            Self::Repository => f.write_str("dépôt refusé (`propriétaire/nom` attendu)"),
            Self::Revision => f.write_str("révision refusée (40 chiffres hexadécimaux minuscules attendus)"),
            Self::Folder => f.write_str("dossier refusé (noms de `A-Z a-z 0-9 . _ -` séparés par `/`)"),
            Self::Digest => f.write_str("empreinte refusée (64 chiffres hexadécimaux minuscules attendus)"),
            Self::Size => write!(f, "taille refusée (entier de 1 à {MAX_SIZE}, sans zéro devant)"),
            Self::Use => f.write_str("`app` ou `extra` attendu"),
            Self::Name => f.write_str("nom de fichier refusé (`A-Z a-z 0-9 . _ -`, sans point final)"),
            Self::Duplicate => f.write_str("chemin local déjà pris"),
            Self::NoSource => f.write_str("fichier avant toute ligne `source`"),
            Self::EmptySource => f.write_str("source sans fichier"),
            Self::Clash => f.write_str("un fichier est aussi un dossier"),
            Self::Empty => f.write_str("aucune source"),
        }
    }
}

/// Une liste refusée : où (la ligne, à partir de 1 ; 0 quand elle l'est en entier) et pourquoi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub fault: Fault,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "liste des images : {}", self.fault)
        } else {
            write!(f, "liste des images, ligne {} : {}", self.line, self.fault)
        }
    }
}

impl std::error::Error for Error {}

/// `text` est-il exactement `digits` chiffres hexadécimaux minuscules ?
fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Un nom de fichier ou de dossier : `A-Z a-z 0-9 . _ -`, non vide, sans point final (ce qui
/// écarte `.` et `..`).
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && !text.ends_with('.')
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Des noms séparés par `/`, ni début ni fin ni double `/`.
fn is_folder(text: &str) -> bool {
    text.split('/').all(is_name)
}

/// `propriétaire/nom`.
fn is_repository(text: &str) -> bool {
    text.split_once('/').is_some_and(|(owner, name)| is_name(owner) && is_name(name))
}

/// Une taille écrite en chiffres, sans signe ni zéro devant, de 1 à [`MAX_SIZE`].
fn parse_size(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) || text.starts_with('0') {
        return None;
    }
    text.parse::<u64>().ok().filter(|size| *size <= MAX_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
    const DIGEST: &str = "d2b505f3a649f7ded725835d7f33dc5402d4f3c3f867f313310e394ebec9b45d";

    fn source() -> String {
        format!("source un/depot {REVISION} assets/sprites capri/perch")
    }

    fn file(name: &str) -> String {
        format!("{DIGEST} 1234 app {name}")
    }

    /// Une petite liste valide, dont un essai change une ligne.
    fn list(lines: &[&str]) -> String {
        lines.join("\n") + "\n"
    }

    fn refused(text: &str) -> Error {
        Catalog::parse(text).expect_err("la liste devrait être refusée")
    }

    fn fault(text: &str) -> (usize, Fault) {
        let error = refused(text);
        (error.line, error.fault)
    }

    #[test]
    fn the_list_of_the_repository_is_read() {
        let catalog = Catalog::bundled().expect("tools/images.list se lit");
        assert!(!catalog.is_empty());
        assert!(catalog.app_images().count() > 0);
        assert!(
            catalog.app_images().count() < catalog.len(),
            "il y a aussi des fichiers que l'app ne lit pas"
        );
        assert_eq!(catalog.len(), catalog.images().count());
        assert!(catalog.sources().iter().all(|source| !source.local().is_empty()));
        // son dessin indispensable est lu par l'app
        let sprite = catalog.images().find(|image| image.local_path() == "capri/capri-cutout.png");
        assert!(sprite.is_some_and(|image| image.is_read_by_app()));
        // le poids est la somme des tailles
        let total: u64 = catalog.images().map(|image| image.size()).sum();
        assert_eq!(catalog.bytes(Use::App) + catalog.bytes(Use::Extra), total);
    }

    #[test]
    fn a_small_list_gives_its_paths_sizes_digests_and_roles() {
        let text = list(&[
            "# un commentaire, avec des accents : é",
            "",
            &source(),
            &file("perch.png"),
            &format!("{DIGEST} 7 extra autre.webp"),
            &format!("source un/autre {REVISION} assets/intros/up-close capri/intro"),
            &file("01.png"),
        ]);
        let catalog = Catalog::parse(&text).unwrap();
        assert_eq!(catalog.len(), 3);
        assert_eq!(catalog.sources().len(), 2);
        let first = &catalog.sources()[0];
        assert_eq!(first.repository(), "un/depot");
        assert_eq!(first.revision(), REVISION);
        assert_eq!(first.origin(), "assets/sprites");
        assert_eq!(first.local(), "capri/perch");
        let images: Vec<Image<'_>> = catalog.images().collect();
        assert_eq!(images[0].name(), "perch.png");
        assert_eq!(images[0].origin_path(), "assets/sprites/perch.png");
        assert_eq!(images[0].local_path(), "capri/perch/perch.png");
        assert_eq!(images[0].size(), 1234);
        assert_eq!(images[0].sha256().as_str(), DIGEST);
        assert_eq!(images[0].role(), Use::App);
        assert_eq!(images[1].role(), Use::Extra);
        assert!(!images[1].is_read_by_app());
        assert_eq!(images[2].source().repository(), "un/autre");
        assert_eq!(images[2].origin_path(), "assets/intros/up-close/01.png");
        assert_eq!(images[2].local_path(), "capri/intro/01.png");
        // l'ordre de la liste est gardé ; seuls les fichiers `app` sont rendus par `app_images`
        let app: Vec<String> = catalog.app_images().map(|image| image.local_path()).collect();
        assert_eq!(app, ["capri/perch/perch.png", "capri/intro/01.png"]);
        assert_eq!(catalog.bytes(Use::App), 2468);
        assert_eq!(catalog.bytes(Use::Extra), 7);
    }

    #[test]
    fn line_endings_never_change_what_is_read() {
        let text = list(&["# commentaire", &source(), &file("a.png"), "", &file("b.png")]);
        let unix = Catalog::parse(&text).unwrap();
        // une extraction sous Windows
        let windows = Catalog::parse(&text.replace('\n', "\r\n")).unwrap();
        assert_eq!(unix, windows);
        // sans fin de ligne finale, avec l'une ou l'autre
        assert_eq!(Catalog::parse(text.trim_end()).unwrap(), unix);
        assert_eq!(Catalog::parse(text.trim_end_matches('\n').replace('\n', "\r\n").as_str()).unwrap(), unix);
        // les deux mélangés
        let mixed = format!("# c\r\n{}\n{}\r\n\n{}", source(), file("a.png"), file("b.png"));
        assert_eq!(Catalog::parse(&mixed).unwrap(), unix);
        // le vrai fichier aussi, extrait avec l'une ou l'autre : ramené d'abord à `\n`, puis converti
        // en entier en `\r\n` (sous Windows, git peut l'avoir déjà converti)
        let unix_list = LIST.replace("\r\n", "\n");
        let windows_list = unix_list.replace('\n', "\r\n");
        assert!(
            !unix_list.contains('\r')
                && windows_list.matches("\r\n").count() == unix_list.matches('\n').count()
        );
        let real = Catalog::bundled().unwrap();
        assert_eq!(Catalog::parse(&unix_list).unwrap(), real);
        assert_eq!(Catalog::parse(&windows_list).unwrap(), real);
        // mais rien d'autre n'est toléré : un `\r` seul, ou doublé, reste dans le champ
        assert_eq!(fault(&text.replace('\n', "\r\r\n")).1, Fault::Control);
        assert_eq!(fault(&format!("{}\r\r\n{}\n", source(), file("a.png"))), (1, Fault::Control));
        assert_eq!(fault(&format!("# c\r\r\n{}\n{}\n", source(), file("a.png"))), (1, Fault::Control));
    }

    #[test]
    fn nothing_but_the_format_is_tolerated() {
        // une tabulation, un caractère de contrôle, même dans un commentaire
        assert_eq!(fault(&list(&["# a\tb", &source(), &file("a.png")])), (1, Fault::Control));
        assert_eq!(fault(&list(&[&source(), &file("a.png").replace(' ', "\t")])).1, Fault::Control);
        // une marque d'ordre des octets en tête
        assert!(Catalog::parse(&format!("\u{feff}# c\n{}\n{}\n", source(), file("a.png"))).is_err());
        // une espace de trop, dedans ou au bout, ou en tête : un champ vide
        let double = file("a.png").replace("1234 app", "1234  app");
        assert_eq!(fault(&list(&[&source(), &double])), (2, Fault::Fields { expected: 4, found: 5 }));
        let trailing = file("a.png") + " ";
        assert_eq!(fault(&list(&[&source(), &trailing])), (2, Fault::Fields { expected: 4, found: 5 }));
        let leading = format!(" {}", file("a.png"));
        assert_eq!(fault(&list(&[&source(), &leading])), (2, Fault::Fields { expected: 4, found: 5 }));
        assert_eq!(fault(&list(&[&source(), " "])), (2, Fault::Fields { expected: 4, found: 2 }));
        // un commentaire ne commence qu'en début de ligne
        assert_eq!(
            fault(&list(&[&source(), &(file("a.png") + " # note")])).1,
            Fault::Fields { expected: 4, found: 6 }
        );
        assert_eq!(fault(&list(&[&source(), " # note"])).1, Fault::Fields { expected: 4, found: 3 });
        // un champ de moins
        assert_eq!(
            fault(&list(&[&source(), &format!("{DIGEST} 1234 app")])).1,
            Fault::Fields { expected: 4, found: 3 }
        );
        assert_eq!(
            fault(&list(&["source un/depot", &file("a.png")])),
            (1, Fault::Fields { expected: 5, found: 2 })
        );
        // un mot que rien ne reconnaît
        assert_eq!(fault(&list(&[&source(), "n'importe quoi"])).1, Fault::Fields { expected: 4, found: 2 });
        assert_eq!(
            fault(&list(&[&source().replace("source", "Source"), &file("a.png")])).1,
            Fault::Fields { expected: 4, found: 5 }
        );
    }

    #[test]
    fn a_digest_is_exactly_sixty_four_lowercase_hexadecimal_digits() {
        let with = |digest: &str| list(&[&source(), &format!("{digest} 10 app a.png")]);
        assert!(Catalog::parse(&with(DIGEST)).is_ok());
        let bad_ones = [
            DIGEST[1..].to_owned(),
            format!("{DIGEST}0"),
            DIGEST.to_ascii_uppercase(),
            DIGEST.replacen('d', "g", 1),
            DIGEST.replacen('d', "é", 1),
            format!("0x{}", &DIGEST[2..]),
            "-".to_owned(),
        ];
        for bad in bad_ones {
            assert_eq!(fault(&with(&bad)), (2, Fault::Digest), "{bad}");
        }
        assert_eq!(Sha256::parse(DIGEST).unwrap().as_str(), DIGEST);
        assert_eq!(Sha256::parse(""), None);
    }

    #[test]
    fn a_size_is_a_canonical_integer_from_one_to_the_bound() {
        let with = |size: &str| list(&[&source(), &format!("{DIGEST} {size} app a.png")]);
        for good in ["1".to_owned(), "1234".to_owned(), MAX_SIZE.to_string()] {
            assert!(Catalog::parse(&with(&good)).is_ok(), "{good}");
        }
        let too_big = (MAX_SIZE + 1).to_string();
        for bad in [
            "0",
            "00",
            "01234",
            "+5",
            "-5",
            "1.5",
            "1e3",
            "1_000",
            "0x10",
            "٣",
            "99999999999999999999999999",
            &too_big,
        ] {
            assert_eq!(fault(&with(bad)), (2, Fault::Size), "{bad}");
        }
    }

    #[test]
    fn the_role_is_app_or_extra() {
        let with = |role: &str| list(&[&source(), &format!("{DIGEST} 10 {role} a.png")]);
        assert!(Catalog::parse(&with("app")).is_ok());
        assert!(Catalog::parse(&with("extra")).is_ok());
        for bad in ["App", "EXTRA", "apps", "yes", "-", "a"] {
            assert_eq!(fault(&with(bad)), (2, Fault::Use), "{bad}");
        }
    }

    #[test]
    fn names_and_folders_are_made_of_plain_characters_only() {
        let named = |name: &str| list(&[&source(), &format!("{DIGEST} 10 app {name}")]);
        for good in ["a.png", "perch_blink-glitch.PNG", "01.png", ".hidden", "a..b", "capri-face.png"] {
            assert!(Catalog::parse(&named(good)).is_ok(), "{good}");
        }
        for bad in [
            "..", ".", "a.", "a/b.png", "a\\b.png", "é.png", "a:b", "a*b", "a?b", "a%2e", "a~", "a\"b", "a'b",
        ] {
            assert_eq!(fault(&named(bad)), (2, Fault::Name), "{bad}");
        }
        let in_folders = |origin: &str, local: &str| {
            list(&[&format!("source un/depot {REVISION} {origin} {local}"), &file("a.png")])
        };
        assert!(Catalog::parse(&in_folders("assets/intros/up-close", "capri/intro")).is_ok());
        assert!(Catalog::parse(&in_folders("a", "b")).is_ok());
        for bad in [
            "", "/", "/a", "a/", "a//b", "a/../b", "../a", "a/./b", "./a", "..", "C:/a", "C:\\a", "a\\b",
            "é/a", "a b",
        ] {
            // vide ou avec une espace, il change le nombre de champs : refusé aussi, mais pour
            // une autre raison
            let result = Catalog::parse(&in_folders(bad, "capri/intro"));
            assert!(result.is_err(), "origine {bad:?}");
            if !bad.is_empty() && !bad.contains(' ') {
                assert_eq!(fault(&in_folders(bad, "capri/intro")).1, Fault::Folder, "origine {bad:?}");
                assert_eq!(fault(&in_folders("assets/x", bad)).1, Fault::Folder, "local {bad:?}");
            }
        }
    }

    #[test]
    fn a_source_is_an_owner_a_name_a_commit_and_two_folders() {
        let with = |repository: &str, revision: &str| {
            list(&[&format!("source {repository} {revision} assets/x capri"), &file("a.png")])
        };
        assert!(Catalog::parse(&with("mochiiwuff/capri-desktop", REVISION)).is_ok());
        for bad in ["capri-desktop", "a/b/c", "/b", "a/", "a/..", "../b", "é/b", "a b/c", "", "a//b"] {
            let text = with(bad, REVISION);
            let error = refused(&text);
            assert_eq!(error.line, 1, "{bad}");
            if !bad.is_empty() && !bad.contains(' ') {
                assert_eq!(error.fault, Fault::Repository, "{bad}");
            }
        }
        let short = &REVISION[1..];
        let long = format!("{REVISION}0");
        let upper = REVISION.to_ascii_uppercase();
        for bad in
            ["main", "v0.3.0", "HEAD", short, &long, &upper, "0123456789abcdef0123456789abcdef0123456g"]
        {
            assert_eq!(fault(&with("a/b", bad)), (1, Fault::Revision), "{bad}");
        }
    }

    #[test]
    fn no_local_path_is_taken_twice() {
        // dans une même section
        assert_eq!(
            fault(&list(&[&source(), &file("a.png"), &file("b.png"), &file("a.png")])),
            (4, Fault::Duplicate)
        );
        // d'une section à l'autre, quand elles rangent au même endroit
        let again = format!("source autre/depot {REVISION} assets/other capri/perch");
        assert_eq!(fault(&list(&[&source(), &file("a.png"), &again, &file("a.png")])), (4, Fault::Duplicate));
        // un autre dossier local : le même nom n'est pas un doublon, ni la même empreinte
        let apart = format!("source autre/depot {REVISION} assets/other capri/stand");
        assert!(Catalog::parse(&list(&[&source(), &file("a.png"), &apart, &file("a.png")])).is_ok());
        assert!(Catalog::parse(&list(&[&source(), &file("a.png"), &file("b.png")])).is_ok());
        // la casse ne compte pas : macOS et Windows n'en tiennent pas compte
        assert_eq!(fault(&list(&[&source(), &file("a.png"), &file("A.PNG")])), (3, Fault::Duplicate));
        let shouted = format!("source autre/depot {REVISION} assets/other CAPRI/Perch");
        assert_eq!(
            fault(&list(&[&source(), &file("a.png"), &shouted, &file("A.png")])),
            (4, Fault::Duplicate)
        );
    }

    #[test]
    fn a_file_is_never_also_a_folder() {
        // un fichier `capri/perch` et des fichiers dans le dossier `capri/perch`
        let folder = format!("source un/depot {REVISION} assets/x capri");
        let inside = format!("source un/depot {REVISION} assets/y capri/perch");
        assert_eq!(fault(&list(&[&folder, &file("perch"), &inside, &file("a.png")])), (3, Fault::Clash));
        // et sans tenir compte de la casse
        assert_eq!(fault(&list(&[&folder, &file("PERCH"), &inside, &file("a.png")])), (3, Fault::Clash));
        // un fichier de même nom, mais dans un autre dossier, est permis
        assert!(
            Catalog::parse(&list(&[
                &folder,
                &file("perch"),
                &inside.replace("capri/perch", "autre/perch"),
                &file("a.png")
            ]))
            .is_ok()
        );
    }

    #[test]
    fn a_list_needs_a_source_and_every_source_needs_a_file() {
        assert_eq!(fault(""), (0, Fault::Empty));
        assert_eq!(fault("# rien d'autre\n\n"), (0, Fault::Empty));
        assert_eq!(fault(&list(&[&file("a.png")])), (1, Fault::NoSource));
        assert_eq!(fault(&list(&["# c", &file("a.png"), &source()])), (2, Fault::NoSource));
        // une source seule, ou suivie d'une autre
        assert_eq!(fault(&list(&[&source()])), (1, Fault::EmptySource));
        let next = format!("source un/depot {REVISION} assets/y capri/stand");
        assert_eq!(fault(&list(&[&source(), &next, &file("a.png")])), (1, Fault::EmptySource));
        assert_eq!(fault(&list(&[&source(), &file("a.png"), &next])), (3, Fault::EmptySource));
    }

    #[test]
    fn a_refusal_says_where_and_why() {
        let error = refused(&list(&["# c", &source(), &file("a.png"), "n'importe quoi"]));
        assert_eq!(error.line, 4);
        assert!(error.to_string().contains("ligne 4"), "{error}");
        assert!(refused("").to_string().contains("aucune source"));
        // l'erreur se prête à `?` et à `anyhow`
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert!(boxed.to_string().starts_with("liste des images"));
    }

    #[test]
    fn the_first_bad_line_refuses_the_whole_list() {
        let good = list(&[&source(), &file("a.png"), &file("b.png")]);
        assert!(Catalog::parse(&good).is_ok());
        let spoiled = format!("{good}{DIGEST} 10 app c.png \n");
        assert!(Catalog::parse(&spoiled).is_err());
    }
}
