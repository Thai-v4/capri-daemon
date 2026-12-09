//! Elle vient te chercher (le lot 14, décidé par l'utilisateur le 30 novembre 2026) : quand Claude
//! Code attend une réponse de l'utilisateur (une permission, une question : la règle de `capri-claude`,
//! `Message::waits_for_the_user`, telle quelle), elle va se tenir debout à côté du curseur, et y
//! reste tant qu'il attend. Ce module dit **où** ([`beside`]), si elle y est **déjà** ([`near`]), ce
//! que l'app lui en dit à chaque pas ([`Calls`]), ce qu'elle fait d'un appel ([`Answer`]), et ses
//! durées ; [`crate::roam`] l'y emmène par son trajet ordinaire (dans un glitch, `look::Way::Glitch`)
//! et l'y retient, dans l'ordre de sa vie.
//!
//! **Où** : debout, entière, dans la part libre de l'écran (`perch::edge_area` : ni sous la barre des
//! menus, ni dans le Dock ; son flottement compris), **à côté** du curseur, jamais dessous : son image
//! à [`BESIDE`] de lui sur le côté, le milieu de son image à sa hauteur (ramenée dans la part libre).
//! À sa droite d'abord : elle regarde à gauche (`sheets::life::FACING`), donc vers lui ; à sa gauche
//! s'il n'y a pas la place ; nulle part si aucun des deux côtés ne lui laisse la place (elle ne vient
//! pas). Le curseur s'il a bougé pendant son trajet : elle apparaît à côté de là où il est alors.
//! Le curseur sur un autre écran que le sien ([`on_screen`]) : elle ne vient pas ; sur la barre des
//! menus ou le Dock de son écran, si.
//!
//! **Elle le suit** (le lot 16, demandé par l'utilisateur le 9 décembre 2026 : le curseur éloigné
//! pendant que Claude Code attend encore, elle revient près de lui) : tant qu'elle attend
//! avec lui ([`Venue::Staying`]), le curseur resté loin d'elle (au-delà de [`NEAR`] de ce qui se voit
//! d'elle) pendant [`FOLLOW_AFTER`] sans interruption, elle le rejoint, par le même trajet.
//!
//! **Pas de va-et-vient** : déjà près du curseur (à moins de [`NEAR`] de ce qui se voit d'elle, ou
//! dessous), elle ne bouge pas ; elle ne le suit pas pendant que la main va encore vers quelque chose
//! ([`FOLLOW_AFTER`]) ; et **jamais deux arrivées près du curseur à moins de [`FOLLOW_EVERY`]**
//! l'une de l'autre, qu'elle vienne pour un appel ou le suive (les demandes de permission viennent
//! parfois en rafale, et plusieurs sessions peuvent attendre à la fois). C'est la seule règle
//! d'espacement : la minute d'avant (`COME_EVERY`, jusqu'au 9 décembre 2026) la laissait loin du
//! curseur pendant toute une attente commencée moins d'une minute après une venue. Appelée trop tôt
//! après une arrivée, le curseur loin, elle attend avec lui quand même ([`Answer::Again`]) : elle le
//! rejoindra comme quand elle le suit.
//!
//! **Combien de temps** : tant qu'une session attend (le suivi des sessions de `capri-claude`), et
//! jamais plus de [`WAIT_LONGEST`] après qu'elle a répondu au premier appel de cette attente (une
//! interruption par Échap laisse une permission sans réponse que Claude Code ne signale pas) : le
//! suivre, ou un autre appel de la même attente, ne la prolonge pas. Ensuite elle reprend sa vie, après une
//! attente ordinaire (`roam::STANDING` debout). L'attente finie pendant son trajet : elle arrive
//! quand même (un glitch ne se défait pas à moitié), et son attente ordinaire est tirée à son
//! arrivée. Pendant qu'elle attend avec lui (et dès qu'un appel attend d'être servi), elle n'est
//! pas timide.
//!
//! **Quand** : seulement si Claude Code attend encore [`WAITS_AT_LEAST`] après l'appel ; l'attente
//! finie avant, l'appel est oublié et elle ne bouge pas. Le temps d'un geste, d'une marche, d'un
//! trajet ou d'une apparition, l'appel attend qu'elle soit là (l'attente finie entre-temps, il est
//! oublié de même). Appelée pendant son propre trajet, l'appel la suit (l'app le garde) ; cachée,
//! non.
//!
//! **Elle ne vient pas** : cachée (elle reste cachée), tenue ou en vol, pendant qu'on se parle (le
//! micro, sa parole, le champ de saisie), pendant une intro, sa case « Vivre sa vie » décochée ou
//! pendant une répétition ; cachée, ou envoyée ailleurs par « Changer de place », pendant l'attente,
//! elle ne revient pas et ne le suit pas tant qu'elle dure, et au plus [`WAIT_LONGEST`] après.
//! Elle fait alors ce qu'elle faisait avant ce lot : endormie, elle se réveille (`Look::stir`, que
//! l'app appelle à chaque appel, sans délai). Elle ne le suit pas non plus le curseur sur un autre
//! écran, ni allongée ou endormie (rien ne la réveille pour cela).
//!
//! **Prise ou lancée pendant qu'elle attend avec lui** (décidé par l'utilisateur le 9 décembre 2026,
//! vu en mouvement : il préfère qu'elle recommence à le suivre) : elle n'est pas écartée, elle attend
//! toujours avec lui ([`Venue::Staying`], jusqu'au même instant : rien ne prolonge [`WAIT_LONGEST`]).
//! Tenue ou en vol, elle ne le suit pas. Posée (ou retombée après un lancer), c'est une arrivée près
//! du curseur : elle reste là au moins [`FOLLOW_EVERY`], et le compte du curseur loin d'elle
//! ([`FOLLOW_AFTER`]) part de là ; puis elle le rejoint comme d'habitude, assise sur un bord comprise
//! (allongée ou endormie, non). Ce délai est **notre interprétation** de « qu'elle recommence à me
//! suivre » : l'utilisateur n'en a pas donné ; il l'a vu en mouvement le soir même, et il lui
//! convient. Un appel juste après qu'on l'a posée suit les règles
//! d'une arrivée ([`Answer::Near`], [`Answer::Again`]).
//!
//! Rien de l'événement n'est lu ici : ni la question posée, ni l'outil, ni un message ; seulement
//! qu'un appel est arrivé, et si une session attend encore. Le suivre ne demande rien de plus que la
//! place du curseur que chaque pas lit déjà.

