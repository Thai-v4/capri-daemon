//! La caresser (le lot 15) : passer la souris en va-et-vient sur ses cheveux, sans cliquer. L'idée
//! vient de mochiiwuff/capri-desktop (une idée seulement : rien de son code). Ce module
//! **reconnaît le geste** ([`Strokes`]) et fait le pas de la boucle de l'app ([`Touch`]) ; où sont ses
//! cheveux, `look` le dit ([`Spot`], `Look::hair_spot`), et ce qu'elle en fait aussi (`Look::caress` :
//! debout elle sourit, assise ou allongée elle ferme les yeux un moment ; une seule fois par
//! `look::CARESS_EVERY`).
//!
//! **Un va-et-vient, pas un passage** : au moins [`SWEEPS`] passages horizontaux de suite, chacun
//! dans le sens contraire du précédent. Un passage s'arrête quand le curseur revient d'au moins
//! [`TURN`] de sa hauteur debout depuis le plus loin qu'il est allé : un demi-tour plus court n'en est
//! pas un, et le passage continue. Un passage ne compte que s'il a parcouru **ses cheveux** sur au
//! moins [`TRAVEL`] de sa hauteur (de son premier à son dernier point sur eux) : ce qu'il fait autour
//! d'eux ne compte pas. Les passages comptés, du premier au dernier, en [`WITHIN`] au plus (comptés à
//! l'instant où chacun a fait sa longueur sur ses cheveux : un curseur posé avant ne retarde rien).
//! Seul compte le mouvement horizontal, dans son dessin redressé (penchée par son élan, elle ne l'est
//! que de quelques degrés).
//!
//! **Où va le curseur pendant ce temps** ([`Spot`]) : sur ses cheveux, ou **autour d'eux** (à côté
//! d'eux à leur hauteur, et au-dessus d'eux, dans une marge de [`MARGIN`] de sa hauteur), le geste
//! continue, et le demi-tour peut s'y faire ; **sous la ligne de ses yeux** (son visage, son corps),
//! [`OFF_HAIR`] au plus, puis tout recommence ; **au-delà de la marge** (un curseur qui file loin : lire
//! une ligne de texte, secouer la souris pour la retrouver), tout recommence tout de suite. Un curseur
//! qui la traverse (un passage, puis au-delà), qui s'arrête sur ses cheveux (aucun), qui tremble de
//! quelques pixels (moins de [`TURN`]), qui la contourne (rien sur ses cheveux) ne fait rien.
//!
//! **Sans bouton** : un bouton de la souris enfoncé annule tout, tant qu'il l'est. Celui d'un appui sur
//! elle ou d'une prise, l'app le sait de ses propres événements ([`Touch::press`]) ; celui d'un glissé
//! commencé dans une autre app, seul le système le sait : [`Touch::step`] ne le lui demande que pendant
//! un va-et-vient (un passage déjà compté, le curseur autour de ses cheveux), jamais quand le curseur
//! est loin d'elle, jamais au repos. Reconnu, tout recommence à zéro : une nouvelle caresse demande de
//! nouveaux passages.
//!
//! **Rien d'autre de nouveau lu du système** : la place du curseur que la boucle de l'app lit déjà au
//! début de chacun de ses pas (montrée : au repos, jamais plus de `pace::REST` entre deux pas, soit 60
//! par seconde ; pressée, à chaque rafraîchissement de l'écran), et une horloge passée en paramètre ;
//! aucun réveil de plus. Ses durées et ses distances sont des constantes nommées, pas des réglages. Le
//! journal n'en dit que sa réaction ([`journal`]), jamais une place du curseur.

use std::collections::VecDeque;

use crate::body::Capri;
use crate::geom::Vec2;
use crate::look::{Gesture, Look};

