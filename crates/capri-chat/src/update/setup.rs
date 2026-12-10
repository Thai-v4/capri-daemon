//! L'installeur de Windows : **tout ce qu'il décide, sans rien faire.** Aucune entrée-sortie, aucun
//! réseau, aucun appel système, aucune horloge lue : le programme `capri-setup` (un autre lot)
//! branche derrière deux traits ce qui agit, et appelle [`run`].
//!
//! - [`Front`] : la façade. Le cœur y dit une étape, une remarque, pose une question à choix,
//!   montre une progression (des octets reçus sur un total connu d'avance) et conclut. La console
//!   de `capri-setup` en sera une ; des boîtes de dialogue pourront la remplacer sans rien refaire
//!   ici (`run` tournant alors sur un fil à part, `ask` attendant la réponse).
//! - [`World`] : les exécutants (réseau, disque, système, journal). Chaque méthode est un ordre,
//!   simple et sans décision ; le cœur décide de tout le reste : quoi télécharger et d'où
//!   ([`wanted`], [`Wanted::plan`] : les adresses sont calculées par `asset_url` et `image_url`,
//!   par la [`Source`]), dans quel ordre créer, vérifier, renommer, et quoi défaire.
//!
//! **Pourquoi des traits, et pas une machine à états comme [`super::install::Installation`]** :
//! celle-ci vit dans la boucle de l'app, dont le fil principal ne doit jamais attendre ; le travail
//! y est fait ailleurs, et ses rapports arrivent quand ils arrivent. L'installeur, lui, est un
//! programme qui ne fait qu'une chose à la fois, chaque étape dépendant de la précédente : une
//! machine à états y multiplierait les états (une trentaine de points d'attente) sans rien
//! apporter. Les décisions restent pures et essayées à part ([`wanted`], [`Wanted::plan`],
//! [`on_stop`], les phrases), et le déroulé entier est essayé de bout en bout dans un faux monde
//! en mémoire. L'arrêt demandé (Ctrl+C) est un drapeau que [`World::stop_requested`] lit, et que
//! [`World::download`] passe au téléchargement ; une attente est un ordre ([`World::wait`]), jamais
//! un `sleep` ici.
//!
//! **Le déroulé** ([`run`]) :
//! 0. **le verrou d'instance unique** ([`World::lock`], `capri_core::setup::INSTANCE_LOCK`), pris
//!    avant de regarder quoi que ce soit et rendu à chaque sortie ; déjà pris, refus immédiat sans
//!    aucun autre ordre (pas même une ligne de journal : le fichier est celui de l'autre). C'est ce
//!    verrou qui permet de tenir pour abandonné un dossier de préparation trouvé au lancement ;
//! 1. les restes d'une installation interrompue : un dossier de préparation à nous, retiré ; une
//!    installation mise de côté **n'est jamais retirée au simple vu de sa marque** : remise en
//!    place si la place est vide et qu'elle est la seule (une reprise, que la conclusion dit) ;
//!    sinon gardée, et on le dit avant la question. Tout le reste est laissé, et on le dit ;
//! 2. ce qui est installé : rien (« Installer » ou « Quitter »), notre installation (« Mettre à jour
//!    ou réparer », « Désinstaller » ou « Quitter »), ou un dossier `Capri` qui n'est pas à nous
//!    (refus, sans question, sans y toucher) ;
//! 3. installer : Capri ne tourne pas (sinon quelques essais, puis refus), le manifeste (**jamais
//!    de retour en arrière** : une version publiée plus ancienne que celle installée est refusée,
//!    on n'y touche pas ; « Désinstaller » reste possible), le plan, ce qui est déjà en place (une
//!    installation intacte n'est pas refaite) ; tout est téléchargé, repris et vérifié dans le
//!    dossier de préparation (le dossier des programmes créé s'il manque) ; Capri ne tourne
//!    toujours pas ; l'installation en place mise de côté, le dossier de préparation à sa place,
//!    vérifié fichier par fichier, et alors seulement les installations mises de côté retirées (au
//!    moindre échec, l'ancienne remise ; impossible : rien par-dessus, et on le dit) ; le
//!    raccourci ; le hook de Claude Code qui suit (s'il y avait une installation) ; « Lancer Capri
//!    maintenant ? » ;
//! 4. désinstaller : aucun réseau ; Capri ne tourne pas ; le hook débranché, le raccourci s'il est
//!    le nôtre ; Capri ne tourne toujours pas (le programme du hook a pu ne pas finir) ; le dossier
//!    s'il porte notre marque, et les installations mises de côté avec lui ; réglages, journal et
//!    clés gardés.
//!
//! **L'arrêt** : Ctrl+C lève un drapeau, le cœur sait où s'arrêter et quoi défaire ([`on_stop`]).
//! Mais **fermer la console tue le processus**, quoi que fasse le gestionnaire, à n'importe quel
//! moment, renommages compris : ce cas-là, c'est la reprise au lancement suivant qui le couvre
//! (dossier de préparation retiré, installation mise de côté remise en place si sa place est vide,
//! ou gardée jusqu'à une installation vérifiée).
//!
//! **Le journal** (ce que reçoit [`World::log`]) : des étapes, des noms d'hôtes, des chemins
//! relatifs à l'installation (`capri/perch/perch.png`) et des nombres ; jamais un chemin de
//! l'utilisateur, jamais une adresse (signée ou non).

use std::path::{Path, PathBuf};
use std::time::Duration;

use capri_core::images::Catalog;
use capri_core::setup::{
    self as layout, CREDITS, HOOK_FOLLOW, HOOK_PROGRAM, HOOK_UNINSTALL, INSTALL_MARK, INSTANCE_LOCK,
    Leftover, PROGRAM, SHORTCUT, SHORTCUT_DESCRIPTION, STAGING_MARK, STAGING_MARK_TEXT,
};

use super::digest;
use super::manifest::{Manifest, Sha256};
use super::{Failure, Obstacle, Route, Source, Version};

/// La cible des versions que l'installeur installe.
pub const WINDOWS_TARGET: &str = "windows-x86_64";
/// Combien de fois regarder si Capri tourne, au plus, avant de refuser : un hook de Claude Code ne
/// tient `capri-hook.exe` qu'un instant.
pub const BUSY_TRIES: u32 = 5;
/// Entre deux de ces regards : quatre secondes d'attente en tout, au plus.
pub const BUSY_WAIT: Duration = Duration::from_secs(1);

/// Ce que porte l'installeur : sa version, et le numéro de bundle de sa propre liste d'images (il
/// ne sait installer qu'une version de ce numéro).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Installer {
    pub version: Version,
    pub bundle: u32,
}

/// Un chemin dans le dossier d'installation (ou dans le dossier de préparation), morceau par morceau : il
/// s'assemble en chemin du système, morceau par morceau ([`RelPath::under`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelPath(Vec<String>);

impl RelPath {
    pub fn new(parts: Vec<String>) -> Self {
        Self(parts)
    }

    pub fn parts(&self) -> &[String] {
        &self.0
    }

    /// Le chemin sous `root`.
    pub fn under(&self, root: &Path) -> PathBuf {
        let mut path = root.to_path_buf();
        for part in &self.0 {
            path.push(part);
        }
        path
    }

    /// Pour le journal : les morceaux séparés par `/` (un chemin relatif à l'installation, jamais
    /// un chemin de l'utilisateur).
    pub fn for_log(&self) -> String {
        self.0.join("/")
    }
}

/// Les endroits de l'installation, tous calculés depuis les deux dossiers que le système donne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// Le dossier des programmes de l'utilisateur (`%LOCALAPPDATA%\Programs`).
    pub programs: PathBuf,
    /// Le dossier d'installation : `Capri`, dans le premier.
    pub install: PathBuf,
    /// Le dossier de préparation de cette installation, à côté.
    pub staging: PathBuf,
    /// L'installation précédente, mise de côté le temps du remplacement, à côté.
    pub previous: PathBuf,
    /// Le dossier des programmes du menu Démarrer.
    pub start_menu: PathBuf,
}

impl Places {
    pub fn new(programs: &Path, start_menu: &Path, pid: u32) -> Self {
        Self {
            programs: programs.to_path_buf(),
            install: programs.join(layout::FOLDER),
            staging: programs.join(layout::staging_name(pid)),
            previous: programs.join(layout::previous_name(pid)),
            start_menu: start_menu.to_path_buf(),
        }
    }

    /// `capri.exe` de l'installation.
    pub fn program(&self) -> PathBuf {
        self.install.join(PROGRAM)
    }

    /// `capri-hook.exe` de l'installation.
    pub fn hook_program(&self) -> PathBuf {
        self.install.join(HOOK_PROGRAM)
    }

    /// Le raccourci du menu Démarrer : `Capri`, vers `capri.exe` de l'installation.
    pub fn shortcut(&self) -> Shortcut {
        Shortcut {
            folder: self.start_menu.clone(),
            name: SHORTCUT,
            target: self.program(),
            working_dir: self.install.clone(),
            description: SHORTCUT_DESCRIPTION,
            ours: self.install.clone(),
        }
    }
}

/// Le raccourci du menu Démarrer, tel que `capri_platform::setup::write_shortcut` le prend : le
/// dossier, le nom, la cible, le dossier de travail, la description, et notre dossier
/// d'installation (un raccourci qui n'y mène pas n'est jamais écrit par-dessus ni retiré).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub folder: PathBuf,
    pub name: &'static str,
    pub target: PathBuf,
    pub working_dir: PathBuf,
    pub description: &'static str,
    pub ours: PathBuf,
}

/// Ce qu'il y a à un chemin, tel que constaté ([`World::examine`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    Absent,
    Folder,
    /// Un fichier ordinaire : sa taille et son empreinte SHA-256 (64 chiffres hexadécimaux
    /// minuscules, `digest::hex`).
    File {
        size: u64,
        sha256: String,
    },
    /// Un lien, une jonction : on ne le suit pas.
    Link,
    /// Autre chose.
    Other,
    /// Illisible.
    Unreadable,
}

/// Un programme est-il en cours d'utilisation ? Le pendant de `capri_platform::setup::Usage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    Free,
    InUse,
    Absent,
    /// Pas un fichier ordinaire : rien ne tourne depuis lui.
    NotAFile,
    /// Un autre refus du système, et son code.
    Failed(u32),
}

/// Un ordre que le système n'a pas pu exécuter. Ce qui s'est passé est l'affaire de l'exécutant
/// (et de son journal) : le cœur décide de la suite d'après le seul fait de l'échec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

/// Pourquoi un raccourci n'a pas été écrit ou retiré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutError {
    /// Il y a là un raccourci qui n'est pas le nôtre (ou autre chose) : on n'y touche pas.
    Foreign,
    /// Un autre échec.
    Failed,
}

/// Un fichier de l'installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Un des deux programmes : son nom.
    Program(String),
    /// Une image : son chemin local dans la liste (`capri/perch/perch.png`).
    Image(String),
}

impl Piece {
    pub fn is_image(&self) -> bool {
        matches!(self, Self::Image(_))
    }

    /// Pour le journal : le nom du programme, ou le chemin local de l'image.
    pub fn for_log(&self) -> &str {
        match self {
            Self::Program(name) | Self::Image(name) => name,
        }
    }
}

/// Un fichier à mettre dans l'installation : où, sa taille et son empreinte, et d'où le
/// télécharger (une adresse **calculée**, et la règle qui la permet : celle de GitHub pour un
/// programme, celle des images pour une image, sans redirection).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub piece: Piece,
    pub at: RelPath,
    pub size: u64,
    pub sha256: Sha256,
    pub url: String,
    pub route: Route,
}

impl Item {
    /// Le fichier `seen` est-il celui-ci ? Même taille, même empreinte.
    pub fn matches(&self, seen: &Seen) -> bool {
        matches!(seen, Seen::File { size, sha256 } if *size == self.size && sha256 == self.sha256.as_str())
    }

    /// L'hôte où il se télécharge, pour le journal.
    fn host(&self) -> String {
        host(&self.url, &self.route)
    }
}

/// Ce que la version publiée demande d'avoir, avant de savoir ce qui est déjà en place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub version: Version,
    pub bundle: u32,
    /// Les deux programmes (`capri.exe`, puis `capri-hook.exe`), puis les images que l'app lit,
    /// dans l'ordre de la liste.
    pub items: Vec<Item>,
}

/// Ce qu'il faut installer pour la version du manifeste, et d'où le télécharger. Dans l'ordre,
/// comme [`super::verdict`] : le format du manifeste, son numéro de bundle (celui de la liste
/// d'images de cet installeur, sinon il ne sait pas l'installer), la cible Windows, qui doit
/// donner **exactement** `capri.exe` et `capri-hook.exe`. Pas `verdict` lui-même : il dit « à
/// jour » pour une version qui n'est pas plus récente, alors que réparer réinstalle la même.
/// `Obstacle::Bundle` porte, dans `installed`, le numéro de bundle de l'installeur.
pub fn wanted(
    manifest: &Manifest,
    installer: &Installer,
    catalog: &Catalog,
    source: &Source,
) -> Result<Wanted, Refusal> {
    let latest = manifest.version();
    let release = match manifest {
        Manifest::Unknown { format, .. } => {
            return Err(Refusal::NotInstallable { latest, why: Obstacle::Format(*format) });
        }
        Manifest::Known(release) => release,
    };
    if release.bundle != installer.bundle {
        let why = Obstacle::Bundle { published: release.bundle, installed: installer.bundle };
        return Err(Refusal::NotInstallable { latest, why });
    }
    let target =
        release.target(WINDOWS_TARGET).ok_or(Refusal::NotInstallable { latest, why: Obstacle::NoTarget })?;
    let mut programs = [None, None];
    for entry in &target.files {
        let slot = match entry.name.as_str() {
            PROGRAM => 0,
            HOOK_PROGRAM => 1,
            _ => return Err(Refusal::Files { latest }),
        };
        // le manifeste refuse déjà un nom en double dans une cible
        programs[slot] = Some(entry);
    }
    let [Some(program), Some(hook)] = programs else { return Err(Refusal::Files { latest }) };
    let mut items = Vec::new();
    for entry in [program, hook] {
        let url = source.asset_url(latest, &entry.asset).ok_or(Refusal::NoAddress)?;
        items.push(Item {
            piece: Piece::Program(entry.name.to_string()),
            at: RelPath::new(vec![entry.name.to_string()]),
            size: entry.size,
            sha256: entry.sha256.clone(),
            url,
            route: source.route(),
        });
    }
    let image_route = source.image_route().ok_or(Refusal::NoAddress)?;
    for image in catalog.app_images() {
        let url = source.image_url(&image).ok_or(Refusal::NoAddress)?;
        let local = image.local_path();
        items.push(Item {
            at: RelPath::new(layout::image_path(&local)),
            piece: Piece::Image(local),
            size: image.size(),
            // les deux empreintes ont la même forme (64 chiffres hexadécimaux minuscules), lue
            // strictement des deux côtés
            sha256: Sha256::parse(image.sha256().as_str()).expect("une empreinte de la liste"),
            url,
            route: image_route.clone(),
        });
    }
    Ok(Wanted { version: latest, bundle: release.bundle, items })
}

/// Ce qu'on fait d'un fichier de l'installation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    /// Déjà en place et vérifié : repris tel quel de l'installation en place.
    Keep,
    /// À télécharger.
    Fetch,
}

/// Un fichier, et ce qu'on en fait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub item: Item,
    pub take: Take,
}

/// Ce qu'il faut faire : les fichiers de la version, chacun téléchargé ou repris.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub version: Version,
    pub bundle: u32,
    pub files: Vec<Planned>,
}

impl Wanted {
    /// Le plan, d'après ce qui a été constaté dans l'installation en place : `seen[i]` pour
    /// `items[i]` (absent s'il manque : une première installation passe une liste vide). Un
    /// fichier n'est repris que s'il a la taille et l'empreinte attendues ; tout le reste
    /// (absent, abîmé, illisible, pas un fichier) est téléchargé. Un fichier de l'installation en
    /// place qui n'est pas dans la version (une image d'une autre version…) n'est pas repris : il
    /// part avec elle.
    pub fn plan(self, seen: &[Seen]) -> Plan {
        let files = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let take = if seen.get(index).is_some_and(|seen| item.matches(seen)) {
                    Take::Keep
                } else {
                    Take::Fetch
                };
                Planned { item, take }
            })
            .collect();
        Plan { version: self.version, bundle: self.bundle, files }
    }
}

impl Plan {
    /// Ce qu'il faut télécharger, dans l'ordre : les programmes, puis les images.
    pub fn to_fetch(&self) -> impl Iterator<Item = &Item> {
        self.files.iter().filter(|planned| planned.take == Take::Fetch).map(|planned| &planned.item)
    }

    /// Ce qui est repris de l'installation en place.
    pub fn to_keep(&self) -> impl Iterator<Item = &Item> {
        self.files.iter().filter(|planned| planned.take == Take::Keep).map(|planned| &planned.item)
    }

    /// Ce qu'il faut télécharger, en octets : le total de la progression.
    pub fn bytes_to_fetch(&self) -> u64 {
        self.to_fetch().map(|item| item.size).sum()
    }

    /// Tout est-il déjà en place ?
    pub fn is_intact(&self) -> bool {
        self.files.iter().all(|planned| planned.take == Take::Keep)
    }

    /// Les dossiers à créer dans le dossier de préparation, chaque dossier avant ceux qu'il contient.
    pub fn folders(&self) -> Vec<RelPath> {
        layout::folders(self.files.iter().map(|planned| planned.item.at.parts()))
            .into_iter()
            .map(RelPath::new)
            .collect()
    }

    /// Les fichiers que l'installeur écrit lui-même : `CREDITS.md` (son texte, qu'il porte) et la
    /// marque de l'installation (cette version, ce numéro de bundle).
    pub fn written(&self, credits: &str) -> [(RelPath, Vec<u8>); 2] {
        let mark = layout::install_mark(&self.version.to_string(), self.bundle);
        [
            (RelPath::new(vec![CREDITS.to_owned()]), credits.as_bytes().to_vec()),
            (RelPath::new(vec![INSTALL_MARK.to_owned()]), mark.into_bytes()),
        ]
    }

    /// Tout ce que doit contenir l'installation, pour la vérifier : chaque fichier, sa taille et
    /// son empreinte.
    pub fn expected(&self, credits: &str) -> Vec<(RelPath, u64, String)> {
        let mut expected: Vec<(RelPath, u64, String)> = self
            .files
            .iter()
            .map(|planned| {
                let item = &planned.item;
                (item.at.clone(), item.size, item.sha256.as_str().to_owned())
            })
            .collect();
        for (at, bytes) in self.written(credits) {
            expected.push((at, bytes.len() as u64, digest::hex(&digest::sha256(&bytes))));
        }
        expected
    }
}

/// Où en est l'installeur, pour savoir quoi faire d'un arrêt demandé ([`on_stop`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Il regarde, demande, télécharge le manifeste : rien n'a encore été fait.
    Looking,
    /// Le dossier de préparation existe : il s'y prépare.
    Building,
    /// Entre le premier renommage et la nouvelle vérifiée à sa place.
    Swapping,
    /// L'installation est faite : le raccourci, le hook, la question de la lancer.
    Finishing,
    /// La désinstallation a commencé.
    Removing,
}

/// Ce que fait un arrêt demandé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undo {
    /// S'arrêter : il n'y a rien à défaire.
    Nothing,
    /// Retirer le dossier de préparation, puis s'arrêter : rien d'autre n'a été touché.
    RemoveStaging,
    /// Pas maintenant : s'arrêter là laisserait pire que d'aller au bout (entre les renommages, au
    /// milieu d'une désinstallation, faite en un instant) ; ou il n'y a plus rien à défaire
    /// (installée : le raccourci et le hook se font, et la question de la lancer reste posée).
    NotNow,
}

/// Ce que fait un arrêt demandé pendant `phase`.
pub fn on_stop(phase: Phase) -> Undo {
    match phase {
        Phase::Looking => Undo::Nothing,
        Phase::Building => Undo::RemoveStaging,
        Phase::Swapping | Phase::Finishing | Phase::Removing => Undo::NotNow,
    }
}

/// Un choix offert par une question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Install,
    Update,
    Uninstall,
    Quit,
    Launch,
    NotNow,
}