use crate::geom::{Rect, Vec2};
use crate::perch::Stature;
use crate::roam::Hold;
use crate::sheets::life;

/// À côté du curseur : son image à tant de sa hauteur debout de lui, sur le côté (45 points à sa
/// taille d'origine) : assez près pour qu'on la voie venir à soi, jamais dessous.
pub const BESIDE: f32 = 0.15;
/// Déjà près du curseur : à moins de tant de sa hauteur debout de ce qui se voit d'elle (150 points à
/// sa taille d'origine ; [`crate::roam::AVOID`], la marge qu'elle garde quand elle choisit une place),
/// elle ne bouge pas. Venue, elle est toujours plus près que ça ([`BESIDE`], son flottement compris).
pub const NEAR: f32 = 0.5;
/// Elle ne vient que si Claude Code attend encore tant de secondes après l'appel (décidé par
/// l'utilisateur) : une permission répondue tout de suite ne demande pas qu'elle vienne. Le délai
/// court depuis l'appel, pendant un trajet, un geste ou une apparition compris : une fois là, pas de
/// second délai. Un appel arrivé pendant qu'un autre attend d'être servi s'y joint (une rafale est
/// un seul appel). Endormie, elle se réveille tout de suite (`Look::stir`), comme avant.
pub const WAITS_AT_LEAST: f64 = 2.0;
/// Pendant qu'elle attend avec lui, le curseur resté loin d'elle tant de secondes sans interruption,
/// elle le rejoint : pas pendant que la main va encore vers quelque chose. Une valeur de départ,
/// choisie par nous le 9 décembre 2026 (l'utilisateur a demandé qu'elle le suive, pas ce délai) :
/// à juger en mouvement.
pub const FOLLOW_AFTER: f64 = 3.0;
/// Jamais deux arrivées près du curseur à moins de tant de secondes l'une de l'autre, qu'elle vienne
/// pour un appel ou le suive : pas en rafale. Une valeur de départ, choisie par nous le 9 décembre
/// 2026, à juger en mouvement comme [`FOLLOW_AFTER`].
pub const FOLLOW_EVERY: f64 = 10.0;
/// Elle reste avec lui au plus tant de secondes après sa réponse au premier appel d'une attente,
/// même si Claude Code attend encore (le suivre ne prolonge rien) : cinq minutes.
pub const WAIT_LONGEST: f64 = 300.0;
/// La place qu'il lui faut au-dessus de son image debout pour flotter, en part de la hauteur de son
/// **image** (sa case, plus haute que sa silhouette : 664 px pour 600 de hauteur debout) : son
/// flottement la monte d'au plus `body::FLOAT_RISE` de celle-ci.
pub const FLOAT_ROOM: f32 = crate::body::FLOAT_RISE;
/// La marge qu'elle garde de chaque bord de la part libre : son rectangle est posé au pixel le plus
/// proche (son coin et sa taille arrondis chacun, `Capri::pose`), et peut dépasser d'un pixel au plus
/// une borne qui n'est pas entière (le bas de l'écran moins `roam::FLOOR` de sa hauteur, une part
/// libre lue du système).
pub const ROUNDING: f32 = 1.0;