/// Combien de passages de suite, chacun dans l'autre sens : quatre, deux allers et retours. Un
/// passage, c'est traverser ; deux, un aller et retour hésitant ; quatre, une caresse voulue.
pub const SWEEPS: usize = 4;
/// Un demi-tour : le curseur revient d'au moins tant de sa hauteur debout depuis le plus loin qu'il
/// est allé (18 points à sa taille d'origine, 7 à la plus petite, 25 à la plus grande) : bien plus
/// qu'un tremblement de la main.
pub const TURN: f32 = 0.06;
/// Chaque passage parcourt ses cheveux sur au moins tant de sa hauteur debout (15 points à sa taille
/// d'origine) : un peu moins qu'un demi-tour, et moins que la moitié de la largeur de ses cheveux
/// (debout, la plus étroite : 0,30 de sa hauteur), pour qu'un geste au milieu de ses cheveux, même
/// petit, compte toujours.
pub const TRAVEL: f32 = 0.05;
/// Autour de ses cheveux, à côté d'eux et au-dessus, le geste continue dans tant de sa hauteur debout
/// (75 points à sa taille d'origine) : plus que ce que dépasse un geste deux fois plus large que ses
/// cheveux (au plus 0,19 de sa hauteur, assise), bien moins qu'une main qui secoue la souris pour la
/// retrouver (±250 points) ou qu'une ligne de texte qu'on suit d'un bord de l'écran à l'autre.
pub const MARGIN: f32 = 0.25;
/// Ses passages comptés, du premier au dernier, en tant de secondes au plus : une caresse lente (un
/// passage par seconde) y tient avec de la marge ; un curseur qui erre sur elle en lisant, non.
pub const WITHIN: f64 = 4.5;
/// Sous la ligne de ses yeux (son visage, son corps), le curseur peut passer tant de secondes au plus
/// sans que tout recommence.
pub const OFF_HAIR: f64 = 0.2;

/// Où est le curseur, pour une caresse (`Look::hair_spot`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Au-delà de la marge autour de ses cheveux, ou elle n'en a pas là (pas là, son dessin d'avant,
    /// ses planches de vie) : tout recommence.
    Away,
    /// Sous la ligne de ses yeux, à côté d'elle ou sur elle : [`OFF_HAIR`] au plus.
    Below,
    /// Sur ses cheveux ou autour d'eux, dans la marge : `x`, la place horizontale du curseur lui-même,
    /// à l'écran (jamais sa place dans son dessin redressé : son balancement n'est pas un mouvement de
    /// la main) ; `band`, de gauche à droite, ses cheveux à cette hauteur-là (la boîte de ses cheveux),
    /// dans le même repère, ou `None` au-dessus d'eux. La part de chaque trajet d'un pas au suivant
    /// faite à la hauteur de ses cheveux et au-dessus d'eux compte comme parcourue sur eux.
    Near { x: f32, band: Option<(f32, f32)> },
}

/// L'étendue (de gauche à droite) de ce qu'un passage a parcouru sur ses cheveux.
type Extent = Option<(f32, f32)>;

fn widen(extent: Extent, part: Extent) -> Extent {
    match (extent, part) {
        (Some((a, b)), Some((c, d))) => Some((a.min(c), b.max(d))),
        (None, part) => part,
        (extent, None) => extent,
    }
}

fn span(extent: Extent) -> f32 {
    extent.map_or(0.0, |(a, b)| b - a)
}

/// Un passage : dans quel sens, le plus loin qu'il est allé, son étendue sur ses cheveux, celle depuis
/// son point le plus loin (le début du passage suivant s'il tourne), et s'il est déjà compté.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    rightward: bool,
    far: f32,
    on: Extent,
    tail: Extent,
    counted: bool,
}

/// Où en est le geste.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// Le curseur n'est pas (encore) autour de ses cheveux.
    Idle,
    /// Autour de ses cheveux, pas encore de passage : le point le plus à gauche et le plus à droite où
    /// il est allé, et son étendue sur ses cheveux depuis chacun.
    Looking { low: f32, high: f32, from_low: Extent, from_high: Extent },
    /// Un passage en cours.
    Going(Run),
}

/// La reconnaissance d'une caresse, pas à pas (voir le module).
#[derive(Clone, Debug)]
pub struct Strokes {
    leg: Leg,
    /// Quand chacun des derniers passages a été compté, du plus ancien au plus récent ([`SWEEPS`] au
    /// plus).
    counted: VecDeque<f64>,
    /// La dernière fois que le curseur était sur ses cheveux ou autour d'eux, et où (sa place, et ses
    /// cheveux à cette hauteur).
    last_near: Option<f64>,
    previous: Option<(f32, Option<(f32, f32)>)>,
    /// L'instant du pas précédent (un temps qui recule fait tout recommencer).
    last: Option<f64>,
}

impl Default for Strokes {
    fn default() -> Self {
        Self::new()
    }
}

impl Strokes {
    pub fn new() -> Self {
        Self {
            leg: Leg::Idle,
            counted: VecDeque::with_capacity(SWEEPS + 1),
            last_near: None,
            previous: None,
            last: None,
        }
    }

    /// Tout recommence.
    pub fn cancel(&mut self) {
        self.leg = Leg::Idle;
        self.counted.clear();
        self.last_near = None;
        self.previous = None;
    }

    /// Combien de passages comptés de suite, en ce moment.
    pub fn sweeps(&self) -> usize {
        self.counted.len()
    }