impl Choice {
    /// Ce qui s'affiche.
    pub fn label(self) -> &'static str {
        match self {
            Self::Install => "Installer",
            Self::Update => "Mettre à jour ou réparer",
            Self::Uninstall => "Désinstaller",
            Self::Quit => "Quitter",
            Self::Launch => "Oui, lance-la",
            Self::NotNow => "Non, plus tard",
        }
    }

    /// Pour le journal.
    pub fn for_log(self) -> &'static str {
        match self {
            Self::Install => "installer",
            Self::Update => "mettre à jour ou réparer",
            Self::Uninstall => "désinstaller",
            Self::Quit => "quitter",
            Self::Launch => "lancer",
            Self::NotNow => "ne pas lancer",
        }
    }
}

/// Une question : son texte, et ses choix, dans l'ordre où les montrer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub choices: Vec<Choice>,
}

impl Question {
    /// Rien n'est installé.
    pub fn fresh() -> Self {
        Self {
            text: "Capri n'est pas encore installée sur ce PC. Que veux-tu faire ?".to_owned(),
            choices: vec![Choice::Install, Choice::Quit],
        }
    }

    /// Notre installation est là.
    pub fn installed(version: Version) -> Self {
        Self {
            text: format!("Capri {version} est installée sur ce PC. Que veux-tu faire ?"),
            choices: vec![Choice::Update, Choice::Uninstall, Choice::Quit],
        }
    }

    /// Après l'installation.
    pub fn launch() -> Self {
        Self { text: "Lancer Capri maintenant ?".to_owned(), choices: vec![Choice::Launch, Choice::NotNow] }
    }
}

/// Ce qu'il y a à la place de l'installation après l'échec de la mise en place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    /// Rien n'a changé : l'installation d'avant est à sa place (ou aucune, pour une première).
    Unchanged,
    /// L'installation d'avant a été remise à sa place.
    Restored,
    /// L'installation d'avant est restée de côté, et sa place est vide : relancé, l'installeur
    /// la remet en place.
    Aside,
    /// L'installation d'avant est restée de côté, et sa place a été prise par autre chose : rien
    /// n'est mis par-dessus, et relancé, l'installeur n'y touche pas.
    Blocked,
    /// La nouvelle est à sa place, mais ne s'y vérifie pas, et n'a pas pu en être retirée ;
    /// l'ancienne reste de côté jusqu'à une installation vérifiée.
    Unverified,
}

/// Pourquoi rien n'est installé (ou désinstallé).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Un autre installeur de Capri tient le verrou d'instance.
    Another,
    /// Le verrou d'instance n'a pas pu être pris (une autre erreur que « déjà pris »).
    Lock,
    /// Le dossier des programmes n'est pas un dossier, ou n'a pas pu être créé.
    Programs,
    /// Un dossier `Capri` qui ne porte pas notre marque, ou autre chose qu'un dossier : on n'y
    /// touche pas.
    Foreign,
    /// Capri (ou son hook) est en cours d'utilisation, après [`BUSY_TRIES`] regards.
    Running,
    /// Savoir si Capri tourne a échoué : le code du système.
    Unsure(u32),
    /// Le manifeste n'a pas pu être lu (réseau, ou refusé).
    Manifest(Failure),
    /// La version publiée est plus ancienne que celle installée : jamais de retour en arrière.
    Older { installed: Version, latest: Version },
    /// La version publiée ne s'installe pas avec cet installeur.
    NotInstallable { latest: Version, why: Obstacle },
    /// La cible Windows ne donne pas exactement `capri.exe` et `capri-hook.exe`.
    Files { latest: Version },
    /// Le serveur d'essai ne sert pas les fichiers (son adresse n'a pas la forme de GitHub).
    NoAddress,
    /// Un fichier n'a pas pu être téléchargé (taille ou empreinte fausses comprises) : lequel,
    /// l'hôte, et pourquoi.
    Download { piece: Piece, host: String, failure: Failure },
    /// Écrire dans le dossier de préparation a échoué.
    Disk,
    /// Ce qui a été préparé ne se vérifie pas.
    Damaged,
    /// La mise en place a échoué : ce qu'il y a à la place.
    Swap(Left),
    /// La désinstallation s'est arrêtée avant d'avoir retiré tout le dossier : parce que Capri
    /// tournait encore (`running`) ou que le retrait a échoué ; `unplugged` : le hook de Claude
    /// Code avait déjà été débranché.
    Remove { running: bool, unplugged: bool },
}

/// Ce que dit un refus qui a laissé Claude Code débranché d'une Capri gardée.
const REPLUG: &str = "J'ai déjà débranché Claude Code : si tu gardes Capri, rebranche-le par « Brancher Claude Code » dans son menu.";

impl Refusal {
    /// Ce qu'il dit : une phrase pour quelqu'un qui n'est pas développeur, jamais une commande.
    pub fn say(&self) -> String {
        match self {
            Self::Another => {
                "Un autre installeur de Capri est déjà ouvert : laisse-le finir, puis relance-moi si besoin."
                    .to_owned()
            }
            Self::Lock => {
                "Je n'arrive pas à m'assurer qu'aucun autre installeur de Capri n'est ouvert : je ne touche à rien."
                    .to_owned()
            }
            Self::Programs => {
                "Je ne peux pas utiliser le dossier des programmes de ce PC : je n'installe rien.".to_owned()
            }
            Self::Foreign => {
                "Il y a déjà un dossier Capri sur ce PC qui n'est pas le mien : je n'y touche pas.".to_owned()
            }
            Self::Running => "Capri tourne encore. Quitte Capri par son menu, puis relance-moi.".to_owned(),
            Self::Unsure(_) => "Je n'arrive pas à savoir si Capri tourne : je ne touche à rien.".to_owned(),
            Self::Manifest(failure) => format!(
                "Je n'ai pas trouvé la dernière version de Capri : {}. Je n'ai rien installé.",
                clause(failure)
            ),
            Self::Older { installed, latest } => format!(
                "La dernière version publiée de Capri ({latest}) est plus ancienne que la tienne ({installed}) : je n'y touche pas."
            ),
            Self::NotInstallable { latest, why: Obstacle::Bundle { published, installed } }
                if published > installed =>
            {
                format!(
                    "Capri {latest} demande un installeur plus récent : télécharge le nouvel installeur, puis lance-le."
                )
            }
            Self::NotInstallable { latest, why: Obstacle::Bundle { published: _, installed: _ } } => format!(
                "Cet installeur est plus récent que la dernière version publiée de Capri ({latest}) : je ne sais pas l'installer."
            ),
            Self::NotInstallable { latest, why: Obstacle::Format(_) } => format!(
                "Capri {latest} est décrite d'une façon que je ne sais pas lire : télécharge le nouvel installeur, puis lance-le."
            ),
            Self::NotInstallable { latest, why: Obstacle::NoTarget } => {
                format!("Capri {latest} n'est pas encore publiée pour Windows. Je n'ai rien installé.")
            }
            Self::Files { latest } => {
                format!("Capri {latest} n'a pas les fichiers que j'attends : je n'installe rien.")
            }
            Self::NoAddress => "Le serveur d'essai ne sert pas les fichiers de Capri : je n'installe rien.".to_owned(),
            Self::Download { piece: Piece::Program(_), host: _, failure } => {
                format!("Je n'ai pas pu télécharger Capri : {}. Je n'ai rien installé.", clause(failure))
            }
            Self::Download { piece: Piece::Image(_), host: _, failure } => format!(
                "Je n'ai pas pu télécharger une image de Capri : {}. Je n'ai rien installé.",
                clause(failure)
            ),
            Self::Disk => "Je n'ai pas pu écrire sur le disque. Je n'ai rien installé.".to_owned(),
            Self::Damaged => "Ce que j'ai préparé ne se vérifie pas. Je n'ai rien installé.".to_owned(),
            Self::Swap(Left::Unchanged) => {
                "Je n'ai pas pu mettre la nouvelle version en place. Je n'ai rien installé.".to_owned()
            }
            Self::Swap(Left::Restored) => {
                "La nouvelle version n'a pas pu se mettre en place : j'ai remis l'ancienne.".to_owned()
            }
            Self::Swap(Left::Aside) => {
                "Je n'ai pas pu remettre l'ancienne version en place : relance-moi, je la remettrai.".to_owned()
            }
            Self::Swap(Left::Blocked) => {
                "Je n'ai pas pu remettre l'ancienne version en place : quelque chose a pris sa place, je n'y touche plus."
                    .to_owned()
            }
            Self::Swap(Left::Unverified) => {
                "La nouvelle version est en place, mais elle ne se vérifie pas : relance-moi et choisis « Mettre à jour ou réparer »."
                    .to_owned()
            }
            Self::Remove { running: true, unplugged } => with_replug(
                "Capri tourne encore : je n'ai pas retiré ses fichiers. Quitte Capri par son menu, puis relance-moi.",
                *unplugged,
            ),
            Self::Remove { running: false, unplugged } => with_replug(
                "Je n'ai pas pu retirer tous les fichiers de Capri : quitte-la si elle tourne, puis relance-moi.",
                *unplugged,
            ),
        }
    }

    /// Pour le journal : la cause, courte ; un hôte et des nombres, jamais une adresse ni un
    /// chemin de l'utilisateur.
    pub fn for_log(&self) -> String {
        match self {
            Self::Another => "un autre installeur tient le verrou d'instance".to_owned(),
            Self::Lock => "verrou d'instance impossible à prendre".to_owned(),
            Self::Programs => "dossier des programmes inutilisable".to_owned(),
            Self::Foreign => "dossier Capri sans notre marque, ou pas un dossier : pas touché".to_owned(),
            Self::Running => format!("Capri en cours d'utilisation après {BUSY_TRIES} regards"),
            Self::Unsure(code) => format!("usage des programmes illisible (code {code:#010x})"),
            Self::Manifest(failure) => format!("manifeste illisible ({})", failure.for_log()),
            Self::Older { installed, latest } => {
                format!(
                    "la {latest} publiée est plus ancienne que la {installed} installée : pas de retour en arrière"
                )
            }
            Self::NotInstallable { latest, why } => {
                format!("la {latest} ne s'installe pas avec cet installeur : {}", obstacle_for_log(why))
            }
            Self::Files { latest } => {
                format!(
                    "la {latest} ne donne pas exactement capri.exe et capri-hook.exe pour {WINDOWS_TARGET}"
                )
            }
            Self::NoAddress => "le serveur d'essai n'a pas la forme de GitHub".to_owned(),
            Self::Download { piece, host, failure } => {
                format!(
                    "téléchargement de {} depuis {host} impossible ({})",
                    piece.for_log(),
                    failure.for_log()
                )
            }
            Self::Disk => "écriture dans le dossier de préparation impossible".to_owned(),
            Self::Damaged => "le dossier de préparation ne se vérifie pas".to_owned(),
            Self::Swap(Left::Unchanged) => "mise en place impossible, rien n'a changé".to_owned(),
            Self::Swap(Left::Restored) => {
                "mise en place impossible, installation précédente remise".to_owned()
            }
            Self::Swap(Left::Aside) => {
                "mise en place impossible, installation précédente restée de côté, sa place vide".to_owned()
            }
            Self::Swap(Left::Blocked) => {
                "mise en place impossible, installation précédente restée de côté, sa place prise".to_owned()
            }
            Self::Swap(Left::Unverified) => {
                "nouvelle installation en place mais pas vérifiée, et pas retirée".to_owned()
            }
            Self::Remove { running, unplugged } => format!(
                "désinstallation inachevée : {} ; hook {}",
                if *running { "Capri en cours d'utilisation" } else { "dossier pas retiré en entier" },
                if *unplugged { "débranché" } else { "pas débranché" }
            ),
        }
    }
}

/// `text`, suivi du rappel qu'il faudra rebrancher Claude Code, s'il a été débranché.
fn with_replug(text: &str, unplugged: bool) -> String {
    if unplugged { format!("{text} {REPLUG}") } else { text.to_owned() }
}

/// Journal : pourquoi une version ne s'installe pas avec cet installeur (pas `say::obstacle`, qui
/// parle de `Capri.app`).
fn obstacle_for_log(why: &Obstacle) -> String {
    match *why {
        Obstacle::Format(format) => format!("manifeste au format {format}, que cet installeur ne lit pas"),
        Obstacle::Bundle { published, installed } => {
            format!("images au bundle {published}, celles de cet installeur au bundle {installed}")
        }
        Obstacle::NoTarget => format!("pas publiée pour {WINDOWS_TARGET}"),
    }
}

/// Ce qui s'est mal passé, dit en clair, à la suite de « Je n'ai pas pu … : ».
fn clause(failure: &Failure) -> &'static str {
    match failure {
        Failure::NoTls => "ce système ne me permet pas de connexion sûre",
        Failure::NotAllowed(_) => "le serveur m'a renvoyée vers une adresse que je ne suis pas",
        Failure::TooManyRedirects => "le serveur m'a renvoyée ailleurs, et je n'y vais pas",
        Failure::Unreachable => "je n'arrive pas à joindre le serveur ; vérifie ta connexion à Internet",
        Failure::Insecure => "la connexion n'était pas sûre",
        Failure::TimedOut => "le serveur a mis trop de temps à répondre",
        Failure::Status(404) => "le fichier n'est pas (ou plus) sur le serveur",
        Failure::Status(_) => "le serveur a refusé",
        Failure::TooLarge => "la réponse était trop grosse",
        Failure::Unreadable => "la réponse était illisible",
        Failure::Manifest(_) => "sa description est illisible",
        Failure::WrongSize | Failure::WrongDigest => "le fichier reçu est abîmé",
        Failure::Disk => "je n'ai pas pu l'écrire sur le disque",
        Failure::Cancelled => "tu m'as arrêtée",
    }
}

/// Comment une installation a fini.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Il n'y avait rien : première installation.
    Fresh,
    /// Une installation était là, et a été remplacée.
    Updated,
    /// Une installation était là, déjà en bon état : rien n'a été refait (le raccourci et le hook,
    /// si).
    Intact,
}

/// Ce que l'installeur a fait au lancement, avant toute question : des restes d'une installation
/// interrompue. Une conclusion qui dirait « je n'ai rien changé » le dit à la place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tidied {
    /// Une installation mise de côté a été remise à sa place, vide.
    pub restored: bool,
    /// Des dossiers de préparation abandonnés, retirés.
    pub removed: u32,
}

impl Tidied {
    pub fn is_nothing(self) -> bool {
        !self.restored && self.removed == 0
    }

    /// Ce qui a été fait, en une phrase ; rien si rien.
    fn say(self) -> Option<&'static str> {
        match (self.restored, self.removed > 0) {
            (false, false) => None,
            (true, false) => Some(
                "J'ai seulement remis en place ton installation de Capri, qu'une installation interrompue avait mise de côté.",
            ),
            (false, true) => Some("J'ai seulement retiré ce qu'une installation interrompue avait laissé."),
            (true, true) => Some(
                "J'ai seulement remis en place ton installation de Capri et retiré ce qu'une installation interrompue avait laissé.",
            ),
        }
    }

    fn for_log(self) -> String {
        format!(
            "installation mise de côté {} ; {} dossier(s) de préparation abandonné(s) retiré(s)",
            if self.restored { "remise en place" } else { "pas touchée" },
            self.removed
        )
    }
}

/// Comment tout a fini.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// On a choisi de quitter (ou rien choisi) ; et ce qui avait été fait au lancement.
    Quit {
        tidied: Tidied,
    },
    /// Installée : sa version, comment, si son raccourci est dans le menu Démarrer, si elle a été
    /// lancée.
    Installed {
        version: Version,
        how: How,
        shortcut: bool,
        launched: bool,
    },
    /// Désinstallée ; `asides` : des installations mises de côté parties avec elle.
    Uninstalled {
        asides: bool,
    },
    /// Arrêté à la demande, avant d'avoir rien installé ; et ce qui avait été fait au lancement.
    Stopped {
        tidied: Tidied,
    },
    Refused(Refusal),
}

impl Outcome {
    /// Tout s'est-il bien passé (pour le code de sortie) ?
    pub fn succeeded(&self) -> bool {
        match self {
            Self::Quit { tidied: _ } | Self::Uninstalled { asides: _ } => true,
            Self::Installed { version: _, how: _, shortcut: _, launched: _ } => true,
            Self::Stopped { tidied: _ } | Self::Refused(_) => false,
        }
    }

    /// La conclusion.
    pub fn say(&self) -> String {
        match self {
            Self::Quit { tidied } => match tidied.say() {
                None => "D'accord, je n'ai rien changé. À bientôt !".to_owned(),
                Some(done) => format!("D'accord. {done} À bientôt !"),
            },
            Self::Installed { version, how: How::Fresh, shortcut: true, launched: _ } => {
                format!("Capri {version} est installée. Tu la trouveras dans le menu Démarrer.")
            }
            Self::Installed { version, how: How::Fresh, shortcut: false, launched: _ } => {
                format!("Capri {version} est installée.")
            }
            Self::Installed { version, how: How::Updated, shortcut: _, launched: _ } => {
                format!("Capri est à jour : version {version}.")
            }
            Self::Installed { version, how: How::Intact, shortcut: _, launched: _ } => {
                format!("Capri {version} était déjà en bon état : rien à réparer.")
            }
            Self::Uninstalled { asides: false } => "Capri est désinstallée. Tes réglages, son journal et tes clés \
                                                    restent sur ce PC, au cas où tu la réinstallerais."
                .to_owned(),
            Self::Uninstalled { asides: true } => "Capri est désinstallée, avec l'ancienne version qu'une installation \
                                                   interrompue avait mise de côté. Tes réglages, son journal et tes \
                                                   clés restent sur ce PC."
                .to_owned(),
            Self::Stopped { tidied } => match tidied.say() {
                None => "Arrêté : je n'ai rien changé.".to_owned(),
                Some(done) => format!("Arrêté. {done}"),
            },
            Self::Refused(refusal) => refusal.say(),
        }
    }

    /// Pour le journal.
    pub fn for_log(&self) -> String {
        match self {
            Self::Quit { tidied } => format!("quitté ; {}", tidied.for_log()),
            Self::Installed { version, how, shortcut, launched } => {
                let how = match how {
                    How::Fresh => "installée",
                    How::Updated => "mise à jour",
                    How::Intact => "déjà intacte",
                };
                format!(
                    "{version} {how} ; raccourci {} ; {}",
                    if *shortcut { "en place" } else { "absent" },
                    if *launched { "lancée" } else { "pas lancée" }
                )
            }
            Self::Uninstalled { asides } => format!(
                "désinstallée (réglages, journal et clés gardés){}",
                if *asides { ", installations mises de côté comprises" } else { "" }
            ),
            Self::Stopped { tidied } => format!("arrêté à la demande, rien installé ; {}", tidied.for_log()),
            Self::Refused(refusal) => format!("refus : {}", refusal.for_log()),
        }
    }
}

/// Ce qu'il dit en route (étapes et remarques), écrit une fois.
pub mod say {
    use super::Version;

    pub const WAITING: &str = "Capri est en cours d'utilisation : j'attends quelques secondes…";
    pub const LOOKING: &str = "Je regarde quelle est la dernière version de Capri…";
    pub const CHECKING: &str = "Je regarde ce qui est déjà installé…";
    pub const VERIFYING: &str = "Je vérifie ce que j'ai préparé…";
    pub const SHORTCUT: &str = "J'ajoute Capri au menu Démarrer…";
    pub const HOOK_FOLLOW: &str = "Je garde Claude Code branché sur Capri, s'il l'était…";
    pub const UNPLUG: &str = "Je débranche Claude Code de Capri, s'il l'était…";
    pub const SHORTCUT_REMOVE: &str = "Je retire Capri du menu Démarrer…";
    pub const REMOVING: &str = "Je retire les fichiers de Capri…";

    pub const RESTORED_ASIDE: &str =
        "Une installation interrompue avait mis Capri de côté : je l'ai remise en place.";
    pub const RESTORE_FAILED: &str =
        "Une installation interrompue a mis Capri de côté, et je n'ai pas pu la remettre en place.";
    pub const SHORTCUT_FOREIGN: &str =
        "Il y a déjà un raccourci « Capri » dans le menu Démarrer qui n'est pas le mien : je le laisse.";
    pub const SHORTCUT_FAILED: &str = "Je n'ai pas pu ajouter Capri au menu Démarrer.";
    pub const SHORTCUT_REMOVE_FOREIGN: &str =
        "Le raccourci « Capri » du menu Démarrer n'est pas le mien : je le laisse.";
    pub const SHORTCUT_REMOVE_FAILED: &str = "Je n'ai pas pu retirer Capri du menu Démarrer.";
    pub const HOOK_FOLLOW_FAILED: &str = "Je n'ai pas pu garder Claude Code branché sur Capri : rebranche-le par « Brancher Claude Code » dans son menu.";
    pub const UNPLUG_FAILED: &str = "Je n'ai pas pu débrancher Claude Code de Capri.";
    pub const LAUNCH_FAILED: &str = "Je n'ai pas pu lancer Capri : lance-la depuis le menu Démarrer.";
    pub const LAUNCH_FAILED_NO_SHORTCUT: &str = "Je n'ai pas pu lancer Capri.";
    pub const OLD_NOT_REMOVED: &str =
        "L'ancienne version n'a pas pu être retirée : elle le sera à ta prochaine mise à jour ou réparation.";
    pub const ASIDES_NOT_REMOVED: &str =
        "Une ancienne version mise de côté n'a pas pu être retirée : elle est restée à côté de Capri.";

