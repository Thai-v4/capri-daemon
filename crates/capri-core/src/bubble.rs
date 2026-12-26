//! La bulle où l'on répond à Claude Code : ce qu'elle montre, où elle se pose, et quand un clic
//! compte.
//!
//! Un clic ici peut lancer une commande. Ce module, pur, porte les règles qui le protègent :
//! - le texte est montré entier et sans rien de caché ([`Text`]) ;
//! - la bulle ne se pose jamais sous le curseur, ni tout près ([`place`]) ;
//! - ses boutons ne répondent qu'après [`ARM_AFTER`], recompté à chaque fois que ce qu'elle montre
//!   ou l'endroit où elle est change, et la souris doit avoir été vue ailleurs que sur eux
//!   ([`Guard`]) : un clic déjà en route, ou un double-clic, n'autorise rien ;
//! - on n'autorise qu'après avoir fait défiler le texte jusqu'au bout.
//!
//! La fenêtre est dans `capri-platform` ; ce qu'elle montre vient de `capri-claude`, qui lit la
//! demande. Ni l'une ni l'autre n'est connue d'ici.

use crate::geom::{Rect, Vec2};

mod unmask;
pub use unmask::{Piece, Text};

/// Ce que la bulle montre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bubble {
    /// Le numéro de la demande : une réponse ne vaut que pour elle.
    pub id: u64,
    /// Ce que Claude demande, en une phrase.
    pub heading: String,
    /// Le projet (le nom de son dossier), et le chemin de ce dossier.
    pub project: Text,
    pub path: Text,
    /// D'où vient la demande, si ce n'est pas la conversation principale (« sous-agent … »).
    pub origin: Option<Text>,
    /// Combien d'autres demandes attendent derrière celle-ci.
    pub others: usize,
    pub content: Content,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    /// Autoriser ou refuser : l'outil, et tout ce qu'il recevra.
    Permission { fields: Vec<Field> },
    /// Des questions à choix.
    Questions(Vec<Question>),
}

/// Un argument de l'outil. `name` vide : la commande elle-même, sans étiquette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: Text,
    pub value: Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub text: Text,
    /// Plusieurs réponses à la fois ?
    pub multiple: bool,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub label: Text,
    pub detail: Text,
}

impl Bubble {
    /// Combien de caractères cachés ou trompeurs la demande contenait, tous textes confondus.
    pub fn hidden(&self) -> usize {
        let content: usize = match &self.content {
            Content::Permission { fields } => {
                fields.iter().map(|field| field.name.hidden() + field.value.hidden()).sum()
            }
            Content::Questions(questions) => questions
                .iter()
                .map(|question| {
                    let choices = question.choices.iter();
                    question.text.hidden()
                        + choices.map(|choice| choice.label.hidden() + choice.detail.hidden()).sum::<usize>()
                })
                .sum(),
        };
        let origin = self.origin.as_ref().map_or(0, Text::hidden);
        content + origin + self.project.hidden() + self.path.hidden()
    }

    /// Une seule question à choix simple : cliquer un choix répond. Sinon, on choisit puis on envoie.
    pub fn answers_at_once(&self) -> bool {
        matches!(&self.content, Content::Questions(questions) if questions.len() == 1 && !questions[0].multiple)
    }

    /// « encore 2 demandes », s'il y en a.
    pub fn waiting(&self) -> Option<String> {
        match self.others {
            0 => None,
            1 => Some("encore 1 demande après".to_owned()),
            n => Some(format!("encore {n} demandes après")),
        }
    }
}

/// Ce que l'utilisateur a répondu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Allow,
    Deny,
    /// Pour chaque question, les choix retenus, par leur rang.
    Answer(Vec<Vec<usize>>),
    /// Répondre dans la session : la bulle se ferme, et l'app de la session passe devant.
    Session,
    /// La bulle se ferme, la demande reste dans Claude.
    Later,
}

/// Les choix cochés, question par question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picks(Vec<Vec<usize>>);

impl Picks {
    pub fn new(questions: usize) -> Self {
        Self(vec![Vec::new(); questions])
    }

    /// Coche ou décoche ; dans une question à choix simple, un choix remplace l'autre.
    pub fn toggle(&mut self, question: usize, choice: usize, multiple: bool) {
        let Some(picked) = self.0.get_mut(question) else { return };
        if let Some(at) = picked.iter().position(|&known| known == choice) {
            picked.remove(at);
            return;
        }
        if !multiple {
            picked.clear();
        }
        picked.push(choice);
        picked.sort_unstable();
    }