    /// Un pas, à l'instant `now` (en secondes) : où est le curseur (`spot`), un bouton de la souris
    /// enfoncé (`pressed`), sa hauteur debout à l'écran (`height`, en pixels). Rend `true` au pas où une
    /// caresse est reconnue (une fois : tout recommence ensuite).
    pub fn step(&mut self, now: f64, spot: Spot, pressed: bool, height: f32) -> bool {
        // un instant qui n'est pas un nombre ne fait rien
        if now.is_nan() {
            return false;
        }
        if self.last.is_some_and(|last| now < last) {
            self.cancel();
        }
        self.last = Some(now);
        let (turn, travel) = (TURN * height, TRAVEL * height);
        // un bouton enfoncé, ou une hauteur qui n'en est pas une : rien ne compte
        if pressed || !turn.is_finite() || turn <= 0.0 {
            self.cancel();
            return false;
        }
        // sous ses yeux trop longtemps (ou plus de pas depuis un moment : cachée, l'intro)
        if self.last_near.is_some_and(|near| now - near > OFF_HAIR) {
            self.cancel();
        }
        let (x, band) = match spot {
            Spot::Near { x, band } if x.is_finite() => (x, band),
            Spot::Below => return false,
            Spot::Away | Spot::Near { .. } => {
                self.cancel();
                return false;
            }
        };
        self.last_near = Some(now);
        // le trajet depuis le pas précédent, à la hauteur de ses cheveux aux deux bouts : ce qu'il en
        // fait au-dessus d'eux
        let here = match (self.previous.replace((x, band)), band) {
            (Some((before, Some(_))), Some((left, right))) => {
                let (a, b) = (before.min(x).max(left), before.max(x).min(right));
                (a <= b).then_some((a, b))
            }
            _ => None,
        };
        self.leg = match self.leg {
            Leg::Idle => {
                Leg::Looking { low: x, high: x, from_low: widen(None, here), from_high: widen(None, here) }
            }
            Leg::Looking { low, high, from_low, from_high } => {
                let (low, from_low) =
                    if x <= low { (x, widen(None, here)) } else { (low, widen(from_low, here)) };
                let (high, from_high) =
                    if x >= high { (x, widen(None, here)) } else { (high, widen(from_high, here)) };
                if x - low >= turn {
                    Leg::Going(Run {
                        rightward: true,
                        far: x,
                        on: from_low,
                        tail: widen(None, here),
                        counted: false,
                    })
                } else if high - x >= turn {
                    Leg::Going(Run {
                        rightward: false,
                        far: x,
                        on: from_high,
                        tail: widen(None, here),
                        counted: false,
                    })
                } else {
                    Leg::Looking { low, high, from_low, from_high }
                }
            }
            Leg::Going(run) => {
                let further = if run.rightward { x >= run.far } else { x <= run.far };
                if further {
                    Leg::Going(Run { far: x, on: widen(run.on, here), tail: widen(None, here), ..run })
                } else if (run.far - x).abs() >= turn {
                    // il a tourné : un nouveau passage, commencé là où il a tourné
                    let on = widen(run.tail, here);
                    Leg::Going(Run {
                        rightward: !run.rightward,
                        far: x,
                        on,
                        tail: widen(None, here),
                        counted: false,
                    })
                } else {
                    Leg::Going(Run { on: widen(run.on, here), tail: widen(run.tail, here), ..run })
                }
            }
        };
        // un passage qui a fait sa longueur sur ses cheveux compte, une fois
        if let Leg::Going(run) = &mut self.leg
            && !run.counted
            && span(run.on) >= travel
        {
            run.counted = true;
            self.counted.push_back(now);
            while self.counted.len() > SWEEPS {
                self.counted.pop_front();
            }
        }
        let done =
            self.counted.len() >= SWEEPS && self.counted.front().is_some_and(|&first| now - first <= WITHIN);
        if done {
            self.cancel();
        }
        done
    }

    /// Un va-et-vient est-il en cours (au moins un passage compté) ?
    pub fn stroking(&self) -> bool {
        !self.counted.is_empty()
    }
}

/// Ce qu'un pas de la caresse a donné ([`Touch::step`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Felt {
    /// Pas de caresse (pas encore, ou pas du tout).
    Nothing,
    /// Une caresse reconnue, sans réaction (elle n'est pas libre, elle dort, ou elle a déjà réagi il y
    /// a moins de `look::CARESS_EVERY`) : elle compte quand même pour sa vie, comme un clic.
    Unanswered,
    /// Elle y répond : ce geste (debout tout de suite ; assise ou allongée, ses yeux se ferment au
    /// prochain passage de sa boucle par son clignement, sauf si quelque chose l'en empêche d'ici là).
    Answered(Gesture),
}

