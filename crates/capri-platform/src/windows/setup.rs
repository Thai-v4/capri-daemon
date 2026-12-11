//! Windows : ce que demande l'installeur. **Écrit et compilé depuis un Mac, jamais exécuté sur un
//! vrai PC** ; ses essais tournent dans la CI (windows-latest), où ils sont passés le 9 décembre
//! 2026.
//!
//! - les dossiers connus : `SHGetKnownFolderPath` (windows-sys), le chemin rendu libéré par
//!   `CoTaskMemFree` que l'appel réussisse ou non, comme le demande sa page ;
//! - un programme en cours d'utilisation : `CreateFileW` en écriture, sans partage ;
//! - le raccourci : `IShellLinkW` et `IPersistFile` (le crate `windows` : windows-sys n'a pas ces
//!   interfaces), COM initialisé et rendu sur le thread appelant le temps de l'opération ;
//! - lancer sans console : `std::process::Command` et `DETACHED_PROCESS` ;
//! - renommer sans remplacer : `MoveFileExW`, sans drapeau ;
//! - le verrou d'instance : `CreateMutexW`, un mutex nommé dont seule l'existence compte ;
//! - l'arrêt demandé : `SetConsoleCtrlHandler`.

use std::ffi::{OsStr, OsString, c_void};
use std::marker::PhantomData;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{Interface, PCWSTR};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND,
    ERROR_SHARING_VIOLATION, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE, MAX_PATH,
    SetLastError,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OPEN_REPARSE_POINT, MoveFileExW, OPEN_EXISTING,
};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler};
use windows_sys::Win32::System::Threading::{CreateMutexW, DETACHED_PROCESS};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Programs, FOLDERID_UserProgramFiles, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath,
};
use windows_sys::core::{BOOL, GUID};

use super::{Found, Removed, SetupError, Shortcut, Usage, Written, points_into, same_path};

/// Un raccourci fait quelques kilo-octets : un fichier plus gros n'est ni lu ni à nous.
const MAX_READ_BYTES: u64 = 1024 * 1024;

/// Une chaîne pour Windows : UTF-16, terminée par un zéro. Un zéro au milieu la couperait en
/// silence (le système lirait un autre chemin) : refusée.
fn wide(text: &OsStr) -> Result<Vec<u16>, SetupError> {
    let mut wide: Vec<u16> = text.encode_wide().collect();
    if wide.contains(&0) {
        return Err(SetupError::Nul(text.to_string_lossy().into_owned()));
    }
    wide.push(0);
    Ok(wide)
}

fn io<'a>(what: &'static str, path: &'a Path) -> impl FnOnce(std::io::Error) -> SetupError + 'a {
    move |source| SetupError::Io { what, path: path.to_owned(), source }
}

fn system(what: &'static str) -> impl FnOnce(windows::core::Error) -> SetupError {
    move |err| SetupError::System { what, code: err.code().0 as u32 }
}

// --- Les dossiers connus ---

pub fn programs_dir() -> Result<PathBuf, SetupError> {
    known_folder(&FOLDERID_UserProgramFiles, "dossier des programmes de l'utilisateur")
}

pub fn start_menu_dir() -> Result<PathBuf, SetupError> {
    known_folder(&FOLDERID_Programs, "dossier du menu Démarrer")
}

/// Le chemin du dossier connu `id`, sans le créer ni vérifier qu'il existe (`KF_FLAG_DONT_VERIFY` :
/// sans lui, d'après « KNOWN_FOLDER_FLAG », un dossier absent fait échouer l'appel), pour
/// l'utilisateur courant (`hToken` nul, « the most common usage »). D'après
/// « SHGetKnownFolderPath », le chemin rendu n'a pas de barre finale.
fn known_folder(id: &GUID, what: &'static str) -> Result<PathBuf, SetupError> {
    let mut raw: *mut u16 = std::ptr::null_mut();
    // SAFETY: `id` désigne un GUID constant qui vit le temps de l'appel ; `raw` est un pointeur à
    // nous que la fonction remplit ; un jeton nul désigne l'utilisateur courant. La page dit que le
    // chemin rendu est à libérer par CoTaskMemFree « whether SHGetKnownFolderPath succeeds or
    // not » : c'est fait plus bas, dans tous les cas.
    let result =
        unsafe { SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY as u32, std::ptr::null_mut(), &mut raw) };
    let path = (result >= 0 && !raw.is_null()).then(|| {
        // SAFETY: l'appel a réussi : `raw` pointe sur une chaîne UTF-16 terminée par un zéro
        // (« a null-terminated Unicode string »), allouée par le système et pas encore libérée ;
        // on la lit jusqu'à son zéro, sans aller au-delà.
        unsafe {
            let length = (0..).take_while(|&at| *raw.add(at) != 0).count();
            OsString::from_wide(std::slice::from_raw_parts(raw, length))
        }
    });
    // SAFETY: `raw` est nul ou vient de SHGetKnownFolderPath, et n'est libéré qu'ici, une fois,
    // après sa dernière lecture ; CoTaskMemFree d'un pointeur nul « has no effect ».
    unsafe { CoTaskMemFree(raw as *const c_void) };
    match path {
        Some(path) => Ok(PathBuf::from(path)),
        None => Err(SetupError::System { what, code: result as u32 }),
    }
}