/// La place qu'il lui faut au-dessus de son image debout, haute de `image` pixels, pour flotter et
/// rester entière ([`FLOAT_ROOM`], [`ROUNDING`] compris).
pub fn float_room(image: f32) -> f32 {
    FLOAT_ROOM * image + ROUNDING
}

/// Ce que l'app lui dit de Claude Code, à chaque pas, avant sa vie (`Roamer::hear`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Calls {
    /// Un message vient de dire que Claude Code attend une réponse de l'utilisateur
    /// (`Message::waits_for_the_user`), depuis le pas précédent.
    pub called: bool,
    /// Une session de Claude Code attend encore l'utilisateur, d'après le suivi des sessions.
    pub waiting: bool,
}

/// Ce qu'elle fait d'un appel de Claude Code (pour le journal : des décisions, rien de l'événement).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Elle vient près du curseur, dans un glitch.
    Comes,
    /// Elle y est déjà : elle ne bouge pas, et y reste tant qu'il attend.
    Near,
    /// Elle est arrivée près du curseur il y a moins de [`FOLLOW_EVERY`] : elle attend avec lui là
    /// où elle est, et le rejoindra s'il reste loin (comme quand elle le suit).
    Again,
    /// Quelque chose la retient (on la tient, on se parle, cachée, une intro) : rien de plus.
    Held(Hold),
    /// Ni le curseur connu, ni la place à côté de lui.
    NoRoom,
    /// Cachée, ou envoyée ailleurs par « Changer de place », pendant cette attente : elle ne revient
    /// pas tant qu'elle dure (prise et posée ailleurs, elle n'est pas écartée).
    Dismissed,
    /// Sa case « Vivre sa vie » décochée, ou une répétition : elle ne vient pas.
    Off,
}

impl Answer {
    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Answer::Comes => "elle vient près du curseur",
            Answer::Near => "elle est déjà près du curseur, elle y reste",
            Answer::Again => "elle vient d'arriver près du curseur, elle le rejoindra s'il reste loin",
            Answer::Held(hold) => hold.describe(),
            Answer::NoRoom => "pas de place à côté du curseur",
            Answer::Dismissed => "cachée ou envoyée ailleurs pendant cette attente, elle y reste",
            Answer::Off => "sa vie décochée, elle ne vient pas",
        }
    }
}