/// Ce qu'un pas de la caresse rend à la boucle : ce qu'il a donné, et la ligne à écrire au journal,
/// s'il y en a une (quand elle commence vraiment à y répondre).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touched {
    pub felt: Felt,
    pub journal: Option<&'static str>,
}

/// La caresse dans la boucle de l'app : sa reconnaissance, les appuis et relâchements de l'app, et le
/// pas qu'elle fait après celui de son dessin. L'app et l'essai de gestes au hasard passent par ce même
/// code.
#[derive(Clone, Debug, Default)]
pub struct Touch {
    strokes: Strokes,
}

impl Touch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Un appui ou un relâchement de l'app (sur elle, ou une prise) : la caresse en cours ne compte
    /// plus.
    pub fn press(&mut self) {
        self.strokes.cancel();
    }

    /// Un va-et-vient est-il en cours ?
    pub fn stroking(&self) -> bool {
        self.strokes.stroking()
    }

    /// Un pas, après celui de son dessin, à l'instant `now` et à l'image `frame` : le curseur de ce pas
    /// (`cursor`, celui que la boucle a déjà lu : aucune lecture de plus) ; un bouton enfoncé d'après les
    /// événements de l'app (`own` : un appui sur elle, une prise) ; et `buttons`, l'état des boutons du
    /// système, appelé seulement pendant un va-et-vient, le curseur autour de ses cheveux (un glissé
    /// commencé dans une autre app). Une caresse reconnue : `Look::caress`.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        cursor: Option<Vec2>,
        own: bool,
        buttons: impl FnOnce() -> bool,
        now: f64,
        frame: u64,
    ) -> Touched {
        let spot = cursor.map_or(Spot::Away, |cursor| look.hair_spot(capri, cursor));
        let elsewhere = !own && self.strokes.stroking() && matches!(spot, Spot::Near { .. }) && buttons();
        let felt = if self.strokes.step(now, spot, own || elsewhere, look.stature().height) {
            match look.caress(capri, frame) {
                Some(gesture) => Felt::Answered(gesture),
                None => Felt::Unanswered,
            }
        } else {
            Felt::Nothing
        };
        Touched { felt, journal: look.take_reacted().and_then(journal) }
    }
}