    pub fn downloading(version: Version) -> String {
        format!("Je télécharge Capri {version}…")
    }

    pub fn keeping(count: usize) -> String {
        if count == 1 {
            "Je reprends un fichier déjà en place et en bon état…".to_owned()
        } else {
            format!("Je reprends {count} fichiers déjà en place et en bon état…")
        }
    }

    pub fn putting_in_place(version: Version) -> String {
        format!("Je mets Capri {version} en place…")
    }

    /// Des installations mises de côté par une installation interrompue, gardées : elles ne partent
    /// qu'avec une installation vérifiée, ou une désinstallation.
    pub fn kept_aside(count: usize) -> String {
        if count == 1 {
            "Une installation interrompue a laissé une ancienne version de Capri de côté : je la garde, \
             jusqu'à ce qu'une installation de Capri soit vérifiée ou que Capri soit désinstallée."
                .to_owned()
        } else {
            format!(
                "Des installations interrompues ont laissé {count} anciennes versions de Capri de côté : je les \
                 garde, jusqu'à ce qu'une installation de Capri soit vérifiée ou que Capri soit désinstallée."
            )
        }
    }

    /// Des restes d'une installation interrompue, laissés faute d'être à nous sans doute possible.
    pub fn left_alone(count: usize) -> String {
        if count == 1 {
            "J'ai trouvé à côté de Capri un dossier que je ne reconnais pas avec certitude : je le laisse."
                .to_owned()
        } else {
            format!(
                "J'ai trouvé à côté de Capri {count} dossiers que je ne reconnais pas avec certitude : je les laisse."
            )
        }
    }
}

/// La façade : ce que voit et répond la personne qui installe.
pub trait Front {
    /// Une étape commence.
    fn step(&mut self, text: &str);
    /// Une remarque : quelque chose qui n'arrête rien, mais qu'il faut savoir.
    fn note(&mut self, text: &str);
    /// Une question à choix. `None` : pas de réponse (fenêtre fermée, Ctrl+C) ; vaut « Quitter »
    /// ou « Non ». Une réponse qui n'est pas parmi les choix vaut aussi `None`.
    fn ask(&mut self, question: &Question) -> Option<Choice>;
    /// La progression des téléchargements : `done` octets reçus sur `total`, connu d'avance (les
    /// tailles du manifeste et de la liste). Appelée à 0, puis après chaque fichier.
    fn progress(&mut self, done: u64, total: u64);
    /// La fin.
    fn conclude(&mut self, outcome: &Outcome);
}

/// Le verrou d'instance unique, tel que le système le rend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// Pris : il est à nous jusqu'à [`World::unlock`], ou jusqu'à la mort du processus.
    Held,
    /// Un autre installeur le tient.
    Taken,
    /// Une autre erreur du système.
    Failed,
}

/// Les exécutants : chaque méthode est un ordre, sans décision. Les chemins reçus sont absolus,
/// calculés par le cœur depuis les deux dossiers du système ([`Context`]).
///
/// **Ce que le programme de l'installeur doit garantir, et essayer sur le Windows de la CI** (le
/// cœur s'y fie ; ses essais le vérifient seulement dans un faux monde) : le verrou d'instance
/// ([`lock`](Self::lock)) ; renommer **sans jamais remplacer** ([`rename`](Self::rename)) ;
/// retirer un dossier **sans suivre un lien et sa marque en dernier**
/// ([`remove_folder`](Self::remove_folder)) ; un arrêt qui **ne quitte jamais de lui-même**
/// ([`stop_requested`](Self::stop_requested)).
pub trait World {
    /// Prend le verrou d'instance unique `name` (`capri_core::setup::INSTANCE_LOCK`), sans
    /// attendre, **libéré par le système si le processus meurt**, sans rien laisser que le cœur
    /// prendrait pour un reste. **Il ne dépend d'aucun dossier que l'installeur crée ou peut
    /// trouver absent** (pas le dossier des programmes, qui manque sur un PC neuf : le verrou y
    /// échouerait, et l'installeur refuserait toujours) : sous Windows, un objet nommé du système
    /// (un mutex `Local\<name>`) ; pour essayer le programme sur un autre système, un fichier
    /// `<name>` verrouillé dans un dossier qui existe toujours (le dossier temporaire). C'est
    /// le premier ordre de [`run`] : tant qu'il n'est pas [`Lock::Held`], aucun autre n'est donné,
    /// pas même une ligne de journal ; le journal ne s'ouvre donc qu'à sa première ligne.
    fn lock(&mut self, name: &str) -> Lock;
    /// Rend le verrou d'instance : le dernier ordre de [`run`], à chaque sortie.
    fn unlock(&mut self);
    /// Un arrêt a-t-il été demandé (Ctrl+C) ? **Le gestionnaire de Ctrl+C ne fait que lever ce
    /// drapeau : il ne quitte jamais lui-même** (le cœur sait où s'arrêter et quoi défaire). Fermer
    /// la console, elle, tue le processus quoi que fasse le gestionnaire : c'est la reprise au
    /// lancement suivant qui couvre ce cas.
    fn stop_requested(&mut self) -> bool;
    /// Attendre (entre deux regards sur un programme en cours d'utilisation).
    fn wait(&mut self, how_long: Duration);
    /// Une ligne du journal de l'installeur (déjà écrite pour lui : rien à y ajouter ni retirer).
    fn log(&mut self, line: &str);

    /// `capri_platform::setup::usage`.
    fn usage(&mut self, program: &Path) -> Usage;

    /// Le manifeste : `capri_net::update::fetch(route, url, …)`.
    fn fetch(&mut self, url: &str, route: &Route) -> Result<Vec<u8>, Failure>;
    /// Un fichier : créé à `to` (son dossier existe, lui pas), puis
    /// `capri_net::update::download(&item.route, &item.url, {item.size, item.sha256}, …, to, …)`,
    /// avec `DownloadLimits::image()` pour une image (`item.piece.is_image()`), et le drapeau de
    /// l'arrêt (qui donne `Failure::Cancelled`). Refusé, le fichier est retiré.
    fn download(&mut self, item: &Item, to: &Path) -> Result<(), Failure>;

    /// Ce qu'il y a à `path`, sans suivre un lien ; l'empreinte d'un fichier ordinaire calculée
    /// (`digest`).
    fn examine(&mut self, path: &Path) -> Seen;
    /// Le contenu d'une marque : un fichier ordinaire d'au plus `capri_core::setup::MAX_MARK_BYTES`
    /// octets ; `None` sinon (absent, trop gros, illisible, un lien…).
    fn read_mark(&mut self, path: &Path) -> Option<Vec<u8>>;
    /// Les noms dans `folder` (ceux qui ne sont pas de l'UTF-8 peuvent être sautés) ; `None` s'il
    /// est illisible.
    fn list(&mut self, folder: &Path) -> Option<Vec<String>>;
    /// Crée le dossier `path` (son parent existe) ; échoue s'il y a déjà quelque chose.
    fn make_dir(&mut self, path: &Path) -> Result<(), Failed>;
    /// Crée le fichier `path` avec `bytes` ; échoue s'il y a déjà quelque chose.
    fn write(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Failed>;
    /// Copie le fichier ordinaire `from` en `to` (qui n'existe pas).
    fn copy(&mut self, from: &Path, to: &Path) -> Result<(), Failed>;
    /// Renomme `from` en `to`, dans le même dossier, d'un seul coup. **Ne remplace jamais rien** :
    /// si `to` existe (fichier, dossier, lien), échoue sans rien changer. Sous Windows,
    /// `MoveFileExW` **sans** `MOVEFILE_REPLACE_EXISTING` ; jamais `std::fs::rename`, qui remplace
    /// un fichier existant. Le cœur regarde aussi que la place est vide avant chaque renommage,
    /// mais entre ce regard et le renommage, seul ce contrat protège ce qui y serait apparu.
    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), Failed>;
    /// Retire le fichier `path`.
    fn remove_file(&mut self, path: &Path) -> Result<(), Failed>;
    /// Retire le dossier `folder` et tout ce qu'il contient, **sans jamais suivre un lien ni une
    /// jonction** (un lien est retiré, pas ce qu'il désigne), et **sa marque `mark` en dernier**
    /// (juste avant le dossier lui-même) : un dossier à moitié retiré la garde, et reste reconnu.
    /// `std::fs::remove_dir_all` ne garantit pas cet ordre.
    fn remove_folder(&mut self, folder: &Path, mark: &str) -> Result<(), Failed>;

    /// `capri_platform::setup::write_shortcut` (le dossier du menu créé s'il manque).
    fn write_shortcut(&mut self, shortcut: &Shortcut) -> Result<(), ShortcutError>;
    /// `capri_platform::setup::remove_shortcut` (rien là : réussi).
    fn remove_shortcut(&mut self, shortcut: &Shortcut) -> Result<(), ShortcutError>;
    /// Lance `program` avec `args` et attend sa fin, **bornée** ; réussi s'il a fini par le code 0.
    /// Pas fini dans sa borne : un échec (il peut tourner encore : le cœur regarde ensuite si les
    /// programmes sont libres avant d'y toucher).
    fn run_program(&mut self, program: &Path, args: &[&str]) -> Result<(), Failed>;
    /// Lance `program` sans console et sans l'attendre : `capri_platform::setup::start_detached`.
    fn launch(&mut self, program: &Path) -> Result<(), Failed>;
}

/// Ce que l'installeur reçoit au départ.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    pub installer: Installer,
    /// Sa liste d'images (`Catalog::bundled`).
    pub catalog: &'a Catalog,
    /// Où regarder : GitHub, ou un faux serveur de cette machine (version de débogage).
    pub source: Source,
    /// Le dossier des programmes de l'utilisateur (`capri_platform::setup::programs_dir`).
    pub programs: PathBuf,
    /// Le dossier du menu Démarrer (`capri_platform::setup::start_menu_dir`).
    pub start_menu: PathBuf,
    /// Le numéro de son processus.
    pub pid: u32,
    /// Le texte de `CREDITS.md`, qu'il porte.
    pub credits: &'a str,
}

/// L'installeur, du début à la fin : voir le haut du module. Rend ce qui a été conclu, déjà dit à
/// `front` (et écrit au journal, sauf si le verrou d'instance n'a pas été pris).
pub fn run(context: &Context<'_>, front: &mut dyn Front, world: &mut dyn World) -> Outcome {
    // avant de regarder quoi que ce soit
    let refused = match world.lock(INSTANCE_LOCK) {
        Lock::Held => None,
        Lock::Taken => Some(Refusal::Another),
        Lock::Failed => Some(Refusal::Lock),
    };
    if let Some(refusal) = refused {
        let outcome = Outcome::Refused(refusal);
        front.conclude(&outcome);
        return outcome;
    }
    let places = Places::new(&context.programs, &context.start_menu, context.pid);
    let mut setup = Setup {
        context,
        places,
        front,
        world,
        phase: Phase::Looking,
        asides: Vec::new(),
        tidied: Tidied::default(),
    };
    let outcome = match setup.go() {
        Ok(outcome) => outcome,
        Err(Halt::Stopped) => Outcome::Stopped { tidied: setup.tidied },
        Err(Halt::Refused(refusal)) => Outcome::Refused(refusal),
    };
    setup.world.log(&format!("conclusion : {}", outcome.for_log()));
    setup.world.unlock();
    setup.front.conclude(&outcome);
    outcome
}

/// Pourquoi le déroulé s'arrête avant la fin.
enum Halt {
    Stopped,
    Refused(Refusal),
}

/// Ce qui est installé.
enum Found {
    Missing,
    Ours { version: Version, bundle: u32 },
    Foreign,
}

struct Setup<'a, 'b> {
    context: &'a Context<'b>,
    places: Places,
    front: &'a mut dyn Front,
    world: &'a mut dyn World,
    phase: Phase,
    /// Les installations mises de côté trouvées au lancement, à nous, gardées : elles ne partent
    /// qu'avec une installation vérifiée, ou une désinstallation.
    asides: Vec<PathBuf>,
    /// Ce qui a été fait au lancement.
    tidied: Tidied,
}

impl Setup<'_, '_> {
    fn log(&mut self, line: &str) {
        self.world.log(line);
    }

    fn go(&mut self) -> Result<Outcome, Halt> {
        let installer = self.context.installer;
        self.log(&format!("installeur {} (bundle {}) : lancé", installer.version, installer.bundle));
        let programs = self.places.programs.clone();
        match self.world.examine(&programs) {
            // il n'est créé qu'au moment d'installer
            Seen::Folder | Seen::Absent => {}
            Seen::File { size: _, sha256: _ } | Seen::Link | Seen::Other | Seen::Unreadable => {
                return Err(Halt::Refused(Refusal::Programs));
            }
        }
        self.clear_leftovers();
        let found = self.survey();
        let question = match found {
            Found::Missing => {
                self.log("aucune installation");
                Question::fresh()
            }
            Found::Ours { version, bundle } => {
                self.log(&format!("installation trouvée : {version} (bundle {bundle})"));
                Question::installed(version)
            }
            Found::Foreign => return Err(Halt::Refused(Refusal::Foreign)),
        };
        self.stop_point()?;
        let choice = self.front.ask(&question).filter(|choice| question.choices.contains(choice));
        self.log(&format!("choix : {}", choice.map_or("aucun", Choice::for_log)));
        match choice {
            None | Some(Choice::Quit) => Ok(Outcome::Quit { tidied: self.tidied }),
            Some(Choice::Install | Choice::Update) => self.install(&found),
            Some(Choice::Uninstall) => self.uninstall(),
            // pas offerts ici (filtrés ci-dessus)
            Some(Choice::Launch | Choice::NotNow) => Ok(Outcome::Quit { tidied: self.tidied }),
        }
    }

    /// Un arrêt demandé, là où il est permis.
    fn stop_point(&mut self) -> Result<(), Halt> {
        match on_stop(self.phase) {
            Undo::NotNow => Ok(()),
            Undo::Nothing | Undo::RemoveStaging => {
                if self.world.stop_requested() {
                    self.log("arrêt demandé");
                    Err(Halt::Stopped)
                } else {
                    Ok(())
                }
            }
        }
    }

    /// Le dossier des programmes, créé s'il manque (au moment d'installer seulement).
    fn make_programs(&mut self) -> Result<(), Halt> {
        let programs = self.places.programs.clone();
        match self.world.examine(&programs) {
            Seen::Folder => Ok(()),
            Seen::Absent => {
                self.world.make_dir(&programs).map_err(|Failed| Halt::Refused(Refusal::Programs))?;
                self.log("dossier des programmes créé");
                Ok(())
            }
            Seen::File { size: _, sha256: _ } | Seen::Link | Seen::Other | Seen::Unreadable => {
                Err(Halt::Refused(Refusal::Programs))
            }
        }
    }

    /// Le dossier `path` porte-t-il la marque d'une installation, lue strictement ?
    fn install_mark(&mut self, path: &Path) -> Option<(Version, u32)> {
        if self.world.examine(path) != Seen::Folder {
            return None;
        }
        let bytes = self.world.read_mark(&path.join(INSTALL_MARK))?;
        let mark = layout::read_install_mark(&bytes)?;
        Some((Version::parse(&mark.version)?, mark.bundle))
    }

    /// Ce qui est installé.
    fn survey(&mut self) -> Found {
        let install = self.places.install.clone();
        match self.world.examine(&install) {
            Seen::Absent => Found::Missing,
            Seen::Folder => match self.install_mark(&install) {
                Some((version, bundle)) => Found::Ours { version, bundle },
                None => Found::Foreign,
            },
            Seen::File { size: _, sha256: _ } | Seen::Link | Seen::Other | Seen::Unreadable => Found::Foreign,
        }
    }

    /// Les restes d'une installation interrompue, à côté du dossier d'installation. Le verrou
    /// d'instance est tenu : aucun autre installeur ne s'en sert.
    /// - un dossier de préparation à nous sans doute possible (un vrai dossier, notre nom au
    ///   chiffre près, sa marque au texte exact) : abandonné, retiré ;
    /// - une installation mise de côté à nous (sa marque) : **jamais retirée ici**. Place vide, et
    ///   la seule : remise en place (une reprise). Sinon, avec notre installation en place ou
    ///   plusieurs mises de côté : gardée, on le dit ; elle ne partira qu'avec une installation
    ///   vérifiée ou une désinstallation. Avec un dossier `Capri` étranger : laissée ;
    /// - tout le reste : laissé, et on le dit.
    fn clear_leftovers(&mut self) {
        let programs = self.places.programs.clone();
        if self.world.examine(&programs) != Seen::Folder {
            return;
        }
        let Some(mut names) = self.world.list(&programs) else {
            self.log("restes : dossier des programmes illisible, pas regardé");
            return;
        };
        names.sort();
        let found: Vec<Leftover> = names.iter().filter_map(|name| layout::leftover(name)).collect();
        if found.is_empty() {
            return;
        }
        let mut left = 0usize;
        let mut asides: Vec<PathBuf> = Vec::new();
        for leftover in found {
            let path = programs.join(leftover.name());
            let ours = match leftover {
                Leftover::Staging(_, _) => {
                    self.world.examine(&path) == Seen::Folder
                        && self
                            .world
                            .read_mark(&path.join(STAGING_MARK))
                            .is_some_and(|bytes| layout::is_staging_mark(&bytes))
                }
                Leftover::Previous(_, _) => self.install_mark(&path).is_some(),
            };
            match (leftover, ours) {
                (Leftover::Staging(_, _) | Leftover::Previous(_, _), false) => left += 1,
                (Leftover::Staging(_, _), true) => {
                    if self.world.remove_folder(&path, STAGING_MARK).is_ok() {
                        self.log("restes : dossier de préparation abandonné retiré");
                        self.tidied.removed += 1;
                    } else {
                        self.log("restes : dossier de préparation abandonné pas retiré");
                        left += 1;
                    }
                }
                (Leftover::Previous(_, _), true) => asides.push(path),
            }
        }
        if !asides.is_empty() {
            match self.survey() {
                Found::Missing if asides.len() == 1 => {
                    let install = self.places.install.clone();
                    if self.world.rename(&asides[0], &install).is_ok() {
                        self.log("restes : installation mise de côté remise en place");
                        self.front.note(say::RESTORED_ASIDE);
                        self.tidied.restored = true;
                    } else {
                        self.log("restes : installation mise de côté pas remise en place");
                        self.front.note(say::RESTORE_FAILED);
                        self.asides = asides;
                    }
                }
                Found::Missing | Found::Ours { version: _, bundle: _ } => {
                    self.log(&format!(
                        "restes : {} installation(s) mise(s) de côté, gardée(s)",
                        asides.len()
                    ));
                    self.front.note(&say::kept_aside(asides.len()));
                    self.asides = asides;
                }
                Found::Foreign => {
                    self.log(&format!(
                        "restes : {} installation(s) mise(s) de côté laissée(s), la place n'étant pas la nôtre",
                        asides.len()
                    ));
                    left += asides.len();
                }
            }
        }
        if left > 0 {
            self.log(&format!("restes : {left} laissé(s), pas à nous sans doute possible"));
            self.front.note(&say::left_alone(left));
        }
    }

    /// Retire les installations mises de côté trouvées au lancement (après une installation
    /// vérifiée, ou avec une désinstallation). Rend si toutes l'ont été.
    fn remove_asides(&mut self) -> bool {
        let mut all = true;
        for aside in std::mem::take(&mut self.asides) {
            // toujours à nous : relue avant d'y toucher
            if self.install_mark(&aside).is_some() && self.world.remove_folder(&aside, INSTALL_MARK).is_ok() {
                self.log("installation mise de côté retirée");
            } else {
                self.log("installation mise de côté pas retirée");
                all = false;
            }
        }
        all
    }

