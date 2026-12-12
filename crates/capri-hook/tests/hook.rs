//! Le binaire `capri-hook`, lancé pour de vrai comme le ferait Claude Code.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use capri_claude::protocol::{Event, MAX_LINE_BYTES, Message, Said};
use capri_ipc::{Endpoint, Listener};

const PRE_TOOL_USE: &str = r#"{
  "session_id": "abc123",
  "transcript_path": "/home/user/.claude/projects/x/transcript.jsonl",
  "cwd": "/home/user/my-project",
  "permission_mode": "default",
  "hook_event_name": "PreToolUse",
  "tool_name": "Bash",
  "tool_input": { "command": "npm test", "description": "Run test suite", "timeout": 120000 },
  "tool_use_id": "toolu_01ABC123"
}"#;

/// Le canal d'un essai, dont le dossier est retiré avec tout ce qu'il contient quand l'essai le
/// lâche.
struct Scratch(Endpoint);

impl std::ops::Deref for Scratch {
    type Target = Endpoint;

    fn deref(&self) -> &Endpoint {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(capri_dir(&self.0));
    }
}

/// Un canal de test dans un dossier neuf, au chemin court.
fn endpoint(name: &str) -> Scratch {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let unique =
        format!("capri-hook-{}-{}-{name}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed));
    let mut base = std::env::temp_dir();
    if cfg!(unix) && base.as_os_str().len() > 55 {
        base = PathBuf::from("/tmp");
    }
    let dir = base.join(unique);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(Endpoint::at(dir.join(if cfg!(windows) { "hook-pipe.txt" } else { "hook.sock" })))
}

/// Le hook, avec le canal de ce test et son dossier de Capri à lui (celui du canal) : jamais
/// celui de l'utilisateur. Sans rien d'autre, le miroir y est désactivé.
fn hook(endpoint: &Endpoint) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_capri-hook"));
    command
        .arg("--capri-managed")
        .env("CAPRI_SOCKET", endpoint.path())
        .env("CAPRI_CONFIG_DIR", capri_dir(endpoint))
        .env_remove("CAPRI_HOOK_DEBUG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Le hook en mode débogage : il dit sur la sortie d'erreur ce qu'il a fait.
fn debugging(endpoint: &Endpoint) -> Command {
    let mut command = hook(endpoint);
    command.env("CAPRI_HOOK_DEBUG", "1");
    command
}

/// Le dossier de Capri du test : celui de son canal.
fn capri_dir(endpoint: &Endpoint) -> &Path {
    endpoint.path().parent().expect("le canal est dans un dossier")
}

/// Écrit le réglage du miroir dans le dossier de Capri du test.
fn set_mirror(endpoint: &Endpoint, contents: &[u8]) {
    let file = capri_dir(endpoint).join("claude-code.json");
    let _ = std::fs::remove_dir_all(&file);
    std::fs::write(file, contents).unwrap();
}

/// Un `Stop` comme celui de la documentation, avec cette réponse de Claude.
fn stop(answer: &str, extra: &str) -> String {
    format!(
        r#"{{"session_id":"abc123","cwd":"/home/user/my-project","permission_mode":"default",
            "hook_event_name":"Stop","stop_hook_active":false,"last_assistant_message":{},
            "background_tasks":[],"session_crons":[]{extra}}}"#,
        json_string(answer)
    )
}

/// `text` en chaîne JSON.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

const ANSWER: &str =
    "J'ai relu secret.rs : la clé sk-123 traînait.\n\n[Capri] C'est réglé, on peut souffler.";

/// La phrase que porte la fin de tour reçue, s'il y en a une.
fn said_in(line: &str) -> Option<String> {
    match Message::decode(line).expect("une ligne du protocole").event {
        Event::TurnEnd { said } => said.map(Said::into_text),
        other => panic!("pas une fin de tour : {other:?}"),
    }
}

