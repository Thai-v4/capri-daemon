//! À partir des messages reçus, quoi afficher dans le bandeau.
//!
//! Chaque session Claude Code a une phase (elle réfléchit, lance un outil, attend une permission,
//! a fini…). Le bandeau montre la phase la plus importante du moment, et se tait dès qu'il n'y a
//! plus rien à dire : le silence est un choix valide.
//!
//! Les hooks sont asynchrones : deux événements proches peuvent arriver dans le désordre, et une
//! session peut disparaître sans prévenir. Rien ici ne suppose un ordre parfait.
//!
//! Deux angles morts viennent de Claude Code lui-même, qui n'envoie alors aucun événement :
//! - une interruption par l'utilisateur (Échap) : ni `Stop`, ni fin d'outil ;
//! - une permission accordée : rien avant la fin de l'outil.
//!
//! Dans le doute, mieux vaut se taire qu'affirmer quelque chose de périmé : une phase sans
//! nouvelles finit par expirer.
//!
//! ## Les attentes, et ce qui les finit
//!
//! Une session peut attendre l'utilisateur pour plusieurs raisons à la fois (une question de la
//! session principale et une permission demandée par un sous-agent en arrière-plan) : chacune est
//! une attente à part ([`Wait`]), tenue à côté de ce que fait Claude ([`Phase`]). Chaque attente
//! a un acteur : la session principale, ou le sous-agent ou le coéquipier où l'événement s'est
//! produit ([`Message::agent`]). **Une attente ne finit que par ce qui la résout** :
//! - une question posée par un outil (`AskUserQuestion`, `ExitPlanMode`) : par la fin de **cet
//!   appel-là** (`PostToolUse` ou `PostToolUseFailure` du même `tool_use_id` ; à défaut
//!   d'identifiant d'un côté ou de l'autre, du même outil chez le même acteur). Un autre outil
//!   qui commence ou finit, du même acteur (appels en parallèle) ou d'un autre, n'y change rien.
//!   La demande de permission que Claude Code envoie pour cette question juste après son
//!   `PreToolUse` est la même question : elle garde son identifiant ;
//! - une demande de permission : `PermissionRequest` ne porte pas de `tool_use_id` (d'après la
//!   documentation des hooks) ; son appel est retrouvé parmi les outils en cours du même acteur
//!   (le plus récent du même nom), ou pris au `PreToolUse` du même outil qui la suit de moins de
//!   `PERMISSION_RACE_MS`. Elle finit par la fin de cet appel (ou, faute de l'avoir, du même
//!   outil chez le même acteur ; de n'importe quel outil du même acteur si elle ne nomme aucun
//!   outil), ou quand le même acteur passe à un autre outil, ou demande une autre permission
//!   (elle a été refusée, ou accordée et Claude Code en est à la suivante) ;
//! - une question sans outil (un serveur MCP, un agent qui attend) : par le début ou la fin d'un
//!   outil du même acteur, comme avant ;
//! - Claude qui attend la suite (`idle_prompt`) : par le début d'un outil du même acteur ;
//! - toutes : par un nouveau prompt, la fin ou l'échec d'un tour, le début ou la fin de la
//!   session, quel que soit l'acteur ; et, sans nouvelles de la session depuis
//!   `STALE_AFTER_MS`, elles ne comptent plus.
//!
//! Limites connues : une fin d'outil perdue (un hook non remis) laisse la session en attente
//! jusqu'à la fin du tour ou `STALE_AFTER_MS` (Capri, elle, reprend sa vie au plus tard après
//! `capri_core::summon::WAIT_LONGEST`) ; deux sous-agents du même type ne se distinguent pas
//! (ils comptent comme un seul acteur) ; la fin du tour d'un coéquipier finit aussi les attentes
//! de la session principale ; une permission accordée à un outil qui tourne longtemps compte
//! comme une attente jusqu'à sa fin (Claude Code ne signale pas l'accord).

use crate::protocol::{Event, Message, asks_the_user};
use crate::text::{file_name, one_line, truncate};

/// Longueur maximale du texte du bandeau.
pub const MAX_HEADLINE_CHARS: usize = 72;

/// Durées d'affichage, en millisecondes.
const STARTED_FOR_MS: u64 = 4_000;
const DONE_FOR_MS: u64 = 6_000;
const FAILED_FOR_MS: u64 = 10_000;
const IDLE_PROMPT_FOR_MS: u64 = 12_000;
/// Sans nouvelles depuis ce délai, une session qui exécute un outil ou attend une réponse est
/// considérée comme partie (une commande peut tourner dix minutes).
const STALE_AFTER_MS: u64 = 10 * 60 * 1000;
/// Sans outil en cours, « Claude réfléchit » expire plus vite : c'est l'état dans lequel une
/// interruption laisse la session.
const THINKING_STALE_AFTER_MS: u64 = 2 * 60 * 1000;
/// Une demande de permission et le `PreToolUse` du même outil se suivent de très près, parfois
/// dans le désordre : en deçà de ce délai, le second ne lève pas l'attente.
const PERMISSION_RACE_MS: u64 = 1_500;

/// Le ton du bandeau, pour le rendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Claude travaille.
    Working,
    /// Claude attend quelque chose de l'utilisateur.
    Waiting,
    /// Claude a fini.
    Done,
    /// Le tour a échoué.
    Failed,
}

/// Ce que le bandeau doit dire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headline {
    pub text: String,
    pub tone: Tone,
}

/// Ce que fait Claude dans une session, en dehors de ce qu'il attend de l'utilisateur.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    /// Rien à dire.
    Quiet,
    /// La session vient de démarrer.
    Started,
    /// Un tour est en cours (les outils en cours disent quoi).
    Thinking,
    Done,
    Failed {
        error: Option<String>,
    },
}

/// Ce qu'une session attend de l'utilisateur.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Need {
    /// Un outil qui demande une réponse est ouvert (question, plan à valider) ; `call` :
    /// l'identifiant de son appel, s'il est connu.
    Question { tool: String, call: Option<String> },
    /// Une question posée sans outil, par une notification (un serveur MCP, un agent qui attend).
    Dialog,
    /// Claude Code attend une permission pour cet outil (vide s'il n'est pas connu).
    Permission { tool: String, summary: Option<String>, call: Option<String> },
    /// Claude a fini depuis un moment et attend la suite.
    Idle,
}

/// Une attente, et qui l'a ouverte : `None` pour la session principale, le type du sous-agent
/// ou du coéquipier sinon ([`Message::agent`]).
#[derive(Clone, Debug)]
struct Wait {
    need: Need,
    by: Option<String>,
    since_ms: u64,
}

impl Wait {
    /// La fin de cet outil (`id` : son appel), chez cet acteur, résout-elle cette attente ?
    fn ends_with(&self, tool: &str, id: Option<&str>, by: Option<&str>) -> bool {
        let same_actor = self.by.as_deref() == by;
        match &self.need {
            Need::Question { tool: asked, call } | Need::Permission { tool: asked, call, .. } => {
                match (call.as_deref(), id) {
                    (Some(call), Some(id)) => call == id,
                    _ => same_actor && (asked == tool || asked.is_empty()),
                }
            }
            Need::Dialog => same_actor,
            Need::Idle => false,
        }
    }

    /// Le texte de cette attente, si elle a quelque chose à dire.
    fn line(&self, now_ms: u64, stale: bool) -> Option<String> {
        let age = now_ms.saturating_sub(self.since_ms);
        match &self.need {
            Need::Question { tool, .. } => (!stale).then(|| match tool.as_str() {
                "ExitPlanMode" => "Claude te soumet son plan".to_owned(),
                _ => "Claude te pose une question".to_owned(),
            }),
            Need::Dialog => (!stale).then(|| "Claude te pose une question".to_owned()),
            Need::Permission { tool, summary, .. } => (!stale).then(|| {
                let what = permission_subject(tool, summary.as_deref());
                format!("Claude attend ton accord{what}")
            }),
            Need::Idle => (age < IDLE_PROMPT_FOR_MS).then(|| "Claude t'attend".to_owned()),
        }
    }
}