    /// Capri ne tourne pas : ses deux programmes, regardés jusqu'à [`BUSY_TRIES`] fois.
    fn wait_until_free(&mut self) -> Result<(), Halt> {
        let programs = [self.places.program(), self.places.hook_program()];
        for attempt in 1..=BUSY_TRIES {
            let mut busy = false;
            for program in &programs {
                match self.world.usage(program) {
                    Usage::Free | Usage::Absent | Usage::NotAFile => {}
                    Usage::InUse => busy = true,
                    Usage::Failed(code) => return Err(Halt::Refused(Refusal::Unsure(code))),
                }
            }
            if !busy {
                return Ok(());
            }
            self.log(&format!("Capri en cours d'utilisation (regard {attempt} sur {BUSY_TRIES})"));
            if attempt == BUSY_TRIES {
                break;
            }
            if attempt == 1 {
                self.front.step(say::WAITING);
            }
            self.world.wait(BUSY_WAIT);
            self.stop_point()?;
        }
        Err(Halt::Refused(Refusal::Running))
    }

    fn install(&mut self, found: &Found) -> Result<Outcome, Halt> {
        let installed = match *found {
            Found::Ours { version, bundle: _ } => Some(version),
            Found::Missing | Found::Foreign => None,
        };
        let existing = installed.is_some();
        if existing {
            self.wait_until_free()?;
        }
        self.stop_point()?;
        // le manifeste
        self.front.step(say::LOOKING);
        let source = self.context.source.clone();
        let (url, route) = (source.url(), source.route());
        let bytes = self.world.fetch(&url, &route).map_err(|failure| match failure {
            Failure::Cancelled => Halt::Stopped,
            failure => Halt::Refused(Refusal::Manifest(failure)),
        })?;
        let manifest = Manifest::parse(&bytes)
            .map_err(|why| Halt::Refused(Refusal::Manifest(Failure::Manifest(why))))?;
        let latest = manifest.version();
        self.log(&format!("manifeste : version {latest} (depuis {})", host(&url, &route)));
        // jamais de retour en arrière
        if let Some(installed) = installed
            && latest < installed
        {
            return Err(Halt::Refused(Refusal::Older { installed, latest }));
        }
        let wanted = wanted(&manifest, &self.context.installer, self.context.catalog, &source)
            .map_err(Halt::Refused)?;
        self.stop_point()?;
        // ce qui est déjà en place
        let seen: Vec<Seen> = if existing {
            self.front.step(say::CHECKING);
            let install = self.places.install.clone();
            wanted.items.iter().map(|item| self.world.examine(&item.at.under(&install))).collect()
        } else {
            Vec::new()
        };
        let plan = wanted.plan(&seen);
        self.log(&format!(
            "plan : {} fichier(s) à télécharger ({} octets), {} repris",
            plan.to_fetch().count(),
            plan.bytes_to_fetch(),
            plan.to_keep().count()
        ));
        if existing && plan.is_intact() {
            let install = self.places.install.clone();
            if self.verify(&plan, &install) {
                self.log("installation déjà intacte, vérifiée : rien à refaire");
                self.phase = Phase::Finishing;
                self.after_verified();
                return Ok(self.finish(plan.version, How::Intact));
            }
        }
        self.stop_point()?;
        self.choose_names(existing)?;
        if let Err(halt) = self.build(&plan, existing) {
            if self.phase == Phase::Building {
                self.remove_staging();
            }
            return Err(halt);
        }
        self.swap(&plan, existing)?;
        self.after_verified();
        Ok(self.finish(plan.version, if existing { How::Updated } else { How::Fresh }))
    }

    /// Les noms du dossier de préparation et de l'installation mise de côté : les premiers libres
    /// (`capri_core::setup::staging_name_at`, `previous_name_at`), décidés avant de rien
    /// télécharger. Windows réutilise les numéros de processus : un reste gardé (une installation
    /// mise de côté, un dossier qui n'est pas à nous) peut porter le nom que ce processus aurait
    /// pris, et ne doit pas bloquer chaque relance.
    fn choose_names(&mut self, existing: bool) -> Result<(), Halt> {
        let (programs, pid) = (self.places.programs.clone(), self.context.pid);
        let staging = (0..layout::NAME_ATTEMPTS)
            .map(|attempt| programs.join(layout::staging_name_at(pid, attempt)))
            .find(|path| self.world.examine(path) == Seen::Absent)
            .ok_or(Halt::Refused(Refusal::Disk))?;
        self.places.staging = staging;
        if existing {
            let previous = (0..layout::NAME_ATTEMPTS)
                .map(|attempt| programs.join(layout::previous_name_at(pid, attempt)))
                .find(|path| self.world.examine(path) == Seen::Absent)
                .ok_or(Halt::Refused(Refusal::Disk))?;
            self.places.previous = previous;
        }
        Ok(())
    }

    /// L'installation en place vient d'être vérifiée fichier par fichier contre le plan : les
    /// installations mises de côté trouvées au lancement peuvent partir.
    fn after_verified(&mut self) {
        if !self.asides.is_empty() && !self.remove_asides() {
            self.front.note(say::ASIDES_NOT_REMOVED);
        }
    }

    /// Tout, dans le dossier de préparation : créé, téléchargé, repris, écrit, vérifié ; puis
    /// Capri ne tourne toujours pas. Au moindre refus ou arrêt, l'appelant retire le dossier de
    /// préparation (s'il a été créé : la phase est alors `Building`).
    fn build(&mut self, plan: &Plan, existing: bool) -> Result<(), Halt> {
        self.make_programs()?;
        let (staging, install) = (self.places.staging.clone(), self.places.install.clone());
        self.world.make_dir(&staging).map_err(|Failed| Halt::Refused(Refusal::Disk))?;
        // créé par nous : désormais, un arrêt ou un refus le retire
        self.phase = Phase::Building;
        self.log("dossier de préparation créé");
        let disk = |Failed| Halt::Refused(Refusal::Disk);
        self.world.write(&staging.join(STAGING_MARK), STAGING_MARK_TEXT.as_bytes()).map_err(disk)?;
        for folder in plan.folders() {
            self.world.make_dir(&folder.under(&staging)).map_err(disk)?;
        }
        // téléchargés
        let total = plan.bytes_to_fetch();
        if total > 0 {
            self.front.step(&say::downloading(plan.version));
            self.front.progress(0, total);
        }
        let mut done = 0u64;
        for item in plan.to_fetch() {
            self.stop_point()?;
            match self.world.download(item, &item.at.under(&staging)) {
                Ok(()) => {}
                Err(Failure::Cancelled) => {
                    self.log("arrêt demandé pendant un téléchargement");
                    return Err(Halt::Stopped);
                }
                Err(failure) => {
                    let refusal = Refusal::Download { piece: item.piece.clone(), host: item.host(), failure };
                    return Err(Halt::Refused(refusal));
                }
            }
            done += item.size;
            self.front.progress(done, total);
        }
        if total > 0 {
            self.log(&format!("téléchargés : {} fichier(s), {total} octets", plan.to_fetch().count()));
        }
        // repris
        let kept = plan.to_keep().count();
        if kept > 0 {
            self.front.step(&say::keeping(kept));
            for item in plan.to_keep() {
                self.stop_point()?;
                self.world.copy(&item.at.under(&install), &item.at.under(&staging)).map_err(disk)?;
            }
            self.log(&format!("repris : {kept} fichier(s)"));
        }
        // écrits
        for (at, bytes) in plan.written(self.context.credits) {
            self.world.write(&at.under(&staging), &bytes).map_err(disk)?;
        }
        // vérifiés
        self.front.step(say::VERIFYING);
        if !self.verify(plan, &staging) {
            return Err(Halt::Refused(Refusal::Damaged));
        }
        self.stop_point()?;
        // juste avant les renommages
        if existing {
            self.wait_until_free()?;
        }
        Ok(())
    }

    /// L'installation sous `root` contient-elle tout ce que dit le plan ?
    fn verify(&mut self, plan: &Plan, root: &Path) -> bool {
        for (at, size, sha256) in plan.expected(self.context.credits) {
            let seen = self.world.examine(&at.under(root));
            let good = matches!(&seen, Seen::File { size: found, sha256: hash } if *found == size && *hash == sha256);
            if !good {
                self.log(&format!("vérification : {} ne correspond pas", at.for_log()));
                return false;
            }
        }
        true
    }

    /// Retire le dossier de préparation ; s'il ne l'est pas, il le sera au prochain lancement.
    fn remove_staging(&mut self) {
        let staging = self.places.staging.clone();
        if self.world.remove_folder(&staging, STAGING_MARK).is_ok() {
            self.log("dossier de préparation retiré");
        } else {
            self.log("dossier de préparation pas retiré : il le sera au prochain lancement");
        }
    }

    /// Met le dossier de préparation à la place de l'installation : l'ancienne mise de côté, la
    /// nouvelle à sa place, vérifiée, l'ancienne retirée. Au moindre échec, l'ancienne est remise
    /// en place ; si elle ne peut pas l'être, rien n'est mis par-dessus. Avant chaque renommage, la
    /// place doit être vide (le contrat de [`World::rename`] tient pour l'instant d'après). Aucun
    /// arrêt n'est écouté ici.
    fn swap(&mut self, plan: &Plan, existing: bool) -> Result<(), Halt> {
        self.front.step(&say::putting_in_place(plan.version));
        let (install, staging, previous) =
            (self.places.install.clone(), self.places.staging.clone(), self.places.previous.clone());
        let refuse = |left| Err(Halt::Refused(Refusal::Swap(left)));
        if existing {
            // toujours la nôtre, et rien à la place où la mettre de côté
            if self.install_mark(&install).is_none() {
                self.log("mise en place : l'installation en place ne porte plus notre marque");
                self.remove_staging();
                return Err(Halt::Refused(Refusal::Foreign));
            }
            if self.world.examine(&previous) != Seen::Absent {
                self.log("mise en place : la place où mettre l'installation de côté est prise");
                self.remove_staging();
                return refuse(Left::Unchanged);
            }
            self.phase = Phase::Swapping;
            if self.world.rename(&install, &previous).is_err() {
                self.log("mise en place : l'installation n'a pas pu être mise de côté");
                self.remove_staging();
                return refuse(Left::Unchanged);
            }
            self.log("mise en place : installation précédente mise de côté");
            if self.world.examine(&install) != Seen::Absent {
                // reprise entre-temps : rien par-dessus ; le dossier de préparation reste (à nous :
                // retiré au prochain lancement)
                self.log("mise en place : la place a été reprise pendant le remplacement");
                return refuse(Left::Blocked);
            }
            if self.world.rename(&staging, &install).is_err() {
                self.log("mise en place : la nouvelle n'a pas pu prendre sa place");
                return refuse(self.restore());
            }
            if !self.verify(plan, &install) {
                self.log("mise en place : la nouvelle ne se vérifie pas à sa place");
                if self.world.examine(&staging) != Seen::Absent
                    || self.world.rename(&install, &staging).is_err()
                {
                    self.log("mise en place : la nouvelle n'a pas pu être retirée de sa place");
                    return refuse(Left::Unverified);
                }
                return refuse(self.restore());
            }
            self.log("mise en place : nouvelle installation à sa place, vérifiée");
            if self.install_mark(&previous).is_some()
                && self.world.remove_folder(&previous, INSTALL_MARK).is_ok()
            {
                self.log("mise en place : installation précédente retirée");
            } else {
                self.log("mise en place : installation précédente pas retirée");
                self.front.note(say::OLD_NOT_REMOVED);
            }
        } else {
            if self.world.examine(&install) != Seen::Absent {
                self.log("mise en place : la place a été prise pendant la préparation");
                self.remove_staging();
                return Err(Halt::Refused(Refusal::Foreign));
            }
            self.phase = Phase::Swapping;
            if self.world.rename(&staging, &install).is_err() {
                self.log("mise en place : la nouvelle n'a pas pu prendre sa place");
                self.remove_staging();
                return refuse(Left::Unchanged);
            }
            if !self.verify(plan, &install) {
                self.log("mise en place : la nouvelle ne se vérifie pas à sa place");
                if self.world.examine(&staging) != Seen::Absent
                    || self.world.rename(&install, &staging).is_err()
                {
                    self.log("mise en place : la nouvelle n'a pas pu être retirée de sa place");
                    return refuse(Left::Unverified);
                }
                self.remove_staging();
                return refuse(Left::Unchanged);
            }
            self.log("mise en place : nouvelle installation à sa place, vérifiée");
        }
        // la marque du dossier de préparation n'a plus rien à faire là
        if self.world.remove_file(&install.join(STAGING_MARK)).is_err() {
            self.log("mise en place : marque du dossier de préparation pas retirée (sans conséquence)");
        }
        Ok(())
    }

    /// Remet l'installation précédente à sa place (vide), puis retire le dossier de préparation
    /// (où est la nouvelle). Sa place prise : elle reste de côté, rien par-dessus ; le renommage
    /// refusé : elle reste de côté, sa place vide.
    fn restore(&mut self) -> Left {
        let (install, previous) = (self.places.install.clone(), self.places.previous.clone());
        if self.world.examine(&install) != Seen::Absent {
            self.log("mise en place : installation précédente pas remise, sa place est prise");
            return Left::Blocked;
        }
        if self.world.rename(&previous, &install).is_err() {
            self.log("mise en place : installation précédente pas remise en place");
            return Left::Aside;
        }
        self.log("mise en place : installation précédente remise en place");
        self.remove_staging();
        Left::Restored
    }

    /// Après l'installation : le raccourci, le hook qui suit (s'il y avait une installation), et
    /// la question de la lancer. Rien de tout cela n'annule l'installation.
    fn finish(&mut self, version: Version, how: How) -> Outcome {
        self.phase = Phase::Finishing;
        self.front.step(say::SHORTCUT);
        let link = self.places.shortcut();
        let shortcut = match self.world.write_shortcut(&link) {
            Ok(()) => {
                self.log("raccourci : en place");
                true
            }
            Err(ShortcutError::Foreign) => {
                self.log("raccourci : un autre est déjà là, laissé");
                self.front.note(say::SHORTCUT_FOREIGN);
                false
            }
            Err(ShortcutError::Failed) => {
                self.log("raccourci : pas écrit");
                self.front.note(say::SHORTCUT_FAILED);
                false
            }
        };
        let program = self.places.program();
        match how {
            How::Fresh => {}
            How::Updated | How::Intact => {
                self.front.step(say::HOOK_FOLLOW);
                if self.world.run_program(&program, &HOOK_FOLLOW).is_ok() {
                    self.log("hook de Claude Code : suivi s'il était branché");
                } else {
                    self.log("hook de Claude Code : échec");
                    self.front.note(say::HOOK_FOLLOW_FAILED);
                }
            }
        }
        let question = Question::launch();
        let choice = self.front.ask(&question).filter(|choice| question.choices.contains(choice));
        let launched = match choice {
            Some(Choice::Launch) => {
                if self.world.launch(&program).is_ok() {
                    self.log("Capri lancée");
                    true
                } else {
                    self.log("Capri pas lancée : échec");
                    self.front.note(if shortcut {
                        say::LAUNCH_FAILED
                    } else {
                        say::LAUNCH_FAILED_NO_SHORTCUT
                    });
                    false
                }
            }
            None
            | Some(Choice::NotNow | Choice::Install | Choice::Update | Choice::Uninstall | Choice::Quit) => {
                self.log("Capri pas lancée : pas demandé");
                false
            }
        };
        Outcome::Installed { version, how, shortcut, launched }
    }

    /// Désinstaller : aucun réseau. Le hook débranché, le raccourci s'il est le nôtre ; Capri ne
    /// tourne toujours pas (le programme du hook a pu ne pas finir dans sa borne) ; le dossier
    /// s'il porte notre marque, et les installations mises de côté avec lui ; ni les réglages, ni
    /// le journal, ni les clés.
    fn uninstall(&mut self) -> Result<Outcome, Halt> {
        self.wait_until_free()?;
        self.stop_point()?;
        let install = self.places.install.clone();
        if self.install_mark(&install).is_none() {
            return Err(Halt::Refused(Refusal::Foreign));
        }
        // faite en un instant : on va au bout
        self.phase = Phase::Removing;
        self.front.step(say::UNPLUG);
        let program = self.places.program();
        let unplugged = self.world.run_program(&program, &HOOK_UNINSTALL).is_ok();
        if unplugged {
            self.log("hook de Claude Code : débranché s'il l'était");
        } else {
            self.log("hook de Claude Code : échec du débranchement");
            self.front.note(say::UNPLUG_FAILED);
        }
        self.front.step(say::SHORTCUT_REMOVE);
        match self.world.remove_shortcut(&self.places.shortcut()) {
            Ok(()) => self.log("raccourci : retiré (ou absent)"),
            Err(ShortcutError::Foreign) => {
                self.log("raccourci : pas le nôtre, laissé");
                self.front.note(say::SHORTCUT_REMOVE_FOREIGN);
            }
            Err(ShortcutError::Failed) => {
                self.log("raccourci : pas retiré");
                self.front.note(say::SHORTCUT_REMOVE_FAILED);
            }
        }
        self.front.step(say::REMOVING);
        if self.wait_until_free().is_err() {
            return Err(Halt::Refused(Refusal::Remove { running: true, unplugged }));
        }
        if self.install_mark(&install).is_none() {
            return Err(Halt::Refused(Refusal::Foreign));
        }
        if self.world.remove_folder(&install, INSTALL_MARK).is_err() {
            return Err(Halt::Refused(Refusal::Remove { running: false, unplugged }));
        }
        self.log("dossier d'installation retiré");
        let asides = !self.asides.is_empty();
        if asides && !self.remove_asides() {
            self.front.note(say::ASIDES_NOT_REMOVED);
        }
        Ok(Outcome::Uninstalled { asides })
    }
}