    pub fn has(&self, question: usize, choice: usize) -> bool {
        self.0.get(question).is_some_and(|picked| picked.contains(&choice))
    }

    /// Chaque question a une réponse : on peut envoyer.
    pub fn complete(&self) -> bool {
        !self.0.is_empty() && self.0.iter().all(|picked| !picked.is_empty())
    }

    pub fn into_inner(self) -> Vec<Vec<usize>> {
        self.0
    }
}

/// Le temps, en secondes, avant que ses boutons répondent.
pub const ARM_AFTER: f64 = 1.0;

/// Ce qui décide si un appui compte. L'horloge est passée en paramètre, en secondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guard {
    since: f64,
    /// La souris a été vue ailleurs que sur les boutons depuis.
    away: bool,
    /// Le texte a été vu jusqu'au bout.
    read: bool,
    /// Change chaque fois qu'on recommence : un appui commencé avant ne compte plus.
    round: u64,
}

/// Un appui de la souris commencé alors que la garde le permettait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press(u64);

impl Guard {
    /// La bulle vient d'apparaître, à l'instant `now`.
    pub fn new(now: f64) -> Self {
        Self { since: now, away: false, read: false, round: 0 }
    }

    /// Une autre demande est montrée.
    pub fn renew(&mut self, now: f64) {
        self.moved(now);
        self.read = false;
    }

    /// La bulle s'est déplacée : ce qui a été lu l'est toujours, le reste recommence.
    pub fn moved(&mut self, now: f64) {
        *self = Self { since: now, away: false, round: self.round + 1, ..*self };
    }

    /// Où est la souris maintenant : sur un des boutons, ou ailleurs.
    pub fn pointer(&mut self, on_buttons: bool) {
        self.away |= !on_buttons;
    }

    /// La fin du texte est (ou a été) à l'écran.
    pub fn seen_end(&mut self) {
        self.read = true;
    }

    pub fn has_read(&self) -> bool {
        self.read
    }

    /// Le délai est-il passé ? Une horloge qui recule ne compte pas.
    pub fn is_armed(&self, now: f64) -> bool {
        now - self.since >= ARM_AFTER
    }

    /// Cette réponse serait-elle acceptée maintenant, venue du clavier ou de VoiceOver (un geste
    /// qui ne dépend pas d'où est la souris) ?
    pub fn allows(&self, reply: &Reply, now: f64) -> bool {
        self.is_armed(now) && (self.read || *reply != Reply::Allow)
    }

    /// La souris s'enfonce sur un bouton : cet appui pourra-t-il compter ?
    pub fn press(&self, now: f64) -> Option<Press> {
        (self.is_armed(now) && self.away).then_some(Press(self.round))
    }

    /// La souris se relâche sur ce bouton : la réponse est-elle acceptée ? Rien ne doit avoir changé
    /// depuis que l'appui a commencé.
    pub fn release(&self, press: Press, reply: &Reply, now: f64) -> bool {
        press.0 == self.round && self.allows(reply, now)
    }
}

/// Une bulle de cette taille tient-elle dans `bounds`, où que soit la souris ? Sinon, elle ne pourra
/// jamais être montrée entière : la demande est laissée à Claude, et ne retient pas les suivantes.
pub fn fits(size: Vec2, bounds: Rect) -> bool {
    size.x <= bounds.size.x && size.y <= bounds.size.y
}

/// Ce que le curseur garde autour de lui, en points : la bulle n'y vient jamais.
pub const CLEARANCE: f32 = 28.0;

