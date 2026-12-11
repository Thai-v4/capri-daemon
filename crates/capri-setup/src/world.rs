//! L'exécutant de l'installeur (`World`) : chaque méthode est un ordre du cœur, exécuté tel quel,
//! sans décision. Le disque par la bibliothèque standard ; le réseau par `capri_net::update` ; le
//! système par `capri_platform::setup` (sous Windows) ; le journal par [`crate::journal`].
//!
//! Ce que le cœur attend, et comment c'est tenu :
//! - **le verrou d'instance** ([`World::lock`]) : sous Windows, le mutex nommé de
//!   `capri_platform::setup::lock_instance` (rien sur le disque, rendu par le système si le
//!   processus meurt) ;
//! - **renommer sans jamais remplacer** ([`World::rename`]) : sous Windows,
//!   `capri_platform::setup::rename_no_replace` (`MoveFileExW` sans `MOVEFILE_REPLACE_EXISTING`) ;
//!   jamais `std::fs::rename` ;
//! - **retirer un dossier sans suivre un lien, sa marque en dernier** ([`World::remove_folder`]) :
//!   [`crate::tree::remove_folder`] ;
//! - **un arrêt qui ne quitte jamais de lui-même** ([`World::stop_requested`]) : le drapeau que
//!   lève le gestionnaire de Ctrl+C (`capri_platform::setup::interrupted`), lu ici et passé au
//!   téléchargement ;
//! - **un programme lancé est borné, jamais tué** ([`World::run_program`], [`RUN_LIMIT`]) : pas
//!   fini à temps, c'est un échec, et il peut tourner encore. Rien ne tue ni ne signale un
//!   processus, nulle part ; sous Windows, il n'est pas attaché à la console de l'installeur
//!   (`CREATE_NO_WINDOW`) : un Ctrl+C ne le tue pas ;
//! - **un refus passager de Windows** au renommage et au retrait (un antivirus qui ouvre le
//!   programme tout juste téléchargé) est retenté, deux secondes au plus ([`RETRIES`]).
//!
//! Ses propres lignes de journal ne disent qu'un ordre et un code d'erreur du système (ou sa
//! sorte), jamais un chemin.
//!
//! Ailleurs que sous Windows, des exécutants de repli en std sûr ([`elsewhere`]) font tourner le
//! même déroulé dans les essais : **ce n'est pas le produit**.

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use capri_chat::update::Failure;
use capri_chat::update::Route;
use capri_chat::update::digest::{self, Hasher};
use capri_chat::update::setup::{Failed, Item, Lock, Seen, Shortcut, ShortcutError, Usage, World};
use capri_core::setup::MAX_MARK_BYTES;
use capri_net::update::{DownloadLimits, Expected, Limits};

use crate::journal::SetupLog;
use crate::tree;

#[cfg(not(windows))]
use elsewhere as here;
#[cfg(windows)]
use system as here;

/// Le temps laissé à un programme lancé et attendu (`capri.exe hook …`) : au-delà, c'est un échec,
/// et il n'est pas arrêté.
pub const RUN_LIMIT: Duration = Duration::from_secs(30);
/// Entre deux regards sur sa fin.
const RUN_POLL: Duration = Duration::from_millis(50);
/// Une attente s'interrompt dès qu'un arrêt est demandé : regardé à ce rythme.
const WAIT_SLICE: Duration = Duration::from_millis(100);