/// L'hôte d'une adresse, pour le journal (jamais l'adresse).
fn host(url: &str, route: &Route) -> String {
    route.check(url).map_or_else(|_| "un hôte refusé".to_owned(), |address| address.host().to_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};

    use super::super::{asset_url, image_url, manifest::Name, manifest_url};
    use super::*;

    // ——— les fausses données ———

    const VERSION: Version = Version::new(0, 4, 0);
    const BUNDLE: u32 = 3;
    const INSTALLER: Installer = Installer { version: VERSION, bundle: BUNDLE };
    const CREDITS_TEXT: &str = "# Crédits\n\nDes mentions.\n";
    const PROGRAM_BYTES: &[u8] = b"capri.exe de la 0.4.0";
    const HOOK_BYTES: &[u8] = b"capri-hook.exe de la 0.4.0";
    /// Un nom qui ne doit jamais paraître au journal : celui de l'utilisateur, dans ses chemins.
    const SECRET: &str = "Utilisateur-Secret";

    fn hex(bytes: &[u8]) -> String {
        digest::hex(&digest::sha256(bytes))
    }

    /// Les octets d'une fausse image.
    fn image_bytes(name: &str) -> Vec<u8> {
        format!("image {name}").into_bytes()
    }

    /// Une petite liste : trois images que l'app lit, dans deux dossiers, et une qu'elle ne lit pas.
    fn catalog() -> Catalog {
        let revision = "0123456789abcdef0123456789abcdef01234567";
        let line = |role: &str, name: &str| {
            let bytes = image_bytes(name);
            format!("{} {} {role} {name}", hex(&bytes), bytes.len())
        };
        let text = [
            format!("source un/depot {revision} assets/perch capri/perch"),
            line("app", "perch.png"),
            line("app", "perch_blink.png"),
            line("extra", "pas-lue.png"),
            format!("source un/depot {revision} assets capri"),
            line("app", "capri-cutout.png"),
        ]
        .join("\n");
        Catalog::parse(&text).expect("la petite liste")
    }

    fn manifest_text(version: &str, bundle: u32, files: &str) -> String {
        format!(
            r#"{{"format": 1, "version": "{version}", "bundle": {bundle}, "targets": {{
              "macos-arm64": {{"files": [{{"name": "capri", "asset": "capri-macos-arm64", "size": 5, "sha256": "{}"}}]}},
              "windows-x86_64": {{"files": [{files}]}}
            }}}}"#,
            hex(b"autre")
        )
    }

    fn windows_files(program: &[u8], hook: &[u8]) -> String {
        format!(
            r#"{{"name": "capri.exe", "asset": "capri-windows-x86_64.exe", "size": {}, "sha256": "{}"}},
               {{"name": "capri-hook.exe", "asset": "capri-hook-windows-x86_64.exe", "size": {}, "sha256": "{}"}}"#,
            program.len(),
            hex(program),
            hook.len(),
            hex(hook)
        )
    }

    fn manifest() -> String {
        manifest_text("0.4.0", BUNDLE, &windows_files(PROGRAM_BYTES, HOOK_BYTES))
    }

    fn parsed(text: &str) -> Manifest {
        Manifest::parse(text.as_bytes()).expect("lisible")
    }

    fn root() -> PathBuf {
        PathBuf::from(SECRET).join("AppData").join("Local")
    }

    fn programs() -> PathBuf {
        root().join("Programs")
    }

    fn places() -> Places {
        Places::new(&programs(), &PathBuf::from(SECRET).join("Menu"), PID)
    }

    const PID: u32 = 4242;

    // ——— le faux monde ———

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Node {
        Dir,
        File(Vec<u8>),
        Link,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Menu {
        Absent,
        Ours,
        Foreign,
    }

    struct Fake {
        nodes: BTreeMap<PathBuf, Node>,
        net: HashMap<String, Result<Vec<u8>, Failure>>,
        /// Combien de regards trouvent `capri.exe` en cours d'utilisation, à partir du regard
        /// `busy_from` (compté à partir de 1).
        busy: u32,
        busy_from: u32,
        usage_failed: Option<u32>,
        usage_seen: u32,
        /// Le n-ième appel de `stop_requested` (à partir de 1) et les suivants répondent oui.
        stop_at: Option<usize>,
        stop_calls: usize,
        /// Les renommages qui échouent (le n-ième, à partir de 1).
        failing_renames: Vec<usize>,
        renames: usize,
        /// Abîme `capri.exe` quand le dossier de préparation prend la place de l'installation.
        corrupt_on_arrival: bool,
        fail_make_dir: Option<usize>,
        make_dirs: usize,
        fail_copy: bool,
        fail_remove: bool,
        menu: Menu,
        menu_fails: bool,
        hook_fails: bool,
        launch_fails: bool,
        /// Ce que rend le verrou d'instance, et combien de fois il a été rendu.
        lock: Lock,
        unlocks: u32,
        /// `rename` remplace ce qui est à la place (comme `std::fs::rename` sous Windows pour un
        /// fichier) : le contrat de `World::rename` n'est plus tenu, seuls les garde-fous du cœur
        /// restent.
        rename_replaces: bool,
        /// Après le n-ième ordre dont le nom commence ainsi : mettre ce nœud à ce chemin (ou retirer
        /// ce qu'il y a, avec `None`). De quoi changer le monde pendant que le cœur travaille.
        tamper: Vec<(String, usize, PathBuf, Option<Node>)>,
        pending: Vec<(PathBuf, Option<Node>)>,
        /// Ce téléchargement « réussit » avec un mauvais contenu (de la bonne taille).
        lying_download: Option<String>,
        /// Les copies s'arrêtent avant la fin.
        truncate_copy: bool,
        /// Le numéro du processus de l'installeur (une relance en a un autre, comme en vrai).
        pid: u32,
        /// Ce qui a été fait, dans l'ordre.
        calls: Vec<String>,
        logs: Vec<String>,
        waits: Vec<Duration>,
        fetched: Vec<String>,
        downloaded: Vec<String>,
        programs_run: Vec<Vec<String>>,
        launched: u32,
    }

    impl Fake {
        fn new() -> Self {
            let mut nodes = BTreeMap::new();
            let mut path = PathBuf::new();
            for part in root().iter() {
                path.push(part);
                nodes.insert(path.clone(), Node::Dir);
            }
            nodes.insert(programs(), Node::Dir);
            let mut net = HashMap::new();
            net.insert(manifest_url(), Ok(manifest().into_bytes()));
            let names = |asset: &str| Name::parse(asset).expect("nom");
            net.insert(asset_url(VERSION, &names("capri-windows-x86_64.exe")), Ok(PROGRAM_BYTES.to_vec()));
            net.insert(asset_url(VERSION, &names("capri-hook-windows-x86_64.exe")), Ok(HOOK_BYTES.to_vec()));
            let catalog = catalog();
            for image in catalog.images() {
                net.insert(image_url(&image), Ok(image_bytes(image.name())));
            }
            Self {
                nodes,
                net,
                busy: 0,
                busy_from: 1,
                usage_failed: None,
                usage_seen: 0,
                stop_at: None,
                stop_calls: 0,
                failing_renames: Vec::new(),
                renames: 0,
                corrupt_on_arrival: false,
                fail_make_dir: None,
                make_dirs: 0,
                fail_copy: false,
                fail_remove: false,
                menu: Menu::Absent,
                menu_fails: false,
                hook_fails: false,
                launch_fails: false,
                lock: Lock::Held,
                unlocks: 0,
                rename_replaces: false,
                tamper: Vec::new(),
                pending: Vec::new(),
                lying_download: None,
                truncate_copy: false,
                pid: PID,
                calls: Vec::new(),
                logs: Vec::new(),
                waits: Vec::new(),
                fetched: Vec::new(),
                downloaded: Vec::new(),
                programs_run: Vec::new(),
                launched: 0,
            }
        }

        /// Une installation de la version `version`, complète, à sa place.
        fn installed(version: &str, program: &[u8], hook: &[u8]) -> Self {
            let mut fake = Self::new();
            let install = places().install;
            fake.dir(&install);
            fake.file(&install.join(PROGRAM), program);
            fake.file(&install.join(HOOK_PROGRAM), hook);
            fake.file(&install.join(CREDITS), CREDITS_TEXT.as_bytes());
            fake.file(&install.join(INSTALL_MARK), layout::install_mark(version, BUNDLE).as_bytes());
            let catalog = catalog();
            for image in catalog.app_images() {
                let at = RelPath::new(layout::image_path(&image.local_path())).under(&install);
                let mut folder = at.clone();
                folder.pop();
                fake.dirs(&folder);
                fake.file(&at, &image_bytes(image.name()));
            }
            fake
        }

        fn dir(&mut self, path: &Path) {
            self.nodes.insert(path.to_path_buf(), Node::Dir);
        }

        fn dirs(&mut self, path: &Path) {
            let mut built = PathBuf::new();
            for part in path.iter() {
                built.push(part);
                self.nodes.entry(built.clone()).or_insert(Node::Dir);
            }
        }

        fn file(&mut self, path: &Path, bytes: &[u8]) {
            self.nodes.insert(path.to_path_buf(), Node::File(bytes.to_vec()));
        }

        fn has_parent_dir(&self, path: &Path) -> bool {
            path.parent().is_some_and(|parent| self.nodes.get(parent) == Some(&Node::Dir))
        }

        /// Tout ce qu'il y a sous `folder` (lui compris).
        fn under(&self, folder: &Path) -> Vec<PathBuf> {
            self.nodes.keys().filter(|path| path.starts_with(folder)).cloned().collect()
        }

        /// Ce qu'il y a dans `folder`, en chemins relatifs à lui (lui exclu).
        fn tree(&self, folder: &Path) -> BTreeMap<String, Node> {
            self.nodes
                .iter()
                .filter(|(path, _)| path.starts_with(folder) && path.as_path() != folder)
                .map(|(path, node)| {
                    let relative = path.strip_prefix(folder).expect("dessous");
                    let parts: Vec<String> =
                        relative.iter().map(|part| part.to_string_lossy().into_owned()).collect();
                    (parts.join("/"), node.clone())
                })
                .collect()
        }

        /// Note un ordre ; une altération qu'il déclenche s'appliquera une fois l'ordre exécuté,
        /// au début de l'ordre (ou du regard) suivant.
        fn record(&mut self, call: String) {
            self.settle();
            self.calls.push(call);
            let mut triggered = Vec::new();
            for (prefix, nth, path, node) in &self.tamper {
                let count = self.calls.iter().filter(|call| call.starts_with(prefix.as_str())).count();
                if count == *nth && self.calls.last().is_some_and(|last| last.starts_with(prefix.as_str())) {
                    triggered.push((path.clone(), node.clone()));
                }
            }
            self.pending.extend(triggered);
        }

        /// Applique les altérations déclenchées par l'ordre précédent.
        fn settle(&mut self) {
            for (path, node) in std::mem::take(&mut self.pending) {
                for under in self.under(&path) {
                    self.nodes.remove(&under);
                }
                if let Some(node) = node {
                    self.nodes.insert(path, node);
                }
            }
        }

        /// Les noms directement dans le dossier des programmes.
        fn beside(&self) -> Vec<String> {
            self.tree(&programs()).into_keys().filter(|name| !name.contains('/')).collect()
        }
    }

    impl World for Fake {
        fn lock(&mut self, name: &str) -> Lock {
            assert_eq!(name, INSTANCE_LOCK);
            self.record("verrou".to_owned());
            self.lock
        }

        fn unlock(&mut self) {
            self.record("déverrou".to_owned());
            self.unlocks += 1;
        }

        fn stop_requested(&mut self) -> bool {
            self.stop_calls += 1;
            self.record("arrêt ?".to_owned());
            self.stop_at.is_some_and(|at| self.stop_calls >= at)
        }

        fn wait(&mut self, how_long: Duration) {
            self.record("attente".to_owned());
            self.waits.push(how_long);
        }

        fn log(&mut self, line: &str) {
            self.logs.push(line.to_owned());
        }

        fn usage(&mut self, program: &Path) -> Usage {
            self.record("usage".to_owned());
            if let Some(code) = self.usage_failed {
                return Usage::Failed(code);
            }
            match self.nodes.get(program) {
                None => Usage::Absent,
                Some(Node::Dir | Node::Link) => Usage::NotAFile,
                Some(Node::File(_)) => {
                    if program.file_name().is_some_and(|name| name == PROGRAM) {
                        self.usage_seen += 1;
                        let seen = self.usage_seen;
                        if seen >= self.busy_from && seen < self.busy_from + self.busy {
                            return Usage::InUse;
                        }
                    }
                    Usage::Free
                }
            }
        }

        fn fetch(&mut self, url: &str, route: &Route) -> Result<Vec<u8>, Failure> {
            self.record("manifeste".to_owned());
            assert!(route.check(url).is_ok(), "une adresse permise par sa règle");
            self.fetched.push(url.to_owned());
            self.net.get(url).cloned().unwrap_or(Err(Failure::Status(404)))
        }

        fn download(&mut self, item: &Item, to: &Path) -> Result<(), Failure> {
            self.record(format!("télécharge {}", item.piece.for_log()));
            assert!(item.route.check(&item.url).is_ok(), "une adresse permise par sa règle");
            assert!(self.has_parent_dir(to) && !self.nodes.contains_key(to));
            self.downloaded.push(item.url.clone());
            let bytes = self.net.get(&item.url).cloned().unwrap_or(Err(Failure::Status(404)))?;
            if self.stop_at.is_some_and(|at| self.stop_calls + 1 >= at) {
                return Err(Failure::Cancelled);
            }
            if bytes.len() as u64 != item.size {
                return Err(Failure::WrongSize);
            }
            if hex(&bytes) != item.sha256.as_str() {
                return Err(Failure::WrongDigest);
            }
            if self.lying_download.as_deref() == Some(item.piece.for_log()) {
                // « réussi », avec un autre contenu de la même taille
                let mut wrong = bytes.clone();
                wrong[0] ^= 1;
                self.file(to, &wrong);
                return Ok(());
            }
            self.file(to, &bytes);
            Ok(())
        }

        fn examine(&mut self, path: &Path) -> Seen {
            self.settle();
            match self.nodes.get(path) {
                None => Seen::Absent,
                Some(Node::Dir) => Seen::Folder,
                Some(Node::Link) => Seen::Link,
                Some(Node::File(bytes)) => Seen::File { size: bytes.len() as u64, sha256: hex(bytes) },
            }
        }

        fn read_mark(&mut self, path: &Path) -> Option<Vec<u8>> {
            self.settle();
            match self.nodes.get(path) {
                Some(Node::File(bytes)) if bytes.len() <= layout::MAX_MARK_BYTES => Some(bytes.clone()),
                Some(Node::File(_) | Node::Dir | Node::Link) | None => None,
            }
        }

        fn list(&mut self, folder: &Path) -> Option<Vec<String>> {
            self.settle();
            (self.nodes.get(folder) == Some(&Node::Dir))
                .then(|| self.tree(folder).into_keys().filter(|name| !name.contains('/')).collect())
        }

        fn make_dir(&mut self, path: &Path) -> Result<(), Failed> {
            self.make_dirs += 1;
            self.record("dossier".to_owned());
            if self.fail_make_dir == Some(self.make_dirs) {
                return Err(Failed);
            }
            if self.nodes.contains_key(path) || !self.has_parent_dir(path) {
                return Err(Failed);
            }
            self.dir(path);
            Ok(())
        }

        fn write(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Failed> {
            self.record("écrit".to_owned());
            if self.nodes.contains_key(path) || !self.has_parent_dir(path) {
                return Err(Failed);
            }
            self.file(path, bytes);
            Ok(())
        }

        fn copy(&mut self, from: &Path, to: &Path) -> Result<(), Failed> {
            self.record("copie".to_owned());
            if self.fail_copy || self.nodes.contains_key(to) || !self.has_parent_dir(to) {
                return Err(Failed);
            }
            let Some(Node::File(mut bytes)) = self.nodes.get(from).cloned() else { return Err(Failed) };
            if self.truncate_copy {
                bytes.truncate(bytes.len() / 2);
            }
            self.file(to, &bytes);
            Ok(())
        }

        fn rename(&mut self, from: &Path, to: &Path) -> Result<(), Failed> {
            self.renames += 1;
            self.record("renomme".to_owned());
            assert_eq!(from.parent(), to.parent(), "dans le même dossier");
            if self.failing_renames.contains(&self.renames) {
                return Err(Failed);
            }
            if !self.nodes.contains_key(from) {
                return Err(Failed);
            }
            if self.nodes.contains_key(to) {
                if !self.rename_replaces {
                    return Err(Failed);
                }
                // remplacé, comme le ferait `std::fs::rename` : ce qui était là est perdu
                for path in self.under(to) {
                    self.nodes.remove(&path);
                }
            }
            for path in self.under(from) {
                let node = self.nodes.remove(&path).expect("là");
                let moved = to.join(path.strip_prefix(from).expect("dessous"));
                self.nodes.insert(moved, node);
            }
            if self.corrupt_on_arrival && to == places().install && from == places().staging {
                self.file(&to.join(PROGRAM), b"abime");
            }
            Ok(())
        }

        fn remove_file(&mut self, path: &Path) -> Result<(), Failed> {
            self.record("retire un fichier".to_owned());
            match self.nodes.get(path) {
                Some(Node::File(_)) => {
                    self.nodes.remove(path);
                    Ok(())
                }
                Some(Node::Dir | Node::Link) | None => Err(Failed),
            }
        }

        fn remove_folder(&mut self, folder: &Path, mark: &str) -> Result<(), Failed> {
            self.record("retire un dossier".to_owned());
            if self.nodes.get(folder) != Some(&Node::Dir) {
                return Err(Failed);
            }
            let mark = folder.join(mark);
            for path in self.under(folder) {
                if self.fail_remove && (path == mark || path == folder) {
                    // à moitié : la marque, retirée en dernier, reste
                    continue;
                }
                self.nodes.remove(&path);
            }
            if self.fail_remove { Err(Failed) } else { Ok(()) }
        }

        fn write_shortcut(&mut self, shortcut: &Shortcut) -> Result<(), ShortcutError> {
            self.record("raccourci".to_owned());
            assert_eq!(shortcut.target, places().program());
            assert_eq!(shortcut.ours, places().install);
            assert_eq!(shortcut.name, "Capri");
            match (self.menu, self.menu_fails) {
                (_, true) => Err(ShortcutError::Failed),
                (Menu::Foreign, false) => Err(ShortcutError::Foreign),
                (Menu::Absent | Menu::Ours, false) => {
                    self.menu = Menu::Ours;
                    Ok(())
                }
            }
        }

        fn remove_shortcut(&mut self, _shortcut: &Shortcut) -> Result<(), ShortcutError> {
            self.record("retire le raccourci".to_owned());
            match (self.menu, self.menu_fails) {
                (_, true) => Err(ShortcutError::Failed),
                (Menu::Foreign, false) => Err(ShortcutError::Foreign),
                (Menu::Absent | Menu::Ours, false) => {
                    self.menu = Menu::Absent;
                    Ok(())
                }
            }
        }

        fn run_program(&mut self, program: &Path, args: &[&str]) -> Result<(), Failed> {
            self.record(format!("lance {}", args.join(" ")));
            assert_eq!(program, places().program());
            self.programs_run.push(args.iter().map(|arg| (*arg).to_owned()).collect());
            if self.hook_fails { Err(Failed) } else { Ok(()) }
        }

        fn launch(&mut self, program: &Path) -> Result<(), Failed> {
            self.record("démarre Capri".to_owned());
            assert_eq!(program, places().program());
            if self.launch_fails {
                return Err(Failed);
            }
            self.launched += 1;
            Ok(())
        }
    }

    // ——— la fausse façade ———

    #[derive(Default)]
    struct Script {
        /// Les réponses, dans l'ordre des questions.
        answers: Vec<Option<Choice>>,
        asked: Vec<Question>,
        steps: Vec<String>,
        notes: Vec<String>,
        progress: Vec<(u64, u64)>,
        concluded: Vec<Outcome>,
    }

    impl Script {
        fn answering(answers: &[Option<Choice>]) -> Self {
            Self { answers: answers.to_vec(), ..Self::default() }
        }

        fn said(&self) -> Vec<String> {
            let mut said = self.steps.clone();
            said.extend(self.notes.iter().cloned());
            said.extend(self.asked.iter().map(|question| question.text.clone()));
            said.extend(self.concluded.iter().map(Outcome::say));
            said
        }
    }

    impl Front for Script {
        fn step(&mut self, text: &str) {
            self.steps.push(text.to_owned());
        }

        fn note(&mut self, text: &str) {
            self.notes.push(text.to_owned());
        }

        fn ask(&mut self, question: &Question) -> Option<Choice> {
            self.asked.push(question.clone());
            if self.answers.is_empty() { None } else { self.answers.remove(0) }
        }

        fn progress(&mut self, done: u64, total: u64) {
            assert!(done <= total);
            self.progress.push((done, total));
        }

        fn conclude(&mut self, outcome: &Outcome) {
            self.concluded.push(outcome.clone());
        }
    }

    fn context(catalog: &Catalog, pid: u32) -> Context<'_> {
        Context {
            installer: INSTALLER,
            catalog,
            source: Source::GitHub,
            programs: programs(),
            start_menu: PathBuf::from(SECRET).join("Menu"),
            pid,
            credits: CREDITS_TEXT,
        }
    }

    /// Lance l'installeur dans ce faux monde, avec ces réponses ; vérifie ce qui vaut toujours.
    fn play(world: &mut Fake, answers: &[Option<Choice>]) -> (Outcome, Script) {
        let catalog = catalog();
        let mut front = Script::answering(answers);
        let outcome = run(&context(&catalog, world.pid), &mut front, world);
        assert_eq!(front.concluded, std::slice::from_ref(&outcome), "une conclusion, une seule fois");
        // le verrou d'instance : le premier ordre ; tenu, il est rendu une fois, en dernier
        assert_eq!(world.calls.first().map(String::as_str), Some("verrou"));
        if world.lock == Lock::Held {
            assert_eq!(world.unlocks, 1, "rendu une fois");
            assert_eq!(world.calls.last().map(String::as_str), Some("déverrou"), "{:?}", world.calls);
            assert!(world.logs.last().is_some_and(|line| line.starts_with("conclusion : ")));
        } else {
            assert_eq!(world.calls, ["verrou"], "aucun autre ordre");
            assert!(world.logs.is_empty(), "pas même une ligne de journal");
            assert_eq!(world.unlocks, 0);
        }
        for line in &world.logs {
            assert!(!line.contains(SECRET), "un chemin de l'utilisateur au journal : {line}");
            assert!(!line.contains("://") && !line.contains('\\'), "une adresse ou un chemin : {line}");
        }
        // jamais d'arrêt écouté entre le premier renommage de la mise en place (après la dernière
        // écriture du dossier de préparation) et la fin
        if let Some(written) = world.calls.iter().rposition(|call| call == "écrit") {
            let after = &world.calls[written..];
            if let Some(first) = after.iter().position(|call| call == "renomme") {
                assert!(!after[first..].iter().any(|call| call == "arrêt ?"), "{:?}", world.calls);
            }
        }
        (outcome, front)
    }

    /// Ce que doit contenir une installation de la 0.4.0 complète, et rien d'autre.
    fn complete() -> BTreeMap<String, Node> {
        let mut expected = BTreeMap::new();
        expected.insert(PROGRAM.to_owned(), Node::File(PROGRAM_BYTES.to_vec()));
        expected.insert(HOOK_PROGRAM.to_owned(), Node::File(HOOK_BYTES.to_vec()));
        expected.insert(CREDITS.to_owned(), Node::File(CREDITS_TEXT.as_bytes().to_vec()));
        expected
            .insert(INSTALL_MARK.to_owned(), Node::File(layout::install_mark("0.4.0", BUNDLE).into_bytes()));
        for folder in ["assets", "assets/capri", "assets/capri/perch"] {
            expected.insert(folder.to_owned(), Node::Dir);
        }
        for path in ["capri/perch/perch.png", "capri/perch/perch_blink.png", "capri/capri-cutout.png"] {
            let name = path.rsplit('/').next().expect("un nom");
            expected.insert(format!("assets/{path}"), Node::File(image_bytes(name)));
        }
        expected
    }

    /// Le même PC, l'installeur relancé : un autre processus.
    fn relaunch(world: &Fake) -> Fake {
        let mut again = Fake::new();
        again.nodes = world.nodes.clone();
        again.menu = world.menu;
        again.pid = world.pid + 1;
        again
    }

    fn installed_tree(world: &Fake) -> BTreeMap<String, Node> {
        world.tree(&places().install)
    }

    // ——— le plan ———

    #[test]
    fn the_plan_takes_exactly_our_two_programs_then_the_images_the_app_reads() {
        let catalog = catalog();
        let wanted =
            wanted(&parsed(&manifest()), &INSTALLER, &catalog, &Source::GitHub).expect("installable");
        assert_eq!((wanted.version, wanted.bundle), (VERSION, BUNDLE));
        let pieces: Vec<&str> = wanted.items.iter().map(|item| item.piece.for_log()).collect();
        assert_eq!(
            pieces,
            [
                "capri.exe",
                "capri-hook.exe",
                "capri/perch/perch.png",
                "capri/perch/perch_blink.png",
                "capri/capri-cutout.png"
            ],
            "les programmes, puis les images que l'app lit, dans l'ordre de la liste ; jamais une autre"
        );
        // les adresses : calculées par `asset_url` et `image_url`, jamais lues ailleurs ; leurs règles
        let asset = |name: &str| asset_url(VERSION, &Name::parse(name).expect("nom"));
        assert_eq!(wanted.items[0].url, asset("capri-windows-x86_64.exe"));
        assert_eq!(wanted.items[1].url, asset("capri-hook-windows-x86_64.exe"));
        let images: Vec<String> = catalog.app_images().map(|image| image_url(&image)).collect();
        for (item, url) in wanted.items[2..].iter().zip(&images) {
            assert_eq!(&item.url, url);
            assert_eq!(item.route, Route::images());
            assert!(item.piece.is_image());
        }
        for item in &wanted.items[..2] {
            assert_eq!(item.route, Route::github());
            assert!(!item.piece.is_image());
        }
        // où chacun va : les programmes à la racine, les images sous assets à leur chemin local
        assert_eq!(wanted.items[0].at.parts(), ["capri.exe"]);
        assert_eq!(wanted.items[2].at.parts(), ["assets", "capri", "perch", "perch.png"]);
        let root = Path::new("racine");
        assert_eq!(
            wanted.items[2].at.under(root),
            root.join("assets").join("capri").join("perch").join("perch.png"),
            "un chemin du système, morceau par morceau"
        );
        // la taille et l'empreinte : celles du manifeste et de la liste
        assert_eq!(wanted.items[0].size, PROGRAM_BYTES.len() as u64);
        assert_eq!(wanted.items[0].sha256.as_str(), hex(PROGRAM_BYTES));
        assert_eq!(wanted.items[4].sha256.as_str(), hex(&image_bytes("capri-cutout.png")));
    }

    #[test]
    fn the_plan_refuses_what_this_installer_cannot_install() {
        let catalog = catalog();
        let latest = VERSION;
        let refused = |text: &str| wanted(&parsed(text), &INSTALLER, &catalog, &Source::GitHub).err();
        // un autre numéro de bundle : un nouvel installeur
        assert_eq!(
            refused(&manifest_text("0.4.0", 4, &windows_files(PROGRAM_BYTES, HOOK_BYTES))),
            Some(Refusal::NotInstallable {
                latest,
                why: Obstacle::Bundle { published: 4, installed: BUNDLE }
            })
        );
        // un format de manifeste inconnu
        assert_eq!(
            refused(r#"{"format": 2, "version": "0.4.0"}"#),
            Some(Refusal::NotInstallable { latest, why: Obstacle::Format(2) })
        );
        // pas de cible Windows
        let mac_only = manifest().replacen("\"windows-x86_64\"", "\"linux-x86_64\"", 1);
        assert_eq!(refused(&mac_only), Some(Refusal::NotInstallable { latest, why: Obstacle::NoTarget }));
        // une cible qui ne donne pas exactement nos deux programmes
        let one = |name: &str, bytes: &[u8]| {
            format!(
                r#"{{"name": "{name}", "asset": "{name}", "size": {}, "sha256": "{}"}}"#,
                bytes.len(),
                hex(bytes)
            )
        };
        let both = windows_files(PROGRAM_BYTES, HOOK_BYTES);
        for files in [
            one("capri.exe", PROGRAM_BYTES),
            one("capri-hook.exe", HOOK_BYTES),
            format!("{both}, {}", one("autre.dll", b"x")),
            format!("{}, {}", one("capri.exe", PROGRAM_BYTES), one("Capri-Hook.exe", HOOK_BYTES)),
            format!("{}, {}", one("capri", PROGRAM_BYTES), one("capri-hook", HOOK_BYTES)),
        ] {
            assert_eq!(
                refused(&manifest_text("0.4.0", BUNDLE, &files)),
                Some(Refusal::Files { latest }),
                "{files}"
            );
        }
        // un serveur d'essai rangé autrement que GitHub ne sert pas de fichiers
        let elsewhere = Source::ThisMachine {
            url: "http://127.0.0.1:8123/x".to_owned(),
            route: Route::this_machine(8123).expect("règle"),
        };
        assert_eq!(
            wanted(&parsed(&manifest()), &INSTALLER, &catalog, &elsewhere).err(),
            Some(Refusal::NoAddress)
        );
        // rangé comme GitHub : les mêmes formes sous son adresse, et jamais l'hôte de GitHub
        let local = super::super::source(
            true,
            Some("http://127.0.0.1:8123/Thai-v4/capri-daemon/releases/latest/download/latest.json"),
        )
        .expect("permise");
        let here = wanted(&parsed(&manifest()), &INSTALLER, &catalog, &local).expect("installable");
        for item in &here.items {
            assert!(item.url.starts_with("http://127.0.0.1:8123/"), "{}", item.url);
            assert!(item.route.check(&item.url).is_ok());
        }
        assert_eq!(here.items[2].route.max_redirects(), 0, "une image, sans redirection");
    }

    #[test]
    fn the_plan_fetches_all_on_an_empty_folder_none_on_an_intact_one_and_only_the_rest_in_a_repair() {
        let catalog = catalog();
        let wanted =
            || wanted(&parsed(&manifest()), &INSTALLER, &catalog, &Source::GitHub).expect("installable");
        let all_bytes: u64 = wanted().items.iter().map(|item| item.size).sum();
        // un dossier vide : tout
        let fresh = wanted().plan(&[]);
        assert_eq!(fresh.to_fetch().count(), 5);
        assert_eq!(fresh.to_keep().count(), 0);
        assert_eq!(fresh.bytes_to_fetch(), all_bytes);
        assert!(!fresh.is_intact());
        let folders: Vec<String> = fresh.folders().iter().map(RelPath::for_log).collect();
        assert_eq!(folders, ["assets", "assets/capri", "assets/capri/perch"]);
        // une installation intacte : rien
        let good: Vec<Seen> = wanted()
            .items
            .iter()
            .map(|item| Seen::File { size: item.size, sha256: item.sha256.as_str().to_owned() })
            .collect();
        let intact = wanted().plan(&good);
        assert!(intact.is_intact());
        assert_eq!((intact.to_fetch().count(), intact.bytes_to_fetch()), (0, 0));
        // réparer : seulement ce qui manque ou ne correspond pas
        let mut seen = good.clone();
        seen[1] = Seen::File { size: 3, sha256: hex(b"abc") }; // capri-hook.exe abîmé
        seen[2] = Seen::Absent; // une image manquante
        seen[3] = Seen::File { size: wanted().items[3].size, sha256: hex(b"autre") }; // même taille, autre empreinte
        seen[4] = Seen::Unreadable;
        let repair = wanted().plan(&seen);
        let fetched: Vec<&str> = repair.to_fetch().map(|item| item.piece.for_log()).collect();
        assert_eq!(
            fetched,
            [
                "capri-hook.exe",
                "capri/perch/perch.png",
                "capri/perch/perch_blink.png",
                "capri/capri-cutout.png"
            ]
        );
        assert_eq!(repair.to_keep().map(|item| item.piece.for_log()).collect::<Vec<_>>(), ["capri.exe"]);
        assert_eq!(repair.bytes_to_fetch(), all_bytes - PROGRAM_BYTES.len() as u64);
        for odd in [Seen::Folder, Seen::Link, Seen::Other] {
            let mut seen = good.clone();
            seen[0] = odd;
            assert_eq!(wanted().plan(&seen).to_fetch().count(), 1);
        }
        // ce qu'elle doit contenir : les fichiers du plan, CREDITS.md et la marque
        let expected = fresh.expected(CREDITS_TEXT);
        assert_eq!(expected.len(), 7);
        let mark = layout::install_mark("0.4.0", BUNDLE);
        assert!(expected.contains(&(
            RelPath::new(vec![INSTALL_MARK.to_owned()]),
            mark.len() as u64,
            hex(mark.as_bytes())
        )));
    }

    #[test]
    fn a_stop_undoes_what_its_phase_has_done_and_nothing_between_the_renames() {
        assert_eq!(on_stop(Phase::Looking), Undo::Nothing);
        assert_eq!(on_stop(Phase::Building), Undo::RemoveStaging);
        assert_eq!(on_stop(Phase::Swapping), Undo::NotNow);
        assert_eq!(on_stop(Phase::Finishing), Undo::NotNow);
        assert_eq!(on_stop(Phase::Removing), Undo::NotNow);
    }

    #[test]
    fn the_places_are_computed_from_the_two_system_folders() {
        let places = places();
        assert_eq!(places.install, programs().join("Capri"));
        assert_eq!(places.staging, programs().join(".Capri.capri-setup-4242"));
        assert_eq!(places.previous, programs().join(".Capri.capri-setup-4242-previous"));
        assert_eq!(places.program(), programs().join("Capri").join("capri.exe"));
        assert_eq!(places.hook_program(), programs().join("Capri").join("capri-hook.exe"));
        let shortcut = places.shortcut();
        assert_eq!(shortcut.folder, PathBuf::from(SECRET).join("Menu"));
        assert_eq!((shortcut.name, shortcut.working_dir.clone()), ("Capri", places.install.clone()));
    }

    // ——— le déroulé, de bout en bout ———

    #[test]
    fn installing_on_an_empty_pc_puts_exactly_the_installation_in_place() {
        let mut world = Fake::new();
        world.nodes.remove(&programs());
        let (outcome, front) = play(&mut world, &[Some(Choice::Install), Some(Choice::Launch)]);
        assert_eq!(
            outcome,
            Outcome::Installed { version: VERSION, how: How::Fresh, shortcut: true, launched: true }
        );
        assert_eq!(front.asked[0], Question::fresh());
        assert_eq!(front.asked[1], Question::launch());
        assert_eq!(installed_tree(&world), complete(), "exactement l'installation, et rien d'autre");
        assert_eq!(world.beside(), ["Capri"], "rien d'autre à côté");
        // le dossier des programmes, absent, a été créé ; Capri lancée ; raccourci écrit
        assert_eq!(world.launched, 1);
        assert_eq!(world.menu, Menu::Ours);
        assert!(world.programs_run.is_empty(), "pas de hook pour une première installation");
        // téléchargés : le manifeste, puis les programmes, puis les images que l'app lit
        assert_eq!(world.fetched, [manifest_url()]);
        let catalog = catalog();
        let mut expected = vec![
            asset_url(VERSION, &Name::parse("capri-windows-x86_64.exe").expect("nom")),
            asset_url(VERSION, &Name::parse("capri-hook-windows-x86_64.exe").expect("nom")),
        ];
        expected.extend(catalog.app_images().map(|image| image_url(&image)));
        assert_eq!(world.downloaded, expected);
        // la progression : de 0 au total connu d'avance
        let total = PROGRAM_BYTES.len() as u64
            + HOOK_BYTES.len() as u64
            + catalog.bytes(capri_core::images::Use::App);
        assert_eq!(front.progress.first(), Some(&(0, total)));
        assert_eq!(front.progress.last(), Some(&(total, total)));
        assert_eq!(front.progress.len(), 6);
        assert!(outcome.say().contains("menu Démarrer"));
        assert!(outcome.succeeded());
    }

    #[test]
    fn updating_takes_only_what_changed_and_follows_the_hook() {
        let mut world = Fake::installed("0.3.0", b"capri.exe de la 0.3.0", b"capri-hook.exe de la 0.3.0");
        let install = places().install;
        // une image abîmée, une manquante, une intacte ; et des fichiers qui ne sont pas de la version
        world.file(&install.join("assets").join("capri").join("perch").join("perch.png"), b"abime");
        world.nodes.remove(&install.join("assets").join("capri").join("perch").join("perch_blink.png"));
        world.file(&install.join("assets").join("capri").join("ancienne.png"), b"vieille image");
        world.file(&install.join("notes.txt"), b"posees la");
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), Some(Choice::NotNow)]);
        assert_eq!(
            outcome,
            Outcome::Installed { version: VERSION, how: How::Updated, shortcut: true, launched: false }
        );
        assert_eq!(front.asked[0], Question::installed(Version::new(0, 3, 0)));
        assert_eq!(installed_tree(&world), complete(), "ce qui n'est pas de la version part avec l'ancienne");
        assert_eq!(world.beside(), ["Capri"], "l'ancienne retirée, le dossier de préparation aussi");
        let pieces: Vec<&str> =
            world.calls.iter().filter_map(|call| call.strip_prefix("télécharge ")).collect();
        assert_eq!(
            pieces,
            ["capri.exe", "capri-hook.exe", "capri/perch/perch.png", "capri/perch/perch_blink.png"]
        );
        assert_eq!(world.calls.iter().filter(|call| *call == "copie").count(), 1, "l'image intacte, reprise");
        assert_eq!(world.programs_run, [vec!["hook", "install", "--if-plugged"]]);
        assert_eq!(world.launched, 0);
        assert_eq!(outcome.say(), "Capri est à jour : version 0.4.0.");
    }

    #[test]
    fn repairing_an_intact_installation_downloads_nothing_and_moves_nothing() {
        let mut world = Fake::installed("0.4.0", PROGRAM_BYTES, HOOK_BYTES);
        let before = installed_tree(&world);
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), None]);
        assert_eq!(
            outcome,
            Outcome::Installed { version: VERSION, how: How::Intact, shortcut: true, launched: false }
        );
        assert_eq!(installed_tree(&world), before);
        assert!(world.downloaded.is_empty() && world.fetched == [manifest_url()]);
        assert!(!world.calls.iter().any(|call| call == "renomme" || call == "dossier" || call == "écrit"));
        assert!(front.progress.is_empty());
        assert_eq!(world.programs_run.len(), 1, "le hook suit quand même");
        assert_eq!(world.menu, Menu::Ours, "le raccourci est refait");
    }

    #[test]
    fn repairing_a_damaged_installation_of_the_same_version_downloads_only_the_damage() {
        let mut world = Fake::installed("0.4.0", PROGRAM_BYTES, b"abime");
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(installed_tree(&world), complete());
        assert_eq!(world.downloaded.len(), 1, "seulement capri-hook.exe");
    }

    #[test]
    fn uninstalling_touches_no_network_and_keeps_the_user_s_things() {
        let mut world = Fake::installed("0.3.0", b"vieux", b"vieux hook");
        world.menu = Menu::Ours;
        let elsewhere = root().join("Capri");
        world.dir(&elsewhere);
        world.file(&elsewhere.join("chat.json"), b"{}");
        let (outcome, front) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Uninstalled { asides: false });
        assert!(world.fetched.is_empty() && world.downloaded.is_empty(), "aucun réseau");
        assert_eq!(world.programs_run, [vec!["hook", "uninstall"]]);
        assert_eq!(world.menu, Menu::Absent);
        assert!(!world.nodes.contains_key(&places().install));
        assert!(world.beside().is_empty());
        assert!(world.nodes.contains_key(&elsewhere.join("chat.json")), "ses réglages ne sont pas touchés");
        assert!(outcome.say().contains("réglages") && outcome.say().contains("clés"));
        assert_eq!(front.asked.len(), 1, "pas de question de lancement");
        // le hook dé-branché avant que le dossier ne parte
        let unplug = world.calls.iter().position(|call| call == "lance hook uninstall").expect("lancé");
        let removed = world.calls.iter().rposition(|call| call == "retire un dossier").expect("retiré");
        assert!(unplug < removed);
    }

    #[test]
    fn quitting_changes_nothing_with_or_without_an_installation() {
        for (mut world, answer) in [
            (Fake::new(), Some(Choice::Quit)),
            (Fake::new(), None),
            (Fake::installed("0.3.0", b"a", b"b"), Some(Choice::Quit)),
            (Fake::installed("0.3.0", b"a", b"b"), None),
            // une réponse qui n'était pas offerte vaut « Quitter »
            (Fake::new(), Some(Choice::Uninstall)),
            (Fake::installed("0.3.0", b"a", b"b"), Some(Choice::Install)),
        ] {
            let before = world.nodes.clone();
            let (outcome, _) = play(&mut world, &[answer]);
            assert_eq!(outcome, Outcome::Quit { tidied: Tidied::default() });
            assert_eq!(world.nodes, before);
            assert!(world.fetched.is_empty() && world.programs_run.is_empty() && world.launched == 0);
            assert!(outcome.succeeded());
        }
    }

    #[test]
    fn a_capri_folder_that_is_not_ours_is_refused_without_a_question() {
        let install = places().install;
        for case in 0..6 {
            let mut world = Fake::new();
            match case {
                0 => world.dir(&install),
                1 => {
                    world.dir(&install);
                    world.file(&install.join(INSTALL_MARK), b"capri-managed : autre chose\n");
                }
                2 => {
                    world.dir(&install);
                    world.file(&install.join(INSTALL_MARK), STAGING_MARK_TEXT.as_bytes());
                }
                3 => {
                    // notre marque, mais écrite avec des fins de ligne de Windows : pas au texte exact
                    world.dir(&install);
                    let mark = layout::install_mark("0.3.0", BUNDLE).replace('\n', "\r\n");
                    world.file(&install.join(INSTALL_MARK), mark.as_bytes());
                }
                4 => world.file(&install, b"un fichier"),
                _ => {
                    world.nodes.insert(install.clone(), Node::Link);
                }
            }
            let before = world.nodes.clone();
            let (outcome, front) = play(&mut world, &[Some(Choice::Install)]);
            assert_eq!(outcome, Outcome::Refused(Refusal::Foreign));
            assert!(front.asked.is_empty());
            assert_eq!(world.nodes, before, "rien n'est touché");
        }
    }

    #[test]
    fn a_running_capri_is_waited_for_a_few_seconds_then_refused_never_stopped() {
        // elle tourne pour de bon : quelques regards espacés, puis le refus
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.busy = 100;
        let before = world.nodes.clone();
        let (outcome, front) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Running));
        assert_eq!(world.waits, vec![BUSY_WAIT; (BUSY_TRIES - 1) as usize]);
        assert_eq!(world.calls.iter().filter(|call| *call == "usage").count(), (BUSY_TRIES * 2) as usize);
        assert_eq!(world.nodes, before);
        assert!(world.fetched.is_empty());
        assert!(front.steps.contains(&say::WAITING.to_owned()));
        assert!(outcome.say().contains("Quitte Capri par son menu, puis relance-moi"));
        // désinstaller aussi
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.busy = 100;
        let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Running));
        assert!(world.programs_run.is_empty() && world.nodes.contains_key(&places().install));
        // un hook bref : deux regards occupés, puis libre
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.busy = 2;
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(world.waits.len(), 2);
        // relancée pendant la préparation : le second regard, juste avant les renommages, refuse
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.busy = 100;
        world.busy_from = 2;
        let before = world.nodes.clone();
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Running));
        assert!(world.calls.iter().any(|call| call.starts_with("télécharge")), "après la préparation");
        assert!(!world.calls.iter().any(|call| call == "renomme"));
        assert_eq!(world.nodes, before, "le dossier de préparation retiré, l'installation intacte");
        // savoir s'il tourne échoue : on ne touche à rien
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.usage_failed = Some(5);
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Unsure(5)));
    }

    #[test]
    fn a_refused_download_is_said_plainly_and_leaves_nothing_behind() {
        let catalog = catalog();
        let image = catalog.app_images().nth(1).expect("une image");
        let image_address = image_url(&image);
        let program_address = asset_url(VERSION, &Name::parse("capri-windows-x86_64.exe").expect("nom"));
        // la même taille que la vraie, une autre empreinte
        let mut same_size = image_bytes(image.name());
        same_size[0] ^= 1;
        let cases = [
            (image_address.clone(), Err(Failure::TooManyRedirects), true),
            (image_address.clone(), Ok(b"pas la bonne taille du tout".to_vec()), true),
            (image_address.clone(), Ok(same_size), true),
            (program_address.clone(), Err(Failure::Unreachable), false),
            (program_address.clone(), Err(Failure::Status(404)), false),
        ];
        for (address, answer, is_image) in cases {
            for existing in [false, true] {
                let mut world = if existing {
                    // l'image abîmée dans l'installation en place : elle sera téléchargée
                    let mut world = Fake::installed("0.3.0", b"a", b"b");
                    let at = RelPath::new(layout::image_path(&image.local_path())).under(&places().install);
                    world.file(&at, b"abime");
                    world
                } else {
                    Fake::new()
                };
                world.net.insert(address.clone(), answer.clone());
                let before = world.nodes.clone();
                let choice = if existing { Choice::Update } else { Choice::Install };
                let (outcome, _) = play(&mut world, &[Some(choice)]);
                let Outcome::Refused(Refusal::Download { piece, host, failure }) = &outcome else {
                    panic!("{outcome:?}")
                };
                assert_eq!(piece.is_image(), is_image);
                assert_eq!(host, if is_image { "raw.githubusercontent.com" } else { "github.com" });
                assert_eq!(world.nodes, before, "le dossier de préparation retiré, rien d'autre touché");
                let said = outcome.say();
                match failure {
                    Failure::TooManyRedirects => assert!(said.contains("renvoyée ailleurs"), "{said}"),
                    Failure::WrongSize | Failure::WrongDigest => assert!(said.contains("abîmé"), "{said}"),
                    Failure::Unreachable => assert!(said.contains("connexion à Internet"), "{said}"),
                    _ => {}
                }
                assert!(said.ends_with("Je n'ai rien installé."), "{said}");
                let logged = world.logs.last().expect("une ligne");
                assert!(logged.contains(if is_image { "raw.githubusercontent.com" } else { "github.com" }));
            }
        }
    }

    #[test]
    fn a_manifest_that_cannot_be_read_or_installed_changes_nothing() {
        // la réponse du serveur au manifeste, et le refus attendu
        type Case = (Result<Vec<u8>, Failure>, fn(&Refusal) -> bool);
        let cases: Vec<Case> = vec![
            (Err(Failure::Unreachable), |refusal| matches!(refusal, Refusal::Manifest(Failure::Unreachable))),
            (Ok(b"{}".to_vec()), |refusal| matches!(refusal, Refusal::Manifest(Failure::Manifest(_)))),
            (
                Ok(manifest_text("0.4.0", 9, &windows_files(PROGRAM_BYTES, HOOK_BYTES)).into_bytes()),
                |refusal| matches!(refusal, Refusal::NotInstallable { why: Obstacle::Bundle { .. }, .. }),
            ),
            (Ok(br#"{"format": 7, "version": "1.0.0"}"#.to_vec()), |refusal| {
                matches!(refusal, Refusal::NotInstallable { why: Obstacle::Format(7), .. })
            }),
            (Ok(manifest().replacen("\"windows-x86_64\"", "\"linux\"", 1).into_bytes()), |refusal| {
                matches!(refusal, Refusal::NotInstallable { why: Obstacle::NoTarget, .. })
            }),
        ];
        for (answer, expected) in cases {
            let mut world = Fake::installed("0.3.0", b"a", b"b");
            world.net.insert(manifest_url(), answer);
            let before = world.nodes.clone();
            let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
            let Outcome::Refused(refusal) = &outcome else { panic!("{outcome:?}") };
            assert!(expected(refusal), "{refusal:?}");
            assert_eq!(world.nodes, before);
            assert!(world.downloaded.is_empty());
        }
        // un nouveau bundle : télécharger le nouvel installeur, sans aucune commande
        let refusal =
            Refusal::NotInstallable { latest: VERSION, why: Obstacle::Bundle { published: 4, installed: 3 } };
        assert!(refusal.say().contains("télécharge le nouvel installeur"));
    }

    #[test]
    fn a_failing_disk_while_preparing_removes_the_hidden_folder() {
        // le dossier de préparation ne peut même pas être créé : rien à retirer
        let mut world = Fake::new();
        world.fail_make_dir = Some(1);
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Disk));
        assert!(!world.calls.iter().any(|call| call == "retire un dossier"));
        // un sous-dossier
        let mut world = Fake::new();
        world.fail_make_dir = Some(2);
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Disk));
        assert_eq!(world.beside(), Vec::<String>::new());
        // une copie, en réparation
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.fail_copy = true;
        let before = world.nodes.clone();
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Disk));
        assert_eq!(world.nodes, before);
        // un dossier de préparation d'un autre, au même nom, déjà là : on n'y touche pas, et on en
        // prend un autre
        let mut world = Fake::new();
        world.dir(&places().staging);
        world.file(&places().staging.join("a-lui"), b"x");
        let (outcome, front) = play(&mut world, &[Some(Choice::Install), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Fresh, .. }), "{outcome:?}");
        assert!(world.nodes.contains_key(&places().staging.join("a-lui")));
        assert_eq!(front.notes, [say::left_alone(1)]);
        assert_eq!(installed_tree(&world), complete());
        assert_eq!(world.beside(), [layout::staging_name(PID), "Capri".to_owned()]);
    }

    /// Une mise à jour dont les renommages échouent, un à un : l'ancienne est remise, ou rien
    /// n'est mis par-dessus.
    #[test]
    fn a_failing_rename_at_each_step_goes_back_or_puts_nothing_over() {
        let old = || Fake::installed("0.3.0", b"capri.exe de la 0.3.0", b"capri-hook.exe de la 0.3.0");
        let old_tree = old().tree(&places().install);
        // 1 : mise de côté refusée
        let mut world = old();
        world.failing_renames = vec![1];
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unchanged)));
        assert_eq!(installed_tree(&world), old_tree);
        assert_eq!(world.beside(), ["Capri"]);
        // 2 : la nouvelle ne prend pas sa place : l'ancienne remise
        let mut world = old();
        world.failing_renames = vec![2];
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Restored)));
        assert_eq!(installed_tree(&world), old_tree);
        assert_eq!(world.beside(), ["Capri"]);
        // 2 puis 3 : ni l'une ni l'autre : l'ancienne reste de côté, rien à sa place
        let mut world = old();
        world.failing_renames = vec![2, 3];
        let (outcome, front) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Aside)));
        assert!(!world.nodes.contains_key(&places().install), "rien par-dessus");
        assert_eq!(world.tree(&places().previous), old_tree);
        assert!(front.concluded[0].say().contains("relance-moi, je la remettrai"));
        // … et relancé, l'installeur la remet en place, retire le dossier de préparation, et le dit
        let mut again = relaunch(&world);
        let (outcome, front) = play(&mut again, &[Some(Choice::Quit)]);
        assert_eq!(outcome, Outcome::Quit { tidied: Tidied { restored: true, removed: 1 } });
        assert!(!outcome.say().contains("rien changé"), "{}", outcome.say());
        assert!(outcome.say().contains("remis en place"));
        assert_eq!(installed_tree(&again), old_tree);
        assert_eq!(again.beside(), ["Capri"]);
        assert_eq!(front.notes, [say::RESTORED_ASIDE]);
        // la nouvelle ne se vérifie pas à sa place : retirée, l'ancienne remise
        let mut world = old();
        world.corrupt_on_arrival = true;
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Restored)));
        assert_eq!(installed_tree(&world), old_tree);
        assert_eq!(world.beside(), ["Capri"]);
        // la nouvelle retirée de sa place, mais l'ancienne pas remise : sa place est vide
        let mut world = old();
        world.corrupt_on_arrival = true;
        world.failing_renames = vec![4];
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Aside)));
        assert!(!world.nodes.contains_key(&places().install));
        // l'ancienne pas retirée après une mise à jour réussie : dit ; gardée au lancement suivant,
        // puis retirée par la réparation suivante, qui vérifie l'installation en place
        let mut world = old();
        world.fail_remove = true;
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert!(front.notes.contains(&say::OLD_NOT_REMOVED.to_owned()));
        let mut again = relaunch(&world);
        let (outcome, front) = play(&mut again, &[None]);
        assert_eq!(outcome, Outcome::Quit { tidied: Tidied::default() });
        assert_eq!(front.notes, [say::kept_aside(1)]);
        assert_eq!(again.beside().len(), 2, "gardée");
        let mut again = relaunch(&again);
        let (outcome, _) = play(&mut again, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Intact, .. }), "{outcome:?}");
        assert_eq!(again.beside(), ["Capri"]);
        assert_eq!(installed_tree(&again), complete());
    }

    /// Le scénario de la relecture : une mise à jour finit « en place mais pas vérifiée » (un
    /// antivirus qui abîme `capri.exe`) ; on relance comme la phrase le dit ; l'ancienne, la seule
    /// bonne, n'est jamais retirée avant qu'une installation ne soit vérifiée.
    #[test]
    fn the_only_good_installation_set_aside_is_never_removed_before_one_is_verified() {
        let mut world = Fake::installed("0.3.0", b"capri.exe de la 0.3.0", b"capri-hook.exe de la 0.3.0");
        let old_tree = installed_tree(&world);
        world.corrupt_on_arrival = true;
        world.failing_renames = vec![3];
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unverified)));
        assert!(outcome.say().contains("Mettre à jour ou réparer"));
        let aside = places().previous;
        assert_eq!(world.tree(&aside), old_tree);
        // relancé : les deux gardées, et dit avant la question ; « Quitter » ne retire rien
        let mut again = relaunch(&world);
        let (outcome, front) = play(&mut again, &[Some(Choice::Quit)]);
        assert_eq!(outcome, Outcome::Quit { tidied: Tidied::default() });
        assert_eq!(front.notes, [say::kept_aside(1)]);
        assert_eq!(again.tree(&aside), old_tree, "la seule bonne est gardée");
        // pas de question posée sans qu'elle ait été dite avant
        assert_eq!(front.asked.len(), 1);
        // relancé, le réseau coupé : rien installé, l'ancienne toujours là
        let mut again = relaunch(&again);
        again.net.insert(manifest_url(), Err(Failure::Unreachable));
        let (outcome, _) = play(&mut again, &[Some(Choice::Update)]);
        assert!(matches!(outcome, Outcome::Refused(Refusal::Manifest(Failure::Unreachable))));
        assert_eq!(again.tree(&aside), old_tree);
        // relancé, une réparation réussie et vérifiée : alors seulement elle part
        let mut again = relaunch(&again);
        let (outcome, _) = play(&mut again, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(installed_tree(&again), complete());
        assert_eq!(again.beside(), ["Capri"]);
    }

    #[test]
    fn a_first_installation_that_cannot_take_its_place_leaves_nothing() {
        let mut world = Fake::new();
        world.failing_renames = vec![1];
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unchanged)));
        assert!(world.beside().is_empty());
        let mut world = Fake::new();
        world.corrupt_on_arrival = true;
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unchanged)));
        assert!(world.beside().is_empty());
        let mut world = Fake::new();
        world.corrupt_on_arrival = true;
        world.failing_renames = vec![2];
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unverified)));
    }

    #[test]
    fn a_foreign_shortcut_a_failing_hook_or_launch_never_undo_the_installation() {
        let mut world = Fake::new();
        world.menu = Menu::Foreign;
        world.launch_fails = true;
        let (outcome, front) = play(&mut world, &[Some(Choice::Install), Some(Choice::Launch)]);
        assert_eq!(
            outcome,
            Outcome::Installed { version: VERSION, how: How::Fresh, shortcut: false, launched: false }
        );
        assert_eq!(world.menu, Menu::Foreign, "pas touché");
        assert_eq!(front.notes, [say::SHORTCUT_FOREIGN, say::LAUNCH_FAILED_NO_SHORTCUT]);
        assert!(!outcome.say().contains("menu Démarrer"));
        assert_eq!(installed_tree(&world), complete());
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.menu_fails = true;
        world.hook_fails = true;
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), Some(Choice::Launch)]);
        assert!(matches!(outcome, Outcome::Installed { shortcut: false, launched: true, .. }), "{outcome:?}");
        assert_eq!(front.notes, [say::SHORTCUT_FAILED, say::HOOK_FOLLOW_FAILED]);
        let mut world = Fake::new();
        world.launch_fails = true;
        let (_, front) = play(&mut world, &[Some(Choice::Install), Some(Choice::Launch)]);
        assert_eq!(front.notes, [say::LAUNCH_FAILED]);
    }

    #[test]
    fn uninstalling_goes_on_past_a_failing_hook_or_a_foreign_shortcut_and_says_so() {
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.hook_fails = true;
        world.menu = Menu::Foreign;
        let (outcome, front) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Uninstalled { asides: false });
        assert_eq!(front.notes, [say::UNPLUG_FAILED, say::SHORTCUT_REMOVE_FOREIGN]);
        assert_eq!(world.menu, Menu::Foreign);
        assert!(!world.nodes.contains_key(&places().install));
        // un dossier qui ne part pas en entier : sa marque reste, il reste reconnu
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.fail_remove = true;
        let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Remove { running: false, unplugged: true }));
        assert!(outcome.say().contains("« Brancher Claude Code »"), "{}", outcome.say());
        assert!(world.nodes.contains_key(&places().install.join(INSTALL_MARK)));
        let mut again = relaunch(&world);
        let (_, front) = play(&mut again, &[None]);
        assert_eq!(front.asked[0], Question::installed(Version::new(0, 3, 0)));
    }

    #[test]
    fn leftovers_are_removed_only_when_ours_beyond_doubt_and_otherwise_said() {
        let programs = programs();
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        // le nôtre, exactement : retiré
        let ours = programs.join(layout::staging_name(17));
        world.dir(&ours);
        world.file(&ours.join(STAGING_MARK), STAGING_MARK_TEXT.as_bytes());
        world.file(&ours.join("capri.exe"), b"x");
        // une installation mise de côté, la nôtre en place : gardée (jamais retirée au vu d'une marque)
        let aside = programs.join(layout::previous_name(18));
        world.dir(&aside);
        world.file(&aside.join(INSTALL_MARK), layout::install_mark("0.2.0", BUNDLE).as_bytes());
        // pas notre marque au texte exact, pas de marque, un fichier, un lien : laissés
        let altered = programs.join(layout::staging_name(19));
        world.dir(&altered);
        world.file(&altered.join(STAGING_MARK), STAGING_MARK_TEXT.replace('\n', "\r\n").as_bytes());
        let unmarked = programs.join(layout::staging_name(20));
        world.dir(&unmarked);
        world.file(&programs.join(layout::staging_name(21)), STAGING_MARK_TEXT.as_bytes());
        world.nodes.insert(programs.join(layout::previous_name(22)), Node::Link);
        // des noms presque les nôtres, et d'autres programmes : jamais regardés
        let others =
            [".Capri.capri-setup-023", ".Capri.capri-setup-24x", "Autre", ".Capri.app.capri-update-5"];
        for name in others {
            world.dir(&programs.join(name));
            world.file(&programs.join(name).join(STAGING_MARK), STAGING_MARK_TEXT.as_bytes());
        }
        let (outcome, front) = play(&mut world, &[None]);
        assert_eq!(outcome, Outcome::Quit { tidied: Tidied { restored: false, removed: 1 } });
        assert!(outcome.say().contains("retiré ce qu'une installation interrompue avait laissé"));
        assert!(!world.nodes.contains_key(&ours));
        assert!(world.nodes.contains_key(&aside.join(INSTALL_MARK)), "gardée");
        for kept in [
            altered,
            unmarked,
            programs.join(layout::staging_name(21)),
            programs.join(layout::previous_name(22)),
        ] {
            assert!(world.nodes.contains_key(&kept), "{kept:?}");
        }
        for name in others {
            assert!(world.nodes.contains_key(&programs.join(name).join(STAGING_MARK)), "{name}");
        }
        assert_eq!(front.notes, [say::kept_aside(1), say::left_alone(4)]);
        // une installation mise de côté, la place prise par un dossier qui n'est pas à nous : laissée
        let mut world = Fake::new();
        world.dir(&places().install);
        let aside = programs.join(layout::previous_name(18));
        world.dir(&aside);
        world.file(&aside.join(INSTALL_MARK), layout::install_mark("0.2.0", BUNDLE).as_bytes());
        let (outcome, front) = play(&mut world, &[None]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Foreign));
        assert!(world.nodes.contains_key(&aside));
        assert_eq!(front.notes, [say::left_alone(1)]);
        // deux mises de côté et la place vide : on ne choisit pas, on les garde
        let mut world = Fake::new();
        for pid in [30, 31] {
            let aside = programs.join(layout::previous_name(pid));
            world.dir(&aside);
            world.file(&aside.join(INSTALL_MARK), layout::install_mark("0.2.0", BUNDLE).as_bytes());
        }
        let (_, front) = play(&mut world, &[None]);
        assert_eq!(front.notes, [say::kept_aside(2)]);
        assert!(!world.nodes.contains_key(&places().install));
        assert_eq!(world.beside().len(), 2);
        // … une installation vérifiée les retire, et la conclusion de « Désinstaller » le dit
        let mut again = relaunch(&world);
        play(&mut again, &[Some(Choice::Install), None]);
        assert_eq!(again.beside(), ["Capri"]);
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        let aside = programs.join(layout::previous_name(18));
        world.dir(&aside);
        world.file(&aside.join(INSTALL_MARK), layout::install_mark("0.2.0", BUNDLE).as_bytes());
        let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Uninstalled { asides: true });
        assert!(outcome.say().contains("ancienne version"));
        assert!(world.beside().is_empty());
    }

    /// Un arrêt demandé à chaque regard possible, pour chaque choix : il finit toujours arrêté sans
    /// rien changer, ou va au bout ; jamais entre les renommages ; jamais rien de laissé à côté.
    #[test]
    fn a_stop_at_every_point_leaves_things_as_they_were_or_finishes() {
        let (mut while_building, mut while_downloading) = (0, 0);
        for existing in [false, true] {
            for choice in [Choice::Install, Choice::Update, Choice::Uninstall] {
                let fresh = || if existing { Fake::installed("0.3.0", b"a", b"b") } else { Fake::new() };
                // combien de regards, sans arrêt
                let mut world = fresh();
                play(&mut world, &[Some(choice), None]);
                let polls = world.stop_calls;
                for at in 1..=polls + 1 {
                    let mut world = fresh();
                    world.stop_at = Some(at);
                    let before = world.nodes.clone();
                    let (outcome, _) = play(&mut world, &[Some(choice), Some(Choice::Launch)]);
                    match &outcome {
                        Outcome::Stopped { tidied } => {
                            assert!(tidied.is_nothing());
                            assert_eq!(world.nodes, before, "arrêté au regard {at} : rien n'a changé");
                            assert!(!world.calls.iter().any(|call| call == "renomme"));
                            if world.calls.iter().any(|call| call == "dossier") {
                                while_building += 1;
                                assert!(world.calls.iter().any(|call| call == "retire un dossier"));
                            }
                            if world.logs.iter().any(|line| line == "arrêt demandé pendant un téléchargement")
                            {
                                while_downloading += 1;
                            }
                        }
                        Outcome::Installed { .. } | Outcome::Uninstalled { .. } | Outcome::Quit { .. } => {}
                        Outcome::Refused(refusal) => panic!("{refusal:?} au regard {at}"),
                    }
                    let staging = layout::staging_name(PID);
                    assert!(!world.beside().contains(&staging), "le dossier de préparation ne reste jamais");
                }
            }
        }
        assert!(while_building >= 10, "des arrêts pendant la préparation : {while_building}");
        assert!(while_downloading >= 2, "des arrêts pendant un téléchargement : {while_downloading}");
    }

    /// Un nœud « à lui » et son contenu : ce qu'un autre a mis là, qui ne doit jamais être perdu.
    fn intruder(world: &mut Fake, trigger: &str, nth: usize, at: &Path) {
        world.tamper.push((trigger.to_owned(), nth, at.to_path_buf(), Some(Node::Dir)));
        world.tamper.push((trigger.to_owned(), nth, at.join("a-lui"), Some(Node::File(b"a lui".to_vec()))));
    }

    fn intruder_is_intact(world: &Fake, at: &Path) -> bool {
        world.nodes.get(at) == Some(&Node::Dir)
            && world.nodes.get(&at.join("a-lui")) == Some(&Node::File(b"a lui".to_vec()))
    }

    #[test]
    fn a_second_installer_is_refused_before_anything_is_read_or_touched() {
        for lock in [Lock::Taken, Lock::Failed] {
            let mut world = Fake::installed("0.3.0", b"a", b"b");
            let staging = programs().join(layout::staging_name(17));
            world.dir(&staging);
            world.file(&staging.join(STAGING_MARK), STAGING_MARK_TEXT.as_bytes());
            world.lock = lock;
            let before = world.nodes.clone();
            let (outcome, front) = play(&mut world, &[Some(Choice::Uninstall)]);
            let expected = if lock == Lock::Taken { Refusal::Another } else { Refusal::Lock };
            assert_eq!(outcome, Outcome::Refused(expected));
            assert_eq!(world.calls, ["verrou"], "aucun autre ordre, pas même un regard");
            assert!(world.logs.is_empty());
            assert_eq!(world.nodes, before, "le dossier de préparation de l'autre n'est pas touché");
            assert!(front.asked.is_empty() && front.notes.is_empty() && front.steps.is_empty());
        }
        assert!(Refusal::Another.say().contains("laisse-le finir"));
    }

    /// `World::rename` qui remplace (comme `std::fs::rename` sous Windows pour un fichier) : les
    /// garde-fous du cœur tiennent seuls, et rien de ce qu'un autre a mis là n'est perdu.
    #[test]
    fn the_core_never_puts_anything_over_even_with_a_rename_that_replaces() {
        let old = || {
            let mut world = Fake::installed("0.3.0", b"capri.exe de la 0.3.0", b"capri-hook.exe de la 0.3.0");
            world.rename_replaces = true;
            world
        };
        let old_tree = old().tree(&places().install);
        // la place où mettre l'installation de côté est déjà prise (pas par nous) : un autre nom
        let mut world = old();
        world.dir(&places().previous);
        world.file(&places().previous.join("a-lui"), b"a lui");
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert!(intruder_is_intact(&world, &places().previous));
        assert_eq!(installed_tree(&world), complete());
        // … prise après que le nom a été choisi : rien n'y est mis
        let mut world = old();
        intruder(&mut world, "télécharge", 1, &places().previous);
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unchanged)));
        assert!(intruder_is_intact(&world, &places().previous));
        assert_eq!(installed_tree(&world), old_tree);
        // quelque chose prend la place juste après la mise de côté
        let mut world = old();
        intruder(&mut world, "renomme", 1, &places().install);
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Blocked)));
        assert!(intruder_is_intact(&world, &places().install));
        assert_eq!(world.tree(&places().previous), old_tree);
        // … ou après l'échec de la nouvelle, avant de remettre l'ancienne
        let mut world = old();
        world.failing_renames = vec![2];
        intruder(&mut world, "renomme", 2, &places().install);
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Blocked)));
        assert!(intruder_is_intact(&world, &places().install));
        assert_eq!(world.tree(&places().previous), old_tree);
        // la nouvelle ne se vérifie pas, et la place du dossier de préparation a été reprise
        let mut world = old();
        world.corrupt_on_arrival = true;
        intruder(&mut world, "renomme", 2, &places().staging);
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unverified)));
        assert!(intruder_is_intact(&world, &places().staging));
        assert_eq!(world.tree(&places().previous), old_tree);
        // une première installation qui ne se vérifie pas à sa place, et la place du dossier de
        // préparation reprise entre-temps : la nouvelle reste, rien n'est mis par-dessus
        let mut world = Fake::new();
        world.rename_replaces = true;
        world.corrupt_on_arrival = true;
        intruder(&mut world, "renomme", 1, &places().staging);
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unverified)));
        assert!(intruder_is_intact(&world, &places().staging));
        // une première installation : la place prise pendant la préparation
        let mut world = Fake::new();
        world.rename_replaces = true;
        intruder(&mut world, "télécharge", 1, &places().install);
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Foreign));
        assert!(intruder_is_intact(&world, &places().install));
        assert!(!world.nodes.contains_key(&places().staging));
        // et sans rien de tout cela, le renommage qui remplace ne change rien au déroulé
        let mut world = old();
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(installed_tree(&world), complete());
    }

    /// Windows réutilise les numéros de processus : relancé avec le même numéro après une mise à
    /// jour « en place mais pas vérifiée », l'installeur prend un autre nom pour la mise de côté,
    /// et la réparation réussit.
    #[test]
    fn a_reused_process_number_never_blocks_a_repair() {
        let mut world = Fake::installed("0.3.0", b"capri.exe de la 0.3.0", b"capri-hook.exe de la 0.3.0");
        world.corrupt_on_arrival = true;
        world.failing_renames = vec![3];
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Swap(Left::Unverified)));
        let mut again = relaunch(&world);
        again.pid = world.pid;
        let (outcome, front) = play(&mut again, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(front.notes, [say::kept_aside(1)]);
        assert_eq!(installed_tree(&again), complete());
        assert_eq!(again.beside(), ["Capri"], "les deux mises de côté retirées");
        // le second nom a bien servi
        let second = programs().join(layout::previous_name_at(PID, 1));
        assert!(again.logs.iter().any(|line| line == "mise en place : installation précédente retirée"));
        assert!(!again.nodes.contains_key(&second));
    }

    /// Une marque relue juste avant chaque retrait : une installation mise de côté dont la marque a
    /// changé entre-temps n'est jamais retirée.
    #[test]
    fn a_set_aside_installation_is_removed_only_if_its_mark_still_says_ours() {
        // trouvée au lancement
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        let aside = programs().join(layout::previous_name(18));
        world.dir(&aside);
        world.file(&aside.join(INSTALL_MARK), layout::install_mark("0.2.0", BUNDLE).as_bytes());
        world.tamper.push((
            "télécharge".to_owned(),
            1,
            aside.join(INSTALL_MARK),
            Some(Node::File(b"x".to_vec())),
        ));
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert!(world.nodes.contains_key(&aside.join(INSTALL_MARK)), "pas retirée");
        assert!(front.notes.contains(&say::ASIDES_NOT_REMOVED.to_owned()));
        // celle que cette mise à jour vient de mettre de côté
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        let previous = places().previous;
        world.tamper.push((
            "renomme".to_owned(),
            1,
            previous.join(INSTALL_MARK),
            Some(Node::File(b"x".to_vec())),
        ));
        let (outcome, front) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert!(world.nodes.contains_key(&previous.join(PROGRAM)), "pas retirée");
        assert!(front.notes.contains(&say::OLD_NOT_REMOVED.to_owned()));
    }

    #[test]
    fn what_was_prepared_is_verified_before_it_takes_the_place() {
        // un téléchargement qui « réussit » avec un mauvais contenu
        let mut world = Fake::new();
        world.lying_download = Some("capri/perch/perch.png".to_owned());
        let (outcome, _) = play(&mut world, &[Some(Choice::Install)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Damaged));
        assert!(world.beside().is_empty(), "le dossier de préparation retiré");
        assert!(!world.calls.iter().any(|call| call == "renomme"));
        assert!(
            world
                .logs
                .iter()
                .any(|line| line == "vérification : assets/capri/perch/perch.png ne correspond pas")
        );
        // une copie tronquée, en réparation
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.truncate_copy = true;
        let before = world.nodes.clone();
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Damaged));
        assert_eq!(world.nodes, before);
    }

    #[test]
    fn an_installation_is_intact_only_if_every_file_verifies() {
        // programmes et images en place, mais pas CREDITS.md : pas intacte, refaite
        let mut world = Fake::installed("0.4.0", PROGRAM_BYTES, HOOK_BYTES);
        world.file(&places().install.join(CREDITS), b"anciennes mentions");
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { how: How::Updated, .. }), "{outcome:?}");
        assert_eq!(installed_tree(&world), complete());
    }

    #[test]
    fn the_mark_is_read_again_just_before_the_installation_is_touched() {
        // changée pendant la préparation : rien n'est mis de côté
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        let mark = places().install.join(INSTALL_MARK);
        world.tamper.push(("télécharge".to_owned(), 1, mark.clone(), Some(Node::File(b"autre".to_vec()))));
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Foreign));
        assert!(!world.calls.iter().any(|call| call == "renomme"));
        assert_eq!(world.nodes.get(&mark), Some(&Node::File(b"autre".to_vec())));
        assert_eq!(world.beside(), ["Capri"], "le dossier de préparation retiré");
        // changée pendant la désinstallation, après le hook : le dossier n'est pas retiré
        let mut world = Fake::installed("0.3.0", b"a", b"b");
        world.tamper.push((
            "lance hook uninstall".to_owned(),
            1,
            mark.clone(),
            Some(Node::File(b"x".to_vec())),
        ));
        let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Refused(Refusal::Foreign));
        assert!(world.nodes.contains_key(&places().program()));
        assert!(!world.calls.iter().any(|call| call == "retire un dossier"));
    }

    #[test]
    fn never_back_to_an_older_version_but_uninstalling_stays_possible() {
        let mut world = Fake::installed("0.5.0", b"a", b"b");
        let before = world.nodes.clone();
        let (outcome, _) = play(&mut world, &[Some(Choice::Update)]);
        assert_eq!(
            outcome,
            Outcome::Refused(Refusal::Older { installed: Version::new(0, 5, 0), latest: VERSION })
        );
        assert!(outcome.say().contains("plus ancienne"));
        assert!(world.downloaded.is_empty());
        assert_eq!(world.nodes, before);
        let mut world = Fake::installed("0.5.0", b"a", b"b");
        let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
        assert_eq!(outcome, Outcome::Uninstalled { asides: false });
        // la même version : une réparation, permise
        let mut world = Fake::installed("0.4.0", PROGRAM_BYTES, b"abime");
        let (outcome, _) = play(&mut world, &[Some(Choice::Update), None]);
        assert!(matches!(outcome, Outcome::Installed { .. }), "{outcome:?}");
    }

    #[test]
    fn uninstalling_checks_again_that_capri_is_free_after_the_hook() {
        for hook_fails in [false, true] {
            // le programme du hook n'a pas fini dans sa borne : capri.exe tenu ensuite
            let mut world = Fake::installed("0.3.0", b"a", b"b");
            world.hook_fails = hook_fails;
            world.busy = 100;
            world.busy_from = 2;
            let (outcome, _) = play(&mut world, &[Some(Choice::Uninstall)]);
            assert_eq!(outcome, Outcome::Refused(Refusal::Remove { running: true, unplugged: !hook_fails }));
            assert!(world.nodes.contains_key(&places().program()), "rien retiré");
            assert_eq!(world.waits.len(), (BUSY_TRIES - 1) as usize);
            assert_eq!(outcome.say().contains("Brancher Claude Code"), !hook_fails);
        }
    }

    // ——— les phrases ———

    /// Une de chaque sorte de refus (et chaque sens d'un écart de bundle).
    fn kinds() -> Vec<Refusal> {
        let latest = VERSION;
        vec![
            Refusal::Another,
            Refusal::Lock,
            Refusal::Programs,
            Refusal::Foreign,
            Refusal::Running,
            Refusal::Unsure(5),
            Refusal::Manifest(Failure::Unreachable),
            Refusal::Older { installed: Version::new(0, 5, 0), latest },
            Refusal::NotInstallable { latest, why: Obstacle::Bundle { published: 4, installed: 3 } },
            Refusal::NotInstallable { latest, why: Obstacle::Bundle { published: 2, installed: 3 } },
            Refusal::NotInstallable { latest, why: Obstacle::Format(2) },
            Refusal::NotInstallable { latest, why: Obstacle::NoTarget },
            Refusal::Files { latest },
            Refusal::NoAddress,
            Refusal::Download {
                piece: Piece::Program("capri.exe".to_owned()),
                host: "github.com".to_owned(),
                failure: Failure::Unreachable,
            },
            Refusal::Download {
                piece: Piece::Image("capri/perch/perch.png".to_owned()),
                host: "raw.githubusercontent.com".to_owned(),
                failure: Failure::Unreachable,
            },
            Refusal::Disk,
            Refusal::Damaged,
            Refusal::Swap(Left::Unchanged),
            Refusal::Swap(Left::Restored),
            Refusal::Swap(Left::Aside),
            Refusal::Swap(Left::Blocked),
            Refusal::Swap(Left::Unverified),
            Refusal::Remove { running: false, unplugged: false },
            Refusal::Remove { running: false, unplugged: true },
            Refusal::Remove { running: true, unplugged: false },
            Refusal::Remove { running: true, unplugged: true },
        ]
    }

    fn refusals() -> Vec<Refusal> {
        let failures = [
            Failure::NoTls,
            Failure::NotAllowed(super::super::RouteError::Host("evil.example".to_owned())),
            Failure::TooManyRedirects,
            Failure::Unreachable,
            Failure::Insecure,
            Failure::TimedOut,
            Failure::Status(404),
            Failure::Status(503),
            Failure::TooLarge,
            Failure::Unreadable,
            Failure::Manifest(super::super::ManifestError::Invalid("sha256")),
            Failure::WrongSize,
            Failure::WrongDigest,
            Failure::Disk,
            Failure::Cancelled,
        ];
        let mut all = kinds();
        for failure in failures {
            all.push(Refusal::Manifest(failure.clone()));
            for piece in
                [Piece::Program("capri.exe".to_owned()), Piece::Image("capri/perch/perch.png".to_owned())]
            {
                all.push(Refusal::Download {
                    piece,
                    host: "raw.githubusercontent.com".to_owned(),
                    failure: failure.clone(),
                });
            }
        }
        all
    }

    fn tidies() -> [Tidied; 4] {
        [
            Tidied::default(),
            Tidied { restored: true, removed: 0 },
            Tidied { restored: false, removed: 2 },
            Tidied { restored: true, removed: 1 },
        ]
    }

    fn outcomes() -> Vec<Outcome> {
        let mut all = vec![Outcome::Uninstalled { asides: false }, Outcome::Uninstalled { asides: true }];
        for tidied in tidies() {
            all.extend([Outcome::Quit { tidied }, Outcome::Stopped { tidied }]);
        }
        for how in [How::Fresh, How::Updated, How::Intact] {
            for shortcut in [false, true] {
                for launched in [false, true] {
                    all.push(Outcome::Installed { version: VERSION, how, shortcut, launched });
                }
            }
        }
        all.extend(refusals().into_iter().map(Outcome::Refused));
        all
    }

    /// Tout ce qu'il peut dire, hors du déroulé.
    fn everything_said() -> Vec<String> {
        let mut said: Vec<String> = outcomes().iter().map(Outcome::say).collect();
        said.extend(
            [
                say::WAITING,
                say::LOOKING,
                say::CHECKING,
                say::VERIFYING,
                say::SHORTCUT,
                say::HOOK_FOLLOW,
                say::UNPLUG,
                say::SHORTCUT_REMOVE,
                say::REMOVING,
                say::RESTORED_ASIDE,
                say::RESTORE_FAILED,
                say::SHORTCUT_FOREIGN,
                say::SHORTCUT_FAILED,
                say::SHORTCUT_REMOVE_FOREIGN,
                say::SHORTCUT_REMOVE_FAILED,
                say::HOOK_FOLLOW_FAILED,
                say::UNPLUG_FAILED,
                say::LAUNCH_FAILED,
                say::LAUNCH_FAILED_NO_SHORTCUT,
                say::OLD_NOT_REMOVED,
                say::ASIDES_NOT_REMOVED,
            ]
            .map(str::to_owned),
        );
        said.extend([say::downloading(VERSION), say::putting_in_place(VERSION)]);
        for count in [1, 2, 66] {
            said.extend([say::keeping(count), say::left_alone(count), say::kept_aside(count)]);
        }
        for question in [Question::fresh(), Question::installed(VERSION), Question::launch()] {
            said.push(question.text.clone());
            said.extend(question.choices.iter().map(|choice| choice.label().to_owned()));
        }
        said
    }

    #[test]
    fn its_phrases_are_plain_and_never_name_a_command() {
        let mut said = everything_said();
        // et ce qu'il a dit dans chaque déroulé de bout en bout
        for (mut world, answers) in [
            (Fake::new(), vec![Some(Choice::Install), Some(Choice::Launch)]),
            (Fake::installed("0.3.0", b"a", b"b"), vec![Some(Choice::Update), Some(Choice::NotNow)]),
            (Fake::installed("0.3.0", b"a", b"b"), vec![Some(Choice::Uninstall)]),
        ] {
            let (_, front) = play(&mut world, &answers);
            said.extend(front.said());
        }
        for text in &said {
            assert!(!text.trim().is_empty(), "une phrase vide");
            assert!(!text.contains('\n'), "une ligne : {text}");
            for command in [
                "capri ",
                "capri.exe",
                "capri-hook",
                "hook install",
                "hook uninstall",
                "--",
                "tools/",
                ".sh",
                ".ps1",
                "cmd",
                "powershell",
                "PowerShell",
                "http",
                "`",
                "\\",
                "%LOCALAPPDATA%",
                "AppData",
                "github",
                "GitHub",
                "winget",
                "sudo",
                "caché",
            ] {
                assert!(!text.contains(command), "« {command} » dans : {text}");
            }
            assert!(text.chars().count() <= 220, "courte : {text}");
        }
        // « je n'ai rien changé » n'est dit que si rien n'a été fait au lancement
        for tidied in tidies() {
            for outcome in [Outcome::Quit { tidied }, Outcome::Stopped { tidied }] {
                assert_eq!(outcome.say().contains("rien changé"), tidied.is_nothing(), "{}", outcome.say());
            }
        }
        // le menu de Capri nomme bien ainsi sa ligne, sous Windows aussi (aucune condition de
        // système autour d'elle)
        let menu = include_str!("../../../capri-app/src/menu.rs");
        assert!(menu.contains(r#"MenuItem::new("Brancher Claude Code", true, None)"#));
        assert!(say::HOOK_FOLLOW_FAILED.contains("« Brancher Claude Code »"));
    }

    #[test]
    fn each_refusal_has_its_sentence_and_a_journal_line_without_an_address() {
        for refusal in refusals() {
            let said = refusal.say();
            assert!(said.ends_with(['.', '!']), "{said}");
            let line = refusal.for_log();
            assert!(!line.is_empty());
            assert!(!line.contains("://") && !line.contains('?') && !line.contains('\\'), "{line}");
            assert!(!line.contains("Capri.app"), "{line}");
        }
        for outcome in outcomes() {
            let line = outcome.for_log();
            assert!(!line.is_empty() && !line.contains("://"), "{line}");
            assert_eq!(
                outcome.succeeded(),
                matches!(
                    outcome,
                    Outcome::Quit { .. } | Outcome::Installed { .. } | Outcome::Uninstalled { .. }
                )
            );
        }
        // chaque sorte de refus a sa phrase à elle
        let kinds = kinds();
        let sentences: std::collections::HashSet<String> = kinds.iter().map(Refusal::say).collect();
        assert_eq!(sentences.len(), kinds.len(), "deux refus disent la même chose");
        // un installeur trop ancien en demande un plus récent ; un installeur plus récent que la
        // version publiée ne le fait pas
        let bundle = |published, installed| Refusal::NotInstallable {
            latest: VERSION,
            why: Obstacle::Bundle { published, installed },
        };
        assert!(bundle(4, 3).say().contains("installeur plus récent"));
        assert!(!bundle(2, 3).say().contains("télécharge"));
        assert!(bundle(2, 3).say().contains("plus récent que la dernière version publiée"));
        // seule « Aside » promet de remettre l'ancienne
        assert!(Refusal::Swap(Left::Aside).say().contains("je la remettrai"));
        assert!(!Refusal::Swap(Left::Blocked).say().contains("remettrai"));
        // une désinstallation inachevée dit si Claude Code a déjà été débranché
        for running in [false, true] {
            let said = Refusal::Remove { running, unplugged: true }.say();
            assert!(said.contains("« Brancher Claude Code »"), "{said}");
            assert!(!Refusal::Remove { running, unplugged: false }.say().contains("Brancher"));
        }
        // la conclusion d'une désinstallation dit ce qui est gardé
        assert!(
            Outcome::Uninstalled { asides: false }
                .say()
                .contains("Tes réglages, son journal et tes clés restent")
        );
        assert_eq!(
            Refusal::Running.say(),
            "Capri tourne encore. Quitte Capri par son menu, puis relance-moi."
        );
    }
}