// --- Un programme en cours d'utilisation ---

/// D'après « CreateFileW » : un partage nul (`dwShareMode` à 0) « prevents subsequent open
/// operations on a file or device if they request delete, read, or write access », et demander un
/// partage qui contredit l'accès d'une poignée déjà ouverte fait échouer l'appel avec
/// `ERROR_SHARING_VIOLATION` ; de même, sans `FILE_SHARE_WRITE`, l'ouverture échoue si le fichier
/// « has a file mapping with write access ». Un fichier qu'un autre processus tient ouvert
/// (lecture comprise) refuse donc notre ouverture.
///
/// **Pas documenté, vérifié dans la CI** : qu'un `.exe` qui tourne refuse lui aussi cette ouverture
/// en écriture, par une violation de partage. La documentation de `CreateFileW` ne parle pas des
/// programmes en cours d'exécution ; l'essai `the_running_test_program_is_in_use` le vérifie sur le
/// programme d'essai lui-même (passé le 9 décembre 2026 sur windows-latest ; jamais sur un vrai
/// PC). L'accès `DELETE` seul ne suffirait pas : Windows laisse renommer un programme qui tourne
/// (**supposé**, d'après l'usage courant, non documenté ici, et qu'aucun essai ne vérifie).
///
/// `OPEN_EXISTING` n'ouvre que ce qui existe, sans le créer ni le tronquer ; rien n'est écrit, et la
/// poignée est refermée aussitôt. `FILE_FLAG_OPEN_REPARSE_POINT` : un lien n'est jamais suivi (et un
/// lien est déjà écarté par la lecture des métadonnées, sans être ouvert).
pub fn usage(program: &Path) -> Result<Usage, SetupError> {
    match std::fs::symlink_metadata(program) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Usage::Absent),
        Err(err) => return Err(io("lecture", program)(err)),
        Ok(meta) if !meta.file_type().is_file() => return Ok(Usage::NotAFile),
        Ok(_) => {}
    }
    let name = wide(program.as_os_str())?;
    // SAFETY: `name` est une chaîne UTF-16 terminée par un zéro, qui vit le temps de l'appel ; pas
    // d'attributs de sécurité (pointeur nul : poignée non héritable) ni de modèle (nul, ignoré à
    // l'ouverture d'un fichier existant, dit la page).
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        // SAFETY: aucune condition ; lit le code d'erreur du dernier appel de ce thread.
        let code = unsafe { GetLastError() };
        return Ok(match code {
            ERROR_SHARING_VIOLATION => Usage::InUse,
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Usage::Absent,
            code => Usage::Failed(code),
        });
    }
    // SAFETY: `handle` vient d'un CreateFileW réussi et n'est fermée qu'ici, une fois.
    unsafe { CloseHandle(handle) };
    Ok(Usage::Free)
}

// --- COM ---

/// COM initialisé sur ce thread le temps d'une opération, et rendu à la fin.
///
/// D'après « CoInitializeEx » : `S_OK` (initialisé) et `S_FALSE` (« already initialized on this
/// thread ») sont deux réussites, et « each successful call […], including any call that returns
/// S_FALSE, must be balanced by a corresponding call to CoUninitialize » : les deux sont rendus.
/// `RPC_E_CHANGED_MODE` dit qu'un appel précédent a choisi un autre modèle pour ce thread : COM y
/// est donc déjà initialisé (par l'appelant), notre appel a échoué et **ne doit pas** être rendu ;
/// on s'en sert tel quel. Décidé ici, et **supposé** : qu'un objet `ShellLink` se crée et
/// s'utilise aussi depuis un thread d'un autre modèle (COM s'en charge d'après son modèle de
/// threads enregistré, que la documentation de `ShellLink` ne donne pas).
///
/// Le modèle choisi, `COINIT_APARTMENTTHREADED`, est celui que prennent les exemples de « Shell
/// Links » (`CoInitialize`, « equivalent to calling CoInitializeEx with the
/// COINIT_APARTMENTTHREADED flag ») ; `COINIT_DISABLE_OLE1DDE` écarte un vieux mécanisme inutile
/// ici. Les objets COM (qui se libèrent en étant lâchés) vivent tous moins longtemps que ce garde.
/// Il ne passe pas d'un thread à l'autre (`PhantomData` d'un pointeur).
struct Com {
    owned: bool,
    _thread_bound: PhantomData<*const ()>,
}