#[derive(Clone, Debug)]
struct RunningTool {
    id: Option<String>,
    tool: String,
    summary: Option<String>,
    /// L'acteur qui l'a lancé, comme pour [`Wait::by`].
    by: Option<String>,
}

#[derive(Clone, Debug)]
struct Session {
    id: String,
    /// Nom du dossier de travail.
    project: Option<String>,
    phase: Phase,
    /// Depuis quand la phase dure, et dernier signe de vie (horloge de Capri).
    since_ms: u64,
    seen_ms: u64,
    /// Outils en cours, du plus ancien au plus récent.
    tools: Vec<RunningTool>,
    /// Ce que la session attend de l'utilisateur, de la plus ancienne attente à la plus récente.
    waits: Vec<Wait>,
}

/// Suit toutes les sessions Claude Code qui envoient des événements.
#[derive(Clone, Debug, Default)]
pub struct Tracker {
    sessions: Vec<Session>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Prend en compte un message reçu à l'instant `now_ms` (horloge de Capri).
    pub fn apply(&mut self, message: &Message, now_ms: u64) {
        if matches!(message.event, Event::SessionEnd { .. }) {
            self.sessions.retain(|s| s.id != message.session);
            return;
        }
        let index = match self.sessions.iter().position(|s| s.id == message.session) {
            Some(index) => index,
            None => {
                self.sessions.push(Session {
                    id: message.session.clone(),
                    project: None,
                    phase: Phase::Quiet,
                    since_ms: now_ms,
                    seen_ms: now_ms,
                    tools: Vec::new(),
                    waits: Vec::new(),
                });
                self.sessions.len() - 1
            }
        };
        let session = &mut self.sessions[index];
        if let Some(cwd) = &message.cwd {
            session.project = Some(file_name(cwd).to_owned()).filter(|p| !p.is_empty());
        }
        session.seen_ms = now_ms;
        session.react(&message.event, message.agent.as_deref(), now_ms);
    }

    /// Ce que le bandeau doit dire à l'instant `now_ms`, s'il y a quelque chose à dire.
    pub fn headline(&mut self, now_ms: u64) -> Option<Headline> {
        self.sessions.retain(|s| now_ms.saturating_sub(s.seen_ms) < 3 * STALE_AFTER_MS);
        let live = self.sessions.iter().filter(|s| now_ms.saturating_sub(s.seen_ms) < STALE_AFTER_MS).count();
        let (session, line, tone) = self
            .sessions
            .iter()
            .filter_map(|s| s.line(now_ms).map(|(line, tone)| (s, line, tone)))
            .min_by_key(|(s, _, tone)| (priority(*tone), std::cmp::Reverse(s.since())))?;
        let text = match (&session.project, live > 1) {
            (Some(project), true) => format!("{project} · {line}"),
            _ => line,
        };
        Some(Headline { text: truncate(&text, MAX_HEADLINE_CHARS), tone })
    }

    /// Une session attend-elle l'utilisateur à l'instant `now_ms` : une permission à accorder, une
    /// question (un outil qui l'interroge, un serveur MCP, un agent qui attend), ou Claude qui attend
    /// la suite depuis un moment (`idle_prompt`) ; et pas sans nouvelles depuis `STALE_AFTER_MS` (une
    /// interruption par Échap n'envoie rien). Les mêmes attentes que le bandeau dit, chacune finie
    /// par ce qui la résout (voir la doc du module : la fin de l'outil d'un autre acteur, ou d'un
    /// autre appel en parallèle, n'en finit aucune). Pour que Capri reste près de l'utilisateur
    /// tant qu'il attend ; rien d'autre n'en est dit.
    pub fn awaits_the_user(&self, now_ms: u64) -> bool {
        self.sessions.iter().any(|session| {
            !session.waits.is_empty() && now_ms.saturating_sub(session.seen_ms) < STALE_AFTER_MS
        })
    }

    /// L'utilisateur vient de refuser depuis Capri (`crate::answer`), et Claude s'est arrêté : cette
    /// session n'attend plus rien et ne fait plus rien. Aucun événement suivi ne le dit (comme pour
    /// Échap) ; sans cela, le bandeau et Capri croiraient pendant des minutes qu'il attend encore.
    pub fn stopped(&mut self, session: &str, now_ms: u64) {
        let known = one_line(session, crate::answer::MAX_NAME_CHARS);
        if let Some(session) = self.sessions.iter_mut().find(|s| s.id == known) {
            session.reset(Phase::Quiet, now_ms);
        }
    }

    /// Nombre de sessions suivies.
    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }
}

/// Du plus au moins urgent.
fn priority(tone: Tone) -> u8 {
    match tone {
        Tone::Waiting => 0,
        Tone::Failed => 1,
        Tone::Working => 2,
        Tone::Done => 3,
    }
}

impl Session {
    fn set_phase(&mut self, phase: Phase, now_ms: u64) {
        if self.phase != phase {
            self.phase = phase;
            self.since_ms = now_ms;
        }
    }

    /// Depuis quand dure ce que dit la session : sa plus récente attente, sinon sa phase.
    fn since(&self) -> u64 {
        self.waits.last().map_or(self.since_ms, |wait| wait.since_ms)
    }

    /// Tout recommence : plus d'outil en cours, plus d'attente.
    fn reset(&mut self, phase: Phase, now_ms: u64) {
        self.tools.clear();
        self.waits.clear();
        self.set_phase(phase, now_ms);
    }

    /// Prend en compte un événement de l'acteur `by` (`None` : la session principale).
    fn react(&mut self, event: &Event, by: Option<&str>, now_ms: u64) {
        match event {
            Event::SessionStart { .. } => self.reset(Phase::Started, now_ms),
            Event::TurnStart => self.reset(Phase::Thinking, now_ms),
            Event::ToolStart { tool, id, summary } => {
                self.tool_starts(tool, id.as_deref(), summary.as_deref(), by, now_ms);
            }
            Event::ToolEnd { tool, id, .. } | Event::ToolFailed { tool, id, .. } => {
                self.tool_ends(tool, id.as_deref(), by, now_ms);
            }
            Event::NeedsPermission { tool, summary } => {
                self.asks_permission(tool, summary.as_deref(), by, now_ms);
            }
            Event::Notification { notification_type, .. } => match notification_type.as_str() {
                // la même demande que `NeedsPermission`, quelques secondes plus tard ; seule, elle
                // nomme l'outil le plus récent de cet acteur
                "permission_prompt" => {
                    if self.waits.is_empty() {
                        let newest = self.tools.iter().rev().find(|t| t.by.as_deref() == by);
                        let need = match newest {
                            Some(t) if asks_the_user(&t.tool) => {
                                Need::Question { tool: t.tool.clone(), call: t.id.clone() }
                            }
                            Some(t) => Need::Permission {
                                tool: t.tool.clone(),
                                summary: t.summary.clone(),
                                call: t.id.clone(),
                            },
                            None => Need::Permission { tool: String::new(), summary: None, call: None },
                        };
                        self.wait(need, by, now_ms);
                    }
                }
                "idle_prompt" => self.wait(Need::Idle, by, now_ms),
                "elicitation_dialog" | "elicitation_url_dialog" | "agent_needs_input" => {
                    self.wait(Need::Dialog, by, now_ms);
                }
                _ => {}
            },
            // Les sous-agents se voient par les outils qu'ils lancent.
            Event::AgentStart { .. } | Event::AgentEnd { .. } => {}
            Event::TurnEnd { .. } => self.reset(Phase::Done, now_ms),
            Event::TurnFailed { error } => self.reset(Phase::Failed { error: error.clone() }, now_ms),
            Event::SessionEnd { .. } => {}
        }
    }

