//! La bulle où l'on répond à Claude Code : ce qu'elle montre, où elle se pose, et quand un clic
//! compte.
//!
//! Un clic ici peut lancer une commande. Ce module, pur, porte les règles qui le protègent :
//! - le texte est montré entier et sans rien de caché ([`Text`]) ;
//! - la bulle ne se pose jamais sous le curseur, ni tout près ([`place`]) ;
//! - ses boutons ne répondent qu'après [`ARM_AFTER`] **passé sous les yeux de l'utilisateur** :
//!   recompté à chaque fois que ce qu'elle montre ou l'endroit où elle est change, et tant qu'elle
//!   n'est pas visible (écran verrouillé, éteint). La souris doit avoir été vue ailleurs que sur eux.
//!   Et un appui est jugé à l'heure où il a été **fait**, pas à celle où il est traité
//!   ([`Guard`]) : un clic déjà en route, ou un double-clic, n'autorise rien ;
//! - on n'autorise qu'après avoir fait défiler le texte jusqu'au bout.
//!
//! La fenêtre est dans `capri-platform` ; ce qu'elle montre vient de `capri-claude`, qui lit la
//! demande. Ni l'une ni l'autre n'est connue d'ici.

use crate::geom::{Rect, Vec2};

mod unmask;
pub use unmask::{Kind, Piece, SPACE, Text, number};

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
    /// Le titre court que Claude lui donne ; vide s'il n'y en a pas.
    pub header: Text,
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

/// Une autorisation de plus de lignes que cela reste dans Claude : elle figerait Capri le temps d'être
/// composée, et personne ne la lirait dans une bulle.
pub const MOST_LINES: usize = 2000;
/// De même pour une question ou un choix, et pour toutes les questions ensemble.
pub const MOST_QUESTION_LINES: usize = 60;
pub const MOST_QUESTIONS_LINES: usize = 400;
/// Combien de caractères tiennent dans une ligne de la bulle, au moins.
const PER_LINE: usize = 40;

impl Bubble {
    /// Peut-elle être montrée entière, et lue ? Sinon la demande est laissée à Claude, jamais coupée.
    pub fn is_showable(&self) -> bool {
        let lines = |text: &Text| text.lines(PER_LINE);
        match &self.content {
            Content::Permission { fields } => {
                fields.iter().map(|field| lines(&field.name) + lines(&field.value) + 1).sum::<usize>()
                    <= MOST_LINES
            }
            Content::Questions(questions) => {
                let texts = questions.iter().flat_map(|question| {
                    let choices = question.choices.iter().flat_map(|choice| [&choice.label, &choice.detail]);
                    [&question.header, &question.text].into_iter().chain(choices)
                });
                let lines: Vec<usize> = texts.map(lines).collect();
                lines.iter().all(|&lines| lines <= MOST_QUESTION_LINES)
                    && lines.iter().sum::<usize>() <= MOST_QUESTIONS_LINES
            }
        }
    }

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
                    question.header.hidden()
                        + question.text.hidden()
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
/// Entre deux pas, au plus. Au-delà, la boucle s'est figée ou la machine a dormi : rien ne dit ce que
/// l'utilisateur a vu entre-temps, et tout recommence.
pub const GAP: f64 = 0.5;

/// Ce qui décide si un appui compte. L'horloge est passée en paramètre, en secondes : la même que
/// celle des événements de la souris et du clavier.
///
/// Rien n'est acquis sans avoir été constaté à un pas ([`Guard::tick`]) : le délai, la lecture et la
/// position de la souris ne comptent que pendant que la bulle est visible, à la même place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guard {
    since: f64,
    /// Le dernier pas.
    last: f64,
    /// Le pas où le délai a été constaté passé.
    armed: Option<f64>,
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

/// Ce que la fenêtre constate à un pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sight {
    /// L'utilisateur peut la voir : à l'écran, écran allumé et déverrouillé, là où elle a été posée.
    pub visible: bool,
    /// La souris est sur un de ses boutons.
    pub on_buttons: bool,
    /// La fin du texte est à l'écran.
    pub at_end: bool,
}

impl Guard {
    /// La bulle vient d'apparaître, à l'instant `now`.
    pub fn new(now: f64) -> Self {
        Self { since: now, last: now, armed: None, away: false, read: false, round: 0 }
    }

    /// Tout recommence : une autre demande, une autre place, ou la bulle qui redevient visible.
    pub fn restart(&mut self, now: f64) {
        *self = Self { round: self.round + 1, ..Self::new(now) };
    }

    /// Un pas. Rend `true` s'il a tout fait recommencer : elle n'est pas visible, ou l'on ne sait pas ce
    /// qui s'est passé depuis le dernier.
    pub fn tick(&mut self, now: f64, sight: Sight) -> bool {
        let lost = !sight.visible || !self.is_recent(now);
        if lost {
            self.restart(now);
        }
        self.last = now;
        // ce pas-ci ne dit rien de ce qui a été vu : le texte n'est pas encore revenu en haut
        if !lost {
            self.away |= !sight.on_buttons;
            self.read |= sight.at_end;
            if self.armed.is_none() && now - self.since >= ARM_AFTER {
                self.armed = Some(now);
            }
        }
        lost
    }