/// Où poser la bulle (son coin haut gauche, en pixels entiers), près d'elle (`capri`), entière dans
/// `bounds` et jamais sur le curseur ni à moins de `clearance` de lui : au-dessus de sa tête, sinon
/// à côté, sinon sous ses pieds, sinon dans un coin. `None` : pas de place, elle attend.
pub fn place(
    capri: Rect,
    size: Vec2,
    bounds: Rect,
    cursor: Option<Vec2>,
    gap: f32,
    clearance: f32,
) -> Option<Vec2> {
    if !fits(size, bounds) {
        return None;
    }
    let end = bounds.max() - size;
    let middle = capri.min + capri.size * 0.5;
    let held = |x: f32, y: f32| {
        Vec2::new(x.clamp(bounds.min.x, end.x).round(), y.clamp(bounds.min.y, end.y).round())
    };
    let beside = middle.y - size.y * 0.5;
    let near = [
        held(middle.x - size.x * 0.5, capri.min.y - gap - size.y),
        held(capri.max().x + gap, beside),
        held(capri.min.x - gap - size.x, beside),
        held(middle.x - size.x * 0.5, capri.max().y + gap),
    ];
    let corners = [
        held(end.x, bounds.min.y),
        held(bounds.min.x, bounds.min.y),
        held(end.x, end.y),
        held(bounds.min.x, end.y),
    ];
    let clear = |at: Vec2| cursor.is_none_or(|cursor| !is_near(Rect::new(at, size), cursor, clearance));
    let covers = |at: Vec2| {
        at.x < capri.max().x
            && at.x + size.x > capri.min.x
            && at.y < capri.max().y
            && at.y + size.y > capri.min.y
    };
    near.into_iter()
        .find(|&at| clear(at) && !covers(at))
        .or_else(|| corners.into_iter().find(|&at| clear(at) && !covers(at)))
        .or_else(|| corners.into_iter().find(|&at| clear(at)))
}