    /// Ouvre une attente, sauf si la même est déjà ouverte par le même acteur.
    fn wait(&mut self, need: Need, by: Option<&str>, now_ms: u64) {
        if !self.waits.iter().any(|w| w.need == need && w.by.as_deref() == by) {
            self.waits.push(Wait { need, by: by.map(str::to_owned), since_ms: now_ms });
        }
    }

    /// L'appel en cours le plus récent de cet outil chez cet acteur qu'aucune attente ne tient
    /// encore : celui dont Claude Code demande la permission.
    fn unclaimed_call(&self, tool: &str, by: Option<&str>) -> Option<String> {
        let claimed = |id: &str| {
            self.waits.iter().any(|w| match &w.need {
                Need::Question { call, .. } | Need::Permission { call, .. } => call.as_deref() == Some(id),
                Need::Dialog | Need::Idle => false,
            })
        };
        self.tools
            .iter()
            .rev()
            .filter(|t| t.tool == tool && t.by.as_deref() == by)
            .find_map(|t| t.id.as_deref().filter(|id| !claimed(id)))
            .map(str::to_owned)
    }

    fn tool_starts(
        &mut self,
        tool: &str,
        id: Option<&str>,
        summary: Option<&str>,
        by: Option<&str>,
        now_ms: u64,
    ) {
        // Ce que ce départ résout chez le même acteur : une permission en attente, s'il passe à
        // autre chose (refusée, ou accordée et finie sans qu'on le sache encore) ; une question
        // sans outil ; `idle_prompt`. Pas une question posée par un outil : un appel lancé en
        // parallèle n'y répond pas. Rien de ce qu'attend un autre acteur.
        let mut denied = Vec::new();
        self.waits.retain_mut(|wait| {
            if wait.by.as_deref() != by {
                return true;
            }
            match &mut wait.need {
                Need::Question { .. } => true,
                Need::Permission { tool: asked, call, .. } => {
                    if id.is_some() && call.as_deref() == id {
                        return true; // le même appel, annoncé deux fois
                    }
                    // la demande et le `PreToolUse` du même outil se suivent de très près, parfois
                    // dans le désordre
                    let racing = asked == tool && now_ms.saturating_sub(wait.since_ms) < PERMISSION_RACE_MS;
                    if racing {
                        if call.is_none() {
                            *call = id.map(str::to_owned);
                        }
                        return true;
                    }
                    denied.push((asked.clone(), call.clone()));
                    false
                }
                Need::Dialog | Need::Idle => false,
            }
        });
        for (asked, call) in denied {
            self.forget_denied_tool(&asked, call.as_deref(), by);
        }
        if id.is_none() || !self.tools.iter().any(|t| t.id.as_deref() == id) {
            self.tools.push(RunningTool {
                id: id.map(str::to_owned),
                tool: tool.to_owned(),
                summary: summary.map(str::to_owned),
                by: by.map(str::to_owned),
            });
        }
        if asks_the_user(tool) {
            self.question_opens(tool, id, by, now_ms);
        }
        self.set_phase(Phase::Thinking, now_ms);
    }

    /// Un outil qui interroge l'utilisateur commence : sa question, une seule fois par appel. Une
    /// demande de permission arrivée avant lui pour le même outil (sans identifiant) est la même
    /// question : elle reçoit le sien.
    fn question_opens(&mut self, tool: &str, id: Option<&str>, by: Option<&str>, now_ms: u64) {
        if id.is_some()
            && self
                .waits
                .iter()
                .any(|w| matches!(&w.need, Need::Question { call, .. } if call.as_deref() == id))
        {
            return;
        }
        let pending = self.waits.iter().rposition(|w| {
            w.by.as_deref() == by
                && matches!(&w.need, Need::Question { tool: asked, call: None } if asked == tool)
        });
        match pending {
            Some(position) => {
                if let Need::Question { call, .. } = &mut self.waits[position].need {
                    *call = id.map(str::to_owned);
                }
            }
            None => self.waits.push(Wait {
                need: Need::Question { tool: tool.to_owned(), call: id.map(str::to_owned) },
                by: by.map(str::to_owned),
                since_ms: now_ms,
            }),
        }
    }

    fn tool_ends(&mut self, tool: &str, id: Option<&str>, by: Option<&str>, now_ms: u64) {
        self.finish_tool(tool, id, by);
        let before = self.waits.len();
        self.waits.retain(|wait| !wait.ends_with(tool, id, by));
        // une attente résolue rend la main à Claude
        if self.waits.len() < before {
            self.set_phase(Phase::Thinking, now_ms);
        }
    }

    /// Claude Code demande une permission. Pour un outil qui interroge l'utilisateur, ce n'en est
    /// pas une : c'est sa question, déjà ouverte par son `PreToolUse` le plus souvent, et qui garde
    /// alors son identifiant. Sinon, l'appel est retrouvé parmi les outils en cours de cet acteur ;
    /// une demande précédente du même acteur pour un autre outil est close (Claude Code les pose
    /// une à une : elle a eu sa réponse).
    fn asks_permission(&mut self, tool: &str, summary: Option<&str>, by: Option<&str>, now_ms: u64) {
        if asks_the_user(tool) {
            let open = self.waits.iter().any(|w| {
                w.by.as_deref() == by
                    && matches!(&w.need, Need::Question { tool: asked, .. } if asked == tool)
            });
            if !open {
                let call = self.unclaimed_call(tool, by);
                self.wait(Need::Question { tool: tool.to_owned(), call }, by, now_ms);
            }
            return;
        }
        let same = self.waits.iter_mut().find(|w| {
            w.by.as_deref() == by && matches!(&w.need, Need::Permission { tool: asked, .. } if asked == tool)
        });
        if let Some(Wait { need: Need::Permission { summary: known, .. }, .. }) = same {
            if known.is_none() {
                *known = summary.map(str::to_owned);
            }
            return;
        }
        self.waits.retain(|w| !(w.by.as_deref() == by && matches!(w.need, Need::Permission { .. })));
        let call = self.unclaimed_call(tool, by);
        self.waits.push(Wait {
            need: Need::Permission { tool: tool.to_owned(), summary: summary.map(str::to_owned), call },
            by: by.map(str::to_owned),
            since_ms: now_ms,
        });
    }

    /// Retire l'outil qui finit : par son appel, sinon le plus récent du même nom chez le même
    /// acteur.
    fn finish_tool(&mut self, tool: &str, id: Option<&str>, by: Option<&str>) {
        let position = match id {
            Some(id) => self.tools.iter().position(|t| t.id.as_deref() == Some(id)),
            None => None,
        }
        .or_else(|| self.tools.iter().rposition(|t| t.tool == tool && t.by.as_deref() == by));
        if let Some(position) = position {
            self.tools.remove(position);
        }
    }

    /// Une permission en attente que suit un autre outil du même acteur a été refusée : l'outil
    /// ne s'exécutera pas, et aucun `PostToolUse` ne viendra le retirer. Appelée avant que l'outil
    /// qui démarre ne soit compté.
    fn forget_denied_tool(&mut self, denied: &str, call: Option<&str>, by: Option<&str>) {
        let position = match call {
            Some(call) => self.tools.iter().position(|t| t.id.as_deref() == Some(call)),
            None => self.tools.iter().rposition(|t| t.tool == denied && t.by.as_deref() == by),
        };
        if let Some(position) = position {
            self.tools.remove(position);
        }
    }

