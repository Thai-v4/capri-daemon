//! Répondre à Claude Code depuis Capri, côté application : la bulle au-dessus d'elle.
//!
//! Éteint par défaut ; allumé (`hook_setup::answers_enabled`), un thread attend les demandes sur leur
//! propre canal (`capri_ipc::AskListener`), et la boucle les montre une à la fois, la plus ancienne
//! d'abord, dans `capri_platform::BubbleWindow`. Ce que dit la demande vient de `capri_claude::answer`,
//! ce qu'en montre la bulle est composé ici ([`bubble_of`]), et les règles d'un clic qui compte sont
//! dans `capri_core::bubble`.
//!
//! La bulle n'est là que si Capri l'est, immobile, et qu'on ne se parle pas. Sinon la demande attend,
//! et reste de toute façon dans Claude. Elle suit Capri quand celle-ci change de place, sauf si la
//! souris est sur elle ou si elle a le clavier : elle ne bouge jamais sous un geste.
//!
//! Le journal dit qu'une demande est arrivée et ce qu'elle est devenue, **jamais ce qu'elle
//! contient**. Rien n'en est gardé une fois répondu.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

use capri_claude::Message;
use capri_claude::answer::{Ask, Desk, MAX_ASK_BYTES, Running, Verdict};
use capri_claude::text::file_name;
use capri_core::bubble::{self, Bubble, Choice, Content, Field, Question, Reply, Text};
use capri_core::{Rect, Vec2};
use capri_ipc::{AskLine, AskListener, Endpoint, IpcError, answers_endpoint};
use capri_platform::{BubbleWindow, Overlay, launch};

use crate::hook_setup;

/// Écart entre la bulle et Capri, en points.
const GAP_POINTS: f32 = 10.0;
/// Capri a bougé d'au moins cela, en points, pour que la bulle la suive.
const FOLLOW_POINTS: f32 = 6.0;
/// Entre deux essais de lui trouver une place, en pas de la boucle (un quart de seconde environ).
const RETRY_EVERY: u32 = 15;

/// Le raccourci qui donne le clavier à la bulle : des lettres à la même place en AZERTY et en QWERTY.
pub const SHORTCUT: &str = "⌃⌥R";

/// Là où en est Capri à ce pas.
pub struct Stage<'a> {
    pub overlay: &'a Overlay,
    /// Ce qu'elle occupe, sans son flottement.
    pub her: Rect,
    /// La part libre de l'écran (sans la barre des menus ni le Dock), ou l'écran.
    pub bounds: Rect,
    pub cursor: Option<Vec2>,
    /// Elle est là, et on ne se parle pas.
    pub free: bool,
    /// Rien ne la déplace en ce moment.
    pub still: bool,
}

pub struct AnswersView {
    asks: Receiver<(Ask, AskLine)>,
    desk: Desk<AskLine>,
    window: BubbleWindow,
    /// Où elle était quand la bulle s'est posée.
    beside: Vec2,
    /// Combien d'autres demandes la bulle annonce : recomposée seulement si cela change.
    others: usize,
    /// Combien de pas attendre avant de lui chercher de nouveau une place.
    pause: u32,
    /// Les sessions que des refus viennent d'arrêter, à dire au bandeau.
    stopped: Vec<String>,
    endpoint: Endpoint,
    home: Option<String>,
}

impl Drop for AnswersView {
    /// Le thread d'écoute ne s'arrête qu'avec le processus : la socket, elle, disparaît tout de suite,
    /// et le hook sait qu'il n'y a plus personne.
    fn drop(&mut self) {
        capri_ipc::retire(&self.endpoint);
        self.window.hide();
    }
}

impl AnswersView {
    /// Ouvre le canal des demandes. Si c'est impossible, le journal dit pourquoi, et la fenêtre de
    /// réglages que cela n'a pas démarré : on répond dans Claude, comme avant.
    pub fn start() -> Result<Self, Running> {
        let failed = |why: String| {
            log::warn!("pas de réponse à Claude Code depuis Capri : {why}");
            Err(Running::NotStarted)
        };
        let endpoint = match Endpoint::for_current_user() {
            Ok(events) => answers_endpoint(&events),
            Err(err) => return failed(err.to_string()),
        };
        let hook = match hook_setup::hook_binary_path() {
            Ok(hook) => hook,
            Err(err) => return failed(format!("{err:#}")),
        };
        let window = match BubbleWindow::new() {
            Ok(window) => window,
            Err(err) => return failed(err.to_string()),
        };
        #[cfg(debug_assertions)]
        if std::env::var_os("CAPRI_ANSWERS_REHEARSAL").is_some() {
            window.for_rehearsal();
        }
        let asks = match listen(&endpoint, hook) {
            Ok(asks) => asks,
            Err(err @ IpcError::AlreadyRunning) => {
                return failed(err.to_string()).map_err(|_| Running::AlreadyListening);
            }
            Err(err) => return failed(err.to_string()),
        };
        log::info!("on peut répondre à Claude Code depuis Capri");
        let home = std::env::var("HOME").ok().filter(|home| !home.is_empty());
        Ok(Self {
            asks,
            desk: Desk::default(),
            window,
            beside: Vec2::ZERO,
            others: 0,
            pause: 0,
            stopped: Vec::new(),
            endpoint,
            home,
        })
    }

