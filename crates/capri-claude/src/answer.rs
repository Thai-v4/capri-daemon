//! Répondre à Claude Code depuis Capri : une autorisation, une question.
//!
//! **Éteint par défaut.** Allumé par l'utilisateur ([`AnswerSettings`]), un second hook est branché
//! sur `PermissionRequest`, que Claude Code attend. Il transmet la demande **entière** à Capri, par
//! une socket à part, et attend sa réponse. C'est l'exception la plus large à « le bandeau ne lit ni
//! les questions ni les commandes » : elle n'existe que là, rien n'en est gardé, ni écrit au
//! journal, ni envoyé au cerveau ou à la voix de Capri. `Debug` n'en montre jamais rien.
//!
//! Ce que dit la documentation des hooks (<https://code.claude.com/docs/en/hooks>), et ce qui a été
//! essayé avec Claude Code 2.1.358 le 26 décembre 2026 :
//! - `PermissionRequest` part au moment où Claude Code va demander ; la demande s'affiche **aussi**
//!   dans Claude, et la première réponse l'emporte. Une réponse tardive est ignorée ;
//! - `AskUserQuestion` y passe aussi (« `AskUserQuestion` and `ExitPlanMode` need this field »,
//!   `updatedInput`, avec les questions d'origine et `answers`). Sur `PreToolUse`, la question ne
//!   s'afficherait pas dans Claude tant que le hook attend : on ne s'en sert pas ;
//! - « The hook can't approve what a deny rule refuses », et `PreToolUse` passe avant : ce qui est
//!   bloqué ailleurs n'arrive jamais ici ;
//! - sans réponse (hook sorti sans rien écrire, tué, ou trop long), la demande reste dans Claude ;
//! - **sauf pour un sous-agent en arrière-plan** : là, Claude n'affiche rien tant qu'un hook attend.
//!   Répondre aux deux endroits y est impossible : toute demande qui porte un `agent_id` reste dans
//!   Claude, quel que soit l'état de la session ([`Ask::from_hook`]).
//!
//! **On ne sollicite Capri que si Claude attend vraiment** ([`awaits`]) : Claude Code note l'état de
//! chaque session dans `sessions/<processus>.json` de son dossier (`status` : `waiting` pendant une
//! demande). Ce fichier n'est **pas documenté** : à la moindre différence (absent, illisible, autre
//! forme), le hook s'en va et la demande reste dans Claude, comme sans Capri. C'est aussi ce qui dit
//! qu'on a répondu dans Claude, pour fermer la bulle, et ce qui évite de faire attendre un
//! `claude -p`, où personne ne répond et où l'état ne passe jamais à `waiting`.
//!
//! Capri ne renvoie jamais de texte à Claude : seulement « oui », « non », ou le rang des choix
//! ([`Verdict`]). C'est le hook qui écrit la réponse, à partir de la demande d'origine qu'il a
//! gardée ([`hook_output`]) : la commande lancée est exactement celle que Claude a proposée.

use std::collections::HashSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::protocol::{Event, Message};
use crate::text::one_line;

/// L'argument du second hook, celui que Claude Code attend.
pub const ANSWER_ARG: &str = "--answer";
/// Le délai donné à ce hook dans `settings.json`, en secondes : celui de Claude Code par défaut.
pub const HOOK_TIMEOUT_SECS: u64 = 600;
/// Le hook s'en va de lui-même un peu avant, et la bulle avec lui.
pub const ANSWER_FOR_SECS: u64 = 570;
const _: () = assert!(ANSWER_FOR_SECS < HOOK_TIMEOUT_SECS);
/// Le fichier du réglage, dans le dossier de Capri.
pub const SETTINGS_FILE: &str = "answers.json";
pub const MAX_SETTINGS_BYTES: u64 = 4 * 1024;
/// Au-delà, la demande n'est pas transmise : elle reste dans Claude, plutôt que d'être coupée.
pub const MAX_ASK_BYTES: usize = 256 * 1024;
/// Une réponse de Capri est minuscule.
pub const MAX_VERDICT_BYTES: usize = 1024;
/// Combien de demandes Capri garde à la fois. Au-delà, les nouvelles restent dans Claude.
pub const MAX_WAITING: usize = 32;
/// Version de ce format. Une autre version : la demande reste dans Claude.
const VERSION: u32 = 1;
/// La longueur d'un nom ou d'un identifiant dans les événements (`hook_input`).
pub(crate) const MAX_NAME_CHARS: usize = 128;

