//! Ce que partagent les essais de l'installeur : un faux serveur **de cette machine** (jamais
//! GitHub ni `raw.githubusercontent.com`), qui compte ce qu'on lui demande ; une fausse version
//! (deux faux programmes, trois fausses images) ; des dossiers d'essai sous le dossier temporaire
//! (jamais le vrai dossier des programmes ni le vrai menu Démarrer) ; et le programme témoin,
//! lancé à la place du programme installé (jamais une vraie Capri).

#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use capri_chat::update::digest;
use capri_chat::update::setup::{self as core, Context, Outcome};
use capri_chat::update::{Route, Source};
use capri_core::images::Catalog;
use capri_setup::front::Console;
use capri_setup::world::{Executor, Rehearsing, Witness};

/// La version publiée par le faux serveur.
pub const VERSION: &str = "0.4.0";
pub const PROGRAM: &[u8] = b"MZ faux capri.exe de la 0.4.0, pour les essais";
pub const HOOK: &[u8] = b"MZ faux capri-hook.exe de la 0.4.0";
pub const REPOSITORY: &str = "un/depot";
pub const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
/// Le programme témoin : ce binaire, en version de débogage.
pub const WITNESS: &str = env!("CARGO_BIN_EXE_capri-setup");

pub fn hex(bytes: &[u8]) -> String {
    digest::hex(&digest::sha256(bytes))
}

pub fn image_bytes(name: &str) -> Vec<u8> {
    format!("fausse image {name}").into_bytes()
}

/// Trois images que l'app lit, dans deux dossiers, et une qu'elle ne lit pas.
pub fn catalog_text() -> String {
    let line = |role: &str, name: &str| {
        let bytes = image_bytes(name);
        format!("{} {} {role} {name}", hex(&bytes), bytes.len())
    };
    [
        format!("source {REPOSITORY} {REVISION} assets/perch capri/perch"),
        line("app", "perch.png"),
        line("app", "perch_blink.png"),
        line("extra", "pas-lue.png"),
        format!("source {REPOSITORY} {REVISION} assets capri"),
        line("app", "capri-cutout.png"),
    ]
    .join("\n")
        + "\n"
}

pub fn catalog() -> Catalog {
    Catalog::parse(&catalog_text()).expect("la petite liste")
}

/// Les images de l'app : leur chemin dans l'installation, et leur nom.
pub const APP_IMAGES: [(&str, &str); 3] = [
    ("assets/capri/perch/perch.png", "perch.png"),
    ("assets/capri/perch/perch_blink.png", "perch_blink.png"),
    ("assets/capri/capri-cutout.png", "capri-cutout.png"),
];

/// Le chemin, sur le serveur, d'une image de la liste.
pub fn image_path(name: &str) -> String {
    let origin = if name == "capri-cutout.png" { "assets" } else { "assets/perch" };
    format!("/{REPOSITORY}/{REVISION}/{origin}/{name}")
}

pub const MANIFEST_PATH: &str = "/releases/latest/download/latest.json";
pub const PROGRAM_PATH: &str = "/releases/download/v0.4.0/capri-windows-x86_64.exe";
pub const HOOK_PATH: &str = "/releases/download/v0.4.0/capri-hook-windows-x86_64.exe";

pub fn manifest(bundle: u32) -> String {
    format!(
        r#"{{"format": 1, "version": "{VERSION}", "bundle": {bundle}, "targets": {{
          "windows-x86_64": {{"files": [
            {{"name": "capri.exe", "asset": "capri-windows-x86_64.exe", "size": {}, "sha256": "{}"}},
            {{"name": "capri-hook.exe", "asset": "capri-hook-windows-x86_64.exe", "size": {}, "sha256": "{}"}}
          ]}}
        }}}}"#,
        PROGRAM.len(),
        hex(PROGRAM),
        HOOK.len(),
        hex(HOOK)
    )
}

// ——— le faux serveur ———

/// Ce qu'il répond à un chemin.
#[derive(Clone)]
pub enum Reply {
    Body(Vec<u8>),
    /// Une redirection vers ce chemin, du même serveur.
    Redirect(String),
    /// Lève ce drapeau (un Ctrl+C), puis envoie ces octets.
    RaiseThen(Arc<AtomicBool>, Vec<u8>),
}