    /// Les demandes arrivées, celles que Claude Code n'attend plus, et ce qu'on a répondu.
    fn sort_out(&mut self, events: &[Message]) {
        while let Ok((ask, line)) = self.asks.try_recv() {
            let kind = if ask.is_question() { "une question" } else { "une autorisation" };
            match self.desk.add(ask, line) {
                Some(_) => log::info!("Claude Code demande {kind} ({} en attente)", self.desk.len()),
                None => log::warn!("trop de demandes en attente : celle-ci reste dans Claude"),
            }
        }
        // d'abord ce qui est répondu : un clic accepté compte, même si une autre demande tombe
        for (id, reply) in self.window.drain() {
            self.answer(id, reply);
        }
        let gone = self.desk.sweep(AskLine::is_gone)
            + events.iter().map(|event| self.desk.hear(event)).sum::<usize>();
        if gone > 0 {
            log::info!(
                "Claude Code n'attend plus {gone} demande(s) : répondu dans Claude, ou session arrêtée"
            );
        }
    }

    /// Répond à la demande `id`, et à elle seule. Si elle n'est plus là, rien.
    fn answer(&mut self, id: u64, reply: Reply) {
        let Some((ask, line)) = self.desk.take(id) else {
            log::info!("réponse arrivée trop tard : Claude Code n'attendait plus");
            return;
        };
        let (verdict, done) = match reply {
            Reply::Allow => (Verdict::Allow, "autorisée"),
            Reply::Deny => (Verdict::Deny, "refusée"),
            Reply::Answer(picks) => (Verdict::Answer { picks }, "répondue"),
            // la connexion se ferme en la lâchant : la demande reste dans Claude
            Reply::Later => return log::info!("demande laissée à Claude"),
            Reply::Session => {
                log::info!("demande laissée à Claude, sa session au premier plan");
                if let Some(app) = ask.app.as_deref()
                    && let Err(err) = launch::bring_forward(app)
                {
                    log::warn!("la session n'a pas pu passer au premier plan : {err}");
                }
                return;
            }
        };
        match line.reply(&verdict.encode()) {
            Ok(()) => {
                log::info!("demande {done} depuis Capri");
                if verdict == Verdict::Deny {
                    self.stopped.push(ask.session);
                }
            }
            Err(_) => log::info!("réponse arrivée trop tard : Claude Code n'attendait plus"),
        }
    }

    /// Un pas : la bulle montre la première demande, près de Capri, ou se cache.
    pub fn step(&mut self, stage: &Stage, events: &[Message]) {
        self.sort_out(events);
        let front = self.desk.front();
        let Some((id, ask, others)) = front.filter(|_| stage.free) else {
            if self.window.shown().is_some() {
                self.window.hide();
            }
            return;
        };
        let scale = stage.overlay.scale_factor() as f32;
        let too_big = Cell::new(false);
        let place = |size: Vec2| {
            too_big.set(!bubble::fits(size, stage.bounds));
            let (gap, clearance) = (GAP_POINTS * scale, bubble::CLEARANCE * scale);
            bubble::place(stage.her, size, stage.bounds, stage.cursor, gap, clearance)
        };
        if self.window.shown() != Some(id) {
            // celle d'avant n'est plus là : rien ne doit rester à l'écran sous un clic
            if self.window.shown().is_some() && !stage.still {
                self.window.hide();
            }
            // pas de place la dernière fois (la souris est là où elle irait) : on réessaie bientôt
            self.pause = self.pause.saturating_sub(1);
            if stage.still && self.pause == 0 {
                let bubble = bubble_of(ask, id, others, self.home.as_deref());
                if self.window.present(&bubble, stage.overlay, place) {
                    (self.beside, self.others) = (stage.her.min, others);
                } else if too_big.get() {
                    // jamais montrée à moitié : elle reste dans Claude, et la suivante prend son tour
                    log::info!("demande trop grande pour cet écran : laissée à Claude");
                    drop(self.desk.take(id));
                } else {
                    self.pause = RETRY_EVERY;
                }
            }
            return;
        }
        if self.others != others {
            self.others = others;
            self.window.present(&bubble_of(ask, id, others, self.home.as_deref()), stage.overlay, place);
        }
        let moved = (stage.her.min - self.beside).length() > FOLLOW_POINTS * scale;
        if moved && stage.still && !self.holds(stage) {
            self.beside = stage.her.min;
            let rect = self.window.rect(stage.overlay);
            match place(rect.size) {
                Some(at) if (at - rect.min).length() > 1.0 => self.window.move_to(stage.overlay, at),
                _ => {}
            }
        }
        self.window.tick();
    }