/// Sous Windows : `CREATE_NO_WINDOW` (« Process Creation Flags » : 0x08000000, « The process is a
/// console application that is being run without a console window »). Le programme lancé et
/// attendu (`capri.exe hook …`) n'est ainsi **pas attaché à la console de l'installeur** : d'après
/// « CTRL+C and CTRL+BREAK Signals », ces signaux vont « to all console processes that are attached
/// to the console », et `capri.exe` n'a pas de gestionnaire. Sans ce drapeau, un Ctrl+C pendant
/// l'étape du hook le tuerait : en désinstallation, le dossier serait retiré quand même et
/// `settings.json` resterait branché sur un programme qui n'existe plus. (Pas `DETACHED_PROCESS` :
/// la même page dit que les deux drapeaux ne se combinent pas, et l'un suffit.)
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Sous Windows, un renommage ou un retrait refusé par `ERROR_ACCESS_DENIED` (5) ou
/// `ERROR_SHARING_VIOLATION` (32) est souvent passager (un antivirus qui ouvre le `capri.exe` tout
/// juste téléchargé) : il est retenté, [`RETRIES`] fois au plus, espacées de [`RETRY_EVERY`]
/// (deux secondes en tout). Renommer reste sans jamais remplacer.
#[cfg(windows)]
const PASSING_CODES: [i32; 2] = [5, 32];
/// Combien de nouvelles tentatives, au plus.
pub const RETRIES: u32 = 8;
/// Entre deux tentatives.
pub const RETRY_EVERY: Duration = Duration::from_millis(250);

/// Le verrou d'instance n'a pas pu être pris (une autre erreur que « déjà pris »).
#[derive(Debug)]
pub struct LockFailed;

/// Le programme témoin d'une répétition : lancé à la place du programme installé.
#[derive(Clone, Debug)]
pub struct Witness {
    /// `capri-setup` lui-même (version de débogage).
    pub program: PathBuf,
    /// Le fichier où il note ce qu'on lui demande.
    pub journal: PathBuf,
}

/// Ce qu'une répétition change de l'exécutant.
#[derive(Clone, Debug)]
pub struct Rehearsing {
    /// Ajouté au nom du verrou d'instance.
    pub lock_tag: String,
    /// Le dossier du fichier de verrou de repli, ailleurs que sous Windows (le dossier d'essai :
    /// retiré avec lui, rien ne traîne dans le dossier temporaire). Sous Windows, le verrou est un
    /// mutex nommé, sans fichier.
    pub lock_dir: PathBuf,
    /// Le témoin, lancé à la place du programme installé ; sans lui, rien n'est lancé.
    pub witness: Option<Witness>,
}

/// L'exécutant.
pub struct Executor<'a> {
    stop: &'a AtomicBool,
    journal: Arc<Mutex<SetupLog>>,
    lock_tag: Option<String>,
    lock_dir: Option<PathBuf>,
    held: Option<here::Held>,
    /// Une répétition : le programme installé n'est jamais lancé (seulement le témoin, s'il y en a
    /// un).
    rehearsal: bool,
    witness: Option<Witness>,
}

impl<'a> Executor<'a> {
    /// Le vrai : `stop`, le drapeau de l'arrêt demandé ; `journal`, la place de `setup.log`.
    pub fn new(stop: &'a AtomicBool, journal: Option<PathBuf>) -> Self {
        Self {
            stop,
            journal: Arc::new(Mutex::new(SetupLog::new(journal))),
            lock_tag: None,
            lock_dir: None,
            held: None,
            rehearsal: false,
            witness: None,
        }
    }

    /// Celui d'une répétition : son verrou porte `lock_tag` en plus ; le programme installé n'est
    /// jamais lancé, le témoin l'est à sa place s'il y en a un.
    pub fn rehearsal(stop: &'a AtomicBool, journal: Option<PathBuf>, rehearsing: Rehearsing) -> Self {
        Self {
            stop,
            journal: Arc::new(Mutex::new(SetupLog::new(journal))),
            lock_tag: Some(rehearsing.lock_tag),
            lock_dir: Some(rehearsing.lock_dir),
            held: None,
            rehearsal: true,
            witness: rehearsing.witness,
        }
    }

    /// Le journal, partagé avec le crochet de panique (`journal::watch_panics`).
    pub fn journal(&self) -> Arc<Mutex<SetupLog>> {
        Arc::clone(&self.journal)
    }

    /// Une ligne du journal (le verrou du journal n'est tenu que le temps d'écrire).
    fn line(&self, text: &str) {
        if let Ok(mut journal) = self.journal.lock() {
            journal.line(text);
        }
    }