impl Com {
    fn enter() -> Result<Com, SetupError> {
        // SAFETY: le paramètre réservé est nul, comme l'exige la page ; les deux options se
        // combinent (seuls APARTMENTTHREADED et MULTITHREADED s'excluent). Jamais appelé depuis
        // DllMain.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        if result == RPC_E_CHANGED_MODE {
            Ok(Com { owned: false, _thread_bound: PhantomData })
        } else if result.is_ok() {
            Ok(Com { owned: true, _thread_bound: PhantomData })
        } else {
            Err(SetupError::System { what: "initialisation de COM", code: result.0 as u32 })
        }
    }

    /// Un objet `ShellLink` neuf, et son interface `IPersistFile` (« IPersistFile is implemented by
    /// the IShellLink object », d'après « Shell Links »).
    fn shell_link(&self) -> Result<(IShellLinkW, IPersistFile), SetupError> {
        // SAFETY: COM est initialisé sur ce thread (`self` le garantit) ; `ShellLink` est un CLSID
        // constant ; pas d'objet englobant ; serveur dans le processus, comme dans « Shell Links ».
        let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
            .map_err(system("création d'un raccourci"))?;
        let persist: IPersistFile = link.cast().map_err(system("création d'un raccourci"))?;
        Ok((link, persist))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.owned {
            // SAFETY: équilibre notre CoInitializeEx réussi (S_OK ou S_FALSE), sur le même thread
            // (le garde n'en change pas), une fois ; tous nos objets COM sont déjà lâchés.
            unsafe { CoUninitialize() };
        }
    }
}

/// Lit la cible et le dossier de travail du raccourci `file`. D'après « Shell Links », le
/// raccourci doit être chargé (`IPersistFile::Load`, ici en lecture, `STGM_READ`) avant
/// `GetPath`. Il n'est jamais « résolu » (`Resolve`, qui pourrait chercher sa cible ailleurs et
/// afficher une fenêtre) : on lit ce qui y est écrit. Sans drapeau, `GetPath` rend le chemin long
/// (pas documenté : la page ne décrit que `SLGP_SHORTPATH`, le chemin court, et `SLGP_RAWPATH` ;
/// dans la CI, l'essai d'aller-retour relit la cible et le dossier tels qu'ils ont été écrits) ; sans
/// `WIN32_FIND_DATAW` (« If this parameter is NULL, then no additional information is
/// returned »). Un chemin vide (`S_FALSE` : « no path is retrieved »), ou qui remplit tout le
/// tampon (`MAX_PATH`, le plus long que `GetPath` rende d'après sa page), est refusé.
fn read_link(com: &Com, file: &Path) -> Result<(PathBuf, PathBuf), SetupError> {
    let name = wide(file.as_os_str())?;
    let (link, persist) = com.shell_link()?;
    // SAFETY: `name` est un chemin absolu (« The absolute path of the file to be opened »), UTF-16,
    // terminé par un zéro, qui vit le temps de l'appel.
    unsafe { persist.Load(PCWSTR(name.as_ptr()), STGM_READ) }.map_err(system("lecture d'un raccourci"))?;
    let mut target = [0u16; MAX_PATH as usize];
    // SAFETY: le tampon nous appartient et la fonction reçoit sa taille (le crate la passe d'après la
    // tranche) ; pas de WIN32_FIND_DATAW (nul, permis) ; aucun drapeau.
    unsafe { link.GetPath(&mut target, std::ptr::null_mut(), 0) }.map_err(system("cible d'un raccourci"))?;
    let mut directory = [0u16; MAX_PATH as usize];
    // SAFETY: même chose pour le dossier de travail.
    unsafe { link.GetWorkingDirectory(&mut directory) }.map_err(system("dossier d'un raccourci"))?;
    let unverified = || SetupError::Unverified(file.to_owned());
    Ok((from_buffer(&target).ok_or_else(unverified)?, from_buffer(&directory).ok_or_else(unverified)?))
}

/// La chaîne d'un tampon rempli par le système : jusqu'à son zéro, qui doit exister et ne pas être
/// la dernière case (un tampon plein a pu être coupé). Vide : `None`.
fn from_buffer(buffer: &[u16]) -> Option<PathBuf> {
    let length = buffer.iter().position(|&unit| unit == 0)?;
    (length > 0 && length + 1 < buffer.len()).then(|| PathBuf::from(OsString::from_wide(&buffer[..length])))
}

/// Écrit le raccourci dans `file` (`IPersistFile::Save`, qui prend « the absolute path of the file
/// to which the object should be saved » ; `fRemember` à vrai, comme dans « Shell Links »).
fn save_link(com: &Com, file: &Path, shortcut: &Shortcut) -> Result<(), SetupError> {
    let target = wide(shortcut.target.as_os_str())?;
    let directory = wide(shortcut.working_dir.as_os_str())?;
    let description = wide(OsStr::new(&shortcut.description))?;
    let name = wide(file.as_os_str())?;
    let (link, persist) = com.shell_link()?;
    // SAFETY: chaque chaîne (ici et dans les trois appels suivants) est UTF-16, terminée par un
    // zéro, et déclarée avant l'objet : elle vit plus longtemps que lui (les variables sont lâchées
    // dans l'ordre inverse), et donc que tout usage qu'il pourrait en faire, `Save` compris, même
    // s'il gardait le pointeur au lieu de copier la chaîne (ce que les pages ne disent pas).
    unsafe { link.SetPath(PCWSTR(target.as_ptr())) }.map_err(system("cible d'un raccourci"))?;
    // SAFETY: voir plus haut.
    unsafe { link.SetWorkingDirectory(PCWSTR(directory.as_ptr())) }
        .map_err(system("dossier d'un raccourci"))?;
    // SAFETY: voir plus haut.
    unsafe { link.SetDescription(PCWSTR(description.as_ptr())) }
        .map_err(system("description d'un raccourci"))?;
    // SAFETY: voir plus haut ; `file` est absolu (son dossier l'est, vérifié par l'appelant).
    unsafe { persist.Save(PCWSTR(name.as_ptr()), true) }.map_err(system("écriture d'un raccourci"))?;
    Ok(())
}