    /// Est-on en train de s'en servir : la souris sur elle ou tout près, ou le clavier ? Capri ne
    /// change alors pas de place.
    pub fn holds(&self, stage: &Stage) -> bool {
        let near = |cursor| {
            let margin = bubble::CLEARANCE * stage.overlay.scale_factor() as f32;
            bubble::is_near(self.window.rect(stage.overlay), cursor, margin)
        };
        self.is_open() && (self.window.has_keyboard() || stage.cursor.is_some_and(near))
    }

    /// Les sessions arrêtées par un refus depuis le dernier appel.
    pub fn take_stopped(&mut self) -> Vec<String> {
        std::mem::take(&mut self.stopped)
    }

    pub fn is_open(&self) -> bool {
        self.window.shown().is_some()
    }

    /// Le raccourci : la bulle prend le clavier.
    pub fn focus(&self) {
        self.window.focus();
    }

    /// En version de débogage, pendant une répétition : les gestes écrits dans ce fichier, un par
    /// ligne (le titre d'un bouton, ou `fin`), joués par la vraie bulle, avec sa garde.
    #[cfg(debug_assertions)]
    pub fn rehearse(&self, script: &Path) {
        if !self.is_open() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(script) else { return };
        let _ = std::fs::remove_file(script);
        for gesture in text.lines() {
            let found = self.window.rehearse(gesture);
            log::info!("répétition de la bulle : un geste ({})", if found { "joué" } else { "inconnu" });
        }
    }
}

/// Le thread qui attend les demandes.
fn listen(endpoint: &Endpoint, hook: PathBuf) -> Result<Receiver<(Ask, AskLine)>, IpcError> {
    let mut listener = AskListener::bind(endpoint, hook, MAX_ASK_BYTES)?;
    let (sender, asks) = channel();
    std::thread::Builder::new().name("capri-reponses".to_owned()).spawn(move || {
        loop {
            match listener.next_ask() {
                Ok((line, answer)) => match Ask::decode(&line) {
                    Some(ask) => {
                        if sender.send((ask, answer)).is_err() {
                            break; // plus personne pour y répondre
                        }
                    }
                    None => log::debug!("demande illisible : elle reste dans Claude"),
                },
                Err(err) => {
                    log::warn!("écoute des demandes interrompue : {err}");
                    break;
                }
            }
        }
    })?;
    Ok(asks)
}

/// Ce que la bulle montre de cette demande : tout ce que l'outil recevra, ou les questions.
pub fn bubble_of(ask: &Ask, id: u64, others: usize, home: Option<&str>) -> Bubble {
    let agent = ask.agent_id.as_ref().map(|_| match ask.agent_type.as_deref() {
        Some(kind) => format!("sous-agent {kind}"),
        None => "un sous-agent".to_owned(),
    });
    let (heading, origin, content) = match ask.questions() {
        Some(questions) => {
            let heading = match questions.len() {
                1 => "Claude te pose une question".to_owned(),
                n => format!("Claude te pose {n} questions"),
            };
            let questions = questions
                .into_iter()
                .map(|question| Question {
                    text: Text::of(&question.text),
                    multiple: question.multiple,
                    choices: question
                        .choices
                        .iter()
                        .map(|(label, detail)| Choice { label: Text::of(label), detail: Text::of(detail) })
                        .collect(),
                })
                .collect();
            (heading, agent, Content::Questions(questions))
        }
        None => {
            let tool = format!("outil {}", ask.tool);
            let origin = agent.map_or_else(|| tool.clone(), |agent| format!("{tool}  ·  {agent}"));
            (heading(&ask.tool).to_owned(), Some(origin), Content::Permission { fields: fields(ask) })
        }
    };
    let path = match home.and_then(|home| Path::new(&ask.cwd).strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => ask.cwd.clone(),
    };
    Bubble {
        id,
        heading,
        project: Text::of(file_name(&ask.cwd)),
        path: Text::of(&path),
        origin: origin.as_deref().map(Text::of),
        others,
        content,
    }
}