    /// Une ligne de l'exécutant : un ordre qui a échoué, et le code du système (jamais un chemin).
    fn failed(&mut self, what: &str, err: &io::Error) {
        let why =
            err.raw_os_error().map_or_else(|| format!("{:?}", err.kind()), |code| format!("code {code}"));
        self.line(&format!("exécutant : {what} impossible ({why})"));
    }

    /// `act`, retenté sous Windows sur un refus passager ([`RETRIES`], [`RETRY_EVERY`]) ; une
    /// ligne au journal quand il a fallu s'y reprendre (des nombres seulement).
    fn patiently(&mut self, what: &str, mut act: impl FnMut() -> io::Result<()>) -> io::Result<()> {
        let mut tries = 0u32;
        loop {
            let done = act();
            let passing =
                cfg!(windows) && done.as_ref().err().and_then(io::Error::raw_os_error).is_some_and(passing);
            if !passing || tries >= RETRIES {
                if tries > 0 {
                    let end = if done.is_ok() { "réussi" } else { "toujours refusé" };
                    self.line(&format!("exécutant : {what} {end} après {} tentative(s)", tries + 1));
                }
                return done;
            }
            tries += 1;
            std::thread::sleep(RETRY_EVERY);
        }
    }

    /// Le programme à lancer à la place de `program` pendant une répétition, et ses arguments.
    fn rehearsed(&mut self, program: &Path, args: &[&str]) -> Option<(PathBuf, Vec<String>)> {
        let Some(witness) = &self.witness else {
            self.line("exécutant : répétition sans témoin, le programme installé n'est pas lancé");
            return None;
        };
        let mut all = vec![crate::witness::ARG.to_owned(), witness.journal.to_string_lossy().into_owned()];
        all.push(program.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default());
        all.extend(args.iter().map(|arg| (*arg).to_owned()));
        Some((witness.program.clone(), all))
    }
}

impl Drop for Executor<'_> {
    /// Une sortie sans `unlock` (une panique, un retour anticipé) rend le verrou de la même façon.
    fn drop(&mut self) {
        if let Some(held) = self.held.take() {
            here::release(&held);
        }
    }
}