    /// Le texte de cette session et son ton, si elle a quelque chose à dire. Tant qu'elle attend
    /// l'utilisateur, elle ne dit que son attente la plus récente, jamais l'outil qu'un autre
    /// acteur lance pendant ce temps.
    fn line(&self, now_ms: u64) -> Option<(String, Tone)> {
        let age = now_ms.saturating_sub(self.since_ms);
        let silent_for = now_ms.saturating_sub(self.seen_ms);
        let stale = silent_for >= STALE_AFTER_MS;
        if !self.waits.is_empty() {
            return self
                .waits
                .iter()
                .rev()
                .find_map(|wait| wait.line(now_ms, stale))
                .map(|line| (line, Tone::Waiting));
        }
        match &self.phase {
            Phase::Quiet => None,
            Phase::Started => (age < STARTED_FOR_MS).then(|| {
                let line = match &self.project {
                    Some(project) => format!("Claude se réveille dans {project}"),
                    None => "Claude se réveille".to_owned(),
                };
                (line, Tone::Working)
            }),
            Phase::Thinking => match self.tools.last() {
                Some(tool) => {
                    (!stale).then(|| (working_line(&tool.tool, tool.summary.as_deref()), Tone::Working))
                }
                None => (silent_for < THINKING_STALE_AFTER_MS)
                    .then(|| ("Claude réfléchit…".to_owned(), Tone::Working)),
            },
            Phase::Done => (age < DONE_FOR_MS).then(|| ("Claude a fini".to_owned(), Tone::Done)),
            Phase::Failed { error } => (age < FAILED_FOR_MS).then(|| {
                let line = match error.as_deref().map(error_label) {
                    Some(label) => format!("Claude a calé : {label}"),
                    None => "Claude a calé".to_owned(),
                };
                (line, Tone::Failed)
            }),
        }
    }
}

fn working_line(tool: &str, summary: Option<&str>) -> String {
    let with = |verb: &str, fallback: &str| match summary {
        Some(summary) => format!("{verb} {summary}"),
        None => fallback.to_owned(),
    };
    match tool {
        "Bash" | "PowerShell" | "Monitor" => match summary {
            Some(summary) => format!("Claude lance : {summary}"),
            None => "Claude lance une commande".to_owned(),
        },
        "Read" => with("Claude lit", "Claude lit un fichier"),
        "Write" => with("Claude écrit", "Claude écrit un fichier"),
        "Edit" | "NotebookEdit" => with("Claude modifie", "Claude modifie un fichier"),
        "Glob" | "Grep" => with("Claude cherche", "Claude cherche dans le projet"),
        "WebFetch" | "WebSearch" => "Claude cherche sur le web".to_owned(),
        "Agent" => match summary {
            Some(summary) => format!("Claude envoie un sous-agent : {summary}"),
            None => "Claude envoie un sous-agent".to_owned(),
        },
        _ => format!("Claude utilise {}", tool_label(tool)),
    }
}

/// Un nom lisible pour un outil : `mcp__github__search` devient `github`.
fn tool_label(tool: &str) -> &str {
    match tool.strip_prefix("mcp__") {
        Some(rest) => rest.split("__").next().filter(|server| !server.is_empty()).unwrap_or(tool),
        None => tool,
    }
}

fn permission_subject(tool: &str, summary: Option<&str>) -> String {
    match (tool, summary) {
        (_, Some(summary)) => format!(" : {summary}"),
        ("", None) => String::new(),
        ("Bash" | "PowerShell" | "Monitor", None) => " pour une commande".to_owned(),
        (tool, None) => format!(" pour {}", tool_label(tool)),
    }
}

