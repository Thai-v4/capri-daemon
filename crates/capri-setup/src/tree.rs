//! Retirer un dossier et tout ce qu'il contient, **sans jamais suivre un lien ni une jonction**,
//! et **sa marque en dernier** (juste avant le dossier lui-même) : un dossier à moitié retiré la
//! garde, et reste reconnu. `std::fs::remove_dir_all` ne garantit pas cet ordre ; ce parcours, en
//! std sûr, le fait.
//!
//! **Les liens.** Chaque entrée est regardée sans suivre de lien (`symlink_metadata`). Sous
//! Windows, d'après la bibliothèque standard (`library/std/src/sys/fs/windows.rs` de Rust
//! 1.100.1, `FileType::new`), `is_symlink` est vrai pour tout point d'analyse dont l'étiquette est
//! un « name surrogate » (le bit `0x20000000`) : les liens symboliques **et les jonctions**
//! (`IO_REPARSE_TAG_MOUNT_POINT`, `0xA0000003`), qui ne sont donc jamais pris pour des dossiers à
//! parcourir. Un lien est retiré lui-même : sous Windows, un lien vers un dossier ou une jonction
//! par `remove_dir` (`RemoveDirectoryW`, dont la page dit qu'il « removes a directory junction,
//! even if the contents of the target are not empty »), un lien vers un fichier par
//! `remove_file` ; ailleurs, tout lien par `remove_file`. Ce qu'il désigne n'est jamais touché.
//!
//! **Limite (une course).** Entre le regard sur une entrée et la descente dans ce dossier, un
//! autre programme qui la remplacerait par une jonction ferait suivre celle-ci : la bibliothèque
//! standard ne permet pas, sans `unsafe`, de descendre par un descripteur déjà ouvert. Ces
//! dossiers sont dans le dossier des programmes de l'utilisateur, où seul lui (et ce qu'il lance)
//! écrit.
//!
//! Au premier échec (un fichier tenu ouvert, un refus), il s'arrête : la marque n'est pas
//! retirée, et le dossier reste reconnu ; un relancement reprendra. **Et si c'est le dossier
//! lui-même qui ne part pas**, une fois vide et sa marque retirée (un terminal dont c'est le
//! dossier courant, une poignée ouverte sur lui), la marque est **récrite telle quelle** (ses
//! octets lus avant de la retirer, récrits par `create_new`) : sinon le cœur verrait au lancement
//! suivant un dossier `Capri` sans marque, le tiendrait pour étranger et refuserait toujours. Si
//! même cela échoue, [`Unremoved::mark_lost`] le dit (l'exécutant l'écrit au journal).

use std::ffi::OsStr;
use std::fs::FileType;
use std::io::{self, Read, Write};
use std::path::Path;

/// La taille d'une marque, au plus, pour la relire avant de la retirer (celles du cœur font
/// moins d'un Kio : `capri_core::setup::MAX_MARK_BYTES`).
const MAX_MARK: u64 = 64 * 1024;

/// Un retrait qui n'a pas abouti : pourquoi, et si la marque est perdue (retirée, le dossier
/// resté, et pas récrite).
#[derive(Debug)]
pub struct Unremoved {
    pub error: io::Error,
    pub mark_lost: bool,
}

impl From<io::Error> for Unremoved {
    fn from(error: io::Error) -> Self {
        Self { error, mark_lost: false }
    }
}

/// Retire `folder` (un vrai dossier, pas un lien) et tout ce qu'il contient, la marque `mark` en
/// dernier, puis le dossier ; le dossier resté, sa marque récrite.
pub fn remove_folder(folder: &Path, mark: &str) -> Result<(), Unremoved> {
    remove_traced(folder, mark, &mut |_, _| {})
}

/// À quelle étape une entrée a été retirée (pour les essais).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Le contenu, la marque exceptée.
    Content,
    /// La marque, à part, une fois tout le contenu retiré.
    Mark,
    /// Le dossier lui-même.
    Folder,
    /// La marque récrite, le dossier n'ayant pas pu partir.
    Restored,
}