/// Ce que lit cette fonction, dit avant qu'on l'allume (la fenêtre de réglages et le README).
pub const ABOUT: &str = "Une autorisation ou une question de Claude s'ouvre dans une bulle près de Capri, et \
    tu y réponds d'un clic (⌃⌥R pour y aller au clavier). Elle reste aussi dans Claude : la première réponse \
    l'emporte. Celles des sous-agents restent dans Claude seulement. Pour cela, Capri lit ce qu'elle ne lit \
    jamais sinon : la commande entière (ou tout ce que l'outil recevra), les questions et leurs choix, le \
    dossier du projet. Tout reste sur ce Mac : rien n'est gardé, ni écrit dans son journal, ni envoyé à son \
    cerveau ou à sa voix. « Autoriser » lance vraiment la commande.";
pub const TURNED_ON: &str = "C'est activé. Les sessions ouvertes le prennent en compte toutes seules.";
pub const TURNED_OFF: &str =
    "C'est désactivé : Capri ne lit plus ni les commandes ni les questions, tu réponds dans Claude.";
/// Allumé, mais Claude Code n'est pas branché.
pub const NOT_PLUGGED: &str = "Il manque le branchement : appuie sur « Brancher », plus haut.";

/// Allumé, mais la bulle n'a pas pu démarrer dans cette Capri.
pub const NOT_STARTED: &str = "Activé, mais la bulle n'a pas pu démarrer : tu réponds dans Claude. Éteins puis \
    rallume ce réglage ; si cela continue, « Montrer le journal » dans le menu de Capri dit pourquoi.";
/// Le même cas, quand on sait pourquoi : une autre Capri écoute déjà.
pub const ALREADY_LISTENING: &str = "Activé, mais une autre Capri est déjà ouverte et reçoit les demandes : c'est \
    chez elle que la bulle s'ouvre. Quitte-la, puis éteins et rallume ce réglage.";

/// Ce que la fonction est devenue dans cette Capri, une fois allumée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Running {
    /// La bulle est prête, ou la fonction est éteinte : rien à dire.
    #[default]
    Fine,
    AlreadyListening,
    NotStarted,
}

/// Le réglage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerSettings {
    /// Peut-on répondre à Claude Code depuis Capri ? Non, par défaut.
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("réglage des réponses à Claude Code illisible")]
pub struct InvalidAnswerSettings;

impl AnswerSettings {
    /// Relit le fichier : un objet JSON. Un champ inconnu est ignoré ; tout le reste est une erreur.
    pub fn from_json(text: &str) -> Result<Self, InvalidAnswerSettings> {
        let value: Value = serde_json::from_str(text).map_err(|_| InvalidAnswerSettings)?;
        if !value.is_object() {
            return Err(InvalidAnswerSettings);
        }
        serde_json::from_value(value).map_err(|_| InvalidAnswerSettings)
    }

    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("un booléen se sérialise toujours");
        text.push('\n');
        text
    }
}

/// Une demande de Claude Code, telle que le hook la transmet : une ligne JSON.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    v: u32,
    pub session: String,
    /// Le dossier de travail de la session, entier.
    pub cwd: String,
    /// L'heure de la demande vue par le hook, en millisecondes depuis 1970.
    pub at_ms: u64,
    /// L'app où tourne la session (son identifiant de bundle), pour y ramener l'utilisateur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    pub tool: String,
    /// Tout ce que l'outil recevra, tel que Claude Code l'a donné.
    pub input: Map<String, Value>,
}

/// Ni la commande, ni la question, ni le dossier : la sorte d'outil et des tailles.
impl fmt::Debug for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ask")
            .field("question", &self.is_question())
            .field("champs", &self.input.len())
            .finish()
    }
}