impl World for Executor<'_> {
    fn lock(&mut self, name: &str) -> Lock {
        let name = match &self.lock_tag {
            Some(tag) => format!("{name}-{tag}"),
            None => name.to_owned(),
        };
        match here::lock(&name, self.lock_dir.as_deref()) {
            Ok(Some(held)) => {
                self.held = Some(held);
                Lock::Held
            }
            Ok(None) => Lock::Taken,
            // rien au journal : le verrou n'est pas tenu
            Err(LockFailed) => Lock::Failed,
        }
    }

    fn unlock(&mut self) {
        if let Some(held) = self.held.take() {
            here::release(&held);
        }
    }

    fn stop_requested(&mut self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn wait(&mut self, how_long: Duration) {
        let until = Instant::now() + how_long;
        while !self.stop.load(Ordering::SeqCst) {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            std::thread::sleep(left.min(WAIT_SLICE));
        }
    }

    fn log(&mut self, line: &str) {
        self.line(line);
    }

    fn usage(&mut self, program: &Path) -> Usage {
        here::usage(program)
    }

    fn fetch(&mut self, url: &str, route: &Route) -> Result<Vec<u8>, Failure> {
        capri_net::update::fetch(route, url, Limits::default())
    }

    fn download(&mut self, item: &Item, to: &Path) -> Result<(), Failure> {
        let file = match OpenOptions::new().write(true).create_new(true).open(to) {
            Ok(file) => file,
            Err(err) => {
                self.failed("création d'un fichier à télécharger", &err);
                return Err(Failure::Disk);
            }
        };
        let limits = if item.piece.is_image() { DownloadLimits::image() } else { DownloadLimits::default() };
        let expected = Expected { size: item.size, sha256: &item.sha256 };
        capri_net::update::download(&item.route, &item.url, expected, file, to, limits, self.stop)
    }

    fn examine(&mut self, path: &Path) -> Seen {
        let meta = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Seen::Absent,
            Err(_) => return Seen::Unreadable,
        };
        let kind = meta.file_type();
        if kind.is_symlink() {
            Seen::Link
        } else if kind.is_dir() {
            Seen::Folder
        } else if kind.is_file() {
            hash(path).map_or(Seen::Unreadable, |(size, sha256)| Seen::File { size, sha256 })
        } else {
            Seen::Other
        }
    }

    fn read_mark(&mut self, path: &Path) -> Option<Vec<u8>> {
        let meta = std::fs::symlink_metadata(path).ok()?;
        if !meta.file_type().is_file() || meta.len() > MAX_MARK_BYTES as u64 {
            return None;
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path).ok()?.take(MAX_MARK_BYTES as u64 + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() <= MAX_MARK_BYTES).then_some(bytes)
    }

    fn list(&mut self, folder: &Path) -> Option<Vec<String>> {
        let entries = std::fs::read_dir(folder).ok()?;
        let mut names = Vec::new();
        for entry in entries {
            // un nom qui n'est pas de l'UTF-8 est sauté (permis par le contrat)
            if let Ok(name) = entry.ok()?.file_name().into_string() {
                names.push(name);
            }
        }
        Some(names)
    }

    fn make_dir(&mut self, path: &Path) -> Result<(), Failed> {
        std::fs::create_dir(path).map_err(|err| {
            self.failed("création d'un dossier", &err);
            Failed
        })
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Failed> {
        let mut file = match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(file) => file,
            Err(err) => {
                self.failed("création d'un fichier", &err);
                return Err(Failed);
            }
        };
        if let Err(err) = file.write_all(bytes).and_then(|()| file.flush()) {
            drop(file);
            // créé par nous : retiré, rien d'incomplet ne reste
            let _ = std::fs::remove_file(path);
            self.failed("écriture d'un fichier", &err);
            return Err(Failed);
        }
        Ok(())
    }

    fn copy(&mut self, from: &Path, to: &Path) -> Result<(), Failed> {
        // un fichier ordinaire seulement, jamais à travers un lien, jamais par-dessus quoi que ce soit
        if !std::fs::symlink_metadata(from).is_ok_and(|meta| meta.file_type().is_file()) {
            self.line("exécutant : copie d'autre chose qu'un fichier ordinaire refusée");
            return Err(Failed);
        }
        let copied = (|| -> io::Result<()> {
            let mut source = std::fs::File::open(from)?;
            let mut target = OpenOptions::new().write(true).create_new(true).open(to)?;
            let copied = io::copy(&mut source, &mut target).and_then(|_| target.flush());
            if copied.is_err() {
                drop(target);
                let _ = std::fs::remove_file(to);
            }
            copied
        })();
        copied.map_err(|err| {
            self.failed("copie d'un fichier", &err);
            Failed
        })
    }

    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), Failed> {
        self.patiently("renommage", || here::rename(from, to)).map_err(|err| {
            self.failed("renommage", &err);
            Failed
        })
    }

    fn remove_file(&mut self, path: &Path) -> Result<(), Failed> {
        self.patiently("retrait d'un fichier", || std::fs::remove_file(path)).map_err(|err| {
            self.failed("retrait d'un fichier", &err);
            Failed
        })
    }

    fn remove_folder(&mut self, folder: &Path, mark: &str) -> Result<(), Failed> {
        // une reprise continue où le retrait s'était arrêté : la marque reste en dernier ; le
        // dossier resté, sa marque est récrite (`tree`), sinon on le dit
        let mut lost = false;
        let removed = self.patiently("retrait d'un dossier", || {
            tree::remove_folder(folder, mark).map_err(|unremoved| {
                lost = unremoved.mark_lost;
                unremoved.error
            })
        });
        if lost {
            self.line("exécutant : dossier resté vide, sa marque n'a pas pu être récrite");
        }
        removed.map_err(|err| {
            self.failed("retrait d'un dossier", &err);
            Failed
        })
    }

    fn write_shortcut(&mut self, shortcut: &Shortcut) -> Result<(), ShortcutError> {
        if let Err(err) = std::fs::create_dir_all(&shortcut.folder) {
            self.failed("création du dossier du menu Démarrer", &err);
            return Err(ShortcutError::Failed);
        }
        here::write_shortcut(shortcut).inspect_err(|err| self.shortcut_failed("écriture", *err))
    }

    fn remove_shortcut(&mut self, shortcut: &Shortcut) -> Result<(), ShortcutError> {
        here::remove_shortcut(shortcut).inspect_err(|err| self.shortcut_failed("retrait", *err))
    }

    fn run_program(&mut self, program: &Path, args: &[&str]) -> Result<(), Failed> {
        let (program, args) = if self.rehearsal {
            self.rehearsed(program, args).ok_or(Failed)?
        } else {
            (program.to_owned(), args.iter().map(|arg| (*arg).to_owned()).collect())
        };
        let mut command = Command::new(&program);
        command.args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // pas attaché à la console de l'installeur : un Ctrl+C ne le tue pas (voir CREATE_NO_WINDOW)
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
        let started = command.spawn();
        let mut child = match started {
            Ok(child) => child,
            Err(err) => {
                self.failed("lancement d'un programme", &err);
                return Err(Failed);
            }
        };
        let until = Instant::now() + RUN_LIMIT;
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => {
                    let code =
                        status.code().map_or_else(|| "sans code".to_owned(), |code| format!("code {code}"));
                    self.line(&format!("exécutant : le programme lancé a fini en échec ({code})"));
                    return Err(Failed);
                }
                Ok(None) if Instant::now() >= until => {
                    // jamais arrêté : il peut tourner encore, le cœur regarde ensuite si les
                    // programmes sont libres avant d'y toucher
                    self.line(&format!(
                        "exécutant : le programme lancé n'a pas fini en {} s, il n'est pas arrêté",
                        RUN_LIMIT.as_secs()
                    ));
                    return Err(Failed);
                }
                Ok(None) => std::thread::sleep(RUN_POLL),
                Err(err) => {
                    self.failed("attente d'un programme", &err);
                    return Err(Failed);
                }
            }
        }
    }

    fn launch(&mut self, program: &Path) -> Result<(), Failed> {
        let (program, args) = if self.rehearsal {
            self.rehearsed(program, &[]).ok_or(Failed)?
        } else {
            (program.to_owned(), Vec::new())
        };
        here::start(&program, &args).map_err(|err| {
            self.failed("lancement de Capri", &err);
            Failed
        })
    }
}