/// Le curseur `cursor` est-il sur son écran (`screen`, l'overlay : barre des menus et Dock compris) ?
/// Sur un autre écran, `World::cursor` le rend hors de lui : elle ne vient pas.
pub fn on_screen(cursor: Vec2, screen: Rect) -> bool {
    (screen.min.x..screen.max().x).contains(&cursor.x) && (screen.min.y..screen.max().y).contains(&cursor.y)
}

/// Où se tenir debout à côté du curseur `cursor` : ses pieds, pour son image debout de la place
/// `standing` autour d'eux (`perch::Stature::standing`), entière dans `area` (la part libre de
/// l'écran), son flottement compris ([`float_room`]), son image à [`BESIDE`] du curseur sur le côté
/// où elle le regarde (`life::FACING`) s'il y a la place, sinon de l'autre, le milieu de son image à
/// sa hauteur ; `None` si aucun côté ne lui laisse la place, si le curseur n'est pas sur son écran
/// `screen` ([`on_screen`]), ou pour des nombres qui n'en sont pas.
pub fn beside(cursor: Vec2, standing: Stature, area: Rect, screen: Rect) -> Option<Vec2> {
    if !on_screen(cursor, screen) {
        return None;
    }
    let Stature { height, reach, .. } = standing;
    let gap = BESIDE * height;
    let rise = float_room(reach.up + reach.down);
    let (top, bottom) = (area.min.y + reach.up + rise, area.max().y - reach.down - ROUNDING);
    // (des nombres qui n'en sont pas ne laissent pas la place)
    let room = top.partial_cmp(&bottom).is_some_and(|order| order.is_le());
    if !room || !cursor.x.is_finite() || !cursor.y.is_finite() {
        return None;
    }
    let y = (cursor.y + (reach.up - reach.down) / 2.0).clamp(top, bottom);
    let fits = |x: f32| area.min.x + ROUNDING <= x - reach.left && x + reach.right + ROUNDING <= area.max().x;
    // à sa droite, elle le regarde si elle regarde à gauche ; à sa gauche, si elle regarde à droite
    let right = cursor.x + gap + reach.left;
    let left = cursor.x - gap - reach.right;
    let sides = if life::FACING.allows(-1.0) { [right, left] } else { [left, right] };
    sides.into_iter().find(|&x| fits(x)).map(|x| Vec2::new(x, y))
}

/// Est-elle déjà près du curseur `cursor` : à moins de [`NEAR`] fois sa hauteur debout `height` de ce
/// qui se voit d'elle (`seen`, `Look::visible`), ou dessus ? Un curseur qui n'est pas un nombre est
/// loin.
pub fn near(seen: Rect, cursor: Vec2, height: f32) -> bool {
    // un curseur qui n'est pas un nombre est loin
    if !cursor.x.is_finite() || !cursor.y.is_finite() {
        return false;
    }
    let dx = (seen.min.x - cursor.x).max(cursor.x - seen.max().x).max(0.0);
    let dy = (seen.min.y - cursor.y).max(cursor.y - seen.max().y).max(0.0);
    (dx * dx + dy * dy).sqrt() <= NEAR * height
}

/// Peut-elle arriver près du curseur à l'instant `now`, sa dernière arrivée près de lui à
/// `arrived` : à [`FOLLOW_EVERY`] au moins (jamais en rafale) ? Un instant qui n'est pas un nombre :
/// non.
pub fn may_arrive(arrived: Option<f64>, now: f64) -> bool {
    !now.is_nan() && arrived.is_none_or(|at| now >= at + FOLLOW_EVERY)
}

/// Pendant qu'elle attend avec lui, est-ce le moment de le rejoindre, à l'instant `now` : le curseur
/// loin d'elle sans interruption depuis `strayed` ([`FOLLOW_AFTER`] au moins), et [`may_arrive`] ?
pub fn may_follow(strayed: Option<f64>, arrived: Option<f64>, now: f64) -> bool {
    strayed.is_some_and(|since| now >= since + FOLLOW_AFTER) && may_arrive(arrived, now)
}