/// Une question d'`AskUserQuestion`.
#[derive(Clone, PartialEq, Eq)]
pub struct Question {
    /// Le titre court que Claude lui donne ; vide s'il n'y en a pas.
    pub header: String,
    pub text: String,
    pub multiple: bool,
    /// Chaque choix : ce qu'il s'appelle, et ce qu'il veut dire.
    pub choices: Vec<(String, String)>,
}

impl fmt::Debug for Question {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Question({} choix)", self.choices.len())
    }
}

impl Ask {
    /// La demande que porte l'entrée d'un hook. `None` : ce n'est pas une demande, ou pas une que la
    /// bulle sait montrer entière et rendre exactement ; elle reste alors dans Claude.
    ///
    /// Restent toujours dans Claude : l'accord sur un plan (`ExitPlanMode` : y répondre choisit
    /// aussi un mode de permission), des questions dont la forme n'est pas celle attendue, et **tout ce
    /// que demande un sous-agent**. Claude ne l'afficherait pas tant qu'on attend, et l'état de la
    /// session n'aide pas à le savoir : il vaut pour elle entière, et la conversation principale peut
    /// attendre de son côté.
    pub fn from_hook(entry: &str, at_ms: u64, app: Option<String>) -> Option<Self> {
        let Value::Object(mut entry) = serde_json::from_str(entry).ok()? else { return None };
        if entry.get("hook_event_name")?.as_str()? != "PermissionRequest" {
            return None;
        }
        if entry.get("agent_id").is_some_and(|id| !id.is_null()) {
            return None;
        }
        let text = |entry: &Map<String, Value>, name: &str| {
            entry.get(name).and_then(Value::as_str).filter(|text| !text.trim().is_empty()).map(str::to_owned)
        };
        let Some(Value::Object(input)) = entry.remove("tool_input") else { return None };
        let ask = Self {
            v: VERSION,
            session: text(&entry, "session_id")?,
            cwd: text(&entry, "cwd")?,
            at_ms,
            app: app.filter(|app| is_bundle_id(app)),
            tool: text(&entry, "tool_name")?,
            input,
        };
        ask.is_known().then_some(ask)
    }

    fn is_known(&self) -> bool {
        match self.tool.as_str() {
            "ExitPlanMode" => false,
            "AskUserQuestion" => self.questions().is_some(),
            _ => true,
        }
    }

    pub fn is_question(&self) -> bool {
        self.tool == "AskUserQuestion"
    }

    /// Les questions, si c'en est, et si on sait y répondre sans ambiguïté : une à quatre, chacune
    /// avec un texte à elle (c'est lui qui désigne la réponse) et des choix aux noms distincts.
    ///
    /// **Un champ de plus, et ce n'en est pas** : la bulle montrerait une question incomplète. C'est le
    /// cas de l'aperçu d'un choix (`preview`), que la page des hooks ne décrit pas.
    pub fn questions(&self) -> Option<Vec<Question>> {
        let only = |object: &Map<String, Value>, known: &[&str]| {
            object.keys().all(|name| known.contains(&name.as_str())).then_some(())
        };
        // absent, ou un texte : toute autre chose serait passée sous silence
        let optional = |object: &Map<String, Value>, name: &str| match object.get(name) {
            None => Some(String::new()),
            Some(value) => value.as_str().map(str::to_owned),
        };
        let required = |object: &Map<String, Value>, name: &str| {
            object.get(name)?.as_str().filter(|text| !text.trim().is_empty()).map(str::to_owned)
        };
        if !self.is_question() {
            return None;
        }
        only(&self.input, &["questions"])?;
        let read = |question: &Value| {
            let question = question.as_object()?;
            only(question, &["question", "header", "options", "multiSelect"])?;
            let read = |choice: &Value| {
                let choice = choice.as_object()?;
                only(choice, &["label", "description"])?;
                Some((required(choice, "label")?, optional(choice, "description")?))
            };
            let choices: Vec<_> =
                question.get("options")?.as_array()?.iter().map(read).collect::<Option<_>>()?;
            let distinct: HashSet<&str> = choices.iter().map(|(label, _)| label.as_str()).collect();
            (!choices.is_empty() && distinct.len() == choices.len()).then_some(())?;
            Some(Question {
                header: optional(question, "header")?,
                text: required(question, "question")?,
                multiple: question.get("multiSelect").map_or(Some(false), Value::as_bool)?,
                choices,
            })
        };
        let questions = self.input.get("questions")?.as_array()?;
        let questions: Vec<Question> = questions.iter().map(read).collect::<Option<_>>()?;
        let distinct: HashSet<&str> = questions.iter().map(|question| question.text.as_str()).collect();
        ((1..=4).contains(&questions.len()) && distinct.len() == questions.len()).then_some(questions)
    }