fn heading(tool: &str) -> &'static str {
    match tool {
        "Bash" | "PowerShell" | "Monitor" => "Claude veut lancer une commande",
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => "Claude veut modifier un fichier",
        "Read" | "Glob" | "Grep" => "Claude veut lire des fichiers",
        "WebFetch" => "Claude veut ouvrir une page web",
        "WebSearch" => "Claude veut chercher sur le web",
        _ => "Claude veut utiliser un outil",
    }
}

/// Tous les champs, sans exception : ce qu'on autorise est ce qu'on a vu. La commande d'abord, sans
/// étiquette ; les autres dans l'ordre de Claude, sous leur nom.
fn fields(ask: &Ask) -> Vec<Field> {
    let shown = |value: &serde_json::Value| match value {
        serde_json::Value::String(text) => Text::of(text),
        other => Text::of(&serde_json::to_string_pretty(other).unwrap_or_else(|_| other.to_string())),
    };
    let command = ask.input.get("command");
    let first = command.map(|command| Field { name: Text::default(), value: shown(command) });
    let rest = ask.input.iter().filter(|(name, _)| *name != "command").map(|(name, value)| Field {
        name: match name.as_str() {
            "description" => Text::of("description (écrite par Claude)"),
            _ => Text::of(name),
        },
        value: shown(value),
    });
    first.into_iter().chain(rest).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn ask(tool: &str, input: Value, agent: bool) -> Ask {
        let mut entry = json!({
            "session_id": "s", "cwd": "/Users/moi/dev/projet", "hook_event_name": "PermissionRequest",
            "tool_name": tool, "tool_input": input,
        });
        if agent {
            entry["agent_id"] = json!("a1");
            entry["agent_type"] = json!("Explore");
        }
        Ask::from_hook(&entry.to_string(), 0, None).expect("une demande")
    }

    fn shown(bubble: &Bubble) -> Vec<(String, String)> {
        match &bubble.content {
            Content::Permission { fields } => {
                fields.iter().map(|field| (field.name.shown(), field.value.shown())).collect()
            }
            Content::Questions(_) => panic!("pas une autorisation"),
        }
    }

    #[test]
    fn everything_the_tool_will_get_is_shown_the_command_first() {
        let input =
            json!({ "description": "Liste", "command": "ls -la\nrm x", "dangerouslyDisableSandbox": true });
        let bubble = bubble_of(&ask("Bash", input, true), 7, 2, Some("/Users/moi"));
        assert_eq!((bubble.id, bubble.others), (7, 2));
        assert_eq!(bubble.heading, "Claude veut lancer une commande");
        assert_eq!((bubble.project.shown(), bubble.path.shown()), ("projet".into(), "~/dev/projet".into()));
        assert_eq!(bubble.origin.as_ref().unwrap().shown(), "outil Bash  ·  sous-agent Explore");
        let expected = [
            ("", "ls -la⏎\nrm x"),
            ("description (écrite par Claude)", "Liste"),
            ("dangerouslyDisableSandbox", "true"),
        ];
        assert_eq!(shown(&bubble), expected.map(|(name, value)| (name.to_owned(), value.to_owned())));
    }

    #[test]
    fn an_unknown_tool_hides_nothing() {
        let input = json!({ "b": { "c": [1, "\u{202E}x"] }, "a": "", "command": 3 });
        let bubble = bubble_of(&ask("mcp__serveur__outil", input, false), 1, 0, None);
        assert_eq!(bubble.heading, "Claude veut utiliser un outil");
        assert_eq!(bubble.path.shown(), "/Users/moi/dev/projet");
        let fields = shown(&bubble);
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0], (String::new(), "3".to_owned()));
        assert!(fields[1].1.contains("⟦U+202E⟧x"), "{fields:?}");
        assert_eq!(fields[2], ("a".to_owned(), String::new()));
        assert_eq!(bubble.hidden(), 1);
    }

    #[test]
    fn questions_keep_their_choices_in_order() {
        let input = json!({ "questions": [
            { "question": "Ville ?", "header": "h", "multiSelect": true,
              "options": [{ "label": "Paris", "description": "p" }, { "label": "Lyon" }] }] });
        let bubble = bubble_of(&ask("AskUserQuestion", input, false), 1, 0, None);
        assert_eq!(bubble.heading, "Claude te pose une question");
        assert_eq!(bubble.origin, None);
        assert!(!bubble.answers_at_once());
        let Content::Questions(questions) = &bubble.content else { panic!() };
        let labels: Vec<_> = questions[0].choices.iter().map(|choice| choice.label.shown()).collect();
        assert!(questions[0].multiple && labels == ["Paris", "Lyon"]);
    }
}