/// Les catégories d'erreur de `StopFailure`, en clair.
fn error_label(error: &str) -> &str {
    match error {
        "rate_limit" => "limite d'usage atteinte",
        "overloaded" => "serveurs surchargés",
        "authentication_failed" | "oauth_org_not_allowed" => "connexion refusée",
        "account_on_hold" | "billing_error" => "problème de compte",
        "invalid_request" => "requête refusée",
        "model_not_found" => "modèle introuvable",
        "server_error" => "erreur du serveur",
        "max_output_tokens" => "réponse trop longue",
        "cloud_credential_error" => "identifiants cloud refusés",
        "unknown" => "erreur inconnue",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::VERSION;

    fn message(session: &str, cwd: Option<&str>, event: Event) -> Message {
        Message {
            v: VERSION,
            session: session.into(),
            cwd: cwd.map(Into::into),
            at_ms: 0,
            agent: None,
            event,
        }
    }

    fn start(tool: &str, id: &str, summary: Option<&str>) -> Event {
        Event::ToolStart { tool: tool.into(), id: Some(id.into()), summary: summary.map(Into::into) }
    }

    fn end(tool: &str, id: &str) -> Event {
        Event::ToolEnd { tool: tool.into(), id: Some(id.into()), duration_ms: None }
    }

    fn failed(tool: &str, id: Option<&str>) -> Event {
        Event::ToolFailed {
            tool: tool.into(),
            id: id.map(Into::into),
            error: Some("Exit code 1".into()),
            interrupted: false,
            duration_ms: None,
        }
    }

    fn notification(kind: &str) -> Event {
        Event::Notification { notification_type: kind.into(), message: None }
    }

    fn permission(tool: &str, summary: Option<&str>) -> Event {
        Event::NeedsPermission { tool: tool.into(), summary: summary.map(Into::into) }
    }

    /// Un suivi à une seule session « s », pour dérouler un scénario.
    struct Scenario(Tracker);

    impl Scenario {
        fn new() -> Self {
            Self(Tracker::new())
        }

        fn at(&mut self, now_ms: u64, event: Event) -> &mut Self {
            self.0.apply(&message("s", Some("/Users/moi/capri"), event), now_ms);
            self
        }

        /// Un événement d'un sous-agent de ce type, dans la même session.
        fn by(&mut self, now_ms: u64, agent: &str, event: Event) -> &mut Self {
            let sent = Message { agent: Some(agent.into()), ..message("s", Some("/Users/moi/capri"), event) };
            self.0.apply(&sent, now_ms);
            self
        }

        fn awaits(&self, now_ms: u64) -> bool {
            self.0.awaits_the_user(now_ms)
        }

        fn text(&mut self, now_ms: u64) -> Option<String> {
            self.0.headline(now_ms).map(|h| h.text)
        }

        fn tone(&mut self, now_ms: u64) -> Option<Tone> {
            self.0.headline(now_ms).map(|h| h.tone)
        }
    }

    #[test]
    fn says_nothing_until_something_happens() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.headline(0), None);
        assert!(tracker.is_empty());
    }

    #[test]
    fn follows_a_whole_turn() {
        let mut s = Scenario::new();
        s.at(0, Event::SessionStart { source: Some("startup".into()), model: None });
        assert_eq!(s.text(100).as_deref(), Some("Claude se réveille dans capri"));
        assert_eq!(s.text(STARTED_FOR_MS), None, "l'accueil ne dure pas");

        s.at(5_000, Event::TurnStart);
        assert_eq!(s.text(5_100).as_deref(), Some("Claude réfléchit…"));

        s.at(6_000, start("Read", "t1", Some("main.rs")));
        assert_eq!(s.text(6_100).as_deref(), Some("Claude lit main.rs"));
        s.at(6_200, end("Read", "t1"));
        assert_eq!(s.text(6_300).as_deref(), Some("Claude réfléchit…"));

        s.at(7_000, start("Bash", "t2", Some("Run test suite")));
        assert_eq!(s.text(7_100).as_deref(), Some("Claude lance : Run test suite"));
        assert_eq!(s.tone(7_100), Some(Tone::Working));
        s.at(
            9_000,
            Event::ToolFailed {
                tool: "Bash".into(),
                id: Some("t2".into()),
                error: Some("Exit code 1".into()),
                interrupted: false,
                duration_ms: None,
            },
        );
        assert_eq!(
            s.text(9_100).as_deref(),
            Some("Claude réfléchit…"),
            "un outil qui échoue, c'est la routine"
        );

        s.at(10_000, Event::TurnEnd { said: None });
        assert_eq!(s.text(10_100).as_deref(), Some("Claude a fini"));
        assert_eq!(s.tone(10_100), Some(Tone::Done));
        assert_eq!(s.text(10_000 + DONE_FOR_MS), None, "puis le bandeau se tait");
    }

    #[test]
    fn names_what_each_tool_does() {
        let line = |tool: &str, summary: Option<&str>| {
            let mut s = Scenario::new();
            s.at(0, start(tool, "t", summary));
            s.text(1).unwrap()
        };
        assert_eq!(line("Bash", None), "Claude lance une commande");
        assert_eq!(line("Write", Some("lib.rs")), "Claude écrit lib.rs");
        assert_eq!(line("Edit", Some("lib.rs")), "Claude modifie lib.rs");
        assert_eq!(line("Grep", Some("TODO")), "Claude cherche TODO");
        assert_eq!(line("Glob", None), "Claude cherche dans le projet");
        assert_eq!(line("WebSearch", Some("rust wgpu")), "Claude cherche sur le web");
        assert_eq!(line("Agent", Some("Explore")), "Claude envoie un sous-agent : Explore");
        assert_eq!(line("mcp__github__search_repositories", None), "Claude utilise github");
        assert_eq!(line("OutilInconnu", None), "Claude utilise OutilInconnu");
    }

    #[test]
    fn a_permission_request_takes_over_until_it_is_answered() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("Bash", "t1", Some("Remove node_modules directory")));
        s.at(1_010, permission("Bash", Some("Remove node_modules directory")));
        assert_eq!(
            s.text(1_100).as_deref(),
            Some("Claude attend ton accord : Remove node_modules directory")
        );
        assert_eq!(s.tone(1_100), Some(Tone::Waiting));

        // le rappel de Claude Code, six secondes plus tard, ne change rien
        s.at(7_000, Event::Notification { notification_type: "permission_prompt".into(), message: None });
        assert_eq!(s.tone(60_000), Some(Tone::Waiting), "tant qu'il n'y a pas de réponse");

        // accordée : l'outil s'exécute puis se termine
        s.at(70_000, end("Bash", "t1"));
        assert_eq!(s.text(70_100).as_deref(), Some("Claude réfléchit…"));
    }

    #[test]
    fn a_permission_request_may_arrive_before_its_tool_start() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, permission("Bash", None));
        s.at(1_020, start("Bash", "t1", Some("cargo publish")));
        assert_eq!(s.tone(1_100), Some(Tone::Waiting), "le PreToolUse en retard ne lève pas l'attente");
        assert_eq!(s.text(1_100).as_deref(), Some("Claude attend ton accord pour une commande"));
        s.at(9_000, end("Bash", "t1"));
        assert_eq!(s.text(9_100).as_deref(), Some("Claude réfléchit…"));
    }

    #[test]
    fn a_denied_tool_is_forgotten_when_claude_moves_on() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("Bash", "t1", Some("rm -rf build")));
        s.at(1_010, permission("Bash", Some("rm -rf build")));
        // refusée : aucun PostToolUse pour t1, Claude passe à autre chose
        s.at(20_000, start("Read", "t2", Some("Makefile")));
        assert_eq!(s.text(20_100).as_deref(), Some("Claude lit Makefile"));
        s.at(20_200, end("Read", "t2"));
        assert_eq!(s.text(20_300).as_deref(), Some("Claude réfléchit…"), "la commande refusée ne traîne pas");
    }

    #[test]
    fn questions_and_plans_wait_for_the_user() {
        let mut s = Scenario::new();
        s.at(0, start("AskUserQuestion", "t1", None));
        assert_eq!(s.text(100).as_deref(), Some("Claude te pose une question"));
        assert_eq!(s.tone(100), Some(Tone::Waiting));
        s.at(5_000, end("AskUserQuestion", "t1"));
        assert_eq!(s.tone(5_100), Some(Tone::Working));

        s.at(6_000, start("ExitPlanMode", "t2", None));
        assert_eq!(s.text(6_100).as_deref(), Some("Claude te soumet son plan"));

        let mut s = Scenario::new();
        s.at(0, Event::TurnEnd { said: None });
        s.at(60_000, Event::Notification { notification_type: "idle_prompt".into(), message: None });
        assert_eq!(s.text(60_100).as_deref(), Some("Claude t'attend"));
        assert_eq!(s.text(60_000 + IDLE_PROMPT_FOR_MS), None);
        s.at(80_000, Event::Notification { notification_type: "auth_success".into(), message: None });
        assert_eq!(s.text(80_100), None, "les autres notifications ne regardent pas le bandeau");
    }

    #[test]
    fn a_question_reported_as_a_permission_request_stays_a_question() {
        // la suite d'événements que Claude Code envoie vraiment pour AskUserQuestion
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("AskUserQuestion", "t1", None));
        s.at(1_010, permission("AskUserQuestion", None));
        assert_eq!(s.text(1_100).as_deref(), Some("Claude te pose une question"));
        s.at(7_000, Event::Notification { notification_type: "permission_prompt".into(), message: None });
        assert_eq!(s.text(7_100).as_deref(), Some("Claude te pose une question"));
        assert_eq!(s.tone(7_100), Some(Tone::Waiting));
        s.at(20_000, end("AskUserQuestion", "t1"));
        assert_eq!(s.text(20_100).as_deref(), Some("Claude réfléchit…"));

        // même chose pour un plan à valider, et si le rappel arrive seul
        let mut s = Scenario::new();
        s.at(0, permission("ExitPlanMode", None));
        assert_eq!(s.text(100).as_deref(), Some("Claude te soumet son plan"));
        // la fin d'un autre outil ne répond pas à la question, et le rappel ne la change pas
        let mut s = Scenario::new();
        s.at(0, start("AskUserQuestion", "t1", None));
        s.at(10, end("Read", "ailleurs"));
        assert_eq!(s.text(100).as_deref(), Some("Claude te pose une question"));
        s.at(6_000, Event::Notification { notification_type: "permission_prompt".into(), message: None });
        assert_eq!(s.text(6_100).as_deref(), Some("Claude te pose une question"));
        // le rappel seul (la demande de permission perdue) nomme l'outil en cours, et finit avec lui
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(10, start("Bash", "t1", None));
        s.at(6_000, notification("permission_prompt"));
        assert_eq!(s.text(6_100).as_deref(), Some("Claude attend ton accord pour une commande"));
        s.at(9_000, end("Bash", "t1"));
        assert!(!s.awaits(9_100));
        assert_eq!(s.text(9_100).as_deref(), Some("Claude réfléchit…"));
    }

    #[test]
    fn a_question_waits_for_its_own_answer_whatever_a_sub_agent_does() {
        for answer in [end("AskUserQuestion", "q"), failed("AskUserQuestion", Some("q"))] {
            let mut s = Scenario::new();
            s.at(0, Event::TurnStart);
            s.at(1_000, start("AskUserQuestion", "q", None));
            // un sous-agent en arrière-plan lance et finit des outils, réussis et ratés
            s.by(1_500, "general-purpose", start("Bash", "b1", Some("ls")));
            assert!(s.awaits(1_600));
            assert_eq!(
                s.text(1_600).as_deref(),
                Some("Claude te pose une question"),
                "pas « Claude lance : ls »"
            );
            s.by(2_000, "general-purpose", end("Bash", "b1"));
            s.by(2_100, "general-purpose", start("Bash", "b2", None));
            s.by(2_200, "general-purpose", failed("Bash", Some("b2")));
            s.by(2_300, "general-purpose", failed("Bash", None));
            s.by(2_400, "general-purpose", end("AskUserQuestion", "autre"));
            s.by(2_500, "general-purpose", start("Read", "r", Some("a.rs")));
            assert!(s.awaits(2_600));
            assert_eq!(s.text(2_600).as_deref(), Some("Claude te pose une question"));
            assert_eq!(s.tone(2_600), Some(Tone::Waiting));
            // la réponse : la session n'attend plus, et le bandeau dit ce qui tourne encore
            s.at(5_000, answer.clone());
            assert!(!s.awaits(5_100), "{answer:?}");
            assert_eq!(s.text(5_100).as_deref(), Some("Claude lit a.rs"), "la liste des outils a été tenue");
            s.by(5_200, "general-purpose", end("Read", "r"));
            assert_eq!(s.text(5_300).as_deref(), Some("Claude réfléchit…"));
        }
    }

    #[test]
    fn calls_launched_together_with_a_question_do_not_answer_it() {
        // AskUserQuestion et Bash dans le même message, dans un ordre ou dans l'autre
        for question_first in [true, false] {
            let mut s = Scenario::new();
            s.at(0, Event::TurnStart);
            if question_first {
                s.at(100, start("AskUserQuestion", "q", None));
                s.at(110, start("Bash", "b", Some("cargo test")));
            } else {
                s.at(100, start("Bash", "b", Some("cargo test")));
                s.at(110, start("AskUserQuestion", "q", None));
            }
            assert!(s.awaits(200), "le début de b (question d'abord : {question_first})");
            s.at(120, permission("AskUserQuestion", None));
            assert_eq!(s.text(200).as_deref(), Some("Claude te pose une question"));
            s.at(3_000, end("Bash", "b"));
            assert!(s.awaits(3_100), "la fin de b (question d'abord : {question_first})");
            s.at(6_000, notification("permission_prompt"));
            s.at(7_000, start("Bash", "b2", None));
            s.at(7_100, failed("Bash", Some("b2")));
            assert!(s.awaits(7_200));
            assert_eq!(s.text(7_200).as_deref(), Some("Claude te pose une question"));
            s.at(9_000, end("AskUserQuestion", "q"));
            assert!(!s.awaits(9_100));
        }
        // sans identifiant : la fin du même outil chez le même acteur répond, celle d'un autre non
        let mut s = Scenario::new();
        s.at(0, start("AskUserQuestion", "q", None));
        s.at(10, Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None });
        assert!(s.awaits(20));
        s.by(30, "Explore", Event::ToolEnd { tool: "AskUserQuestion".into(), id: None, duration_ms: None });
        assert!(s.awaits(40), "pas chez un autre acteur");
        s.at(50, Event::ToolEnd { tool: "AskUserQuestion".into(), id: None, duration_ms: None });
        assert!(!s.awaits(60));
    }

    #[test]
    fn the_sequence_seen_in_the_real_app_waits_until_the_answer() {
        // relevée dans son journal le 9 décembre 2026 (forme `Message::for_log`)
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("AskUserQuestion", "c34300a3", None));
        s.at(1_200, permission("AskUserQuestion", None));
        assert!(s.awaits(1_300));
        // la demande de permission a gardé l'identifiant : un autre appel du même outil ne répond pas
        s.at(1_400, end("AskUserQuestion", "pas-celui-la"));
        assert!(s.awaits(1_500));
        s.at(7_000, notification("permission_prompt"));
        s.by(8_000, "general-purpose", start("Bash", "e019cc25", Some("git status")));
        assert_eq!(s.text(8_100).as_deref(), Some("Claude te pose une question"));
        s.by(9_000, "general-purpose", end("Bash", "e019cc25"));
        assert!(s.awaits(9_100));
        assert!(s.awaits(60_000), "aussi longtemps que la question est posée");
        assert_eq!(s.text(9_100).as_deref(), Some("Claude te pose une question"));
        s.at(
            60_000,
            Event::ToolEnd {
                tool: "AskUserQuestion".into(),
                id: Some("c34300a3".into()),
                duration_ms: Some(2),
            },
        );
        assert!(!s.awaits(60_100));
        assert_eq!(s.text(60_100).as_deref(), Some("Claude réfléchit…"));
    }

    #[test]
    fn a_permission_of_the_main_session_ends_only_by_its_own_tool_or_by_moving_on() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("Bash", "t1", Some("cargo publish")));
        s.at(1_010, permission("Bash", Some("cargo publish")));
        // les outils d'un sous-agent, même du même nom, avec ou sans identifiant
        s.by(2_000, "general-purpose", start("Read", "r", Some("a.rs")));
        s.by(2_100, "general-purpose", end("Read", "r"));
        s.by(2_200, "general-purpose", start("Bash", "x", None));
        s.by(2_300, "general-purpose", failed("Bash", Some("x")));
        s.by(2_400, "general-purpose", Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None });
        assert!(s.awaits(2_500));
        assert_eq!(s.text(2_500).as_deref(), Some("Claude attend ton accord : cargo publish"));
        // accordée : la fin de l'outil demandé
        s.at(10_000, end("Bash", "t1"));
        assert!(!s.awaits(10_100));
        // refusée : la session principale passe à autre chose ; un sous-agent, non
        s.at(20_000, permission("Edit", Some("main.rs")));
        s.by(21_000, "general-purpose", start("Bash", "y", None));
        assert!(s.awaits(21_100));
        s.at(22_000, start("Read", "t3", Some("Makefile")));
        assert!(!s.awaits(22_100));
        assert_eq!(s.text(22_100).as_deref(), Some("Claude lit Makefile"));
        // la fin de l'outil demandé, sans identifiant
        s.at(30_000, start("Bash", "t4", None));
        s.at(30_010, permission("Bash", None));
        s.at(31_000, Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None });
        assert!(!s.awaits(31_100));
        // une demande qui ne nomme aucun outil (le rappel seul) : n'importe quel outil du même acteur
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(10, notification("permission_prompt"));
        assert_eq!(s.text(100).as_deref(), Some("Claude attend ton accord"));
        s.by(200, "Explore", end("Grep", "g"));
        assert!(s.awaits(300));
        s.at(400, end("Grep", "g2"));
        assert!(!s.awaits(500));
    }

    #[test]
    fn a_permission_inside_a_sub_agent_is_not_ended_by_the_main_session() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(100, start("Agent", "a", Some("Explore")));
        s.by(200, "Explore", start("Bash", "x", Some("rm -rf build")));
        s.by(210, "Explore", permission("Bash", Some("rm -rf build")));
        assert_eq!(s.text(300).as_deref(), Some("Claude attend ton accord : rm -rf build"));
        // la session principale continue : ni ses débuts ni ses fins d'outils ne répondent
        s.at(500, start("Read", "r", Some("a.rs")));
        s.at(600, end("Read", "r"));
        s.at(700, start("Bash", "b", None));
        s.at(800, failed("Bash", Some("b")));
        s.at(900, Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None });
        assert!(s.awaits(1_000));
        assert_eq!(s.text(1_000).as_deref(), Some("Claude attend ton accord : rm -rf build"));
        s.by(5_000, "Explore", end("Bash", "x"));
        assert!(!s.awaits(5_100));
        // refusée dans le sous-agent : il passe à autre chose
        s.by(6_000, "Explore", permission("Edit", None));
        s.at(6_100, start("Grep", "g", None));
        assert!(s.awaits(6_200));
        s.by(7_000, "Explore", start("Read", "y", None));
        assert!(!s.awaits(7_100));
    }

    #[test]
    fn two_waits_at_once_each_end_on_their_own() {
        // la session principale pose une question, un sous-agent demande une permission
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(100, start("AskUserQuestion", "q", None));
        s.by(200, "general-purpose", start("Bash", "x", Some("npm install")));
        s.by(210, "general-purpose", permission("Bash", Some("npm install")));
        assert_eq!(s.text(300).as_deref(), Some("Claude attend ton accord : npm install"), "la plus récente");
        s.at(6_000, notification("permission_prompt"));
        // la permission accordée, la commande finie : la question reste posée
        s.by(9_000, "general-purpose", end("Bash", "x"));
        assert!(s.awaits(9_100));
        assert_eq!(s.text(9_100).as_deref(), Some("Claude te pose une question"));
        s.at(12_000, end("AskUserQuestion", "q"));
        assert!(!s.awaits(12_100));
        // dans l'autre sens : la question répondue, la permission du sous-agent attend toujours
        let mut s = Scenario::new();
        s.at(100, start("AskUserQuestion", "q", None));
        s.by(200, "general-purpose", start("Bash", "x", None));
        s.by(210, "general-purpose", permission("Bash", None));
        s.at(5_000, end("AskUserQuestion", "q"));
        assert!(s.awaits(5_100));
        assert_eq!(s.text(5_100).as_deref(), Some("Claude attend ton accord pour une commande"));
        // le prompt suivant finit tout
        s.at(8_000, Event::TurnStart);
        assert!(!s.awaits(8_100));
    }

    #[test]
    fn waiting_for_what_comes_next_is_not_ended_by_a_sub_agent() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnEnd { said: None });
        s.at(60_000, notification("idle_prompt"));
        s.by(61_000, "general-purpose", start("Bash", "b", Some("ls")));
        s.by(62_000, "general-purpose", end("Bash", "b"));
        assert!(s.awaits(62_100));
        assert_eq!(s.text(62_100).as_deref(), Some("Claude t'attend"), "pas l'outil du sous-agent");
        assert_eq!(s.text(60_000 + IDLE_PROMPT_FOR_MS), None, "le bandeau se tait vite, comme avant");
        assert!(s.awaits(60_000 + IDLE_PROMPT_FOR_MS));
        s.at(70_000, Event::TurnStart);
        assert!(!s.awaits(70_100));
        // un outil de la session principale y met fin, comme avant ; sa fin, non
        let mut s = Scenario::new();
        s.at(0, notification("idle_prompt"));
        s.at(10, end("Read", "r"));
        assert!(s.awaits(20));
        s.at(30, start("Read", "r2", None));
        assert!(!s.awaits(40));
        // une question sans outil : les outils d'un sous-agent ne la finissent pas, ceux du même
        // acteur, si
        for kind in ["elicitation_dialog", "elicitation_url_dialog", "agent_needs_input"] {
            let mut s = Scenario::new();
            s.at(0, notification(kind));
            s.by(10, "Explore", start("Bash", "b", None));
            s.by(20, "Explore", end("Bash", "b"));
            assert!(s.awaits(30), "{kind}");
            assert_eq!(s.text(30).as_deref(), Some("Claude te pose une question"), "{kind}");
            s.at(40, end("mcp__serveur__outil", "m"));
            assert!(!s.awaits(50), "{kind}");
        }
    }

    #[test]
    fn failures_are_explained_in_plain_words() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnFailed { error: Some("rate_limit".into()) });
        assert_eq!(s.text(100).as_deref(), Some("Claude a calé : limite d'usage atteinte"));
        assert_eq!(s.tone(100), Some(Tone::Failed));
        assert_eq!(s.text(FAILED_FOR_MS), None);

        let mut s = Scenario::new();
        s.at(0, Event::TurnFailed { error: None });
        assert_eq!(s.text(100).as_deref(), Some("Claude a calé"));
    }

    #[test]
    fn parallel_tools_and_late_events_do_not_confuse_it() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(100, start("Read", "a", Some("a.rs")));
        s.at(110, start("Read", "b", Some("b.rs")));
        assert_eq!(s.text(200).as_deref(), Some("Claude lit b.rs"), "le plus récent");
        s.at(300, end("Read", "b"));
        assert_eq!(s.text(400).as_deref(), Some("Claude lit a.rs"));
        // la fin d'un outil jamais vu, puis un doublon : sans effet
        s.at(500, end("Grep", "inconnu"));
        s.at(510, start("Read", "a", Some("a.rs")));
        s.at(600, end("Read", "a"));
        assert_eq!(s.text(700).as_deref(), Some("Claude réfléchit…"));
    }

    #[test]
    fn a_session_that_goes_silent_is_dropped() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(1_000, start("Bash", "t1", None));
        assert!(s.text(STALE_AFTER_MS).is_some(), "une commande peut tourner longtemps");
        assert_eq!(s.text(1_000 + STALE_AFTER_MS), None, "Claude Code a sans doute été fermé sans prévenir");
        assert_eq!(s.text(1_000 + 3 * STALE_AFTER_MS), None);
        assert!(s.0.is_empty(), "et la session finit par être oubliée");
    }

    #[test]
    fn thinking_without_news_expires_quickly() {
        // après une interruption (Échap), Claude Code n'envoie plus rien
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        assert!(s.text(THINKING_STALE_AFTER_MS - 1).is_some());
        assert_eq!(s.text(THINKING_STALE_AFTER_MS), None, "mieux vaut se taire");
        // le moindre signe de vie la ranime
        s.at(THINKING_STALE_AFTER_MS + 5_000, start("Read", "t1", Some("a.rs")));
        assert_eq!(s.text(THINKING_STALE_AFTER_MS + 5_100).as_deref(), Some("Claude lit a.rs"));
    }

    #[test]
    fn a_tool_end_arriving_after_the_end_of_the_turn_changes_nothing() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(100, start("Read", "t1", Some("a.rs")));
        s.at(200, Event::TurnEnd { said: None });
        s.at(210, end("Read", "t1"));
        assert_eq!(s.text(300).as_deref(), Some("Claude a fini"));
        assert_eq!(s.text(210 + DONE_FOR_MS), None);
    }

    #[test]
    fn the_end_of_a_session_clears_it_at_once() {
        let mut s = Scenario::new();
        s.at(0, Event::TurnStart);
        s.at(100, Event::SessionEnd { reason: Some("other".into()) });
        assert_eq!(s.text(200), None);
        assert_eq!(s.0.len(), 0);
        // la fin d'une session inconnue n'en crée pas
        s.at(300, Event::SessionEnd { reason: None });
        assert_eq!(s.0.len(), 0);
    }

    #[test]
    fn with_several_sessions_the_most_urgent_speaks_and_names_its_project() {
        let mut tracker = Tracker::new();
        tracker.apply(&message("a", Some("/Users/moi/capri"), Event::TurnStart), 0);
        assert_eq!(
            tracker.headline(10).unwrap().text,
            "Claude réfléchit…",
            "une seule session : pas de préfixe"
        );

        tracker.apply(&message("b", Some("/Users/moi/portfolio"), start("Bash", "t", Some("npm test"))), 100);
        assert_eq!(
            tracker.headline(200).unwrap().text,
            "portfolio · Claude lance : npm test",
            "la plus récente"
        );

        tracker.apply(&message("a", None, permission("Edit", Some("main.rs"))), 300);
        let headline = tracker.headline(400).unwrap();
        assert_eq!(headline.text, "capri · Claude attend ton accord : main.rs");
        assert_eq!(headline.tone, Tone::Waiting, "une attente passe avant un travail en cours");

        tracker.apply(&message("a", None, Event::TurnEnd { said: None }), 500);
        assert_eq!(tracker.headline(600).unwrap().text, "portfolio · Claude lance : npm test");
        tracker.apply(&message("b", None, Event::SessionEnd { reason: None }), 700);
        assert_eq!(tracker.headline(800).unwrap().text, "Claude a fini");
    }

    #[test]
    fn a_session_awaits_the_user_from_a_permission_or_a_question_until_it_moves_on() {
        // une permission : jusqu'à la fin de l'outil
        let mut s = Scenario::new();
        assert!(!s.0.awaits_the_user(0));
        s.at(0, Event::TurnStart);
        s.at(1_000, start("Bash", "t1", Some("cargo publish")));
        assert!(!s.0.awaits_the_user(1_100), "un outil ordinaire");
        s.at(1_010, permission("Bash", None));
        assert!(s.0.awaits_the_user(1_100));
        // le rappel de Claude Code ne change rien
        s.at(7_000, Event::Notification { notification_type: "permission_prompt".into(), message: None });
        assert!(s.0.awaits_the_user(60_000));
        s.at(70_000, end("Bash", "t1"));
        assert!(!s.0.awaits_the_user(70_100), "accordée : l'outil a fini");
        // refusée : Claude passe à autre chose
        s.at(80_000, permission("Edit", None));
        assert!(s.0.awaits_the_user(80_100));
        s.at(90_000, start("Read", "t2", None));
        assert!(!s.0.awaits_the_user(90_100));
        // une question, un plan : jusqu'à la réponse
        s.at(100_000, start("AskUserQuestion", "t3", None));
        assert!(s.0.awaits_the_user(100_100));
        s.at(110_000, end("AskUserQuestion", "t3"));
        assert!(!s.0.awaits_the_user(110_100));
        // Claude t'attend depuis un moment : jusqu'au prompt suivant (le bandeau, lui, se tait vite)
        s.at(120_000, Event::TurnEnd { said: None });
        assert!(!s.0.awaits_the_user(120_100), "la fin d'un tour n'attend personne");
        s.at(180_000, Event::Notification { notification_type: "idle_prompt".into(), message: None });
        assert!(s.0.awaits_the_user(180_000 + IDLE_PROMPT_FOR_MS + 1));
        s.at(200_000, Event::TurnStart);
        assert!(!s.0.awaits_the_user(200_100));
        // une question d'un serveur MCP, un agent qui attend
        for kind in ["elicitation_dialog", "elicitation_url_dialog", "agent_needs_input"] {
            let mut s = Scenario::new();
            s.at(0, Event::Notification { notification_type: kind.into(), message: None });
            assert!(s.0.awaits_the_user(100), "{kind}");
        }
        // une interruption (Échap) n'envoie rien : sans nouvelles, l'attente finit par expirer
        let mut s = Scenario::new();
        s.at(0, permission("Bash", None));
        assert!(s.0.awaits_the_user(STALE_AFTER_MS - 1));
        assert!(!s.0.awaits_the_user(STALE_AFTER_MS));
        // la fin de la session, une erreur d'API
        let mut s = Scenario::new();
        s.at(0, permission("Bash", None));
        s.at(10, Event::SessionEnd { reason: None });
        assert!(!s.0.awaits_the_user(20));
        let mut s = Scenario::new();
        s.at(0, permission("Bash", None));
        s.at(10, Event::TurnFailed { error: None });
        assert!(!s.0.awaits_the_user(20));
    }

    #[test]
    fn with_several_sessions_one_waiting_is_enough_and_a_sub_agent_waits_for_the_user_too() {
        let mut tracker = Tracker::new();
        tracker.apply(&message("a", None, start("Bash", "t", None)), 0);
        tracker.apply(&message("b", None, permission("Edit", None)), 10);
        assert!(tracker.awaits_the_user(20));
        tracker.apply(&message("a", None, Event::TurnEnd { said: None }), 30);
        assert!(tracker.awaits_the_user(40), "la session b attend toujours");
        tracker.apply(&message("b", None, end("Edit", "x")), 50);
        assert!(!tracker.awaits_the_user(60));
        // une permission demandée dans un sous-agent : c'est toujours l'utilisateur qui répond
        let inside =
            Message { agent: Some("Explore".into()), ..message("c", None, permission("Bash", None)) };
        assert!(inside.waits_for_the_user());
        tracker.apply(&inside, 70);
        assert!(tracker.awaits_the_user(80));
        // chaque message qui appelle l'utilisateur le laisse attendre
        for event in [
            permission("Bash", None),
            start("AskUserQuestion", "q", None),
            start("ExitPlanMode", "p", None),
            Event::Notification { notification_type: "permission_prompt".into(), message: None },
            Event::Notification { notification_type: "idle_prompt".into(), message: None },
            Event::Notification { notification_type: "elicitation_dialog".into(), message: None },
            Event::Notification { notification_type: "elicitation_url_dialog".into(), message: None },
            Event::Notification { notification_type: "agent_needs_input".into(), message: None },
        ] {
            let sent = message("d", None, event.clone());
            assert!(sent.waits_for_the_user(), "{event:?}");
            let mut tracker = Tracker::new();
            tracker.apply(&sent, 0);
            assert!(tracker.awaits_the_user(1), "{event:?}");
        }
    }

    /// Tout message qui appelle l'utilisateur (`Message::waits_for_the_user`) laisse sa session dans
    /// une phase que `awaits_the_user` compte, quelle que soit la phase d'avant, dans la session
    /// principale comme dans un sous-agent : sinon Capri, qui ne vient que si l'attente dure encore
    /// (`capri_core::summon::WAITS_AT_LEAST`), ne viendrait jamais pour un appel de cette sorte. Les
    /// messages essayés : chaque sorte d'événement, avec des outils et des catégories de chaque genre ;
    /// ceux qui appellent sont triés par la règle même.
    #[test]
    fn every_message_that_calls_the_user_leaves_its_session_waiting_from_any_phase() {
        let s = |text: &str| text.to_owned();
        let mut candidates = vec![
            Event::SessionStart { source: Some(s("startup")), model: None },
            Event::TurnStart,
            Event::TurnEnd { said: None },
            Event::TurnFailed { error: Some(s("rate_limit")) },
            Event::AgentStart { agent_type: Some(s("Explore")), agent_id: Some(s("a")) },
            Event::AgentEnd { agent_type: Some(s("Explore")), agent_id: Some(s("a")) },
            Event::SessionEnd { reason: None },
        ];
        for tool in ["Bash", "Edit", "AskUserQuestion", "ExitPlanMode", "mcp__github__search", ""] {
            candidates.push(Event::ToolStart { tool: s(tool), id: Some(s("t")), summary: None });
            candidates.push(Event::ToolEnd { tool: s(tool), id: Some(s("t")), duration_ms: None });
            candidates.push(Event::ToolFailed {
                tool: s(tool),
                id: Some(s("t")),
                error: None,
                interrupted: false,
                duration_ms: None,
            });
            candidates.push(Event::NeedsPermission { tool: s(tool), summary: Some(s("…")) });
            candidates.push(Event::NeedsPermission { tool: s(tool), summary: None });
        }
        for kind in crate::protocol::WAITING_NOTIFICATIONS.iter().chain(&["auth_success", "autre_chose"]) {
            candidates.push(Event::Notification { notification_type: s(kind), message: None });
        }
        // les phases d'avant : rien, et ce que chaque message laisse
        let mut befores: Vec<Option<Event>> = vec![None];
        befores.extend(candidates.iter().cloned().map(Some));
        let mut calling = 0;
        for event in &candidates {
            for agent in [None, Some(s("Explore"))] {
                let sent = Message { agent: agent.clone(), ..message("s", None, event.clone()) };
                if !sent.waits_for_the_user() {
                    continue;
                }
                calling += 1;
                for before in &befores {
                    let mut tracker = Tracker::new();
                    if let Some(before) = before {
                        tracker.apply(&message("s", None, before.clone()), 0);
                    }
                    tracker.apply(&sent, 1_000);
                    // tout de suite, et encore bien après le délai de Capri
                    for at in [1_000, 3_000, 60_000] {
                        assert!(
                            tracker.awaits_the_user(at),
                            "{event:?} (agent {agent:?}) après {before:?}, à {at}"
                        );
                    }
                }
            }
        }
        // les permissions, les questions et les notifications qui attendent, dans les deux cas
        assert_eq!(calling, 2 * (6 * 2 + 2 + crate::protocol::WAITING_NOTIFICATIONS.len()));
    }

    #[test]
    fn headlines_never_exceed_the_banner_width() {
        let mut s = Scenario::new();
        s.at(0, start("Bash", "t", Some(&"très long ".repeat(40))));
        let text = s.text(1).unwrap();
        assert_eq!(text.chars().count(), MAX_HEADLINE_CHARS);
        assert!(text.ends_with('…'));
    }

    #[test]
    fn a_refusal_from_capri_ends_the_wait_of_that_session_only() {
        let mut tracker = Tracker::new();
        for session in ["a", "b"] {
            tracker.apply(&message(session, Some("/Users/moi/capri"), Event::TurnStart), 0);
            tracker.apply(&message(session, None, permission("Bash", None)), 100);
        }
        tracker.stopped("a", 200);
        assert!(tracker.awaits_the_user(300), "b attend toujours");
        tracker.stopped("b", 400);
        assert!(!tracker.awaits_the_user(500));
        assert_eq!(tracker.headline(500), None, "et le bandeau se tait");
        // la suite reprend comme d'habitude ; une session inconnue ne change rien
        tracker.stopped("c", 600);
        tracker.apply(&message("a", None, Event::TurnStart), 700);
        assert!(tracker.headline(800).is_some());
    }
}