/// [`remove_folder`], qui dit à `trace` chaque retrait réussi et son étape : les essais vérifient
/// ainsi que la marque part à sa propre étape, quel que soit l'ordre où le système liste le dossier.
fn remove_traced(folder: &Path, mark: &str, trace: &mut dyn FnMut(Step, &Path)) -> Result<(), Unremoved> {
    if !std::fs::symlink_metadata(folder)?.file_type().is_dir() {
        return Err(io::Error::other("pas un dossier (ou un lien) : il n'est pas parcouru").into());
    }
    empty(folder, Some(OsStr::new(mark)), trace)?;
    let mark = folder.join(mark);
    // ses octets, lus avant de la retirer : de quoi la récrire si le dossier ne part pas
    let mut kept: Option<Vec<u8>> = None;
    match std::fs::symlink_metadata(&mark) {
        Ok(meta) => {
            if meta.file_type().is_file() {
                let mut bytes = Vec::new();
                std::fs::File::open(&mark)?.take(MAX_MARK).read_to_end(&mut bytes)?;
                kept = Some(bytes);
            }
            remove_entry(&mark, meta.file_type())?;
            trace(Step::Mark, &mark);
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }
    if let Err(error) = std::fs::remove_dir(folder) {
        let mark_lost = match kept {
            None => false,
            Some(bytes) => {
                let restored = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&mark)
                    .and_then(|mut file| file.write_all(&bytes));
                if restored.is_ok() {
                    trace(Step::Restored, &mark);
                }
                restored.is_err()
            }
        };
        return Err(Unremoved { error, mark_lost });
    }
    trace(Step::Folder, folder);
    Ok(())
}

/// Retire tout ce que contient `directory`, sauf l'entrée `skip`.
fn empty(directory: &Path, skip: Option<&OsStr>, trace: &mut dyn FnMut(Step, &Path)) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if skip.is_some_and(|skip| entry.file_name() == skip) {
            continue;
        }
        let path = entry.path();
        // regardé à nouveau, sans suivre un lien
        let kind = std::fs::symlink_metadata(&path)?.file_type();
        if kind.is_dir() {
            empty(&path, None, trace)?;
            std::fs::remove_dir(&path)?;
        } else {
            remove_entry(&path, kind)?;
        }
        trace(Step::Content, &path);
    }
    Ok(())
}