#[derive(Default)]
struct State {
    replies: HashMap<String, Reply>,
    hits: HashMap<String, u32>,
}

/// Un faux serveur, sur `127.0.0.1` : une connexion par requête, servie par son propre fil.
pub struct Server {
    pub port: u16,
    state: Arc<Mutex<State>>,
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("un port libre");
        let port = listener.local_addr().expect("son adresse").port();
        let state = Arc::new(Mutex::new(State::default()));
        let shared = Arc::clone(&state);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let state = Arc::clone(&shared);
                std::thread::spawn(move || serve(stream, &state, port));
            }
        });
        Self { port, state }
    }

    /// Une fausse version complète, du bundle `bundle`.
    pub fn publishing(bundle: u32) -> Self {
        let server = Self::start();
        server.set(MANIFEST_PATH, Reply::Body(manifest(bundle).into_bytes()));
        server.set(PROGRAM_PATH, Reply::Body(PROGRAM.to_vec()));
        server.set(HOOK_PATH, Reply::Body(HOOK.to_vec()));
        for name in ["perch.png", "perch_blink.png", "pas-lue.png", "capri-cutout.png"] {
            server.set(&image_path(name), Reply::Body(image_bytes(name)));
        }
        server
    }

    pub fn set(&self, path: &str, reply: Reply) {
        self.state.lock().unwrap().replies.insert(path.to_owned(), reply);
    }

    pub fn hits(&self, path: &str) -> u32 {
        self.state.lock().unwrap().hits.get(path).copied().unwrap_or(0)
    }

    pub fn all_hits(&self) -> HashMap<String, u32> {
        self.state.lock().unwrap().hits.clone()
    }

    pub fn manifest_url(&self) -> String {
        format!("http://127.0.0.1:{}{MANIFEST_PATH}", self.port)
    }

    pub fn source(&self) -> Source {
        Source::ThisMachine {
            url: self.manifest_url(),
            route: Route::this_machine(self.port).expect("règle"),
        }
    }
}

fn serve(mut stream: TcpStream, state: &Mutex<State>, port: u16) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 16 * 1024 {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head);
    let path = head.split_whitespace().nth(1).unwrap_or("").to_owned();
    let reply = {
        let mut state = state.lock().unwrap();
        *state.hits.entry(path.clone()).or_insert(0) += 1;
        state.replies.get(&path).cloned()
    };
    let response = match reply {
        None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        Some(Reply::Redirect(to)) => format!(
            "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port}{to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .into_bytes(),
        Some(Reply::Body(body)) => ok(&body),
        Some(Reply::RaiseThen(flag, body)) => {
            flag.store(true, Ordering::SeqCst);
            ok(&body)
        }
    };
    let _ = stream.write_all(&response);
    let _ = stream.flush();
}

fn ok(body: &[u8]) -> Vec<u8> {
    let mut response =
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
            .into_bytes();
    response.extend_from_slice(body);
    response
}

// ——— les dossiers d'essai ———