/// La ligne du journal quand elle réagit à une caresse (`gesture`, ce qu'elle commence à jouer) :
/// « caressée : elle sourit », « caressée : elle ferme les yeux ». Rien d'autre : ni où, ni le
/// curseur. `None` pour un geste qu'une caresse ne joue pas.
pub fn journal(gesture: Gesture) -> Option<&'static str> {
    match gesture {
        Gesture::Grin => Some("caressée : elle sourit"),
        Gesture::PerchEyesShut | Gesture::LieEyesShut => Some("caressée : elle ferme les yeux"),
        Gesture::Rise | Gesture::PerchGlitch | Gesture::LieGlitch | Gesture::Jolt => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sa hauteur debout à sa taille d'origine, sur un écran Retina.
    const HEIGHT: f32 = 600.0;

    /// Sur ses cheveux, larges de tout l'écran.
    fn on(x: f32) -> Spot {
        Spot::Near { x, band: Some((0.0, 10_000.0)) }
    }

    /// Le curseur, échantillonné `hz` fois par seconde à partir de `from`, qui va et vient autour de
    /// `x0` (de `amplitude` de chaque côté), en commençant à gauche : `passages` passages de `each`
    /// secondes ; `spot` dit où il est pour chaque place. Rend l'instant où une caresse a été reconnue,
    /// et s'arrête là.
    #[allow(clippy::too_many_arguments)]
    fn stroke_with(
        strokes: &mut Strokes,
        from: f64,
        hz: f64,
        x0: f32,
        amplitude: f32,
        passages: u32,
        each: f64,
        spot: impl Fn(f32) -> Spot,
    ) -> Option<f64> {
        let samples = (f64::from(passages) * each * hz).round() as u32;
        for i in 0..=samples {
            let t = f64::from(i) / hz;
            let phase = t / each;
            let k = phase.floor();
            let f = (phase - k) as f32;
            let s = if (k as i64) % 2 == 0 { -1.0 + 2.0 * f } else { 1.0 - 2.0 * f };
            if strokes.step(from + t, spot(x0 + amplitude * s), false, HEIGHT) {
                return Some(from + t);
            }
        }
        None
    }

    /// De même, tout du long sur ses cheveux.
    fn stroke(
        strokes: &mut Strokes,
        from: f64,
        hz: f64,
        x0: f32,
        amplitude: f32,
        passages: u32,
        each: f64,
    ) -> Option<f64> {
        stroke_with(strokes, from, hz, x0, amplitude, passages, each, on)
    }

    #[test]
    fn two_back_and_forths_on_her_hair_are_a_caress_once() {
        let mut strokes = Strokes::new();
        // 60 pixels de chaque côté, un passage par demi-seconde : reconnue au quatrième
        let found = stroke(&mut strokes, 10.0, 60.0, 500.0, 60.0, 4, 0.5);
        assert!(found.is_some_and(|at| (11.5..=12.0).contains(&at)), "{found:?}");
        // reconnue, tout recommence : un passage de plus ne suffit pas
        assert_eq!(strokes.sweeps(), 0);
        assert_eq!(stroke(&mut strokes, 12.02, 60.0, 500.0, 60.0, 1, 0.5), None);
    }

    #[test]
    fn fewer_passages_a_tremble_a_still_or_a_vertical_cursor_are_nothing() {
        for passages in [1, 2, 3] {
            let mut strokes = Strokes::new();
            assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, passages, 0.4), None, "{passages}");
        }
        // un tremblement de quelques pixels, aussi longtemps qu'on veut
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 4.0, 40, 0.1), None);
        // juste moins qu'un demi-tour : rien ; juste plus : une caresse
        let turn = TURN * HEIGHT;
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, turn / 2.0 - 0.5, 12, 0.3), None);
        let mut strokes = Strokes::new();
        assert!(stroke(&mut strokes, 0.0, 120.0, 500.0, turn / 2.0 + 2.0, 4, 0.3).is_some());
        // immobile sur ses cheveux ; un va-et-vient vertical (le curseur ne bouge pas de côté)
        let mut strokes = Strokes::new();
        assert!((0..600).all(|i| !strokes.step(f64::from(i) / 60.0, on(500.0), false, HEIGHT)));
        let mut strokes = Strokes::new();
        assert!((0..600).all(|i| !strokes.step(
            f64::from(i) / 60.0,
            on(500.0 + (i % 2) as f32),
            false,
            HEIGHT
        )));
    }

    #[test]
    fn every_passage_must_be_long_enough_the_first_one_too() {
        // un petit mouvement vers la droite (moins qu'un demi-tour), puis trois vrais passages : trois
        let mut strokes = Strokes::new();
        let turn = TURN * HEIGHT;
        let mut t = 0.0;
        for i in 0..=10 {
            assert!(!strokes.step(t, on(500.0 + turn / 3.0 * i as f32 / 10.0), false, HEIGHT));
            t += 1.0 / 60.0;
        }
        assert_eq!(strokes.sweeps(), 0, "trop court pour un passage");
        let back = 500.0 + turn / 3.0;
        for (from, to) in [(back, back - 2.0 * turn), (back - 2.0 * turn, back), (back, back - 2.0 * turn)] {
            for i in 1..=12 {
                let x = from + (to - from) * i as f32 / 12.0;
                assert!(!strokes.step(t, on(x), false, HEIGHT), "{x}");
                t += 1.0 / 60.0;
            }
        }
        assert_eq!(strokes.sweeps(), 3);
        let mut done = false;
        for i in 1..=12 {
            done |= strokes.step(t, on(back - 2.0 * turn + 2.0 * turn * i as f32 / 12.0), false, HEIGHT);
            t += 1.0 / 60.0;
        }
        assert!(done, "le quatrième");
    }

    #[test]
    fn a_real_passage_then_small_back_and_forths_is_still_one_passage() {
        // un vrai passage, puis des allers et retours un peu plus courts qu'un demi-tour mais plus longs
        // qu'un parcours sur ses cheveux : ce n'est toujours qu'un passage
        let (turn, travel) = (TURN * HEIGHT, TRAVEL * HEIGHT);
        let small = (turn + travel) / 2.0;
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 120.0, 500.0, 60.0, 1, 0.4), None);
        assert_eq!(strokes.sweeps(), 1);
        let mut t = 0.41;
        for i in 0..240 {
            let x = 560.0
                - if (i / 12) % 2 == 0 { (i % 12) as f32 } else { 12.0 - (i % 12) as f32 } * small / 12.0;
            assert!(!strokes.step(t, on(x), false, HEIGHT), "{i}");
            t += 1.0 / 120.0;
        }
        assert_eq!(strokes.sweeps(), 1);
    }

    #[test]
    fn around_her_hair_the_stroke_goes_on_and_turns_but_only_her_hair_counts() {
        // ses cheveux de 440 à 560 ; le geste va de 380 à 620 et tourne dans la marge, autour d'eux
        let hair = |x: f32| Spot::Near { x, band: Some((440.0, 560.0)) };
        let mut strokes = Strokes::new();
        assert!(stroke_with(&mut strokes, 0.0, 60.0, 500.0, 120.0, 4, 0.5, hair).is_some());
        // tout autour d'eux, rien sur eux (au-dessus d'elle, en la contournant) : jamais
        let around = |x: f32| Spot::Near { x, band: None };
        let mut strokes = Strokes::new();
        assert_eq!(stroke_with(&mut strokes, 0.0, 60.0, 500.0, 120.0, 12, 0.5, around), None);
        // à peine sur eux à chaque passage (moins que `TRAVEL`) : jamais
        let travel = TRAVEL * HEIGHT;
        let edge = |x: f32| Spot::Near { x, band: Some((620.0 - travel / 2.0, 10_000.0)) };
        let mut strokes = Strokes::new();
        assert_eq!(stroke_with(&mut strokes, 0.0, 60.0, 500.0, 120.0, 12, 0.5, edge), None);
    }

    #[test]
    fn beyond_the_margin_it_starts_over_at_once_below_her_eyes_after_a_moment() {
        // trois passages, puis un seul pas au-delà de la marge : tout recommence
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 3, 0.3), None);
        assert_eq!(strokes.sweeps(), 3);
        assert!(!strokes.step(0.91, Spot::Away, false, HEIGHT));
        assert_eq!(strokes.sweeps(), 0);
        // sous ses yeux un instant : le geste continue ; plus de `OFF_HAIR`, il recommence
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 3, 0.3), None);
        for i in 1..=6 {
            assert!(!strokes.step(0.9 + f64::from(i) / 60.0, Spot::Below, false, HEIGHT));
        }
        assert_eq!(strokes.sweeps(), 3);
        assert!(stroke(&mut strokes, 1.02, 60.0, 500.0, 60.0, 2, 0.3).is_some());
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 3, 0.3), None);
        for i in 1..=18 {
            assert!(!strokes.step(0.9 + f64::from(i) / 60.0, Spot::Below, false, HEIGHT));
        }
        assert!(!strokes.step(1.21, on(440.0), false, HEIGHT));
        assert_eq!(strokes.sweeps(), 0, "sous ses yeux 0,3 s");
    }

    #[test]
    fn a_slow_caress_counts_a_wandering_cursor_does_not() {
        // quatre passages d'une seconde : reconnue
        let mut strokes = Strokes::new();
        assert!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 4, 1.0).is_some());
        // de deux secondes : jamais, même en continuant
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 12, 2.0), None);
    }

    #[test]
    fn a_cursor_resting_on_her_hair_before_delays_nothing() {
        // posé cinq secondes sur ses cheveux, puis quatre passages : reconnue au quatrième
        let mut strokes = Strokes::new();
        for i in 0..300 {
            assert!(!strokes.step(f64::from(i) / 60.0, on(440.0), false, HEIGHT));
        }
        let found = stroke(&mut strokes, 5.0, 60.0, 500.0, 60.0, 4, 1.0);
        assert!(found.is_some_and(|at| at < 9.0), "{found:?}");
    }

    #[test]
    fn a_pressed_button_cancels_it() {
        let mut strokes = Strokes::new();
        for i in 0..240 {
            let x = 500.0 + if (i / 15) % 2 == 0 { 60.0 } else { -60.0 };
            assert!(!strokes.step(f64::from(i) / 60.0, on(x), true, HEIGHT));
        }
        let mut strokes = Strokes::new();
        assert_eq!(stroke(&mut strokes, 0.0, 60.0, 500.0, 60.0, 3, 0.3), None);
        assert!(!strokes.step(0.95, on(500.0), true, HEIGHT));
        assert_eq!(strokes.sweeps(), 0);
        assert_eq!(stroke(&mut strokes, 1.0, 60.0, 500.0, 60.0, 3, 0.3), None);
    }

    #[test]
    fn the_same_caress_is_seen_whatever_the_cadence_of_the_loop() {
        for hz in [24.0, 30.0, 60.0, 120.0] {
            let mut strokes = Strokes::new();
            assert!(stroke(&mut strokes, 3.0, hz, 800.0, 40.0, 4, 0.35).is_some(), "{hz} Hz");
        }
    }

    #[test]
    fn its_lengths_follow_her_size() {
        // 40 pixels d'un bout à l'autre : une caresse à 40 % et à sa taille d'origine, rien à 140 %
        let caress = |height: f32| {
            let mut strokes = Strokes::new();
            (0..240).any(|i| {
                let x = 500.0 + if (i / 15) % 2 == 0 { 20.0 } else { -20.0 };
                strokes.step(f64::from(i) / 60.0, on(x), false, height)
            })
        };
        assert!(caress(240.0) && caress(600.0) && !caress(840.0));
        assert!(!caress(0.0) && !caress(f32::NAN) && !caress(-600.0));
    }

    #[test]
    fn odd_times_and_places_never_count_nor_panic() {
        let mut strokes = Strokes::new();
        assert!(!strokes.step(f64::NAN, on(500.0), false, HEIGHT));
        assert!(!strokes.step(1.0, on(f32::NAN), false, HEIGHT));
        assert!(!strokes.step(1.1, on(f32::INFINITY), false, HEIGHT));
        assert_eq!(stroke(&mut strokes, 2.0, 60.0, 500.0, 60.0, 3, 0.3), None);
        assert!(!strokes.step(1.5, on(500.0), false, HEIGHT));
        assert_eq!(strokes.sweeps(), 0, "le temps a reculé");
    }

    /// Debout, ses planches debout et son sourire (des masques pleins), là, à l'image 100.
    fn standing() -> (Look, Capri) {
        use crate::geom::Rect;
        use crate::look::{Moves, Wardrobe};
        use crate::mask::AlphaMask;
        use crate::sheets::{self, life, stand};
        let full = |w: u32, h: u32| AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: None,
            life: None,
            moves: Moves { grin: Some(full(life::CELL_WIDTH, sheets::CELL_HEIGHT)), ..Moves::default() },
        };
        let look = Look::new(wardrobe, HEIGHT);
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut capri = Capri::new(look.standing_size(), screen, Vec2::new(1000.0, 800.0));
        capri.set_feet(look.standing_feet());
        capri.step(0.0, 100);
        (look, capri)
    }

    /// Des pas de la boucle (`Touch::step`) : le curseur va et vient sur ses cheveux (ou sous eux,
    /// `below`), un passage tous les dix pas d'un soixantième de seconde, de `from` à `from + 80/60`, un
    /// bouton enfoncé par l'app (`own`) ou ailleurs (`elsewhere`). Rend ce que chaque pas a donné (sauf
    /// rien), les lignes du journal, et combien de fois l'état des boutons du système a été demandé.
    fn run(
        touch: &mut Touch,
        look: &mut Look,
        capri: &mut Capri,
        from: f64,
        below: bool,
        own: bool,
        elsewhere: bool,
    ) -> (Vec<Felt>, Vec<&'static str>, usize) {
        let picture = look.picture(capri);
        let hair = picture.rect.min + Vec2::new(picture.rect.size.x * 0.5, picture.rect.size.y * 0.15);
        let at = if below { hair + Vec2::new(0.0, 200.0) } else { hair };
        let (mut felt, mut lines, mut asked) = (Vec::new(), Vec::new(), 0);
        for i in 0..80u32 {
            let now = from + f64::from(i) / 60.0;
            let frame = (now * 24.0) as u64;
            capri.step(0.0, frame);
            look.update(capri, frame, false, false);
            let x = if (i / 10) % 2 == 0 { -40.0 } else { 40.0 };
            let touched = touch.step(
                look,
                capri,
                Some(at + Vec2::new(x, 0.0)),
                own,
                || {
                    asked += 1;
                    elsewhere
                },
                now,
                frame,
            );
            if touched.felt != Felt::Nothing {
                felt.push(touched.felt);
            }
            lines.extend(touched.journal);
        }
        (felt, lines, asked)
    }

    #[test]
    fn a_step_of_the_loop_feels_a_caress_on_her_hair_only_without_any_button() {
        let (mut look, mut capri) = standing();
        let mut touch = Touch::new();
        // sous ses yeux : rien, et l'état des boutons jamais demandé
        let (felt, _, asked) = run(&mut touch, &mut look, &mut capri, 5.0, true, false, false);
        assert!(felt.is_empty() && asked == 0, "{felt:?} {asked}");
        // un bouton enfoncé par l'app : rien, et jamais demandé au système
        let (felt, _, asked) = run(&mut touch, &mut look, &mut capri, 10.0, false, true, false);
        assert!(felt.is_empty() && asked == 0, "{felt:?} {asked}");
        // un glissé commencé dans une autre app : rien ; demandé seulement pendant le va-et-vient
        let (felt, _, asked) = run(&mut touch, &mut look, &mut capri, 15.0, false, false, true);
        assert!(felt.is_empty() && asked > 0, "{felt:?} {asked}");
        // sans bouton : elle sourit, une fois, et le journal le dit, sans un chiffre
        let (felt, lines, _) = run(&mut touch, &mut look, &mut capri, 20.0, false, false, false);
        assert_eq!(felt, [Felt::Answered(Gesture::Grin)]);
        assert_eq!(lines, ["caressée : elle sourit"]);
        assert!(lines.iter().all(|line| !line.chars().any(|c| c.is_ascii_digit())));
        assert!(look.take_attention());
        // moins de vingt secondes plus tard : reconnue, sans réaction ni ligne, mais comptée pour sa vie
        let (felt, lines, _) = run(&mut touch, &mut look, &mut capri, 30.0, false, false, false);
        assert_eq!((felt, lines), (vec![Felt::Unanswered], vec![]));
        assert!(look.take_attention());
        // vingt secondes après : de nouveau
        let (felt, _, _) = run(&mut touch, &mut look, &mut capri, 45.0, false, false, false);
        assert_eq!(felt, [Felt::Answered(Gesture::Grin)]);
    }

    #[test]
    fn a_back_and_forth_above_her_hair_in_the_margin_is_no_caress() {
        // au-dessus de ses cheveux, dans la marge : le geste continue, mais rien n'y est parcouru sur eux
        use crate::sheets::{self, stand};
        let (mut look, mut capri) = standing();
        let picture = look.picture(&capri);
        let k = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
        let top = picture.rect.min.y + stand::HAIR.0.1 as f32 * k;
        let above = Vec2::new(picture.rect.min.x + picture.rect.size.x * 0.5, top - MARGIN * HEIGHT * 0.5);
        assert!(matches!(look.hair_spot(&capri, above), Spot::Near { band: None, .. }));
        let mut touch = Touch::new();
        for i in 0..240u32 {
            let now = 5.0 + f64::from(i) / 60.0;
            let x = if (i / 10) % 2 == 0 { -40.0 } else { 40.0 };
            let touched =
                touch.step(&mut look, &mut capri, Some(above + Vec2::new(x, 0.0)), false, || false, now, 120);
            assert_eq!(touched.felt, Felt::Nothing, "pas {i}");
        }
        // sur ses cheveux, le même geste : une caresse
        let on_hair = above + Vec2::new(0.0, MARGIN * HEIGHT * 0.5 + 20.0);
        assert!(matches!(look.hair_spot(&capri, on_hair), Spot::Near { band: Some(_), .. }));
        let felt = (0..240u32).any(|i| {
            let x = if (i / 10) % 2 == 0 { -40.0 } else { 40.0 };
            let at = on_hair + Vec2::new(x, 0.0);
            touch.step(&mut look, &mut capri, Some(at), false, || false, 10.0 + f64::from(i) / 60.0, 240).felt
                != Felt::Nothing
        });
        assert!(felt);
    }

    #[test]
    fn a_click_or_a_grab_between_two_steps_cancels_it_and_at_rest_nothing_is_asked() {
        let (mut look, mut capri) = standing();
        let picture = look.picture(&capri);
        let hair = picture.rect.min + Vec2::new(picture.rect.size.x * 0.5, picture.rect.size.y * 0.15);
        let mut touch = Touch::new();
        let mut asked = 0;
        // trois passages, un appui de l'app (un clic, une prise) entre deux pas, puis un passage : rien
        for i in 0..40u32 {
            let now = 5.0 + f64::from(i) / 60.0;
            let x = if (i / 10) % 2 == 0 { -40.0 } else { 40.0 };
            let felt = touch.step(
                &mut look,
                &mut capri,
                Some(hair + Vec2::new(x, 0.0)),
                false,
                || {
                    asked += 1;
                    false
                },
                now,
                120,
            );
            assert_eq!(felt.felt, Felt::Nothing);
            if i == 34 {
                assert!(touch.stroking());
                touch.press();
                assert!(!touch.stroking());
            }
        }
        // au repos, loin d'elle, ou sans curseur : rien, et l'état des boutons jamais demandé
        let before = asked;
        for i in 0..600u32 {
            let now = 10.0 + f64::from(i) / 60.0;
            let cursor = if i % 2 == 0 { None } else { Some(Vec2::new(2900.0, 100.0)) };
            let touched = touch.step(
                &mut look,
                &mut capri,
                cursor,
                false,
                || {
                    asked += 1;
                    false
                },
                now,
                240,
            );
            assert_eq!(touched, Touched { felt: Felt::Nothing, journal: None });
        }
        assert_eq!(asked, before);
    }

    #[test]
    fn the_journal_says_only_how_she_reacts() {
        assert_eq!(journal(Gesture::Grin), Some("caressée : elle sourit"));
        assert_eq!(journal(Gesture::PerchEyesShut), Some("caressée : elle ferme les yeux"));
        assert_eq!(journal(Gesture::LieEyesShut), Some("caressée : elle ferme les yeux"));
        for other in [Gesture::Rise, Gesture::PerchGlitch, Gesture::LieGlitch, Gesture::Jolt] {
            assert_eq!(journal(other), None, "{other:?}");
        }
    }
}