/// Où en est sa venue (voir le module).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Venue {
    /// Rien : Claude Code ne l'a pas appelée, ou c'est fini.
    #[default]
    Idle,
    /// En chemin vers le curseur (pour un appel, ou pour le suivre) ; arrivée, elle restera jusqu'à
    /// `until` au plus.
    Coming { until: f64 },
    /// Elle attend avec lui : venue, déjà là, ou arrivée près de lui il y a moins de
    /// [`FOLLOW_EVERY`] ; elle reste tant que Claude Code attend, jusqu'à `until` au plus, et le
    /// rejoint s'il s'éloigne ([`FOLLOW_AFTER`]).
    Staying { until: f64 },
    /// Cachée, ou envoyée ailleurs par « Changer de place », pendant cette attente (prise et posée
    /// ailleurs, non : elle attend toujours avec lui) : elle ne revient pas tant qu'elle dure, et
    /// jamais plus tard que `until` ([`WAIT_LONGEST`] après : une autre session qui attend sans fin,
    /// sur `idle_prompt` par exemple, ne l'empêche pas de venir pour toujours).
    Dismissed { until: f64 },
}

impl Venue {
    /// Pour le journal détaillé.
    pub fn describe(self) -> &'static str {
        match self {
            Venue::Idle => "elle ne vient pas",
            Venue::Coming { .. } => "elle est en chemin vers lui",
            Venue::Staying { .. } => "elle attend avec lui",
            Venue::Dismissed { .. } => "écartée pendant cette attente (cachée ou envoyée ailleurs)",
        }
    }

    /// La retient-elle de changer de place d'elle-même ? En chemin vers le curseur, ou à côté de lui
    /// tant qu'il attend.
    pub fn holds(self) -> bool {
        matches!(self, Venue::Coming { .. } | Venue::Staying { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perch::Reach;

    /// Debout, à sa taille d'origine sur un écran Retina : son image de 181 × 600 environ, ses pieds
    /// en bas, au milieu.
    fn standing() -> Stature {
        Stature::standing(Vec2::new(181.0, 690.0), Vec2::new(0.5, 0.94), 600.0)
    }

    /// Son écran entier, et la part libre de l'écran (sous la barre des menus, au-dessus du Dock).
    const SCREEN: Rect = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
    const FREE: Rect = Rect::new(Vec2::new(0.0, 66.0), Vec2::new(3024.0, 1758.0));

    /// Son image debout, ses pieds en `feet`.
    fn image(feet: Vec2, stature: Stature) -> Rect {
        let Reach { left, up, right, down } = stature.reach;
        Rect::new(feet - Vec2::new(left, up), Vec2::new(left + right, up + down))
    }

    fn gap(rect: Rect, p: Vec2) -> f32 {
        let dx = (rect.min.x - p.x).max(p.x - rect.max().x).max(0.0);
        let dy = (rect.min.y - p.y).max(p.y - rect.max().y).max(0.0);
        (dx * dx + dy * dy).sqrt()
    }

    #[test]
    fn beside_the_cursor_on_the_side_she_looks_whole_in_the_free_area_never_under_it() {
        let stature = standing();
        let height = stature.height;
        // partout dans l'écran, et même sur la barre des menus ou le Dock
        let mut right_side = 0;
        for x in (0..=3024).step_by(37) {
            for y in (0..=1964).step_by(41) {
                let cursor = Vec2::new(x as f32, y as f32);
                let feet = beside(cursor, stature, FREE, SCREEN).expect("toujours la place sur cet écran");
                let her = image(feet, stature);
                // entière dans la part libre, son flottement compris
                assert!(her.min.x >= FREE.min.x - 0.01 && her.max().x <= FREE.max().x + 0.01, "{cursor:?}");
                assert!(her.min.y - float_room(her.size.y) >= FREE.min.y - 0.01, "{cursor:?}");
                assert!(her.max().y <= FREE.max().y + 0.01, "{cursor:?}");
                // à côté de lui, jamais dessous : séparée de lui de `BESIDE` sur le côté
                assert!(!(her.min.x <= cursor.x && cursor.x <= her.max().x), "{cursor:?} : dessous");
                assert!(
                    (gap(her, cursor) - BESIDE * height).abs() <= 0.01 || gap(her, cursor) > BESIDE * height
                );
                let side_gap = (her.min.x - cursor.x).max(cursor.x - her.max().x);
                assert!((side_gap - BESIDE * height).abs() < 0.01, "{cursor:?} : {side_gap}");
                // assez près pour qu'elle y soit « déjà », son flottement compris
                let floated = Rect::new(her.min - Vec2::new(0.0, float_room(her.size.y)), her.size);
                assert!(near(floated, cursor, height) && near(her, cursor, height), "{cursor:?}");
                // le milieu de son image à sa hauteur, quand la part libre le permet
                let middle = her.min.y + her.size.y / 2.0;
                let room = FREE.min.y + stature.reach.up + float_room(her.size.y)
                    ..=FREE.max().y - stature.reach.down;
                if room.contains(&(cursor.y + (stature.reach.up - stature.reach.down) / 2.0)) {
                    assert!((middle - cursor.y).abs() < 0.01, "{cursor:?}");
                }
                right_side += usize::from(her.min.x > cursor.x);
            }
        }
        // le plus souvent à sa droite (elle regarde à gauche, vers lui) ; à sa gauche près du bord droit
        assert!(life::FACING.allows(-1.0));
        assert!(right_side > 82 * 48 * 9 / 10, "{right_side}");
        let near_the_right = beside(Vec2::new(3000.0, 900.0), stature, FREE, SCREEN).unwrap();
        assert!(near_the_right.x < 3000.0);
        let elsewhere = beside(Vec2::new(1000.0, 900.0), stature, FREE, SCREEN).unwrap();
        assert!(elsewhere.x > 1000.0);
    }

    #[test]
    fn without_room_on_either_side_or_with_numbers_that_are_not_she_does_not_come() {
        let stature = standing();
        // un écran à peine plus large qu'elle : ni à droite, ni à gauche du curseur au milieu
        let narrow = Rect::new(Vec2::ZERO, Vec2::new(300.0, 1964.0));
        assert_eq!(beside(Vec2::new(150.0, 900.0), stature, narrow, SCREEN), None);
        // plus bas qu'elle
        let low = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 500.0));
        assert_eq!(beside(Vec2::new(1000.0, 200.0), stature, low, SCREEN), None);
        for cursor in [Vec2::new(f32::NAN, 10.0), Vec2::new(10.0, f32::INFINITY)] {
            assert_eq!(beside(cursor, stature, FREE, SCREEN), None);
        }
        assert_eq!(
            beside(
                Vec2::new(1000.0, 900.0),
                stature,
                Rect::new(Vec2::ZERO, Vec2::new(f32::NAN, 9.0)),
                SCREEN
            ),
            None
        );
    }

    /// Le curseur sur un autre écran (au-dessus, au-dessous, à gauche, à droite du sien : `World::cursor`
    /// le rend alors hors de son écran) : elle ne vient pas. Sur la barre des menus ou le Dock de son
    /// écran, hors de la part libre mais dans l'écran : elle vient, entière dans la part libre.
    #[test]
    fn with_the_cursor_on_another_screen_she_does_not_come_but_on_her_menu_bar_or_dock_she_does() {
        let stature = standing();
        for cursor in [
            Vec2::new(1000.0, -1.0),
            Vec2::new(1000.0, -600.0),
            Vec2::new(1000.0, 1964.5),
            Vec2::new(1000.0, 2800.0),
            Vec2::new(-0.5, 900.0),
            Vec2::new(-1500.0, 900.0),
            Vec2::new(3024.5, 900.0),
            Vec2::new(5000.0, -300.0),
        ] {
            assert_eq!(beside(cursor, stature, FREE, SCREEN), None, "{cursor:?}");
        }
        for cursor in [
            Vec2::new(1000.0, 10.0),
            Vec2::new(1000.0, 1900.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(3023.0, 1963.0),
        ] {
            let feet = beside(cursor, stature, FREE, SCREEN).unwrap_or_else(|| panic!("{cursor:?}"));
            let her = image(feet, stature);
            assert!(her.min.y >= FREE.min.y && her.max().y <= FREE.max().y + 0.01, "{cursor:?} : {her:?}");
        }
    }

    #[test]
    fn near_means_within_half_her_height_of_what_shows_of_her_or_on_her() {
        let her = Rect::new(Vec2::new(1000.0, 500.0), Vec2::new(180.0, 690.0));
        assert!(near(her, Vec2::new(1050.0, 800.0), 600.0), "dessus");
        assert!(near(her, Vec2::new(1180.0 + 299.0, 800.0), 600.0));
        assert!(!near(her, Vec2::new(1180.0 + 301.0, 800.0), 600.0));
        assert!(!near(her, Vec2::new(1000.0 - 250.0, 500.0 - 250.0), 600.0), "en diagonale, plus loin");
        assert!(!near(her, Vec2::new(f32::NAN, 800.0), 600.0));
        // les durées : trois secondes loin d'elle, dix entre deux arrivées, cinq minutes ; le suivre
        // attend plus que l'appel (la main va encore), et deux arrivées sont plus espacées que ça
        assert_eq!((FOLLOW_AFTER, FOLLOW_EVERY, WAIT_LONGEST), (3.0, 10.0, 300.0));
        const { assert!(FOLLOW_AFTER > WAITS_AT_LEAST && FOLLOW_EVERY > FOLLOW_AFTER) };
        // venue, elle est toujours « déjà près » : son image est moins de deux fois plus haute qu'elle
        const { assert!(NEAR > BESIDE + 2.0 * FLOAT_ROOM) };
    }

    #[test]
    fn she_follows_after_three_seconds_far_and_never_arrives_twice_within_ten() {
        // le curseur loin depuis moins de `FOLLOW_AFTER` : pas encore ; à l'heure dite, si
        assert!(!may_follow(None, None, 100.0), "le curseur près d'elle");
        assert!(!may_follow(Some(98.0), None, 100.0));
        assert!(!may_follow(Some(97.01), None, 100.0));
        assert!(may_follow(Some(97.0), None, 100.0));
        // sa dernière arrivée il y a moins de `FOLLOW_EVERY` : pas encore, même loin depuis longtemps
        assert!(!may_follow(Some(50.0), Some(91.0), 100.0));
        assert!(may_follow(Some(50.0), Some(90.0), 100.0));
        // venir pour un appel : la même règle d'espacement, sans attendre le curseur
        assert!(may_arrive(None, 0.0) && may_arrive(Some(10.0), 20.0) && !may_arrive(Some(10.0), 19.9));
        // un instant qui n'est pas un nombre ne fait rien
        assert!(!may_arrive(None, f64::NAN) && !may_follow(Some(0.0), None, f64::NAN));
    }

    #[test]
    fn only_coming_or_staying_holds_her_and_each_answer_says_what_she_does() {
        assert!(!Venue::Idle.holds() && !Venue::Dismissed { until: 3.0 }.holds());
        assert!(Venue::Coming { until: 3.0 }.holds() && Venue::Staying { until: 3.0 }.holds());
        assert_eq!(Venue::default(), Venue::Idle);
        assert_eq!(Calls::default(), Calls { called: false, waiting: false });
        for answer in [
            Answer::Comes,
            Answer::Near,
            Answer::Again,
            Answer::Held(Hold::Talking),
            Answer::NoRoom,
            Answer::Dismissed,
            Answer::Off,
        ] {
            assert!(!answer.describe().is_empty());
        }
        assert_eq!(Answer::Held(Hold::Carried).describe(), Hold::Carried.describe());
    }
}