// --- Le raccourci ---

/// Ce qu'il y a à la place du raccourci, et son contenu s'il a été lu. Un lien, un dossier, un
/// fichier spécial ou trop gros ne sont ni lus ni à nous ; un fichier que Windows ne lit pas comme
/// un raccourci n'est pas à nous.
fn look(file: &Path, ours: &Path) -> Result<(Found, Option<Vec<u8>>), SetupError> {
    match std::fs::symlink_metadata(file) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok((Found::Absent, None)),
        Err(err) => Err(io("lecture", file)(err)),
        Ok(meta) if !meta.file_type().is_file() || meta.len() > MAX_READ_BYTES => Ok((Found::Foreign, None)),
        Ok(_) => {
            let bytes = std::fs::read(file).map_err(io("lecture", file))?;
            let com = Com::enter()?;
            let found = match read_link(&com, file) {
                Ok((target, working_dir)) if points_into(ours, &target) => {
                    Found::Ours { target, working_dir }
                }
                _ => Found::Foreign,
            };
            Ok((found, Some(bytes)))
        }
    }
}

pub fn find_shortcut(file: &Path, ours: &Path) -> Result<Found, SetupError> {
    look(file, ours).map(|(found, _)| found)
}

/// Le nom temporaire d'un raccourci, dans le même dossier : `.<nom>.capri-tmp-<processus>`, sans
/// l'extension `.lnk`, pour que le menu Démarrer ne le prenne pas pour un raccourci le temps de
/// l'écrire (pas documenté : `IPersistFile::Save` d'un raccourci ne demande pas l'extension ;
/// l'essai d'aller-retour le vérifie dans la CI, où il est passé le 9 décembre 2026).
fn temporary_for(file: &Path) -> PathBuf {
    let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    file.with_file_name(format!(".{name}.capri-tmp-{}", std::process::id()))
}

pub fn write_shortcut(file: &Path, shortcut: &Shortcut, ours: &Path) -> Result<Written, SetupError> {
    let (found, existing) = look(file, ours)?;
    let done = match found {
        Found::Foreign => return Err(SetupError::Foreign(file.to_owned())),
        Found::Ours { .. } => Written::Replaced,
        Found::Absent => Written::Created,
    };
    let temporary = temporary_for(file);
    let _ = std::fs::remove_file(&temporary);
    let written = (|| -> Result<(), SetupError> {
        {
            let com = Com::enter()?;
            save_link(&com, &temporary, shortcut)?;
            // relu : d'après sa page, `Save` peut rendre S_FALSE pour un échec, que le crate
            // compte comme une réussite (un HRESULT positif)
            let (target, working_dir) =
                read_link(&com, &temporary).map_err(|_| SetupError::Unverified(file.to_owned()))?;
            if !same_path(&target, &shortcut.target) || !same_path(&working_dir, &shortcut.working_dir) {
                return Err(SetupError::Unverified(file.to_owned()));
            }
        }
        // celui qui était là n'a pas changé depuis qu'on l'a lu
        let current = match std::fs::read(file) {
            Ok(bytes) => Some(bytes),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => return Err(io("relecture", file)(err)),
        };
        if current != existing {
            return Err(SetupError::Changed(file.to_owned()));
        }
        std::fs::rename(&temporary, file).map_err(io("remplacement", file))
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written.map(|()| done)
}

pub fn remove_shortcut(file: &Path, ours: &Path) -> Result<Removed, SetupError> {
    let (found, existing) = look(file, ours)?;
    match found {
        Found::Absent => Ok(Removed::NothingThere),
        Found::Foreign => Err(SetupError::Foreign(file.to_owned())),
        Found::Ours { .. } => {
            // quelqu'un a pu le remplacer entre-temps : on ne retire que ce qu'on a lu
            if std::fs::read(file).ok() != existing {
                return Err(SetupError::Changed(file.to_owned()));
            }
            std::fs::remove_file(file).map_err(io("suppression", file))?;
            Ok(Removed::Removed)
        }
    }
}

// --- Lancer sans console ---

/// `DETACHED_PROCESS` (« Process Creation Flags ») : « for console processes, the new process
/// does not inherit its parent's console » ; aucune fenêtre ne s'ouvre, et la console de
/// l'installeur fermée ne l'arrête pas. std ajoute ses propres drapeaux à celui-ci. Son dossier de
/// travail est celui du programme, pour qu'il ne garde pas en usage celui de l'installeur.
///
/// Rien n'attend sa fin, à la différence de `launch::start_program` sur macOS (un thread y attend
/// l'enfant pour que le système n'en garde pas la trace) : sous Windows, il n'y a pas de telle
/// trace à relever. Lâcher le `Child` de std ferme nos poignées sans arrêter le programme (std :
/// « There is no implementation of Drop for child processes, so if you do not ensure the Child has
/// exited then it will continue to run »). Limite : un installeur lancé dans un objet job qui tue
/// ses processus à sa fermeture emporterait le programme (supposé sans objet pour un double-clic
/// dans l'Explorateur, jamais essayé).
pub fn start_detached(program: &Path, args: &[&OsStr]) -> Result<u32, SetupError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS);
    if let Some(directory) = program.parent() {
        command.current_dir(directory);
    }
    let child = command.spawn().map_err(io("lancement", program))?;
    Ok(child.id())
}

