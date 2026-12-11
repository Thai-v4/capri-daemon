//! Le journal de l'installeur, `setup.log` (sa place : `capri_claude::places::setup_log_file`, à
//! côté de `capri.log`). Il n'écrit que les lignes que le cœur lui donne (`World::log` : des
//! étapes, des hôtes, des chemins relatifs à l'installation et des nombres) et celles de
//! l'exécutant (des codes d'erreur du système, jamais un chemin), chacune précédée de l'heure en
//! temps universel.
//!
//! Les mêmes garanties que le journal de l'app (`capri-app`, `journal.rs`) :
//! - **rien avant le verrou d'instance** : le fichier ne s'ouvre qu'à la première ligne, et le
//!   cœur n'en donne aucune tant que le verrou n'est pas tenu (le fichier est alors celui de
//!   l'autre installeur) ;
//! - **borné** : deux fichiers au plus, `setup.log` et [`PREVIOUS_NAME`], chacun d'au plus
//!   `capri_core::journal::MAX_BYTES` octets (la décision et la ligne trop longue rognée :
//!   `capri_core::journal`) ;
//! - **réservé à l'utilisateur** : le dossier créé en `0700`, le fichier en `0600` (resserré s'il
//!   existait) sous Unix ; sous Windows, les droits du dossier de l'utilisateur. Jamais écrit à
//!   travers un lien ni par-dessus autre chose qu'un fichier ordinaire (`create_new`, et la
//!   comparaison avant chaque ligne) ;
//! - **jamais une panne** : au moindre problème, il cesse d'écrire, le dit une fois sur la sortie
//!   d'erreur, et l'installeur continue ; jamais de panique ;
//! - chaque ligne écrite tout de suite, d'un seul `write`.
//!
//! **Une panique** ([`watch_panics`]) y écrit son emplacement et le nom de son fil, **jamais son
//! message** (arbitraire : il ne peut pas être relu contre les interdits du journal), sans jamais
//! attendre le verrou du journal (s'il est tenu, rien), et seulement si le journal est déjà
//! ouvert (donc le verrou d'instance tenu). Le message part sur la sortie d'erreur, par le
//! crochet d'avant, comme pour l'app.
//!
//! Il ne le relit jamais, et rien n'en part nulle part. L'heure est calculée ici (le calendrier
//! civil depuis le nombre de jours écoulés depuis 1970), sans dépendance de plus.

use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{SystemTime, UNIX_EPOCH};

use capri_core::journal::{self, MAX_BYTES};

/// Le fichier précédent, à côté du courant.
pub const PREVIOUS_NAME: &str = "setup.old.log";

/// Le journal : pas encore ouvert, ouvert, ou éteint (pas de place connue, ou une panne).
pub struct SetupLog {
    state: State,
    /// Où dire qu'il cesse d'écrire.
    complaints: Box<dyn Write + Send>,
}

enum State {
    Waiting(PathBuf),
    Open(LogFile),
    Off,
}

impl SetupLog {
    /// Le journal `path`, ouvert à sa première ligne ; `None` : pas de journal.
    pub fn new(path: Option<PathBuf>) -> Self {
        Self::with_complaints(path, Box::new(io::stderr()))
    }

    fn with_complaints(path: Option<PathBuf>, complaints: Box<dyn Write + Send>) -> Self {
        Self { state: path.map_or(State::Off, State::Waiting), complaints }
    }

    /// Le fichier est-il ouvert (une première ligne écrite, et pas de panne depuis) ?
    pub fn is_open(&self) -> bool {
        matches!(self.state, State::Open(_))
    }

    /// Écrit `text` (une ligne, sans son saut), précédée de l'heure.
    pub fn line(&mut self, text: &str) {
        self.line_at(text, SystemTime::now());
    }