/// Le point est-il dans ce rectangle, ou à moins de `margin` de lui ?
pub fn is_near(rect: Rect, point: Vec2, margin: f32) -> bool {
    let end = rect.max();
    point.x >= rect.min.x - margin
        && point.x <= end.x + margin
        && point.y >= rect.min.y - margin
        && point.y <= end.y + margin
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard_ready() -> Guard {
        let mut guard = Guard::new(10.0);
        guard.pointer(false);
        guard.seen_end();
        guard
    }

    #[test]
    fn nothing_answers_before_the_delay() {
        let guard = guard_ready();
        for reply in [Reply::Allow, Reply::Deny, Reply::Answer(vec![vec![0]]), Reply::Session, Reply::Later] {
            assert!(!guard.allows(&reply, 10.0));
            assert!(!guard.allows(&reply, 10.99));
            assert!(guard.allows(&reply, 11.0));
            assert!(!guard.allows(&reply, 5.0), "une horloge qui recule");
        }
        assert_eq!(guard.press(10.5), None);
    }

    #[test]
    fn a_press_begun_too_early_never_counts_even_released_late() {
        let guard = guard_ready();
        // l'appui commence avant le délai : la fenêtre n'a rien à relâcher
        assert_eq!(guard.press(10.9), None);
        let press = guard.press(11.2).expect("armée");
        assert!(guard.release(press, &Reply::Allow, 11.3));
    }

    #[test]
    fn the_mouse_must_have_been_elsewhere_first() {
        let mut guard = Guard::new(0.0);
        guard.seen_end();
        guard.pointer(true);
        assert_eq!(guard.press(60.0), None, "elle est restée sur le bouton depuis le début");
        assert!(guard.allows(&Reply::Allow, 60.0), "au clavier, la souris ne compte pas");
        guard.pointer(false);
        guard.pointer(true);
        assert!(guard.press(60.0).is_some());
    }

    #[test]
    fn the_next_request_starts_over_and_a_double_click_answers_only_once() {
        let mut guard = guard_ready();
        let press = guard.press(12.0).expect("armée");
        assert!(guard.release(press, &Reply::Allow, 12.0));
        guard.renew(12.0); // la demande suivante prend sa place
        assert_eq!(guard.press(12.2), None, "le second clic du double-clic");
        assert!(!guard.release(press, &Reply::Allow, 14.0), "ni l'appui d'avant");
        assert!(!guard.allows(&Reply::Allow, 14.0), "et le nouveau texte reste à lire");
        assert!(guard.allows(&Reply::Deny, 14.0));
    }

    #[test]
    fn moving_starts_the_delay_over_but_what_was_read_stays_read() {
        let mut guard = guard_ready();
        let press = guard.press(12.0).expect("armée");
        guard.moved(12.0);
        assert!(!guard.release(press, &Reply::Deny, 12.1) && !guard.allows(&Reply::Allow, 12.5));
        assert!(guard.allows(&Reply::Allow, 13.0));
    }

    #[test]
    fn a_long_text_must_be_read_to_the_end_before_allowing() {
        let mut guard = Guard::new(0.0);
        guard.pointer(false);
        assert!(!guard.allows(&Reply::Allow, 100.0));
        let press = guard.press(100.0).expect("on peut refuser sans tout lire");
        assert!(!guard.release(press, &Reply::Allow, 100.0) && guard.release(press, &Reply::Deny, 100.0));
        guard.seen_end();
        assert!(guard.allows(&Reply::Allow, 100.0));
    }

    #[test]
    fn picks_follow_the_kind_of_question() {
        let mut picks = Picks::new(2);
        assert!(!picks.complete());
        picks.toggle(0, 1, false);
        picks.toggle(0, 2, false);
        assert!(!picks.has(0, 1) && picks.has(0, 2) && !picks.complete());
        picks.toggle(1, 2, true);
        picks.toggle(1, 0, true);
        assert!(picks.complete());
        picks.toggle(7, 0, true); // une question qui n'existe pas
        assert_eq!(picks.clone().into_inner(), [vec![2], vec![0, 2]]);
        picks.toggle(0, 2, false);
        assert!(!picks.complete());
        assert!(!Picks::new(0).complete());
    }

    const SCREEN: Rect = Rect::new(Vec2::ZERO, Vec2::new(3000.0, 1900.0));

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(Vec2::new(x, y), Vec2::new(w, h))
    }

    #[test]
    fn it_goes_above_her_head_when_there_is_room() {
        let her = rect(1400.0, 1000.0, 200.0, 600.0);
        let at = place(her, Vec2::new(800.0, 500.0), SCREEN, None, 16.0, 56.0);
        assert_eq!(at, Some(Vec2::new(1100.0, 484.0)));
    }

    #[test]
    fn it_never_lands_under_or_near_the_cursor_and_stays_on_the_screen() {
        // elle, la bulle et le curseur partout où ils peuvent être
        let size = Vec2::new(800.0, 640.0);
        let mut placed = 0;
        for her_x in [0.0, 700.0, 1400.0, 2800.0] {
            for her_y in [0.0, 400.0, 1300.0] {
                let her = rect(her_x, her_y, 200.0, 600.0);
                for x in (0..=3000).step_by(150) {
                    for y in (0..=1900).step_by(95) {
                        let cursor = Vec2::new(x as f32, y as f32);
                        let Some(at) = place(her, size, SCREEN, Some(cursor), 16.0, 56.0) else {
                            panic!("sur un grand écran, il y a toujours une place : {her:?} {cursor:?}");
                        };
                        placed += 1;
                        let bubble = Rect::new(at, size);
                        assert!(!is_near(bubble, cursor, 56.0), "{bubble:?} {cursor:?}");
                        assert!(at.x >= 0.0 && at.y >= 0.0);
                        assert!(bubble.max().x <= 3000.0 && bubble.max().y <= 1900.0);
                    }
                }
            }
        }
        assert!(placed > 4000);
    }

    #[test]
    fn without_room_it_waits_rather_than_covering_the_cursor() {
        let small = rect(0.0, 0.0, 900.0, 700.0);
        let her = rect(300.0, 100.0, 200.0, 600.0);
        assert_eq!(
            place(her, Vec2::new(800.0, 640.0), small, Some(Vec2::new(450.0, 350.0)), 16.0, 56.0),
            None
        );
        // la souris partie, la première ira ; une trop grande n'ira jamais
        assert!(fits(Vec2::new(800.0, 640.0), small));
        assert!(!fits(Vec2::new(1000.0, 640.0), small) && !fits(Vec2::new(800.0, 701.0), small));
        assert_eq!(
            place(her, Vec2::new(1000.0, 640.0), small, None, 16.0, 56.0),
            None,
            "plus grande que l'écran"
        );
    }

    #[test]
    fn its_debug_never_shows_what_claude_asked() {
        let bubble = Bubble {
            id: 1,
            heading: "Claude veut lancer une commande".to_owned(),
            project: Text::of("projet-secret"),
            path: Text::of("~/projet-secret"),
            origin: Some(Text::of("outil\u{202E}")),
            others: 2,
            content: Content::Permission {
                fields: vec![Field { name: Text::default(), value: Text::of("rm secret\u{200B}") }],
            },
        };
        assert!(!format!("{bubble:?}").contains("secret"));
        assert_eq!(bubble.hidden(), 2);
        assert_eq!(bubble.waiting().as_deref(), Some("encore 2 demandes après"));
        assert!(!bubble.answers_at_once());
    }
}