/// Retire une entrée qui n'est pas un dossier à parcourir : un fichier, un lien (lui-même), un
/// dossier (vide, sinon c'est un refus).
fn remove_entry(path: &Path, kind: FileType) -> io::Result<()> {
    if kind.is_dir() {
        return std::fs::remove_dir(path);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        if kind.is_symlink_dir() {
            return std::fs::remove_dir(path);
        }
    }
    std::fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("capri-setup-arbre-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn a_folder_goes_whole_mark_included() {
        let base = scratch("entier");
        let folder = base.join("Capri");
        std::fs::create_dir_all(folder.join("assets").join("capri").join("perch")).unwrap();
        std::fs::write(folder.join("assets").join("capri").join("perch").join("a.png"), b"a").unwrap();
        std::fs::write(folder.join("capri.exe"), b"x").unwrap();
        std::fs::write(folder.join("capri-installation"), b"marque").unwrap();
        remove_folder(&folder, "capri-installation").unwrap();
        assert!(!folder.exists());
        // un dossier sans sa marque aussi
        std::fs::create_dir(&folder).unwrap();
        remove_folder(&folder, "capri-installation").unwrap();
        assert!(!folder.exists());
        // un fichier, ou rien : refusé
        std::fs::write(&folder, b"x").unwrap();
        assert!(remove_folder(&folder, "capri-installation").is_err());
        assert!(folder.is_file());
        assert!(remove_folder(&base.join("absent"), "m").is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// La marque part à sa propre étape, après tout le contenu et juste avant le dossier, **quel
    /// que soit l'ordre où le système liste le dossier** : chaque retrait est noté avec son étape.
    #[test]
    fn the_mark_goes_at_its_own_step_after_everything_else() {
        let base = scratch("ordre");
        let folder = base.join("Capri");
        std::fs::create_dir_all(folder.join("assets").join("capri")).unwrap();
        // des noms avant et après celui de la marque, quel que soit l'ordre du système
        for name in ["a", "capri.exe", "capri-installation-bis", "zz", "assets/capri/image.png"] {
            std::fs::write(folder.join(name), b"x").unwrap();
        }
        std::fs::write(folder.join("capri-installation"), b"marque").unwrap();
        let mut done: Vec<(Step, PathBuf)> = Vec::new();
        remove_traced(&folder, "capri-installation", &mut |step, path| done.push((step, path.to_owned())))
            .map_err(|unremoved| unremoved.error)
            .unwrap();
        let mark = folder.join("capri-installation");
        assert_eq!(done.iter().filter(|(_, path)| *path == mark).count(), 1, "{done:?}");
        let (last, before) = done.split_last().unwrap();
        assert_eq!(last, &(Step::Folder, folder.clone()));
        assert_eq!(before.last(), Some(&(Step::Mark, mark)), "{done:?}");
        assert!(before[..before.len() - 1].iter().all(|(step, _)| *step == Step::Content), "{done:?}");
        assert_eq!(before.len() - 1, 7, "tout le contenu : {done:?}");
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Le dossier vidé ne part pas (sous Unix, son dossier parent sans droit d'écriture ; sous
    /// Windows, une poignée ouverte sur lui sans partage de suppression) : sa marque est récrite,
    /// au texte exact.
    #[test]
    fn a_folder_that_stays_keeps_its_mark() {
        let base = scratch("reste");
        let parent = base.join("Programs");
        let folder = parent.join("Capri");
        std::fs::create_dir_all(folder.join("assets")).unwrap();
        std::fs::write(folder.join("assets").join("a.png"), b"a").unwrap();
        std::fs::write(folder.join("capri.exe"), b"x").unwrap();
        let text = b"capri-managed : la marque, au texte exact\nversion 0.4.0\nbundle 3\n";
        std::fs::write(folder.join("capri-installation"), text).unwrap();
        let mut done: Vec<Step> = Vec::new();
        let removed = {
            #[cfg(unix)]
            let _guard = {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o500)).unwrap();
                ParentBack(parent.clone())
            };
            #[cfg(windows)]
            let _held = {
                use std::os::windows::fs::OpenOptionsExt;
                // FILE_FLAG_BACKUP_SEMANTICS, pour ouvrir un dossier (« CreateFileW »)
                const BACKUP_SEMANTICS: u32 = 0x0200_0000;
                // FILE_SHARE_READ (0x1) et FILE_SHARE_WRITE (0x2), d'après windows-sys : le dossier
                // se lit et ses enfants se retirent, mais, sans FILE_SHARE_DELETE, seul le retrait
                // du dossier lui-même est refusé (violation de partage). Avec `share_mode(0)`, même
                // sa lecture l'aurait été : rien n'aurait été retiré, donc aucune marque à remettre.
                const SHARE_READ_WRITE: u32 = 0x1 | 0x2;
                std::fs::OpenOptions::new()
                    .read(true)
                    .share_mode(SHARE_READ_WRITE)
                    .custom_flags(BACKUP_SEMANTICS)
                    .open(&folder)
                    .unwrap()
            };
            remove_traced(&folder, "capri-installation", &mut |step, _| done.push(step))
        };
        if removed.is_ok() {
            // sous l'administrateur (Unix), les droits ne l'arrêtent pas : rien à vérifier ici
            let _ = std::fs::remove_dir_all(&base);
            return;
        }
        assert!(!removed.unwrap_err().mark_lost);
        assert_eq!(done.last(), Some(&Step::Restored), "{done:?}");
        assert_eq!(std::fs::read(folder.join("capri-installation")).unwrap(), text, "récrite telle quelle");
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["capri-installation"], "vide, sauf sa marque");
        // relancé, libre : il part
        remove_folder(&folder, "capri-installation").unwrap();
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Rend au dossier parent ses droits, même si l'essai échoue.
    #[cfg(unix)]
    struct ParentBack(PathBuf);

    #[cfg(unix)]
    impl Drop for ParentBack {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_removed_never_what_it_points_to() {
        let base = scratch("lien");
        let outside = base.join("dehors");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("precieux"), b"ne pas toucher").unwrap();
        let folder = base.join("Capri");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("m"), b"marque").unwrap();
        std::os::unix::fs::symlink(&outside, folder.join("vers-dehors")).unwrap();
        std::os::unix::fs::symlink(outside.join("precieux"), folder.join("vers-un-fichier")).unwrap();
        remove_folder(&folder, "m").unwrap();
        assert!(!folder.exists());
        assert_eq!(std::fs::read(outside.join("precieux")).unwrap(), b"ne pas toucher");
        // le dossier lui-même, un lien : refusé, rien n'est suivi
        std::os::unix::fs::symlink(&outside, &folder).unwrap();
        assert!(remove_folder(&folder, "m").is_err());
        assert!(outside.join("precieux").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Un sous-dossier dont on ne peut rien retirer (sans droit d'écriture, sous Unix) : le
    /// retrait s'arrête, et la marque reste.
    #[cfg(unix)]
    #[test]
    fn a_removal_that_fails_keeps_the_mark() {
        use std::os::unix::fs::PermissionsExt;
        let base = scratch("echec");
        let folder = base.join("Capri");
        let locked = folder.join("verrouille");
        std::fs::create_dir_all(&locked).unwrap();
        std::fs::write(locked.join("dedans"), b"x").unwrap();
        std::fs::write(folder.join("m"), b"marque").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
        let removed = remove_folder(&folder, "m");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        if removed.is_ok() {
            // sous l'administrateur, les droits ne l'arrêtent pas : rien à vérifier ici
            let _ = std::fs::remove_dir_all(&base);
            return;
        }
        assert!(folder.join("m").is_file(), "la marque reste");
        remove_folder(&folder, "m").unwrap();
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Une jonction (`mklink /J`) dans le dossier : elle est retirée, ce qu'elle désigne reste.
    #[cfg(windows)]
    #[test]
    fn a_junction_is_removed_never_what_it_points_to() {
        let base = scratch("jonction");
        let outside = base.join("dehors");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("precieux"), b"ne pas toucher").unwrap();
        let folder = base.join("Capri");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("m"), b"marque").unwrap();
        let junction = folder.join("jonction");
        let root = std::env::var_os("SystemRoot").expect("SystemRoot");
        let shell = PathBuf::from(root).join("System32").join("cmd.exe");
        let made = std::process::Command::new(shell)
            .arg("/d")
            .arg("/c")
            .arg("mklink")
            .arg("/J")
            .arg(&junction)
            .arg(&outside)
            .output()
            .expect("cmd lancé");
        assert!(made.status.success(), "mklink /J : {made:?}");
        assert!(std::fs::symlink_metadata(&junction).unwrap().file_type().is_symlink(), "une jonction");
        assert!(junction.join("precieux").exists(), "elle mène dehors");
        remove_folder(&folder, "m").unwrap();
        assert!(!folder.exists());
        assert_eq!(std::fs::read(outside.join("precieux")).unwrap(), b"ne pas toucher");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Un fichier tenu ouvert sans partage de suppression : le retrait échoue, et la marque reste.
    #[cfg(windows)]
    #[test]
    fn a_removal_that_fails_keeps_the_mark() {
        use std::os::windows::fs::OpenOptionsExt;
        let base = scratch("echec");
        let folder = base.join("Capri");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("m"), b"marque").unwrap();
        std::fs::write(folder.join("tenu"), b"x").unwrap();
        {
            let _held =
                std::fs::OpenOptions::new().read(true).share_mode(0).open(folder.join("tenu")).unwrap();
            assert!(remove_folder(&folder, "m").is_err());
            assert!(folder.join("m").is_file(), "la marque reste");
        }
        remove_folder(&folder, "m").unwrap();
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