/// La durée de vie du hook (`LIFETIME` de `src/main.rs`, que `the_lifetime_expected_here_is_the_hooks`
/// garde d'accord) : passé ce délai, il sort avec le code 0 quoi qu'il soit en train de faire, sans
/// avoir rien envoyé s'il n'avait pas encore fini de lire son entrée.
const HOOK_LIFETIME: Duration = Duration::from_secs(2);
/// Au-delà, un hook lancé par un essai est tenu pour planté, et tué : un échec net, pas un blocage.
const HOOK_DEADLINE: Duration = Duration::from_secs(30);
/// Le temps laissé à une ligne pour arriver une fois le hook sorti. Une ligne envoyée est déjà dans
/// la file du canal à ce moment-là : cette marge ne sert qu'à une machine très chargée, et ne coûte
/// rien quand la ligne est là.
const LINE_WAIT: Duration = Duration::from_secs(5);
/// Le temps qu'un hook rapide met à sortir, mesuré du lancement à la sortie.
const QUICK: Duration = Duration::from_millis(1500);
/// Combien de fois un essai relance un hook que sa durée de vie a coupé avant qu'il n'ait rien fait.
const ATTEMPTS: usize = 4;

/// Attend la sortie de `child` au plus `limit`, puis le tue et échoue : jamais un essai qui pend.
fn wait_for(child: &mut Child, limit: Duration, what: &str) -> ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if started.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{what} ne s'arrête pas en {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Ce qu'un lancement du hook a rendu, et le temps qu'il a pris, du lancement à la sortie.
struct Ran {
    output: Output,
    took: Duration,
}

impl Ran {
    /// Sorti en ayant atteint sa durée de vie : il a pu être coupé avant d'avoir envoyé quoi que ce
    /// soit (sa durée de vie court depuis le début de son `main`, donc après le lancement). Un hook qui
    /// sort plus vite que cela a fini de lui-même.
    fn hit_its_lifetime(&self) -> bool {
        self.took >= HOOK_LIFETIME
    }
}

/// Lit un tube jusqu'au bout sur un fil à part.
fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

/// Lance le hook, lui écrit `input` puis ferme son entrée, comme Claude Code. L'écriture et la lecture
/// de ses sorties se font à part, et l'attente de sa sortie est bornée (`HOOK_DEADLINE`).
fn launch(mut command: Command, input: &[u8]) -> Ran {
    let started = Instant::now();
    let mut child = command.spawn().expect("lancement de capri-hook");
    let mut stdin = child.stdin.take().unwrap();
    let stdout = drain(child.stdout.take().unwrap());
    let stderr = drain(child.stderr.take().unwrap());
    let input = input.to_vec();
    // le hook peut partir avant d'avoir tout lu : ce n'est pas une erreur du test ; l'entrée est
    // fermée quand le fil se termine, comme le fait Claude Code
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let status = wait_for(&mut child, HOOK_DEADLINE, "capri-hook");
    let took = started.elapsed();
    writer.join().unwrap();
    Ran { output: Output { status, stdout: stdout.join().unwrap(), stderr: stderr.join().unwrap() }, took }
}

/// Lance le hook une fois et rend sa sortie (voir `launch`).
fn run(command: Command, input: &[u8]) -> Output {
    launch(command, input).output
}

/// La file des lignes que Capri recevrait : le canal du test, écouté sur un fil à part pour que
/// l'attente d'une ligne soit bornée. Un hook sorti sans rien envoyer donne `None`, pas un blocage.
struct Inbox {
    lines: mpsc::Receiver<Result<String, String>>,
    stop: Arc<AtomicBool>,
    endpoint: Endpoint,
}

impl Inbox {
    fn open(endpoint: &Endpoint) -> Self {
        let mut listener = Listener::bind(endpoint, MAX_LINE_BYTES).unwrap();
        let (sender, lines) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let asked = Arc::clone(&stop);
        std::thread::spawn(move || {
            while !asked.load(Ordering::SeqCst) {
                let line = listener.next_line().map_err(|err| err.to_string());
                let failed = line.is_err();
                if asked.load(Ordering::SeqCst) || sender.send(line).is_err() || failed {
                    break;
                }
            }
        });
        Self { lines, stop, endpoint: endpoint.clone() }
    }

    /// La prochaine ligne reçue, ou `None` si rien n'est arrivé en `wait`.
    fn line(&self, wait: Duration) -> Option<String> {
        match self.lines.recv_timeout(wait) {
            Ok(Ok(line)) => Some(line),
            Ok(Err(err)) => panic!("le canal de Capri a échoué : {err}"),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => panic!("le fil qui écoute le canal s'est arrêté"),
        }
    }
}