impl Executor<'_> {
    fn shortcut_failed(&mut self, what: &str, err: ShortcutError) {
        let why = match err {
            ShortcutError::Foreign => "un autre raccourci est là",
            ShortcutError::Failed => "refusé",
        };
        self.line(&format!("exécutant : {what} du raccourci impossible ({why})"));
    }
}

/// Un code de refus passager, sous Windows ; ailleurs, aucun.
fn passing(code: i32) -> bool {
    #[cfg(windows)]
    return PASSING_CODES.contains(&code);
    #[cfg(not(windows))]
    {
        let _ = code;
        false
    }
}

/// La taille et l'empreinte d'un fichier, lu jusqu'au bout.
fn hash(path: &Path) -> io::Result<(u64, String)> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Hasher::new();
    let (mut buffer, mut size) = (vec![0u8; 64 * 1024], 0u64);
    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                hasher.update(&buffer[..read]);
                size += read as u64;
            }
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(err),
        }
    }
    Ok((size, digest::hex(&hasher.finish())))
}

/// Sous Windows : le système, par `capri_platform::setup`.
#[cfg(windows)]
mod system {
    use std::ffi::OsStr;
    use std::io;
    use std::path::Path;

    use capri_chat::update::setup::{Shortcut, ShortcutError, Usage};
    use capri_platform::setup::{self as platform, Removed, SetupError};