    /// La ligne à envoyer à Capri ; `None` si elle est trop longue (la demande reste dans Claude).
    pub fn encode(&self) -> Option<String> {
        let mut line = serde_json::to_string(self).ok()?;
        line.push('\n');
        (line.len() <= MAX_ASK_BYTES).then_some(line)
    }

    pub fn decode(line: &str) -> Option<Self> {
        let ask: Self = serde_json::from_str(line).ok()?;
        (ask.v == VERSION && ask.is_known()).then_some(ask)
    }
}

/// Un identifiant d'app : des lettres, des chiffres, `.` et `-` seulement. Il servira d'argument à
/// `open -b`.
pub fn is_bundle_id(text: &str) -> bool {
    let part = |part: &str| {
        !part.is_empty()
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !part.starts_with('-')
    };
    text.len() <= MAX_NAME_CHARS && text.contains('.') && text.split('.').all(part)
}

/// La réponse de Capri au hook : jamais un texte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case", deny_unknown_fields)]
pub enum Verdict {
    Allow,
    Deny,
    /// Pour chaque question, le rang des choix retenus.
    Answer {
        picks: Vec<Vec<usize>>,
    },
}

impl Verdict {
    pub fn encode(&self) -> String {
        let mut line = serde_json::to_string(self).expect("une réponse se sérialise toujours");
        line.push('\n');
        line
    }

    pub fn decode(line: &str) -> Option<Self> {
        if line.len() > MAX_VERDICT_BYTES { None } else { serde_json::from_str(line).ok() }
    }
}

/// Ce que Claude garde d'un refus. Il s'arrête (`interrupt`, « if `true`, stops Claude »), comme sur
/// « No » dans le terminal, et attend la suite : décidé par l'utilisateur le 26 décembre 2026.
const DENIED: &str = "L'utilisateur a refusé cette action, depuis Capri.";

/// Ce que le hook écrit pour Claude Code. `None` : la réponse ne va pas avec la demande, et la
/// demande reste dans Claude. Une autorisation ne change jamais ce que l'outil recevra, n'ajoute
/// aucune règle et ne change aucun mode.
pub fn hook_output(ask: &Ask, verdict: &Verdict) -> Option<String> {
    let decision = match (verdict, ask.questions()) {
        (Verdict::Allow, None) if !ask.is_question() => json!({ "behavior": "allow" }),
        (Verdict::Deny, None) if !ask.is_question() => {
            json!({ "behavior": "deny", "message": DENIED, "interrupt": true })
        }
        (Verdict::Answer { picks }, Some(questions)) if picks.len() == questions.len() => {
            let mut answers = Map::new();
            for (question, picks) in questions.iter().zip(picks) {
                let distinct: HashSet<usize> = picks.iter().copied().collect();
                let fits = !picks.is_empty()
                    && distinct.len() == picks.len()
                    && (question.multiple || picks.len() == 1);
                let labels: Option<Vec<&str>> = picks
                    .iter()
                    .map(|&pick| question.choices.get(pick).map(|(label, _)| label.as_str()))
                    .collect();
                let labels = labels.filter(|_| fits)?;
                answers.insert(question.text.clone(), Value::String(labels.join(", ")));
            }
            let mut input = ask.input.clone();
            input.insert("answers".to_owned(), Value::Object(answers));
            json!({ "behavior": "allow", "updatedInput": input })
        }
        _ => return None,
    };
    let output = json!({
        "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
    });
    serde_json::to_string(&output).ok()
}