    fn line_at(&mut self, text: &str, now: SystemTime) {
        if let State::Waiting(path) = &self.state {
            self.state = match LogFile::open(path, MAX_BYTES) {
                Ok(file) => State::Open(file),
                Err(err) => {
                    self.stop(&err);
                    return;
                }
            };
        }
        let State::Open(file) = &mut self.state else { return };
        let seconds = now.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
        let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let line = format!("[{}] {text}\n", utc(seconds));
        if let Err(err) = file.append(line.as_bytes()) {
            self.stop(&err);
        }
    }

    fn stop(&mut self, err: &io::Error) {
        self.state = State::Off;
        let _ = writeln!(self.complaints, "(le journal de l'installeur ne s'écrit plus : {err})");
    }
}

/// Pose le crochet de panique : la ligne de [`record_panic`] dans `journal` (et, si elle est
/// écrite, [`panic_noted`]), puis le crochet d'avant (le message sur la sortie d'erreur).
pub fn watch_panics(journal: Arc<Mutex<SetupLog>>) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        if record_panic(&journal, info.location(), thread.name()) {
            PANIC_NOTED.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        previous(info);
    }));
}

/// Une panique a-t-elle été écrite au journal (par le crochet de [`watch_panics`]) ?
static PANIC_NOTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Une panique a-t-elle vraiment été écrite au journal ? Ce qui s'affiche n'en parle que si oui.
pub fn panic_noted() -> bool {
    PANIC_NOTED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Écrit la ligne d'une panique : son emplacement et son fil, jamais son message. Rien si le
/// journal est tenu (sans attendre), empoisonné, pas encore ouvert ou éteint. Rend si elle a
/// vraiment été écrite.
pub fn record_panic(
    journal: &Mutex<SetupLog>,
    location: Option<&std::panic::Location<'_>>,
    thread: Option<&str>,
) -> bool {
    let mut journal = match journal.try_lock() {
        Ok(journal) => journal,
        Err(TryLockError::WouldBlock | TryLockError::Poisoned(_)) => return false,
    };
    if !journal.is_open() {
        return false;
    }
    let place = location.map_or_else(
        || "emplacement inconnu".to_owned(),
        |at| format!("{}:{}:{}", at.file(), at.line(), at.column()),
    );
    journal.line(&format!("panique ({place}, fil « {} »)", thread.unwrap_or("sans nom")));
    // écrite, si le journal ne s'est pas éteint en l'écrivant
    journal.is_open()
}

/// `secondes` depuis 1970 en temps universel : `AAAA-MM-JJTHH:MM:SSZ`, comme `env_logger`.
pub fn utc(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil(days);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// La date du calendrier grégorien du jour `days` après le 1er janvier 1970. Les années sont
/// comptées en ères de 400 ans (146 097 jours), qui se répètent exactement ; dans une ère, l'année
/// commence au 1er mars, pour que le jour bissextile tombe à la fin.
fn civil(days: u64) -> (u64, u64, u64) {
    // le 1er mars de l'an 0 est 719 468 jours avant le 1er janvier 1970
    let days = days + 719_468;
    let era = days / 146_097;
    let of_era = days % 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day_of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// Le fichier : borné, réservé à l'utilisateur.
struct LogFile {
    path: PathBuf,
    previous: PathBuf,
    max: u64,
    file: Option<File>,
}

impl LogFile {
    fn open(path: &Path, max: u64) -> io::Result<Self> {
        let directory = path
            .parent()
            .filter(|directory| !directory.as_os_str().is_empty())
            .ok_or_else(|| io::Error::other("sa place n'a pas de dossier"))?;
        private_dir(directory)?;
        let mut log =
            Self { path: path.to_owned(), previous: path.with_file_name(PREVIOUS_NAME), max, file: None };
        match look(path)? {
            None => log.file = Some(create(path)?),
            Some(meta) if !meta.file_type().is_file() => {
                return Err(io::Error::other("sa place n'est pas un fichier ordinaire"));
            }
            Some(meta) if journal::must_rotate(meta.len(), 0, max) => log.rotate()?,
            Some(_) => {
                let file = OpenOptions::new().append(true).open(path)?;
                same_file(path, &file)?;
                restrict(&file)?;
                log.file = Some(file);
            }
        }
        Ok(log)
    }

    fn append(&mut self, line: &[u8]) -> io::Result<()> {
        let Some(file) = &self.file else { return Err(io::Error::other("fermé")) };
        let len = same_file(&self.path, file)?;
        let line = journal::clip(line, self.max);
        if journal::must_rotate(len, line.len() as u64, self.max) {
            self.rotate()?;
        }
        let file = self.file.as_mut().ok_or_else(|| io::Error::other("fermé"))?;
        file.write_all(&line)
    }

    /// Le courant devient le précédent (l'ancien précédent, un fichier ordinaire, disparaît).
    fn rotate(&mut self) -> io::Result<()> {
        // fermé avant d'être renommé : Windows refuse parfois de renommer un fichier ouvert
        self.file = None;
        if let Some(meta) = look(&self.previous)?
            && !meta.file_type().is_file()
        {
            return Err(io::Error::other("le fichier précédent n'est pas un fichier ordinaire"));
        }
        std::fs::rename(&self.path, &self.previous)?;
        self.file = Some(create(&self.path)?);
        Ok(())
    }
}

fn look(path: &Path) -> io::Result<Option<Metadata>> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Crée le dossier s'il manque (`0700` sous Unix) ; refuse un lien ou autre chose qu'un dossier.
fn private_dir(directory: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(directory)?;
    match look(directory)? {
        Some(meta) if meta.file_type().is_dir() => Ok(()),
        _ => Err(io::Error::other("son dossier n'est pas un dossier (un lien ?)")),
    }
}

/// Crée le fichier (`0600` sous Unix) ; `create_new` échoue s'il y a déjà quelque chose, lien
/// compris.
fn create(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Le chemin désigne-t-il toujours ce fichier-ci, ordinaire ? Rend sa taille. Sous Windows,
/// seulement qu'il est là et ordinaire (comme le journal de l'app).
fn same_file(path: &Path, file: &File) -> io::Result<u64> {
    let there = std::fs::symlink_metadata(path)?;
    let held = file.metadata()?;
    if !there.file_type().is_file() {
        return Err(io::Error::other("remplacé par autre chose qu'un fichier ordinaire"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (there.dev(), there.ino()) != (held.dev(), held.ino()) {
            return Err(io::Error::other("remplacé par un autre fichier"));
        }
    }
    Ok(held.len())
}

fn restrict(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("capri-setup-journal-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    /// La sortie d'erreur, retenue.
    #[derive(Clone, Default)]
    struct Said(Arc<Mutex<Vec<u8>>>);

    impl Write for Said {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Said {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    #[test]
    fn the_time_is_written_in_universal_time() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z", "un 29 février d'une année divisible par 400");
        assert_eq!(utc(4_107_542_399), "2100-02-28T23:59:59Z", "2100 n'est pas bissextile");
        assert_eq!(utc(4_107_542_400), "2100-03-01T00:00:00Z");
        assert_eq!(utc(1_796_901_045), "2026-12-10T11:10:45Z");
        assert_eq!(utc(1_709_164_800), "2024-02-29T00:00:00Z");
        assert_eq!(utc(1_735_689_599), "2024-12-31T23:59:59Z");
    }

    #[test]
    fn it_opens_at_its_first_line_only_and_writes_each_line_with_its_time() {
        let base = scratch("ligne");
        let path = base.join("logs").join("setup.log");
        let said = Said::default();
        let mut log = SetupLog::with_complaints(Some(path.clone()), Box::new(said.clone()));
        assert!(!path.exists() && !path.parent().unwrap().exists(), "rien avant la première ligne");
        let at = UNIX_EPOCH + Duration::from_secs(1_796_901_045);
        log.line_at("installeur 0.3.0 (bundle 3) : lancé", at);
        log.line_at("une ligne\navec un saut", at);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            "[2026-12-10T11:10:45Z] installeur 0.3.0 (bundle 3) : lancé\n\
             [2026-12-10T11:10:45Z] une ligne avec un saut\n"
        );
        assert!(said.text().is_empty());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
            assert_eq!(
                std::fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        // relancé : il continue le même fichier
        let mut again = SetupLog::with_complaints(Some(path.clone()), Box::new(said.clone()));
        again.line_at("encore", at);
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 3);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_panic_writes_where_never_what_and_never_waits() {
        let base = scratch("panique");
        let path = base.join("setup.log");
        let journal = Mutex::new(SetupLog::with_complaints(Some(path.clone()), Box::new(Said::default())));
        let here = std::panic::Location::caller();
        // pas encore ouvert (le verrou d'instance n'est peut-être pas tenu) : rien
        assert!(!record_panic(&journal, Some(here), Some("main")));
        assert!(!path.exists());
        journal.lock().unwrap().line("installeur : lancé");
        // tenu par ce fil (une panique pendant une écriture) : rien, sans attendre
        {
            let _held = journal.lock().unwrap();
            assert!(!record_panic(&journal, Some(here), Some("main")));
        }
        assert!(record_panic(&journal, Some(here), Some("capri-saisie")));
        assert!(record_panic(&journal, None, None));
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert!(lines[1].contains(&format!("panique ({}:{}:", here.file(), here.line())), "{text}");
        assert!(lines[1].ends_with("fil « capri-saisie »)"), "{text}");
        assert!(lines[2].ends_with("panique (emplacement inconnu, fil « sans nom »)"), "{text}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn it_stays_bounded_to_two_files() {
        let base = scratch("borne");
        let path = base.join("setup.log");
        let mut file = LogFile::open(&path, 100).unwrap();
        for n in 0..50 {
            file.append(format!("ligne {n:02} pour remplir le fichier\n").as_bytes()).unwrap();
        }
        let mut names: Vec<String> = std::fs::read_dir(&base)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["setup.log", "setup.old.log"]);
        assert!(std::fs::metadata(&path).unwrap().len() <= 100);
        assert!(std::fs::metadata(base.join(PREVIOUS_NAME)).unwrap().len() <= 100);
        assert!(std::fs::read_to_string(&path).unwrap().contains("ligne 49"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_place_that_is_not_a_plain_file_is_never_written_and_it_says_so_once() {
        let base = scratch("pas-un-fichier");
        let path = base.join("setup.log");
        std::fs::create_dir(&path).unwrap();
        let said = Said::default();
        let mut log = SetupLog::with_complaints(Some(path.clone()), Box::new(said.clone()));
        log.line("une");
        log.line("deux");
        assert!(path.is_dir());
        assert_eq!(said.text().lines().count(), 1, "dit une fois : {}", said.text());
        #[cfg(unix)]
        {
            let outside = base.join("ailleurs");
            std::fs::write(&outside, b"").unwrap();
            let link = base.join("lien.log");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            let mut log = SetupLog::with_complaints(Some(link), Box::new(Said::default()));
            log.line("une");
            assert_eq!(std::fs::read(&outside).unwrap(), b"", "jamais à travers un lien");
        }
        // sans place : rien, sans un mot
        let mut none = SetupLog::with_complaints(None, Box::new(said.clone()));
        none.line("rien");
        assert_eq!(said.text().lines().count(), 1);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_file_removed_while_writing_stops_the_journal_without_a_panic() {
        let base = scratch("retire");
        let path = base.join("setup.log");
        let said = Said::default();
        let mut log = SetupLog::with_complaints(Some(path.clone()), Box::new(said.clone()));
        log.line("une");
        std::fs::remove_file(&path).unwrap();
        log.line("deux");
        log.line("trois");
        assert!(!path.exists(), "pas recréé");
        assert_eq!(said.text().lines().count(), 1);
        let _ = std::fs::remove_dir_all(&base);
    }
}