    pub type Held = platform::InstanceLock;

    /// Un mutex nommé : le dossier n'a pas d'usage ici.
    pub fn lock(name: &str, _dir: Option<&std::path::Path>) -> Result<Option<Held>, super::LockFailed> {
        platform::lock_instance(name).map_err(|_| super::LockFailed)
    }

    /// Rien à rendre : le mutex est lâché par `Drop`.
    pub fn release(_held: &Held) {}

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        platform::rename_no_replace(from, to).map_err(to_io)
    }

    pub fn usage(program: &Path) -> Usage {
        match platform::usage(program) {
            Ok(platform::Usage::Free) => Usage::Free,
            Ok(platform::Usage::InUse) => Usage::InUse,
            Ok(platform::Usage::Absent) => Usage::Absent,
            Ok(platform::Usage::NotAFile) => Usage::NotAFile,
            Ok(platform::Usage::Failed(code)) => Usage::Failed(code),
            Err(err) => Usage::Failed(code_of(&err)),
        }
    }

    fn link(shortcut: &Shortcut) -> platform::Shortcut {
        platform::Shortcut {
            target: shortcut.target.clone(),
            working_dir: shortcut.working_dir.clone(),
            description: shortcut.description.to_owned(),
        }
    }

    fn refusal(err: &SetupError) -> ShortcutError {
        match err {
            SetupError::Foreign(_) => ShortcutError::Foreign,
            _ => ShortcutError::Failed,
        }
    }

    pub fn write_shortcut(shortcut: &Shortcut) -> Result<(), ShortcutError> {
        platform::write_shortcut(&shortcut.folder, shortcut.name, &link(shortcut), &shortcut.ours)
            .map(|_| ())
            .map_err(|err| refusal(&err))
    }

    pub fn remove_shortcut(shortcut: &Shortcut) -> Result<(), ShortcutError> {
        match platform::remove_shortcut(&shortcut.folder, shortcut.name, &shortcut.ours) {
            Ok(Removed::Removed | Removed::NothingThere) => Ok(()),
            Err(err) => Err(refusal(&err)),
        }
    }

    pub fn start(program: &Path, args: &[String]) -> io::Result<()> {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        platform::start_detached(program, &args).map(|_| ()).map_err(to_io)
    }

    /// Le code du système d'un refus, ou `u32::MAX` s'il n'en a pas.
    fn code_of(err: &SetupError) -> u32 {
        match err {
            SetupError::System { code, .. } => *code,
            SetupError::Io { source, .. } => source.raw_os_error().map_or(u32::MAX, |code| code as u32),
            _ => u32::MAX,
        }
    }

    /// Une erreur d'entrée-sortie qui ne porte que le code (jamais le chemin du refus).
    fn to_io(err: SetupError) -> io::Error {
        match code_of(&err) {
            u32::MAX => io::Error::other("refusé"),
            code => io::Error::from_raw_os_error(code as i32),
        }
    }
}

/// **Pas le produit** : ailleurs que sous Windows, de quoi faire tourner le déroulé dans les
/// essais, en std sûr. Le verrou : un fichier verrouillé (`File::try_lock`) dans le dossier de la
/// répétition (sinon le dossier temporaire, qui existe toujours), libéré par le système si le processus meurt. Le renommage :
/// refusé si la place est prise, puis `std::fs::rename` (entre les deux, la garantie de Windows
/// manque ; et `rename(2)` remplacerait un dossier vide). Un programme en cours d'utilisation ne
/// se voit pas : libre, ou absent. Le raccourci : un fichier texte qui nomme sa cible.
#[cfg(not(windows))]
pub mod elsewhere {
    use std::fs::{File, OpenOptions, TryLockError};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use capri_chat::update::setup::{Shortcut, ShortcutError, Usage};

    pub type Held = File;