/// D'après le fichier d'état de la session (voir l'en-tête du module), Claude attend-il une réponse
/// de l'utilisateur dans cette session ? `None` : on ne sait pas (fichier illisible, autre session,
/// autre forme).
pub fn awaits(state: &str, session: &str) -> Option<bool> {
    #[derive(Deserialize)]
    struct State {
        #[serde(rename = "sessionId")]
        session: String,
        status: String,
    }
    let state: State = serde_json::from_str(state).ok()?;
    (state.session == session).then(|| state.status == "waiting")
}

/// Une demande en attente, et par où y répondre.
struct Waiting<C> {
    id: u64,
    ask: Ask,
    line: C,
}

/// Les demandes en attente, la plus ancienne d'abord : la bulle montre la première. `C` : par où
/// répondre à chacune (une connexion du hook ; une doublure dans les essais).
pub struct Desk<C> {
    waiting: Vec<Waiting<C>>,
    next: u64,
}

impl<C> Default for Desk<C> {
    fn default() -> Self {
        Self { waiting: Vec::new(), next: 1 }
    }
}

impl<C> Desk<C> {
    /// Une demande arrive. Rend son numéro, ou `None` s'il y en a déjà trop : elle est lâchée, et
    /// reste dans Claude.
    pub fn add(&mut self, ask: Ask, line: C) -> Option<u64> {
        if self.waiting.len() >= MAX_WAITING {
            return None;
        }
        let id = self.next;
        self.next += 1;
        self.waiting.push(Waiting { id, ask, line });
        Some(id)
    }

    /// Celle que la bulle montre : son numéro, la demande, et combien attendent derrière.
    pub fn front(&self) -> Option<(u64, &Ask, usize)> {
        self.waiting.first().map(|first| (first.id, &first.ask, self.waiting.len() - 1))
    }

    /// Prend la demande `id`, pour y répondre ou la lâcher : elle ne resservira pas. `None` si elle
    /// n'est plus là (déjà traitée, retirée).
    pub fn take(&mut self, id: u64) -> Option<(Ask, C)> {
        let at = self.waiting.iter().position(|waiting| waiting.id == id)?;
        let waiting = self.waiting.remove(at);
        Some((waiting.ask, waiting.line))
    }

    /// Lâche celles dont le hook est parti (`gone`) : on a répondu dans Claude, la session s'est
    /// arrêtée, ou le délai est passé. Rend combien.
    pub fn sweep(&mut self, mut gone: impl FnMut(&mut C) -> bool) -> usize {
        let before = self.waiting.len();
        self.waiting.retain_mut(|waiting| !gone(&mut waiting.line));
        before - self.waiting.len()
    }