/// Un dossier neuf, propre à cet essai, sous le dossier temporaire ; écrit en chemin long, sans le
/// préfixe `\\?\` (sous Windows, le dossier temporaire des runners peut s'écrire en nom court, et
/// un raccourci relu le rend en nom long).
pub fn scratch(name: &str) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let unique = format!(
        "capri-setup-essai-{}-{}-{name}",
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

/// Les lieux d'une répétition.
pub struct Places {
    pub base: PathBuf,
    pub programs: PathBuf,
    pub menu: PathBuf,
    pub config: PathBuf,
    pub witness: PathBuf,
}

impl Places {
    pub fn new(name: &str) -> Self {
        let base = scratch(name);
        Self {
            programs: base.join("Programs"),
            menu: base.join("Menu"),
            config: base.join("Config"),
            witness: base.join("temoin.txt"),
            base,
        }
    }

    pub fn install(&self) -> PathBuf {
        self.programs.join("Capri")
    }

    pub fn log(&self) -> PathBuf {
        self.config.join("logs").join("setup.log")
    }

    /// Ce que le témoin a noté, une ligne par lancement.
    pub fn witnessed(&self) -> Vec<String> {
        std::fs::read_to_string(&self.witness).unwrap_or_default().lines().map(str::to_owned).collect()
    }

    /// Les noms dans le dossier des programmes.
    pub fn beside(&self) -> Vec<String> {
        names(&self.programs)
    }

    /// Le raccourci du menu Démarrer est-il là ?
    pub fn shortcut(&self) -> bool {
        self.menu.join("Capri.lnk").is_file()
    }
}

/// Les lieux d'essai partent avec l'essai (le fichier de verrou de repli compris, rangé dans
/// `config`) : rien ne traîne dans le dossier temporaire.
impl Drop for Places {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

pub fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map(|entries| {
            entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Tout ce que contient `folder`, en chemins relatifs écrits avec `/`, et le contenu des fichiers.
pub fn tree(folder: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(root: &Path, at: &Path, found: &mut Vec<(String, Option<Vec<u8>>)>) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            let relative: Vec<String> = path
                .strip_prefix(root)
                .unwrap()
                .iter()
                .map(|part| part.to_string_lossy().into_owned())
                .collect();
            if path.is_dir() {
                found.push((relative.join("/"), None));
                walk(root, &path, found);
            } else {
                found.push((relative.join("/"), Some(std::fs::read(&path).unwrap())));
            }
        }
    }
    let mut found = Vec::new();
    walk(folder, folder, &mut found);
    found.sort();
    found
}

/// Une installation complète de la fausse 0.4.0, et rien d'autre.
pub fn complete() -> Vec<(String, Option<Vec<u8>>)> {
    let credits = capri_setup::CREDITS.as_bytes().to_vec();
    let bundle = capri_setup::installer().bundle;
    let mark = capri_core::setup::install_mark(VERSION, bundle).into_bytes();
    let mut expected = vec![
        ("capri.exe".to_owned(), Some(PROGRAM.to_vec())),
        ("capri-hook.exe".to_owned(), Some(HOOK.to_vec())),
        ("CREDITS.md".to_owned(), Some(credits)),
        ("capri-installation".to_owned(), Some(mark)),
        ("assets".to_owned(), None),
        ("assets/capri".to_owned(), None),
        ("assets/capri/perch".to_owned(), None),
    ];
    for (at, name) in APP_IMAGES {
        expected.push((at.to_owned(), Some(image_bytes(name))));
    }
    expected.sort();
    expected
}

/// L'installeur, dans ce processus, par ses vrais exécutants (et le témoin), avec ces réponses
/// (une par ligne) et ce drapeau d'arrêt. Rend la conclusion et ce qu'a dit la console.
pub fn run(places: &Places, server: &Server, answers: &str, stop: &AtomicBool) -> (Outcome, String) {
    let catalog = catalog();
    let context = Context {
        installer: capri_setup::installer(),
        catalog: &catalog,
        source: server.source(),
        programs: places.programs.clone(),
        start_menu: places.menu.clone(),
        pid: std::process::id(),
        credits: capri_setup::CREDITS,
    };
    // un verrou à cet essai : les essais tournent en même temps
    let tag = hex(places.base.to_string_lossy().as_bytes())[..16].to_owned();
    let witness = Witness { program: PathBuf::from(WITNESS), journal: places.witness.clone() };
    let rehearsing = Rehearsing { lock_tag: tag, lock_dir: places.config.clone(), witness: Some(witness) };
    let mut world = Executor::rehearsal(stop, Some(places.log()), rehearsing);
    let interruptions = AtomicU32::new(0);
    let mut front =
        Console::new(std::io::Cursor::new(answers.as_bytes().to_vec()), Vec::new(), &interruptions);
    let outcome = core::run(&context, &mut front, &mut world);
    drop(world);
    let said = String::from_utf8(front.into_inner()).unwrap();
    check_journal(places);
    (outcome, said)
}

/// Le journal ne dit jamais un chemin de l'utilisateur ni une adresse.
pub fn check_journal(places: &Places) {
    let Ok(text) = std::fs::read_to_string(places.log()) else { return };
    let base = places.base.to_string_lossy().into_owned();
    for line in text.lines() {
        assert!(line.starts_with("[20") && line.contains("Z] "), "une heure : {line}");
        assert!(!line.contains(&base), "un chemin de l'utilisateur : {line}");
        assert!(!line.contains("://") && !line.contains('\\'), "une adresse ou un chemin : {line}");
        assert!(!line.contains("127.0.0.1:"), "une adresse : {line}");
    }
}