    /// La première ligne d'un raccourci d'essai.
    pub const SHORTCUT_HEADER: &str = "capri-setup : raccourci d'essai, pas un vrai raccourci";

    /// Un fichier verrouillé dans `dir` (celui d'une répétition, créé s'il manque), sinon dans le
    /// dossier temporaire. Il n'est jamais retiré ici : un autre processus pourrait être en train de
    /// le prendre.
    pub fn lock(name: &str, dir: Option<&Path>) -> Result<Option<Held>, super::LockFailed> {
        let dir = match dir {
            Some(dir) => {
                std::fs::create_dir_all(dir).map_err(|_| super::LockFailed)?;
                dir.to_owned()
            }
            None => std::env::temp_dir(),
        };
        let path = dir.join(name);
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path);
        let file = file.map_err(|_| super::LockFailed)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(_)) => Err(super::LockFailed),
        }
    }

    /// Rend le verrou, puis (par l'appelant) lâche le fichier. Lâcher le fichier ne suffit pas : un
    /// verrou `flock` appartient à la description de fichier ouverte, pas au descripteur. Si un
    /// autre fil du processus lance un programme au même moment, l'enfant tout juste créé tient une
    /// copie du descripteur jusqu'à son `exec`, et le verrou survit à la fermeture par le parent :
    /// le lancement suivant le trouverait pris. `File::unlock` (`flock(LOCK_UN)`) le libère pour
    /// toutes les copies. Erreur ignorée : le fichier va être lâché de toute façon.
    pub fn release(held: &Held) {
        let _ = held.unlock();
    }

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        match std::fs::symlink_metadata(to) {
            Ok(_) => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => std::fs::rename(from, to),
            Err(err) => Err(err),
        }
    }

    pub fn usage(program: &Path) -> Usage {
        match std::fs::symlink_metadata(program) {
            Ok(meta) if meta.file_type().is_file() => Usage::Free,
            Ok(_) => Usage::NotAFile,
            Err(err) if err.kind() == io::ErrorKind::NotFound => Usage::Absent,
            Err(err) => Usage::Failed(err.raw_os_error().map_or(u32::MAX, |code| code as u32)),
        }
    }

    pub fn shortcut_file(shortcut: &Shortcut) -> PathBuf {
        shortcut.folder.join(format!("{}.lnk", shortcut.name))
    }

    /// Ce qu'il y a à la place : rien, le nôtre, ou autre chose.
    fn look(file: &Path, ours: &Path) -> Result<Option<bool>, ShortcutError> {
        match std::fs::symlink_metadata(file) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(ShortcutError::Failed),
            Ok(meta) if !meta.file_type().is_file() => Ok(Some(false)),
            Ok(_) => {
                let text = std::fs::read_to_string(file).unwrap_or_default();
                let mut lines = text.lines();
                let ours = lines.next() == Some(SHORTCUT_HEADER)
                    && lines.next().is_some_and(|target| {
                        let target = Path::new(target);
                        target.starts_with(ours) && target != ours
                    });
                Ok(Some(ours))
            }
        }
    }

    pub fn write_shortcut(shortcut: &Shortcut) -> Result<(), ShortcutError> {
        let file = shortcut_file(shortcut);
        if look(&file, &shortcut.ours)? == Some(false) {
            return Err(ShortcutError::Foreign);
        }
        let text = format!("{SHORTCUT_HEADER}\n{}\n", shortcut.target.display());
        std::fs::write(&file, text).map_err(|_| ShortcutError::Failed)
    }

    pub fn remove_shortcut(shortcut: &Shortcut) -> Result<(), ShortcutError> {
        let file = shortcut_file(shortcut);
        match look(&file, &shortcut.ours)? {
            None => Ok(()),
            Some(false) => Err(ShortcutError::Foreign),
            Some(true) => std::fs::remove_file(&file).map_err(|_| ShortcutError::Failed),
        }
    }

    /// Lancé sans être attendu, entrée et sorties nulles.
    pub fn start(program: &Path, args: &[String]) -> io::Result<()> {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
    }
}