    /// Lâche ce que cet événement de la même session rend périmé : la session finit, un nouveau
    /// prompt part, ou elle a fini son tour (pas celui d'un sous-agent). Un événement d'avant la demande (les
    /// hooks sont asynchrones) ne compte pas. Rend combien.
    pub fn hear(&mut self, message: &Message) -> usize {
        let before = self.waiting.len();
        self.waiting.retain(|Waiting { ask, .. }| {
            let over = match &message.event {
                Event::SessionEnd { .. } => true,
                Event::TurnStart | Event::TurnEnd { .. } | Event::TurnFailed { .. } => {
                    message.agent.is_none()
                }
                _ => false,
            };
            !(over && message.session == one_line(&ask.session, MAX_NAME_CHARS) && message.at_ms >= ask.at_ms)
        });
        before - self.waiting.len()
    }

    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Lâche tout.
    pub fn clear(&mut self) {
        self.waiting.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(tool: &str, input: Value) -> Value {
        json!({
            "session_id": "s1", "cwd": "/Users/moi/projet", "hook_event_name": "PermissionRequest",
            "permission_mode": "default", "tool_name": tool, "tool_input": input,
            "permission_suggestions": [{ "type": "addRules" }],
        })
    }

    fn ask(tool: &str, input: Value) -> Option<Ask> {
        Ask::from_hook(&entry(tool, input).to_string(), 1000, None)
    }

    fn bash(command: &str) -> Ask {
        ask("Bash", json!({ "command": command, "description": "d" })).expect("une commande")
    }

    fn question(multiple: bool) -> Value {
        json!({ "question": if multiple { "Lesquels ?" } else { "Lequel ?" }, "header": "h", "multiSelect": multiple,
                "options": [{ "label": "A", "description": "a" }, { "label": "B" }, { "label": "C", "description": "c" }] })
    }

    fn decision(output: &str) -> Value {
        let output: Value = serde_json::from_str(output).unwrap();
        assert_eq!(output["hookSpecificOutput"]["hookEventName"], "PermissionRequest");
        assert_eq!(output.as_object().unwrap().len(), 1);
        output["hookSpecificOutput"]["decision"].clone()
    }

    #[test]
    fn a_command_crosses_whole() {
        let command = format!("echo {}\n\u{202E}fin\t", "x".repeat(100_000));
        let sent = bash(&command);
        let line = sent.encode().unwrap();
        assert_eq!(line.matches('\n').count(), 1, "une seule ligne");
        let received = Ask::decode(line.trim_end()).unwrap();
        assert_eq!(received, sent);
        assert_eq!(received.input["command"], command);
        assert_eq!(received.input["description"], "d");
    }

    #[test]
    fn too_long_a_command_stays_in_claude_rather_than_being_cut() {
        assert_eq!(bash(&"x".repeat(MAX_ASK_BYTES)).encode(), None);
    }

    #[test]
    fn what_the_bubble_cannot_show_stays_in_claude() {
        assert_eq!(ask("ExitPlanMode", json!({ "plan": "p" })), None);
        assert_eq!(ask("Bash", json!("pas un objet")), None);
        for bad in [
            json!({ "questions": [] }),
            json!({ "questions": "?" }),
            json!({ "questions": [{ "question": "Q", "options": [] }] }),
            json!({ "questions": [{ "question": "", "options": [{ "label": "A" }] }] }),
            json!({ "questions": [{ "question": "Q", "options": [{ "label": "A" }, { "label": "A" }] }] }),
            json!({ "questions": [question(false), question(false)] }),
            json!({ "questions": [1, 2, 3, 4, 5] }),
        ] {
            assert_eq!(ask("AskUserQuestion", bad.clone()), None, "{bad}");
        }
        for broken in ["", "[]", "{}", r#"{"hook_event_name":"PreToolUse"}"#] {
            assert_eq!(Ask::from_hook(broken, 0, None), None);
        }
        let mut other = entry("Bash", json!({ "command": "ls" }));
        other["hook_event_name"] = json!("PreToolUse");
        assert_eq!(Ask::from_hook(&other.to_string(), 0, None), None);
    }

    #[test]
    fn allowing_changes_nothing_and_adds_no_rule() {
        let output = hook_output(&bash("ls"), &Verdict::Allow).unwrap();
        assert_eq!(decision(&output), json!({ "behavior": "allow" }));
        let denied = decision(&hook_output(&bash("ls"), &Verdict::Deny).unwrap());
        assert_eq!(denied["behavior"], "deny");
        assert_eq!(denied["message"], DENIED);
        assert_eq!(denied["interrupt"], true, "Claude s'arrête et attend");
    }

    #[test]
    fn answers_carry_the_original_questions() {
        let input = json!({ "questions": [question(false), question(true)] });
        let ask = ask("AskUserQuestion", input.clone()).unwrap();
        let output = hook_output(&ask, &Verdict::Answer { picks: vec![vec![1], vec![0, 2]] }).unwrap();
        let decision = decision(&output);
        assert_eq!(decision["behavior"], "allow");
        assert_eq!(decision["updatedInput"]["questions"], input["questions"]);
        assert_eq!(decision["updatedInput"]["answers"], json!({ "Lequel ?": "B", "Lesquels ?": "A, C" }));
    }

    #[test]
    fn an_answer_that_does_not_fit_is_no_answer() {
        let asked = ask("AskUserQuestion", json!({ "questions": [question(false)] })).unwrap();
        for picks in [vec![], vec![vec![]], vec![vec![3]], vec![vec![0, 1]], vec![vec![0], vec![0]]] {
            assert_eq!(hook_output(&asked, &Verdict::Answer { picks: picks.clone() }), None, "{picks:?}");
        }
        let many = ask("AskUserQuestion", json!({ "questions": [question(true)] })).unwrap();
        assert_eq!(hook_output(&many, &Verdict::Answer { picks: vec![vec![0, 0]] }), None);
        // « oui » n'est pas la réponse à une question, ni un choix celle d'une autorisation
        assert_eq!(hook_output(&asked, &Verdict::Allow), None);
        assert_eq!(hook_output(&asked, &Verdict::Deny), None);
        assert_eq!(hook_output(&bash("ls"), &Verdict::Answer { picks: vec![vec![0]] }), None);
    }

    #[test]
    fn a_verdict_is_only_one_of_three_things() {
        for verdict in [Verdict::Allow, Verdict::Deny, Verdict::Answer { picks: vec![vec![0, 2], vec![1]] }] {
            assert_eq!(Verdict::decode(verdict.encode().trim_end()), Some(verdict));
        }
        for bad in
            ["", "allow", "{}", r#"{"reply":"always"}"#, r#"{"reply":"ALLOW"}"#, r#"{"reply":"answer"}"#]
        {
            assert_eq!(Verdict::decode(bad), None, "{bad}");
        }
        assert_eq!(
            Verdict::decode(&format!(r#"{{"reply":"allow"}}{}"#, " ".repeat(MAX_VERDICT_BYTES))),
            None
        );
    }

    #[test]
    fn capri_is_asked_only_while_claude_waits() {
        let state =
            |status: &str| json!({ "sessionId": "s1", "status": status, "kind": "interactive" }).to_string();
        assert_eq!(awaits(&state("waiting"), "s1"), Some(true));
        assert_eq!(awaits(&state("busy"), "s1"), Some(false));
        assert_eq!(awaits(&state("idle"), "s1"), Some(false));
        assert_eq!(awaits(&state("waiting"), "s2"), None, "le numéro du processus a resservi");
        for broken in ["", "{", "{}", r#"{"sessionId":"s1"}"#, r#"{"sessionId":"s1","status":3}"#] {
            assert_eq!(awaits(broken, "s1"), None, "{broken}");
        }
    }

    #[test]
    fn only_the_shape_of_a_bundle_id_is_accepted() {
        for good in ["com.stablyai.orca", "com.apple.Terminal", "com.googlecode.iterm2"] {
            assert!(is_bundle_id(good));
        }
        for bad in ["", "orca", "-a.b", "a.-b", "a..b", "/Applications/X.app", "a.b c", "a.b;rm"] {
            assert!(!is_bundle_id(bad), "{bad}");
        }
        let ask = Ask::from_hook(
            &entry("Bash", json!({ "command": "x" })).to_string(),
            0,
            Some("-a Calculator".into()),
        );
        assert_eq!(ask.unwrap().app, None);
    }

    fn message(session: &str, at_ms: u64, agent: Option<&str>, event: Event) -> Message {
        Message { v: 1, session: session.into(), cwd: None, at_ms, agent: agent.map(str::to_owned), event }
    }

    #[test]
    fn requests_wait_their_turn_and_each_serves_once() {
        let mut desk = Desk::default();
        let first = desk.add(bash("un"), "a").unwrap();
        let second = desk.add(bash("deux"), "b").unwrap();
        assert_ne!(first, second);
        let (id, front, behind) = desk.front().unwrap();
        assert_eq!((id, front.input["command"].as_str(), behind), (first, Some("un"), 1));
        assert_eq!(desk.take(first).unwrap().1, "a");
        assert!(desk.take(first).is_none(), "déjà traitée");
        assert_eq!(desk.front().unwrap().0, second);
        assert_eq!(desk.sweep(|line| *line == "b"), 1, "son hook est parti");
        assert!(desk.is_empty() && desk.take(second).is_none());
        let third = desk.add(bash("trois"), "c").unwrap();
        assert!(third > second, "un numéro ne resert jamais");
    }

    #[test]
    fn beyond_the_limit_requests_stay_in_claude() {
        let mut desk = Desk::default();
        for _ in 0..MAX_WAITING {
            assert!(desk.add(bash("x"), ()).is_some());
        }
        assert_eq!(desk.add(bash("x"), ()), None);
        assert_eq!(desk.len(), MAX_WAITING);
        desk.clear();
        assert!(desk.is_empty());
    }

    #[test]
    fn what_a_subagent_asks_always_stays_in_claude() {
        for id in [json!("a1"), json!(""), json!(3)] {
            let mut entry = entry("Bash", json!({ "command": "x" }));
            entry["agent_id"] = id;
            assert_eq!(Ask::from_hook(&entry.to_string(), 0, None), None, "{entry}");
        }
        // une session lancée avec `--agent` est bien la principale : elle n'a que ce type
        let mut main = entry("Bash", json!({ "command": "x" }));
        main["agent_type"] = json!("relecteur");
        assert!(Ask::from_hook(&main.to_string(), 0, None).is_some());
        // et une ligne qui dirait autre chose que ce qu'on attend n'est pas une demande
        let line = bash("x").encode().unwrap().replacen('{', r#"{"agent_id":"a1","#, 1);
        assert_eq!(Ask::decode(&line), None);
    }

    #[test]
    fn a_question_with_something_the_bubble_would_not_show_stays_in_claude() {
        let with = |change: &dyn Fn(&mut Value)| {
            let mut input = json!({ "questions": [question(false)] });
            change(&mut input);
            ask("AskUserQuestion", input).is_some()
        };
        assert!(with(&|_| ()));
        assert!(!with(&|input| input["questions"][0]["options"][0]["preview"] = json!("SUPPRIME la base")));
        assert!(!with(&|input| input["questions"][0]["nouveau"] = json!(null)));
        assert!(!with(&|input| input["metadata"] = json!({ "source": "x" })));
        assert!(!with(&|input| input["questions"][0]["multiSelect"] = json!("oui")));
        assert!(!with(&|input| input["questions"][0]["header"] = json!(["h"])));
        assert!(!with(&|input| input["questions"][0]["options"][0]["description"] = json!(1)));
        let asked = ask("AskUserQuestion", json!({ "questions": [question(false)] })).unwrap();
        assert_eq!(asked.questions().unwrap()[0].header, "h");
    }

    #[test]
    fn what_happens_in_the_session_makes_a_request_stale() {
        let left = |event: Message| {
            let mut desk = Desk::default();
            desk.add(bash("x"), ()).unwrap();
            desk.hear(&event);
            desk.len()
        };
        let end = || Event::TurnEnd { said: None };
        assert_eq!(left(message("s1", 2000, None, end())), 0);
        assert_eq!(left(message("s1", 2000, None, Event::TurnStart)), 0);
        assert_eq!(left(message("s1", 2000, None, Event::SessionEnd { reason: None })), 0);
        assert_eq!(left(message("s2", 2000, None, Event::SessionEnd { reason: None })), 1, "autre session");
        assert_eq!(left(message("s1", 999, None, end())), 1, "un événement d'avant");
        assert_eq!(left(message("s1", 2000, Some("Explore"), end())), 1, "un sous-agent a fini son tour");
        let agent_end = Event::AgentEnd { agent_type: None, agent_id: Some("a1".into()) };
        assert_eq!(left(message("s1", 2000, None, agent_end)), 1);
        let tool = Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None };
        assert_eq!(left(message("s1", 2000, None, tool)), 1, "un autre outil, lancé en même temps");
    }

    #[test]
    fn debug_never_shows_what_was_asked() {
        let asked = ask("AskUserQuestion", json!({ "questions": [question(false)] })).unwrap();
        for debug in
            [format!("{:?}", bash("rm secret")), format!("{asked:?}"), format!("{:?}", asked.questions())]
        {
            for secret in ["secret", "Lequel", "projet", "s1"] {
                assert!(!debug.contains(secret), "{debug}");
            }
        }
    }

    #[test]
    fn it_is_off_by_default_and_when_in_doubt() {
        assert!(!AnswerSettings::default().enabled);
        assert_eq!(AnswerSettings::from_json("{}"), Ok(AnswerSettings { enabled: false }));
        for broken in ["", "true", "[]", r#"{"enabled":1}"#, r#"{"enabled":"oui"}"#] {
            assert_eq!(AnswerSettings::from_json(broken), Err(InvalidAnswerSettings), "{broken}");
        }
        let on = AnswerSettings { enabled: true };
        assert_eq!(AnswerSettings::from_json(&on.to_json()), Ok(on));
    }
}