impl Drop for Inbox {
    fn drop(&mut self) {
        // le fil attend une connexion : une dernière ligne le réveille, il voit qu'il doit s'arrêter
        self.stop.store(true, Ordering::SeqCst);
        let _ = capri_ipc::send_line(&self.endpoint, "fin", Duration::from_millis(150));
    }
}

/// Lance le hook (une commande neuve à chaque fois : `make`) et rend ce qu'il a rendu avec la ligne
/// qu'il a envoyée à `inbox`. Un lancement qui sort **sans rien envoyer après avoir atteint sa durée
/// de vie** est relancé, au plus `ATTEMPTS` fois : sur une machine chargée, le hook peut y arriver
/// avant d'avoir reçu son entrée, et il sort alors en silence, ce que doit faire un hook en retard.
/// Un hook qui sort **plus vite** sans rien envoyer est un défaut, et l'essai échoue tout de suite.
/// Chaque lancement, relancé ou non, doit être invisible (code 0, rien sur la sortie standard).
fn deliver(make: impl Fn() -> Command, input: &[u8], inbox: &Inbox) -> (Ran, String) {
    for attempt in 1..=ATTEMPTS {
        let ran = launch(make(), input);
        assert_invisible(&ran.output);
        if let Some(line) = inbox.line(LINE_WAIT) {
            return (ran, line);
        }
        assert!(
            ran.hit_its_lifetime(),
            "le hook est sorti en {:?}, avant sa durée de vie, sans rien envoyer (sortie d'erreur : {:?})",
            ran.took,
            String::from_utf8_lossy(&ran.output.stderr)
        );
        eprintln!("lancement {attempt}/{ATTEMPTS} : coupé par sa durée de vie ({:?}), relancé", ran.took);
    }
    panic!("le hook n'a rien envoyé en {ATTEMPTS} lancements, tous coupés par sa durée de vie");
}

/// Comme `deliver`, pour un essai qui vérifie que le hook est **rapide** (`QUICK`). Un lancement lent
/// n'en dit pas autant sur le hook que sur la machine, qui peut être saturée : il est relancé, au plus
/// `ATTEMPTS` fois, et seul un lancement rapide est rendu. Un hook qui est lent à chaque lancement
/// échoue, avec les durées relevées.
fn deliver_quickly(make: impl Fn() -> Command, input: &[u8], inbox: &Inbox) -> (Ran, String) {
    let mut took = Vec::new();
    for _ in 1..=ATTEMPTS {
        let (ran, line) = deliver(&make, input, inbox);
        if ran.took < QUICK {
            return (ran, line);
        }
        eprintln!("lancement lent ({:?}), relancé", ran.took);
        took.push(ran.took);
    }
    panic!("le hook n'a jamais été plus rapide que {QUICK:?} en {ATTEMPTS} lancements : {took:?}");
}

/// Lance le hook sans Capri pour mesurer le temps qu'il met à partir : même règle que
/// `deliver_quickly` pour un lancement lent.
fn leave_quickly(make: impl Fn() -> Command, input: &[u8]) -> Ran {
    let mut took = Vec::new();
    for _ in 1..=ATTEMPTS {
        let ran = launch(make(), input);
        assert_invisible(&ran.output);
        if ran.took < QUICK {
            return ran;
        }
        eprintln!("lancement lent ({:?}), relancé", ran.took);
        took.push(ran.took);
    }
    panic!("le hook n'a jamais été plus rapide que {QUICK:?} en {ATTEMPTS} lancements : {took:?}");
}

/// Comme `deliver`, pour un hook en mode débogage dont on lit ce qu'il dit sur la sortie d'erreur :
/// il en écrit toujours une ligne entière, sauf si sa durée de vie l'a coupé, auquel cas il est
/// relancé. Coupé, il a pu n'en écrire que le début : sa ligne part en plusieurs écritures
/// (« capri-hook : », son rapport, puis le saut de ligne ; vu le 12 décembre 2026 en branchant sa
/// sortie d'erreur sur une socket à datagrammes), et sa durée de vie peut l'arrêter entre deux. Un
/// hook sorti plus vite que sa durée de vie est toujours rendu, tel quel : l'essai juge sa ligne.
fn explain(make: impl Fn() -> Command, input: &[u8]) -> Ran {
    for attempt in 1..=ATTEMPTS {
        let ran = launch(make(), input);
        assert_invisible(&ran.output);
        if ran.output.stderr.ends_with(b"\n") || !ran.hit_its_lifetime() {
            return ran;
        }
        eprintln!(
            "lancement {attempt}/{ATTEMPTS} : coupé par sa durée de vie ({:?}) avant d'avoir fini sa ligne ({:?}), relancé",
            ran.took,
            String::from_utf8_lossy(&ran.output.stderr)
        );
    }
    panic!("le hook n'a dit aucune ligne entière en {ATTEMPTS} lancements, tous coupés par sa durée de vie");
}