// --- Renommer sans remplacer ---

/// `MoveFileExW` sans aucun drapeau : ni `MOVEFILE_REPLACE_EXISTING` (rien n'est remplacé), ni
/// `MOVEFILE_COPY_ALLOWED` (jamais une copie suivie d'une suppression : d'un seul coup, sur le même
/// volume, ou rien). Voir `setup::rename_no_replace`.
pub fn rename_no_replace(from: &Path, to: &Path) -> Result<(), SetupError> {
    let from = wide(from.as_os_str())?;
    let to = wide(to.as_os_str())?;
    // SAFETY: deux chaînes UTF-16 terminées par un zéro, qui vivent le temps de l'appel ; aucun
    // drapeau. La fonction ne garde aucun pointeur.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } != 0 {
        return Ok(());
    }
    // SAFETY: aucune condition ; lit le code d'erreur du dernier appel de ce thread.
    Err(SetupError::System { what: "renommage", code: unsafe { GetLastError() } })
}

// --- Le verrou d'instance ---

/// Le descripteur du mutex nommé : tant qu'il est ouvert, l'objet existe, et le nom est pris.
pub struct Held(HANDLE);

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: le descripteur vient d'un CreateMutexW réussi, et n'est fermé qu'ici, une fois.
        unsafe { CloseHandle(self.0) };
    }
}

/// `CreateMutexW` : sans attributs (descripteur non héritable : un programme lancé par
/// l'installeur ne garde pas le verrou), sans propriété initiale (`bInitialOwner` à faux, comme
/// la page le conseille quand plusieurs processus créent le même nom), dans l'espace de noms de la
/// session (`Local\`). Le code d'erreur est remis à zéro avant l'appel, pour que
/// `ERROR_ALREADY_EXISTS` ne puisse venir que de lui.
pub fn lock_instance(name: &str) -> Result<Option<Held>, SetupError> {
    let name = wide(OsStr::new(&format!("Local\\{name}")))?;
    // SAFETY: aucune condition ; remet à zéro le code d'erreur de ce thread.
    unsafe { SetLastError(0) };
    // SAFETY: pas d'attributs (pointeur nul, permis) ; `name` est UTF-16, terminé par un zéro, et
    // vit le temps de l'appel.
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    // SAFETY: aucune condition ; lit le code d'erreur de l'appel précédent de ce thread.
    let code = unsafe { GetLastError() };
    if handle.is_null() {
        // le nom existe mais on ne peut pas l'ouvrir : d'après « CreateMutexW », un nom existant
        // demande « the MUTEX_ALL_ACCESS access right », que la sécurité de l'objet peut refuser
        // (un installeur lancé élevé, dont le jeton a fait la sécurité par défaut de l'objet) ;
        // quelqu'un le tient donc : « pris », pas un échec
        if code == ERROR_ACCESS_DENIED {
            return Ok(None);
        }
        return Err(SetupError::System { what: "verrou d'instance", code });
    }
    let held = Held(handle);
    if code == ERROR_ALREADY_EXISTS {
        // un autre le tient : notre descripteur est rendu aussitôt
        drop(held);
        return Ok(None);
    }
    Ok(Some(held))
}

// --- L'arrêt demandé ---

/// Le gestionnaire de Ctrl+C. D'après « HandlerRoutine » : le système l'appelle sur un nouveau
/// thread du processus ; rendre `TRUE` dit que le signal est traité (le gestionnaire par défaut,
/// qui appelle `ExitProcess`, n'est pas appelé) ; rendre `FALSE` passe au suivant, et pour la
/// console fermée, la session fermée ou l'arrêt du système, le processus est terminé de toute
/// façon. Ici : Ctrl+C et Ctrl+Pause lèvent le drapeau et sont traités ; tout le reste suit son
/// cours. Il ne touche qu'à deux atomiques.
extern "system" fn on_control(kind: u32) -> BOOL {
    match kind {
        CTRL_C_EVENT | CTRL_BREAK_EVENT => {
            super::raise_interrupt();
            1
        }
        _ => 0,
    }
}