    /// Le dernier pas est-il assez proche pour dire encore ce que l'utilisateur a devant lui ? À demander
    /// au moment d'un geste : il peut être traité avant que la boucle n'ait repris.
    pub fn is_recent(&self, now: f64) -> bool {
        (0.0..=GAP).contains(&(now - self.last))
    }

    pub fn has_read(&self) -> bool {
        self.read
    }

    /// Un geste fait à l'instant `at` vient-il après que le délai a été constaté ?
    fn is_armed(&self, at: f64) -> bool {
        self.armed.is_some_and(|armed| at >= armed)
    }

    /// Cette réponse serait-elle acceptée, donnée à l'instant `at` au clavier ou par VoiceOver (un geste
    /// qui ne dépend pas d'où est la souris) ?
    pub fn allows(&self, reply: &Reply, at: f64) -> bool {
        self.is_armed(at) && (self.read || *reply != Reply::Allow)
    }

    /// La souris s'est enfoncée sur un bouton à l'instant `at` (celui de l'événement, pas celui où il
    /// est traité) : cet appui pourra-t-il compter ?
    pub fn press(&self, at: f64) -> Option<Press> {
        (self.is_armed(at) && self.away).then_some(Press(self.round))
    }

    /// La souris se relâche sur ce bouton : la réponse est-elle acceptée ? Rien ne doit avoir changé
    /// depuis que l'appui a commencé.
    pub fn release(&self, press: Press, reply: &Reply, at: f64) -> bool {
        press.0 == self.round && self.allows(reply, at)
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

    const SEEN: Sight = Sight { visible: true, on_buttons: false, at_end: true };

    /// Des pas à 60 Hz, de `from` à `to`.
    fn run(guard: &mut Guard, from: f64, to: f64, sight: Sight) {
        let mut now = from;
        while now < to {
            guard.tick(now, sight);
            now += 1.0 / 60.0;
        }
        guard.tick(to, sight);
    }

    fn ready() -> Guard {
        let mut guard = Guard::new(10.0);
        run(&mut guard, 10.0, 11.1, SEEN);
        guard
    }

    #[test]
    fn nothing_answers_before_the_delay() {
        let mut guard = Guard::new(10.0);
        run(&mut guard, 10.0, 10.9, SEEN);
        let all = [Reply::Allow, Reply::Deny, Reply::Answer(vec![vec![0]]), Reply::Session, Reply::Later];
        for reply in &all {
            assert!(!guard.allows(reply, 10.9) && !guard.allows(reply, 99.0), "jamais constaté");
        }
        assert_eq!(guard.press(10.9), None);
        run(&mut guard, 10.9, 11.1, SEEN);
        for reply in &all {
            assert!(guard.allows(reply, 11.1));
        }
    }

    #[test]
    fn a_click_is_judged_when_it_was_made_not_when_it_is_handled() {
        // la bulle s'ouvre, on clique 0,2 s après, et Capri se fige : le clic n'est traité qu'ensuite
        for stall in [0.0, 0.5, 1.3, 5.0] {
            let mut guard = Guard::new(10.0);
            guard.tick(10.0, SEEN);
            assert_eq!(guard.press(10.2), None, "figée {stall} s, avant le pas suivant");
            guard.tick(10.0 + stall, SEEN);
            assert_eq!(guard.press(10.2), None, "et après");
        }
        // armée depuis, un clic fait avant de l'être arrive enfin : il ne compte pas non plus
        assert_eq!(ready().press(10.2), None);
        assert!(!ready().allows(&Reply::Allow, 10.2), "au clavier de même");
        assert!(ready().press(11.1).is_some());
    }

    #[test]
    fn time_spent_unseen_never_counts() {
        let dark = Sight { visible: false, ..SEEN };
        // ouverte derrière un écran verrouillé, puis une heure passe
        let mut guard = Guard::new(0.0);
        run(&mut guard, 0.0, 60.0, dark);
        assert!(guard.press(60.0).is_none() && !guard.allows(&Reply::Deny, 60.0));
        assert!(!guard.has_read(), "ni lue");
        // elle redevient visible : tout part de là, la souris comprise
        let on_button = Sight { on_buttons: true, ..SEEN };
        run(&mut guard, 60.0, 60.9, on_button);
        assert_eq!(guard.press(60.9), None);
        run(&mut guard, 60.9, 62.0, on_button);
        assert_eq!(guard.press(62.0), None, "la souris n'a pas été vue ailleurs");
        run(&mut guard, 62.0, 62.1, SEEN);
        assert!(guard.press(62.1).is_some());
        // et armée, un instant caché suffit à tout reprendre
        let press = guard.press(62.1).unwrap();
        assert!(guard.tick(62.12, dark));
        guard.tick(62.14, SEEN);
        assert!(guard.press(62.2).is_none() && !guard.release(press, &Reply::Deny, 62.2));
    }

    #[test]
    fn a_gesture_handled_before_the_loop_resumes_is_not_trusted() {
        let guard = ready();
        assert!(guard.is_recent(11.1) && guard.is_recent(11.1 + GAP));
        assert!(!guard.is_recent(11.2 + GAP), "figée depuis");
        assert!(!guard.is_recent(11.0), "ni une horloge qui recule");
    }

    #[test]
    fn a_frozen_loop_or_a_sleeping_machine_starts_over() {
        let mut guard = ready();
        assert!(!guard.tick(11.1 + GAP, SEEN));
        let mut guard = ready();
        assert!(guard.tick(11.2 + GAP, SEEN), "on ne sait pas ce qu'il a vu");
        assert_eq!(guard.press(12.0), None);
        assert!(ready().tick(5.0, SEEN), "une horloge qui recule non plus");
    }

    #[test]
    fn the_mouse_must_have_been_elsewhere_first() {
        let on_button = Sight { on_buttons: true, ..SEEN };
        let mut guard = Guard::new(0.0);
        run(&mut guard, 0.0, 60.0, on_button);
        assert_eq!(guard.press(60.0), None, "elle est restée sur le bouton depuis le début");
        assert!(guard.allows(&Reply::Allow, 60.0), "au clavier, la souris ne compte pas");
        run(&mut guard, 60.0, 60.1, SEEN);
        run(&mut guard, 60.1, 60.2, on_button);
        assert!(guard.press(60.2).is_some());
    }

    #[test]
    fn the_next_request_starts_over_and_a_double_click_answers_only_once() {
        let mut guard = ready();
        let press = guard.press(11.1).expect("armée");
        assert!(guard.release(press, &Reply::Allow, 11.15));
        guard.restart(11.15); // la demande suivante prend sa place
        let unread = Sight { at_end: false, ..SEEN };
        run(&mut guard, 11.15, 11.3, unread);
        assert_eq!(guard.press(11.3), None, "le second clic du double-clic");
        run(&mut guard, 11.3, 13.0, unread);
        assert!(!guard.release(press, &Reply::Allow, 13.0), "ni l'appui d'avant");
        assert!(!guard.allows(&Reply::Allow, 13.0), "et le nouveau texte reste à lire");
        assert!(guard.allows(&Reply::Deny, 13.0));
    }

    #[test]
    fn a_long_text_must_be_read_to_the_end_before_allowing() {
        let unread = Sight { at_end: false, ..SEEN };
        let mut guard = Guard::new(0.0);
        run(&mut guard, 0.0, 30.0, unread);
        let press = guard.press(30.0).expect("on peut refuser sans tout lire");
        assert!(!guard.release(press, &Reply::Allow, 30.0) && guard.release(press, &Reply::Deny, 30.0));
        run(&mut guard, 30.0, 30.1, SEEN);
        run(&mut guard, 30.1, 30.2, unread);
        assert!(guard.allows(&Reply::Allow, 30.2), "lu une fois, c'est lu");
        guard.restart(30.2);
        run(&mut guard, 30.2, 32.0, unread);
        assert!(!guard.allows(&Reply::Allow, 32.0), "déplacée, il faut le relire");
    }

    fn asked(content: Content) -> Bubble {
        let text = Text::default;
        let heading = String::new();
        Bubble { id: 1, heading, project: text(), path: text(), origin: None, others: 0, content }
    }

    #[test]
    fn what_is_too_long_to_be_shown_whole_is_not_shown() {
        let write = |content: &str| {
            let field = Field { name: Text::label("content"), value: Text::code(content) };
            asked(Content::Permission { fields: vec![field] }).is_showable()
        };
        assert!(write("ls") && write(&"let x = 1;\n".repeat(1500)));
        assert!(!write(&"a\n".repeat(80_000)), "la demande qui figeait Capri quatre secondes");
        assert!(!write(&"x".repeat(180_000)), "d'une seule ligne, elle en prend autant");
        assert!(!write(&"\t".repeat(60_000)) && !write(&"\u{200B}".repeat(20_000)), "marques comprises");

        let question = |text: &str, label: &str, choices: usize| {
            let choice = Choice { label: Text::of(label), detail: Text::default() };
            let (header, text) = (Text::of("Titre"), Text::of(text));
            let question = Question { header, text, multiple: false, choices: vec![choice; choices] };
            asked(Content::Questions(vec![question])).is_showable()
        };
        assert!(question("Quel format ?", "PDF", 4));
        assert!(!question(&"mot ".repeat(9000), "Oui", 2), "la question qui perdait sa fin");
        assert!(!question("Q ?", &format!("Oui{}non", " ".repeat(4000)), 2));
        assert!(!question("Q ?", "A", 1000), "mille boutons");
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