/// Ce que Claude Code doit toujours voir : succès, et pas un octet sur la sortie standard.
fn assert_invisible(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "code de sortie");
    assert!(output.stdout.is_empty(), "sortie standard : {:?}", String::from_utf8_lossy(&output.stdout));
}

#[test]
fn forwards_the_event_and_stays_invisible() {
    let endpoint = endpoint("envoi");
    let inbox = Inbox::open(&endpoint);
    let (ran, line) = deliver(|| hook(&endpoint), PRE_TOOL_USE.as_bytes(), &inbox);
    let output = ran.output;
    assert_invisible(&output);
    assert!(output.stderr.is_empty(), "sortie d'erreur : {:?}", String::from_utf8_lossy(&output.stderr));

    let message = Message::decode(&line).unwrap();
    assert_eq!(message.session, "abc123");
    assert_eq!(message.cwd.as_deref(), Some("/home/user/my-project"));
    assert!(message.at_ms > 1_700_000_000_000, "heure du hook : {}", message.at_ms);
    assert_eq!(
        message.event,
        Event::ToolStart {
            tool: "Bash".into(),
            id: Some("toolu_01ABC123".into()),
            summary: Some("Run test suite".into())
        }
    );
}

#[test]
fn without_capri_it_leaves_quietly_and_fast() {
    let endpoint = endpoint("absente");
    // Un premier lancement, non chronométré : macOS inspecte un binaire tout juste compilé la
    // première fois qu'il s'exécute, ce qui peut prendre plus d'une seconde et ne dit rien du hook.
    run(hook(&endpoint), PRE_TOOL_USE.as_bytes());
    let ran = leave_quickly(|| hook(&endpoint), PRE_TOOL_USE.as_bytes());
    assert!(ran.output.stderr.is_empty());
    assert!(ran.took < QUICK, "{:?}", ran.took);
}

#[test]
fn garbage_unknown_events_and_empty_input_are_not_errors() {
    let endpoint = endpoint("rebut");
    let inbox = Inbox::open(&endpoint);
    for input in [
        &b"pas du json"[..],
        b"",
        b"{}",
        br#"{"session_id":"s","hook_event_name":"PreCompact"}"#,
        &[0xff, 0xfe],
    ] {
        assert_invisible(&run(hook(&endpoint), input));
    }
    // rien de tout cela n'a été transmis : la prochaine ligne reçue est celle-ci
    let (_, line) = deliver(|| hook(&endpoint), br#"{"session_id":"s","hook_event_name":"Stop"}"#, &inbox);
    assert_eq!(Message::decode(&line).unwrap().event, Event::TurnEnd { said: None });
}

#[test]
fn a_huge_payload_becomes_a_small_line() {
    let endpoint = endpoint("gros");
    let inbox = Inbox::open(&endpoint);
    let input = format!(
        r#"{{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{{"file_path":"/a/b/gros.txt","content":"{}"}}}}"#,
        "x".repeat(3_000_000)
    );
    let (_, line) = deliver(|| hook(&endpoint), input.as_bytes(), &inbox);
    assert!(line.len() < 300, "{} octets", line.len());
    assert!(
        matches!(Message::decode(&line).unwrap().event, Event::ToolStart { summary: Some(s), .. } if s == "gros.txt")
    );
}

#[test]
fn it_never_outlives_its_welcome_even_if_stdin_stays_open() {
    let endpoint = endpoint("pendu");
    let mut child = hook(&endpoint).spawn().unwrap();
    let stdin = child.stdin.take().unwrap(); // gardée ouverte, sans rien écrire
    let status = wait_for(&mut child, Duration::from_secs(6), "capri-hook");
    drop(stdin);
    assert_eq!(status.code(), Some(0));
}

#[test]
fn debug_mode_explains_itself_on_stderr_only() {
    let endpoint = endpoint("debug");
    let output = explain(|| debugging(&endpoint), PRE_TOOL_USE.as_bytes()).output;
    assert_invisible(&output);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "capri-hook : Capri n'écoute pas\n");

    let output = explain(|| debugging(&endpoint), b"pas du json").output;
    assert_invisible(&output);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.starts_with("capri-hook : échec : entrée illisible") && said.ends_with('\n'), "{said:?}");
}