/// D'après « SetConsoleCtrlHandler » : ajoute le gestionnaire à la liste du processus (« called on
/// a last-registered, first-called basis until one of the handlers returns TRUE »). Une lecture
/// de la console en cours n'en est pas interrompue : la bibliothèque standard relance
/// `ReadConsoleW` quand il rend `ERROR_OPERATION_ABORTED` pour un Ctrl+C (lu dans
/// `library/std/src/sys/stdio/windows.rs` de Rust 1.100.1) ; c'est à l'installeur de ne pas
/// attendre cette lecture.
pub fn watch_interrupts() -> Result<(), SetupError> {
    let handler: unsafe extern "system" fn(u32) -> BOOL = on_control;
    // SAFETY: `on_control` est une fonction à la convention « system », qui vit tout le
    // processus, ne panique pas et ne touche qu'à des atomiques (le système l'appelle sur un autre
    // thread).
    if unsafe { SetConsoleCtrlHandler(Some(handler), 1) } != 0 {
        return Ok(());
    }
    // SAFETY: aucune condition ; lit le code d'erreur du dernier appel de ce thread.
    Err(SetupError::System { what: "gestionnaire de Ctrl+C", code: unsafe { GetLastError() } })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Duration, Instant};

    use crate::setup::{self, Found, Removed, SetupError, Shortcut, Usage, Written};

    use super::*;

    /// Un dossier neuf, propre à cet essai, sous le dossier temporaire : jamais le vrai menu
    /// Démarrer ni le vrai dossier des programmes. Écrit en chemin long (le dossier temporaire des
    /// runners peut s'écrire en nom court, `RUNNER~1`), sans le préfixe `\\?\` de `canonicalize`.
    fn scratch(name: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let unique = format!(
            "capri-test-installeur-{}-{}-{name}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let base = std::env::temp_dir().join(unique);
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let long = std::fs::canonicalize(&base).unwrap();
        let text = long.to_str().unwrap();
        PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
    }

    fn entries(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(directory)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// Un faux dossier d'installation (un faux programme vide dedans) et un faux menu Démarrer.
    fn installation(base: &Path) -> (PathBuf, PathBuf, Shortcut) {
        let ours = base.join("Programs").join("Capri");
        let menu = base.join("Menu");
        std::fs::create_dir_all(&ours).unwrap();
        std::fs::create_dir_all(&menu).unwrap();
        std::fs::write(ours.join("capri.exe"), b"").unwrap();
        let shortcut = Shortcut {
            target: ours.join("capri.exe"),
            working_dir: ours.clone(),
            description: "Capri".to_owned(),
        };
        (ours, menu, shortcut)
    }

    #[test]
    fn the_known_folders_are_absolute_paths_of_this_user() {
        let programs = setup::programs_dir().expect("dossier des programmes");
        let menu = setup::start_menu_dir().expect("menu Démarrer");
        assert!(programs.is_absolute(), "{}", programs.display());
        assert!(menu.is_absolute(), "{}", menu.display());
        // le menu Démarrer d'un compte existe ; le dossier des programmes peut ne pas exister
        // encore (rien ne s'est installé ainsi), mais son parent, %LOCALAPPDATA%, oui
        assert!(menu.is_dir(), "{}", menu.display());
        assert!(programs.parent().is_some_and(Path::is_dir), "{}", programs.display());
        assert!(menu.ends_with("Programs") && programs.ends_with("Programs"), "chemins par défaut");
    }

    #[test]
    fn a_shortcut_is_written_read_back_replaced_and_removed_without_leftovers() {
        let base = scratch("aller-retour");
        let (ours, menu, shortcut) = installation(&base);
        assert_eq!(setup::find_shortcut(&menu, "Capri", &ours).unwrap(), Found::Absent);
        assert_eq!(setup::write_shortcut(&menu, "Capri", &shortcut, &ours).unwrap(), Written::Created);
        assert_eq!(entries(&menu), ["Capri.lnk"], "aucun fichier temporaire ne traîne");
        match setup::find_shortcut(&menu, "Capri", &ours).unwrap() {
            Found::Ours { target, working_dir } => {
                assert!(setup::same_path(&target, &shortcut.target), "{}", target.display());
                assert!(setup::same_path(&working_dir, &ours), "{}", working_dir.display());
            }
            other => panic!("{other:?}"),
        }
        // une autre cible dans notre dossier : le nôtre est remplacé
        std::fs::write(ours.join("capri-hook.exe"), b"").unwrap();
        let other = Shortcut { target: ours.join("capri-hook.exe"), ..shortcut.clone() };
        assert_eq!(setup::write_shortcut(&menu, "Capri", &other, &ours).unwrap(), Written::Replaced);
        assert!(matches!(
            setup::find_shortcut(&menu, "Capri", &ours).unwrap(),
            Found::Ours { target, .. } if setup::same_path(&target, &other.target)
        ));
        assert_eq!(entries(&menu), ["Capri.lnk"]);
        assert_eq!(setup::remove_shortcut(&menu, "Capri", &ours).unwrap(), Removed::Removed);
        assert_eq!(setup::remove_shortcut(&menu, "Capri", &ours).unwrap(), Removed::NothingThere);
        assert!(entries(&menu).is_empty(), "le dossier reste, vide");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_shortcut_that_leads_elsewhere_is_never_overwritten_nor_removed() {
        let base = scratch("ailleurs");
        let (ours, menu, shortcut) = installation(&base);
        // un raccourci au même nom, d'un autre programme
        let theirs = base.join("Autre");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::write(theirs.join("autre.exe"), b"").unwrap();
        let foreign = Shortcut {
            target: theirs.join("autre.exe"),
            working_dir: theirs.clone(),
            description: "Autre".to_owned(),
        };
        assert_eq!(setup::write_shortcut(&menu, "Capri", &foreign, &theirs).unwrap(), Written::Created);
        let file = menu.join("Capri.lnk");
        let before = std::fs::read(&file).unwrap();
        assert_eq!(setup::find_shortcut(&menu, "Capri", &ours).unwrap(), Found::Foreign);
        assert!(matches!(
            setup::write_shortcut(&menu, "Capri", &shortcut, &ours),
            Err(SetupError::Foreign(_))
        ));
        assert!(matches!(setup::remove_shortcut(&menu, "Capri", &ours), Err(SetupError::Foreign(_))));
        assert_eq!(std::fs::read(&file).unwrap(), before, "intact");
        assert_eq!(entries(&menu), ["Capri.lnk"]);

        // ni un fichier qui n'est pas un raccourci
        std::fs::write(&file, b"pas un raccourci").unwrap();
        assert_eq!(setup::find_shortcut(&menu, "Capri", &ours).unwrap(), Found::Foreign);
        assert!(setup::write_shortcut(&menu, "Capri", &shortcut, &ours).is_err());
        assert!(setup::remove_shortcut(&menu, "Capri", &ours).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"pas un raccourci");
        // ni un dossier qui porte son nom
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert_eq!(setup::find_shortcut(&menu, "Capri", &ours).unwrap(), Found::Foreign);
        assert!(setup::write_shortcut(&menu, "Capri", &shortcut, &ours).is_err());
        assert!(setup::remove_shortcut(&menu, "Capri", &ours).is_err());
        assert!(file.is_dir());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_shortcut_to_somewhere_else_is_never_written() {
        let base = scratch("hors");
        let (ours, menu, shortcut) = installation(&base);
        let outside = Shortcut { target: base.join("capri.exe"), ..shortcut.clone() };
        assert!(matches!(
            setup::write_shortcut(&menu, "Capri", &outside, &ours),
            Err(SetupError::Outside { .. })
        ));
        let relative = Shortcut { target: PathBuf::from(r"Capri\capri.exe"), ..shortcut.clone() };
        assert!(matches!(
            setup::write_shortcut(&menu, "Capri", &relative, &ours),
            Err(SetupError::NotAbsolute(_))
        ));
        assert!(matches!(
            setup::write_shortcut(&menu, "..\\Capri", &shortcut, &ours),
            Err(SetupError::BadName(_))
        ));
        assert!(entries(&menu).is_empty(), "rien n'est écrit");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Le programme d'essai tourne : c'est lui qui exécute cet essai. **Ce qu'il vérifie n'est pas
    /// documenté** : qu'un `.exe` qui tourne refuse l'ouverture en écriture sans partage.
    #[test]
    fn the_running_test_program_is_in_use() {
        let running = std::env::current_exe().unwrap();
        let before = std::fs::metadata(&running).unwrap().len();
        assert_eq!(setup::usage(&running).unwrap(), Usage::InUse, "{}", running.display());
        assert_eq!(std::fs::metadata(&running).unwrap().len(), before, "rien n'est changé");
    }

    #[test]
    fn a_free_file_an_open_one_an_absent_one_and_a_folder_are_told_apart() {
        let base = scratch("usage");
        let free = base.join("libre.exe");
        std::fs::write(&free, b"MZ").unwrap();
        assert_eq!(setup::usage(&free).unwrap(), Usage::Free);
        assert_eq!(std::fs::read(&free).unwrap(), b"MZ", "rien n'est écrit");
        {
            // ouvert en lecture par un autre (std partage lecture, écriture et suppression) : notre
            // ouverture sans partage contredit son accès en lecture
            let _held = std::fs::File::open(&free).unwrap();
            assert_eq!(setup::usage(&free).unwrap(), Usage::InUse);
        }
        assert_eq!(setup::usage(&free).unwrap(), Usage::Free, "refermé, il est de nouveau libre");
        assert_eq!(setup::usage(&base.join("absent.exe")).unwrap(), Usage::Absent);
        assert_eq!(setup::usage(&base.join("absent").join("capri.exe")).unwrap(), Usage::Absent);
        assert_eq!(setup::usage(&base).unwrap(), Usage::NotAFile);
        assert!(matches!(setup::usage(Path::new(r"Capri\capri.exe")), Err(SetupError::NotAbsolute(_))));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Lance l'interpréteur de commandes du système, qui écrit un fichier et s'arrête aussitôt :
    /// rien ne reste en vie, et aucune fenêtre ne s'ouvre (sans console). Jamais Capri.
    #[test]
    fn a_program_starts_without_a_console_and_is_not_waited_for() {
        let base = scratch("lance");
        let marker = base.join("lance.txt");
        let root = std::env::var_os("SystemRoot").expect("SystemRoot");
        let shell = PathBuf::from(root).join("System32").join("cmd.exe");
        let args: Vec<&OsStr> = vec![
            OsStr::new("/d"),
            OsStr::new("/c"),
            OsStr::new("echo"),
            OsStr::new("lance>"),
            marker.as_os_str(),
        ];
        let started = Instant::now();
        let pid = setup::start_detached(&shell, &args).expect("lancé");
        assert!(pid > 0);
        assert!(started.elapsed() < Duration::from_secs(5), "pas attendu : {:?}", started.elapsed());
        let deadline = Instant::now() + Duration::from_secs(20);
        while !std::fs::read_to_string(&marker).is_ok_and(|text| text.starts_with("lance")) {
            assert!(Instant::now() < deadline, "le programme n'a rien écrit");
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(matches!(setup::start_detached(Path::new("cmd.exe"), &[]), Err(SetupError::NotAbsolute(_))));
        assert!(matches!(setup::start_detached(&base.join("absent.exe"), &[]), Err(SetupError::Io { .. })));
        // le fichier peut être encore tenu un instant par l'interpréteur qui finit
        let deadline = Instant::now() + Duration::from_secs(10);
        while std::fs::remove_dir_all(&base).is_err() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Le contrat de `World::rename` : rien n'est jamais remplacé, ni un fichier, ni un dossier
    /// vide, ni un dossier plein ; et ce qui devait être renommé reste à sa place.
    #[test]
    fn renaming_never_replaces_anything() {
        let base = scratch("renomme");
        let source = base.join("source");
        std::fs::write(&source, b"la source").unwrap();
        // par-dessus un fichier
        let file = base.join("fichier");
        std::fs::write(&file, b"le fichier").unwrap();
        assert!(matches!(setup::rename_no_replace(&source, &file), Err(SetupError::System { .. })));
        assert_eq!(std::fs::read(&file).unwrap(), b"le fichier");
        // par-dessus un dossier vide, puis un dossier plein
        let empty = base.join("vide");
        std::fs::create_dir(&empty).unwrap();
        assert!(setup::rename_no_replace(&source, &empty).is_err());
        assert!(empty.is_dir() && entries(&empty).is_empty());
        let full = base.join("plein");
        std::fs::create_dir(&full).unwrap();
        std::fs::write(full.join("dedans"), b"dedans").unwrap();
        assert!(setup::rename_no_replace(&source, &full).is_err());
        assert_eq!(entries(&full), ["dedans"]);
        assert_eq!(std::fs::read(&source).unwrap(), b"la source", "la source n'a pas bougé");
        // un dossier non plus ne remplace rien
        let folder = base.join("dossier");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("x"), b"x").unwrap();
        for occupied in [&file, &empty, &full] {
            assert!(setup::rename_no_replace(&folder, occupied).is_err(), "{}", occupied.display());
        }
        assert_eq!(entries(&folder), ["x"]);
        // la place libre : renommé, d'un coup
        let moved = base.join("dossier-renomme");
        setup::rename_no_replace(&folder, &moved).unwrap();
        assert!(!folder.exists() && entries(&moved) == ["x"]);
        setup::rename_no_replace(&source, &base.join("source-renommee")).unwrap();
        assert!(!source.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_instance_lock_is_taken_once_and_given_back_when_dropped() {
        let name = format!("capri-setup-essai-{}", std::process::id());
        let first = setup::lock_instance(&name).unwrap();
        assert!(first.is_some(), "pris");
        assert!(setup::lock_instance(&name).unwrap().is_none(), "pris deux fois : refusé");
        drop(first);
        let again = setup::lock_instance(&name).unwrap();
        assert!(again.is_some(), "rendu, il se reprend");
        // un autre nom est un autre verrou
        assert!(setup::lock_instance(&format!("{name}-autre")).unwrap().is_some());
    }

    /// Le gestionnaire est appelé directement : jamais `GenerateConsoleCtrlEvent`, qui enverrait le
    /// signal à toute la console, lanceur des essais compris.
    #[test]
    fn ctrl_c_only_raises_the_flag_and_is_handled() {
        let before = setup::interruptions().load(Ordering::SeqCst);
        assert_eq!(on_control(CTRL_C_EVENT), 1, "traité : le processus continue");
        assert!(setup::interrupted().load(Ordering::SeqCst));
        assert_eq!(on_control(CTRL_BREAK_EVENT), 1);
        assert!(setup::interruptions().load(Ordering::SeqCst) >= before + 2);
        // la console fermée suit son cours (le processus sera terminé)
        let counted = setup::interruptions().load(Ordering::SeqCst);
        assert_eq!(on_control(windows_sys::Win32::System::Console::CTRL_CLOSE_EVENT), 0);
        assert_eq!(setup::interruptions().load(Ordering::SeqCst), counted, "pas compté");
        // posé pour de bon (le lanceur des essais peut n'avoir aucune console : le résultat n'est
        // pas exigé ; le gestionnaire lui-même est essayé ci-dessus)
        let _ = setup::watch_interrupts();
    }

    #[test]
    fn a_buffer_is_read_up_to_its_zero_and_never_when_full() {
        let text: Vec<u16> = "C:\\x".encode_utf16().collect();
        let mut buffer = [0u16; 8];
        buffer[..text.len()].copy_from_slice(&text);
        assert_eq!(from_buffer(&buffer), Some(PathBuf::from("C:\\x")));
        assert_eq!(from_buffer(&[0u16; 8]), None, "vide");
        assert_eq!(from_buffer(&[b'a' as u16; 8]), None, "sans zéro");
        let mut full = [b'a' as u16; 8];
        full[7] = 0;
        assert_eq!(from_buffer(&full), None, "plein : peut-être coupé");
        assert!(matches!(wide(OsStr::new("a\u{0}b")), Err(SetupError::Nul(_))));
        assert_eq!(wide(OsStr::new("ab")).unwrap(), [b'a' as u16, b'b' as u16, 0]);
    }
}