#[test]
fn the_mirror_is_off_by_default_and_then_nothing_more_is_sent() {
    let endpoint = endpoint("miroir-eteint");
    let inbox = Inbox::open(&endpoint);
    for setting in [None, Some(&b"{\n  \"mirror\": false\n}\n"[..])] {
        if let Some(setting) = setting {
            set_mirror(&endpoint, setting);
        }
        let (ran, line) = deliver(|| hook(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
        assert!(ran.output.stderr.is_empty());
        assert_eq!(said_in(&line), None);
        for absent in ["souffler", "secret", "sk-123", "said", "Capri"] {
            assert!(!line.contains(absent), "{absent} dans {line}");
        }
        // la même ligne qu'avant le miroir, à l'heure près
        let message = Message::decode(&line).unwrap();
        assert_eq!(
            line,
            format!(
                r#"{{"v":1,"session":"abc123","cwd":"/home/user/my-project","at_ms":{},"kind":"turn_end"}}"#,
                message.at_ms
            )
        );
    }
}

#[test]
fn with_the_mirror_on_only_the_marked_line_of_the_main_session_is_sent() {
    let endpoint = endpoint("miroir");
    let inbox = Inbox::open(&endpoint);
    set_mirror(&endpoint, b"{\n  \"mirror\": true\n}\n");

    let (ran, line) = deliver(|| hook(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
    assert!(ran.output.stderr.is_empty());
    assert_eq!(said_in(&line).as_deref(), Some("C'est réglé, on peut souffler."));
    assert!(!line.contains("secret") && !line.contains("sk-123"), "rien d'autre de la réponse : {line}");

    // pas de ligne marquée, un Stop dans un sous-agent, un SubagentStop : rien de plus qu'avant
    let (_, line) = deliver(|| hook(&endpoint), stop("Fini, sans rien pour elle.", "").as_bytes(), &inbox);
    assert_eq!(said_in(&line), None);
    let (_, line) = deliver(|| hook(&endpoint), stop(ANSWER, r#","agent_id":"a1""#).as_bytes(), &inbox);
    assert_eq!(said_in(&line), None);
    let subagent = br#"{"session_id":"s","hook_event_name":"SubagentStop","agent_id":"a1","agent_type":"Explore","last_assistant_message":"[Capri] Pas moi."}"#;
    let (_, line) = deliver(|| hook(&endpoint), subagent, &inbox);
    assert!(matches!(Message::decode(&line).unwrap().event, Event::AgentEnd { .. }));
    assert!(!line.contains("Pas moi"));

    // le reste ne change pas
    let (_, line) = deliver(|| hook(&endpoint), PRE_TOOL_USE.as_bytes(), &inbox);
    assert!(matches!(Message::decode(&line).unwrap().event, Event::ToolStart { .. }));
}

#[test]
fn an_unreadable_mirror_setting_counts_as_off() {
    let endpoint = endpoint("miroir-illisible");
    let inbox = Inbox::open(&endpoint);
    let too_big = format!("{{\"mirror\":true,\"bourrage\":\"{}\"}}", "x".repeat(5_000));
    for setting in [
        &b"{ cass\xc3\xa9"[..],
        b"{\"mirror\":\"oui\"}",
        b"[true]",
        b"\xff\xfe{\"mirror\":true}",
        b"",
        too_big.as_bytes(),
    ] {
        set_mirror(&endpoint, setting);
        let (ran, line) = deliver(|| hook(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
        assert!(ran.output.stderr.is_empty());
        assert_eq!(said_in(&line), None, "{}", String::from_utf8_lossy(setting));
    }

    // un dossier à la place du fichier
    let file = capri_dir(&endpoint).join("claude-code.json");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let (_, line) = deliver(|| hook(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
    assert_eq!(said_in(&line), None);
    std::fs::remove_dir(&file).unwrap();

    // un tube nommé à la place du fichier : surtout ne pas l'ouvrir, la lecture bloquerait
    #[cfg(unix)]
    {
        let made = Command::new("mkfifo").arg(&file).status().expect("mkfifo");
        assert!(made.success());
        let (ran, line) = deliver_quickly(|| hook(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
        assert_eq!(said_in(&line), None);
        assert!(ran.took < QUICK, "{:?}", ran.took);
        std::fs::remove_file(&file).unwrap();
    }

    // un dossier de Capri qui n'existe pas
    let elsewhere = || {
        let mut command = hook(&endpoint);
        command.env("CAPRI_CONFIG_DIR", capri_dir(&endpoint).join("nulle-part"));
        command
    };
    let (_, line) = deliver(elsewhere, stop(ANSWER, "").as_bytes(), &inbox);
    assert_eq!(said_in(&line), None);
}

#[test]
fn a_huge_answer_with_the_mirror_on_stays_small_quick_and_invisible() {
    let endpoint = endpoint("miroir-gros");
    let inbox = Inbox::open(&endpoint);
    set_mirror(&endpoint, b"{\"mirror\":true}");
    let answer = format!(
        "{}\n```\n[Capri] Dans un bloc de code.\n```\n[Capri] {}",
        "Une réponse très longue. ".repeat(120_000),
        "😀 \"guillemets\" et \\ ".repeat(400)
    );
    assert!(answer.len() > 3_000_000);
    let input = stop(&answer, "");
    // un premier lancement, non chronométré (voir `without_capri_it_leaves_quietly_and_fast`)
    let _ = deliver(|| hook(&endpoint), PRE_TOOL_USE.as_bytes(), &inbox);

    let (ran, line) = deliver_quickly(|| hook(&endpoint), input.as_bytes(), &inbox);
    assert!(ran.output.stderr.is_empty());
    assert!(ran.took < QUICK, "{:?}", ran.took);
    assert!(line.len() < 2_500, "{} octets", line.len());
    let said = said_in(&line).expect("la ligne marquée, hors du bloc de code");
    assert!(said.starts_with("😀 \"guillemets\" et \\ 😀"), "{said}");
    assert_eq!(said.chars().count(), capri_claude::mirror::MAX_SAID_CHARS);
    assert!(said.len() <= capri_claude::mirror::MAX_SAID_BYTES);
}

#[test]
fn with_the_mirror_on_it_still_never_outlives_its_welcome() {
    let endpoint = endpoint("miroir-pendu");
    set_mirror(&endpoint, b"{\"mirror\":true}");
    let mut child = hook(&endpoint).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // le début d'un Stop, puis plus rien, entrée gardée ouverte
    let _ =
        stdin.write_all(br#"{"hook_event_name":"Stop","last_assistant_message":"[Capri] Je n'ai pas fini"#);
    let status = wait_for(&mut child, Duration::from_secs(6), "capri-hook");
    drop(stdin);
    assert_eq!(status.code(), Some(0));
    let mut stdout = Vec::new();
    std::io::Read::read_to_end(&mut child.stdout.take().unwrap(), &mut stdout).unwrap();
    assert!(stdout.is_empty());
}

#[test]
fn debug_mode_never_quotes_the_line_for_capri() {
    let endpoint = endpoint("miroir-debug");
    let inbox = Inbox::open(&endpoint);
    set_mirror(&endpoint, b"{\"mirror\":true}");
    let (ran, line) = deliver(|| debugging(&endpoint), stop(ANSWER, "").as_bytes(), &inbox);
    assert_eq!(
        String::from_utf8_lossy(&ran.output.stderr).trim(),
        "capri-hook : fin de tour transmise, avec une phrase pour Capri"
    );
    assert!(said_in(&line).is_some());
}

#[test]
fn the_lifetime_expected_here_is_the_hooks() {
    let source = include_str!("../src/main.rs");
    assert!(
        source.contains(&format!(
            "const LIFETIME: Duration = Duration::from_secs({});",
            HOOK_LIFETIME.as_secs()
        )),
        "HOOK_LIFETIME ne suit plus LIFETIME de src/main.rs"
    );
}

#[test]
fn waiting_for_a_line_that_never_comes_ends_by_itself() {
    // le cas qui figeait les essais : personne n'envoie rien, l'attente doit finir
    let endpoint = endpoint("rien");
    let inbox = Inbox::open(&endpoint);
    let started = Instant::now();
    assert_eq!(inbox.line(Duration::from_millis(200)), None);
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
}
