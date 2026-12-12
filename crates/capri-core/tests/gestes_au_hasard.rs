//! Des gestes au hasard, à graines fixes, dans l'ordre où la boucle de l'app les traite : entre
//! deux pas, les menus, les raccourcis et la souris (cacher, montrer, attraper, cliquer, lâcher,
//! « Changer de place », sa taille, ses cases), Claude Code qui finit son tour ; puis le pas
//! lui-même, comme `Running::tick` (son pas, le suivi de sa fenêtre comme `perch_view`, son dessin,
//! sa vie) ; et, autour, un bureau qui bouge (des fenêtres qui glissent, se ferment, s'ouvrent,
//! passent devant) et le temps qui passe, par à-coups. Ses gestes (sourire, éclat, se relever), sa
//! marche et sa planche en l'air s'y mêlent : attrapée, lâchée, cachée, on lui parle pendant
//! chacun.
//!
//! Ce qui doit toujours tenir, quoi qu'il arrive :
//! - « cachée » et son état sont d'accord (`Look::is_hidden`), et jamais elle n'est cachée, ni
//!   entre deux places, sans qu'on l'ait cachée : la fenêtre ne disparaît pas sous elle ;
//! - jamais coincée : montrée, elle est de nouveau là peu après ; cachée, elle finit de s'effacer ;
//! - là et debout, son tour avance (son flottement et sa boucle ne sont jamais figés) ;
//! - posée, avec ses planches assises, elle est dessinée assise, sa ligne d'assise sur son bord ;
//! - en chemin, elle va sur un bord où elle tient, ou debout en bas de l'écran, jamais sous le
//!   curseur ; la liste des fenêtres n'est lue qu'une fois par décision (et relue à l'arrivée sur
//!   un bord) ;
//! - jamais deux gestes à la fois : ce qui est dessiné est le geste en cours, ou aucun ; ni en
//!   marchant, ni tenue ; un geste finit toujours (au plus tard à sa dernière image) ;
//! - la main (`capri_core::input::Hand`, comme l'app) : un appui bref est un clic, un appui long
//!   ou déplacé une prise, un glissé plus court qu'un pas une prise lâchée à la fin du pas suivant ;
//!   un clic sur elle restée tenue (le relâchement perdu) la lâche, sans geste ;
//! - tenue, avec sa planche en l'air : jamais immobile pendant que le curseur s'éloigne d'un bord ;
//!   loin des bords, sa mèche se rapproche du curseur d'au moins la moitié de son chemin à chaque
//!   pas, jusqu'à être sous lui ;
//! - elle ne marche jamais à reculons, toujours vers la gauche (là où elle regarde), et sa marche
//!   finit ; une vie sur trois la laisse aller au bout (rien ne la dérange en marchant), et elle
//!   arrive là où elle allait ou au bord de l'écran ; elle ne s'arrête en chemin que si on lui
//!   parle ;
//! - une vie commence par la suite de l'intro, comme dans l'app : le film « de tout près » (quand
//!   ses images sont là : deux vies sur trois), puis n'importe quelle entrée
//!   (`capri_core::intro::LIST`) ; pendant le film, rien d'elle ne se joue ni ne s'attrape, la
//!   cacher le coupe net (cachée, sans entrée), lui parler aussi (à sa place tout de suite, sans
//!   entrée) ; fini à son heure, l'entrée suit. « Voir une intro » fait partie des gestes : refusée
//!   seulement quand quelque chose la retient, sans rien changer ; acceptée, elle s'efface, le film
//!   se joue, puis l'entrée suivante ; une entrée qu'elle joue finit toujours, à temps, coupée net si
//!   on la cache, matérialisée à sa place si on lui parle, tenue si on l'attrape ; jouée jusqu'au
//!   bout, elle est à sa place ; hors d'une intro, elle est toujours dans l'écran ; ce qui est
//!   dessiné pendant une entrée est l'entrée en cours ;
//! - elle guette (une vie sur trois commence sur un bureau dont les fenêtres touchent le haut de
//!   l'écran, et des fenêtres s'ouvrent parfois tout en haut) : seulement sans aucun bord, sa vie et
//!   « S'asseoir » cochées ; là, elle est sortie tout entière, ce qui se voit d'elle est dans
//!   l'écran, non vide, et son côté est sous elle ; jamais coincée derrière la fenêtre ; sa glissade
//!   finit toujours, sans saut ; ni geste (sauf le glitch d'une erreur) ni repos ; dessinée penchée, sa boucle debout seulement ;
//!   son côté parti, recouvert, sa taille, ses cases : elle ne guette plus, debout, entière ;
//! - elle guette depuis les bords de l'écran (la barre des menus et le Dock dits ou non, le Dock qui
//!   change ; une vie sur sept, un seul bord où elle tient) : seulement sans bord ni côté de fenêtre
//!   libre (sinon demandé), sa vie cochée, la case « S'asseoir » cochée ou non ; là, ce qui se voit
//!   d'elle est dans la part de l'écran où elle guette, jamais vide, son bord sous elle ; et debout
//!   reste tiré de temps en temps sans bord où s'asseoir, qu'elle puisse guetter derrière une
//!   fenêtre ou depuis un bord de l'écran ; la veille et la case « S'asseoir » sont celles de l'app
//!   (`perch::Watch::flank`, `Capri::leave_windows`) ;
//! - sa timidité (le curseur approché d'elle, à côté ou dessus) : elle ne se dérobe que guettant, là,
//!   le curseur près d'elle sans être dessus depuis `STARTLE`, rien à dire ni à montrer, sa vie
//!   cochée ; vers une place où elle tient, jamais sous le curseur, ou là même ; jamais plus de deux
//!   fois de suite ; retirée sans autre place, elle n'attend jamais plus de `LIE_LOW` ; pendant
//!   qu'elle se retire, on la prend encore, sans saut ; et une prise réussit toujours quand le
//!   curseur est sur elle ;
//! - son repos : de temps en temps, personne ne s'occupe d'elle pendant longtemps (le temps passe
//!   alors à grandes enjambées) ; elle s'allonge, s'endort, se réveille par chaque moyen (on lui
//!   parle, un clic, une prise, Claude Code qui attend, « Changer de place », cachée), son bord s'en
//!   va sous elle, ses planches de repos arrivent tard, jamais, ou échouent, et sont reprises un
//!   moment après qu'elle n'en veut plus (comme `on_demand` dans l'app). Elle ne dort jamais
//!   pendant qu'on lui parle, n'est jamais allongée hors d'un bord (ni sans la place, ni sans ses
//!   planches), n'est jamais dessinée dans une planche qui n'est pas là, et finit toujours par se
//!   relever (allongée, jamais plus de `LIE_LONGEST`) et par se réveiller debout ;
//! - Claude Code (tiré au hasard parmi ses gestes, relevé et fait dans l'ordre de l'app,
//!   `claude::react` puis `Roamer::hear` ; pendant qu'elle s'efface, est partie ou joue une intro,
//!   l'app n'en relève qu'un appel, et seulement en chemin vers une autre place, jamais cachée) : une session se met à attendre l'utilisateur (un appel),
//!   l'appelle encore en rafale, reprend ; une commande échoue ; son tour finit. Elle encaisse
//!   seulement libre, éveillée, dans une de ses poses, jamais plus d'une fois en dix secondes, un
//!   geste à la fois, et son glitch finit toujours ; elle vient près du curseur seulement là, ni tenue
//!   ni parlée, sa vie cochée, jamais deux arrivées près de lui à moins de `FOLLOW_EVERY`, et
//!   n'arrive jamais sous le curseur, debout, entière dans la part libre de l'écran ; tant qu'elle
//!   attend avec lui, elle ne part pas d'elle-même et ne se dérobe pas, et le curseur (qui saute
//!   d'un bout à l'autre de l'écran) resté loin d'elle `FOLLOW_AFTER`, elle le rejoint (le lot 16),
//!   jamais tenue, en vol, parlée, cachée, ni après qu'on l'a cachée ou envoyée ailleurs pendant
//!   cette attente (moins de `WAIT_LONGEST` après) ; prise puis posée (ou retombée) pendant qu'elle
//!   attend avec lui, elle n'en est pas écartée : c'est une arrivée, et aucune arrivée près du
//!   curseur ne vient moins de `FOLLOW_EVERY` après ; ensuite elle repart après une attente
//!   ordinaire ; cachée, elle reste cachée ;
//! - elle penche avec son élan (en vol, et un peu en flottant) : seuls ses dessins qui penchent sont
//!   penchés, de ce que son corps penche ; son élan ne change d'un pas au suivant que de ce qu'il
//!   rejoint en douceur, et son inclinaison que de lui, d'un dessin de son balancement (il commence
//!   et cesse d'un coup) et de ce que la place près d'un bord en retranche (en vol, au plus quelques
//!   dixièmes de degré : son élan s'y prépare), sauf à une prise (elle se redresse), une nouvelle
//!   taille, cachée, ou quand le temps passe par à-coups ; penchée, aucune bande d'aucune de ses
//!   silhouettes ne va plus loin hors de l'écran que droite au même endroit, et `Look::visible` la
//!   contient ; en marche, endormie debout, arrivant, s'effaçant ou dans une intro : droite ; seul ce
//!   qui se voit d'elle penchée l'attrape, une prise réussit toujours quand le curseur est dessus, le
//!   point tenu reste sous le curseur, son corps ne bouge pas plus que se redresser ne l'impose, ni ne
//!   sort plus de l'écran que de cela ; et, rien ne la bousculant pendant une seconde et quart, son
//!   élan est retombé : son inclinaison est celle de son balancement ;
//! - on la caresse (le lot 15 : des va-et-vient du curseur sur ses cheveux, tirés au hasard parmi ses
//!   gestes, de toutes sortes : assez, trop peu de passages, un tremblement, un passage, coupés par
//!   un appui ou une prise ; reconnus comme l'app, `Running::caress`) : elle ne réagit que libre,
//!   éveillée, ni tenue, ni cachée, ni guettant, ni sur la musique assise, jamais deux gestes à la
//!   fois, jamais plus d'une fois en vingt secondes, sa réaction finit toujours (ses yeux fermés :
//!   seulement son clignement, sur son bord), endormie elle dort encore ; une prise pendant un
//!   va-et-vient réussit toujours ;
//! - ses deux côtés (le lot 7 ; `random_gestures_with_her_two_sides_never_break_a_rule`, ses planches
//!   tournées offertes, chargées à la demande comme dans l'app, chacune plus ou moins vite, parfois
//!   jamais ou en échouant, une pose sans elles une vie sur cinq, ses planches assises ordinaires
//!   lâchées et rechargées) : son côté ne change qu'en prenant une place (au bout d'un trajet, en se
//!   posant, lâchée, en apparaissant, au bout d'une marche, venue près du curseur), ou debout au début
//!   d'une parole (vers son côté ordinaire) ; jamais un dessin d'un côté dont les planches ne sont pas
//!   là ; tournée, seulement sa pose debout, assise ou allongée (jamais ses planches de vie, son dessin
//!   d'avant ni ses bandes : aucun miroir d'autre chose qu'une planche tournée), jamais avec sa bouche,
//!   jamais guettant ; son dessin assis sur son bord de ses deux côtés ; allongée, de son côté, la
//!   place qu'il lui faut de ce côté-là ; et au repos (ni tenue, ni en chemin), jamais les deux côtés
//!   de sa pose assise ou allongée voulus à la fois ;
//! - la même graine donne la même vie.
//!
//! Sans écran ni bruit ; une trentaine de secondes en version de débogage (une vingtaine avant son
//! élan : chaque dessin vérifié l'est aussi penché).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use capri_core::body::{GLIDE, Tilt, Tilting};
use capri_core::caress::{self, Felt, Touch, Touched};
use capri_core::input::{Hand, Let};
use capri_core::intro::glitch::{AWAY, HIT};
use capri_core::intro::{self, Act, After, End, Entry, Part, Play, Suite};
use capri_core::look::{
    CARESS_EVERY, Drawing, Gesture, JOLT_EVERY, LONGEST_GESTURE, LieMasks, Look, Moves, NapMasks, PerchMasks,
    Rest, SideWhy, Turns, Unsettled, Wants, Wardrobe, Way,
};
use capri_core::perch::{self, LurkStature, Seen, Stature, Support};
use capri_core::roam::{
    AVOID, BY_HAND, Busy, Choice, DODGES, Event, FLOOR, Hold, LIE_LONGEST, LIE_LOW, LURK_STAY, Rng, Roamer,
    SEATED, SHY, STANDING, STARTLE, Shyness, TAME, UP_ASLEEP, WALK_LONGEST, World,
};
use capri_core::sheets::{self, Aspect, lie, life, stand};
use capri_core::summon::{self, Answer, Calls, FOLLOW_AFTER, FOLLOW_EVERY, Venue, WAIT_LONGEST};
use capri_core::{AlphaMask, Capri, Rect, Stance, Vec2};

const SCREEN: Rect = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
/// Ses tailles possibles sur un écran Retina, de 40 % à 140 % (600 : sa taille d'origine).
const HEIGHTS: [f32; 5] = [240.0, 360.0, 600.0, 780.0, 840.0];
/// Combien de pas par vie, et combien de vies par garde-robe.
const STEPS: usize = 4000;
const SEEDS: u64 = 100;
/// Montrée, elle est de nouveau là en moins de ça (en images) ; cachée, partie en moins de ça.
const SETTLED_WITHIN: u64 = 150;
/// Une intro qu'elle joue dure au plus ça, en pas de la boucle (chacun avance son corps d'un
/// vingt-quatrième de seconde) : se matérialiser (28 images), puis marcher 4 s, et un peu de marge.
const PERFORM_LONGEST: u64 = 28 + 4 * 24 + 4;

fn full(width: u32, height: u32) -> AlphaMask {
    AlphaMask::from_rgba(width, height, &vec![255; (width * height * 4) as usize], 96, 0)
}

/// Ses planches de gestes et de variantes, chacune là ou non : la marche, en l'air, se relever,
/// sourire, l'éclat assise, ses clignements glitchés (un bit chacune, dans cet ordre).
const ALL_MOVES: u8 = 0b11_1111;
/// Ses planches de repos, offertes ou non : sa pose allongée, son sommeil debout (les deux bits
/// suivants).
const RESTS: u8 = 0b1100_0000;
/// Ses planches de repos reprises tant de secondes après qu'elle n'en veut plus (`on_demand::KEEP`,
/// en temps comme dans l'app : quand personne ne s'occupe d'elle, le temps passe vite, et elles sont
/// reprises en quelques pas).
const KEEP_SECONDS: f64 = 60.0;

/// Quand ses planches de repos arrivent, une fois qu'elle en veut : après tant de pas, jamais, ou
/// le chargement échoue.
#[derive(Clone, Copy, Debug)]
enum Arrival {
    After(u64),
    Never,
    Fails,
}

/// Ce qu'un pas du chargement change.
enum Load {
    Nothing,
    Dress,
    Undress,
    Fail,
}

/// Le chargement à la demande d'un jeu de planches, comme `on_demand` dans l'app : commencé quand
/// elle en veut, fini à son heure (en pas) même si elle n'en veut plus, repris `KEEP_SECONDS` après
/// qu'elle n'en veut plus.
struct Loader {
    arrival: Arrival,
    started: Option<u64>,
    ready: bool,
    unwanted: Option<f64>,
    failed: bool,
}

impl Loader {
    fn new(arrival: Arrival) -> Self {
        Self { arrival, started: None, ready: false, unwanted: None, failed: false }
    }

    /// Déjà confiées (au lancement : ses planches assises ordinaires), rechargées de même ensuite.
    fn ready(arrival: Arrival) -> Self {
        Self { ready: true, ..Self::new(arrival) }
    }

    fn step(&mut self, wanted: bool, step: u64, now: f64) -> Load {
        if self.failed {
            return Load::Nothing;
        }
        if !self.ready {
            if wanted && self.started.is_none() {
                self.started = Some(step);
            }
            let Some(started) = self.started else { return Load::Nothing };
            return match self.arrival {
                Arrival::After(delay) if step >= started + delay => {
                    self.ready = true;
                    self.unwanted = None;
                    Load::Dress
                }
                Arrival::Fails if step >= started + 3 => {
                    self.failed = true;
                    Load::Fail
                }
                Arrival::After(_) | Arrival::Fails | Arrival::Never => Load::Nothing,
            };
        }
        if wanted {
            self.unwanted = None;
            return Load::Nothing;
        }
        let since = *self.unwanted.get_or_insert(now);
        if now >= since + KEEP_SECONDS {
            self.ready = false;
            self.started = None;
            return Load::Undress;
        }
        Load::Nothing
    }
}

/// Le lot 7 : ses planches de chaque côté, chargées à la demande comme dans l'app
/// (`Figure::sync_rests`) : sa pose debout tournée, sa pose assise de chaque côté (l'ordinaire déjà là),
/// sa pose allongée tournée (l'ordinaire : `lying_sheets`).
struct Sided {
    stand: Loader,
    perch: [Loader; 2],
    lie: Loader,
}

/// Une place : posée le long de quelle fenêtre et où, guettant, dessinée assise.
type Place = (Option<(u64, i64)>, bool, bool);

/// Est-elle à une place, à la fin d'un pas : ni tenue, ni lancée, ni en train de tomber (une intro),
/// ni au moment de son pas (`seen_carried` : lâchée depuis, elle prend sa place au pas suivant), là, ni en marche, ni dans une intro, ni cachée, ni en chemin ; et laquelle (posée sur quelle
/// fenêtre, guettant, dessinée assise). D'un pas à l'autre à la même place, son côté ne change que
/// pour parler.
fn place(look: &Look, capri: &Capri, seen_carried: bool) -> Option<Place> {
    let still = !seen_carried
        && matches!(capri.stance(), Stance::Floating | Stance::Perched { .. } | Stance::Lurking { .. });
    let there = still
        && look.is_here()
        && !look.is_walking(capri)
        && !look.is_performing()
        && !look.is_gone()
        && !look.is_traveling();
    // posée, debout sur son bord le temps que sa pose assise se recharge, puis assise : elle s'y pose
    // (le long de quelle fenêtre : sa fenêtre qui bouge l'emporte, sans qu'elle change de place)
    let perched = capri.perched().map(|spot| (spot.window, spot.along.round() as i64));
    there.then(|| (perched, capri.lurking().is_some(), look.is_seated(capri)))
}

fn lie_masks() -> LieMasks {
    LieMasks { narrow: full(lie::NARROW, lie::CELL_HEIGHT), wide: full(lie::WIDE, lie::CELL_HEIGHT) }
}

fn nap_masks() -> NapMasks {
    NapMasks {
        sleep: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
        wake: full(life::CELL_WIDTH, sheets::CELL_HEIGHT),
    }
}

/// Posée, y a-t-il la place pour elle allongée là où elle est (ce que l'app sait de la lecture de
/// sa veille posée) ?
fn room_to_lie(look: &Look, capri: &Capri, desk: &Desk) -> bool {
    desk.perch
        && look
            .lying_stature()
            .zip(capri.perched())
            .is_some_and(|(stature, spot)| perch::fits(&desk.windows, SCREEN, stature, spot))
}

fn wardrobe((stand_, perch_, life_, moves): (bool, bool, bool, u8)) -> Wardrobe {
    let on = |bit: u8| moves & (1 << bit) != 0;
    let body = || full(life::CELL_WIDTH, sheets::CELL_HEIGHT);
    Wardrobe {
        cutout: full(220, 420),
        stand: stand_.then(|| full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
        perch: perch_.then(|| PerchMasks {
            narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
            wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
        }),
        life: life_.then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
        moves: Moves {
            walk: on(0).then(body),
            dangle: on(1).then(body),
            glitch: on(2).then(body),
            grin: on(3).then(body),
            perch_glitch: on(4),
            perch_blink_glitch: on(5),
            stand_blink_glitch: on(5),
        },
    }
}

/// Les bords de l'écran que touche son image debout : leur normale vers l'extérieur.
fn edges(capri: &Capri) -> Vec<Vec2> {
    let (min, max) = (capri.position(), capri.position() + capri.size());
    let mut touching = Vec::new();
    if min.x <= 0.5 {
        touching.push(Vec2::new(-1.0, 0.0));
    }
    if min.y <= 0.5 {
        touching.push(Vec2::new(0.0, -1.0));
    }
    if max.x >= SCREEN.max().x - 0.5 {
        touching.push(Vec2::new(1.0, 0.0));
    }
    if max.y >= SCREEN.max().y - 0.5 {
        touching.push(Vec2::new(0.0, 1.0));
    }
    touching
}

/// Combien son image debout dépasse de l'écran, au plus d'un côté (0 : entièrement dedans).
fn outside(capri: &Capri) -> f32 {
    beyond_screen(capri.position(), capri.position() + capri.size())
}

/// Combien ce qu'on voit d'elle dépasse de l'écran : guettant, tout ce qui se voit d'elle
/// (`Look::visible` : sa part derrière la fenêtre ne se dessine pas ; pas la place de son bandeau,
/// plus étroite) ; sinon son image debout.
fn outside_seen(capri: &Capri, look: &Look) -> f32 {
    if capri.lurking().is_some() {
        let seen = look.visible(capri);
        return beyond_screen(seen.min, seen.max());
    }
    outside(capri)
}

/// Combien le rectangle de `min` à `max` dépasse de l'écran, au plus d'un côté.
fn beyond_screen(min: Vec2, max: Vec2) -> f32 {
    [SCREEN.min.x - min.x, SCREEN.min.y - min.y, max.x - SCREEN.max().x, max.y - SCREEN.max().y]
        .into_iter()
        .fold(0.0, f32::max)
}

/// Les bords de l'écran au-delà desquels dépasse son image debout, de coin haut gauche `at` et de
/// taille `size` : leur normale vers l'extérieur.
fn beyond(at: Vec2, size: Vec2) -> Vec<Vec2> {
    let (min, max) = (at, at + size);
    let mut out = Vec::new();
    if min.x < SCREEN.min.x - 0.5 {
        out.push(Vec2::new(-1.0, 0.0));
    }
    if min.y < SCREEN.min.y - 0.5 {
        out.push(Vec2::new(0.0, -1.0));
    }
    if max.x > SCREEN.max().x + 0.5 {
        out.push(Vec2::new(1.0, 0.0));
    }
    if max.y > SCREEN.max().y + 0.5 {
        out.push(Vec2::new(0.0, 1.0));
    }
    out
}

/// Un vrai curseur est dans l'écran.
fn on_screen(cursor: Vec2) -> Vec2 {
    Vec2::new(
        cursor.x.clamp(SCREEN.min.x + 1.0, SCREEN.max().x - 1.0),
        cursor.y.clamp(SCREEN.min.y + 1.0, SCREEN.max().y - 1.0),
    )
}

/// Le chemin du curseur depuis l'appui jusqu'à la prise (ce que la prise rejoue).
fn trail_length(grab: &capri_core::input::Grab) -> f32 {
    let mut last = grab.at;
    grab.trail.iter().fold(0.0, |length, &(_, cursor)| {
        let step = (cursor - last).length();
        last = cursor;
        length + step
    })
}

/// Le seuil d'une prise, en pixels (`CLICK_SLOP` sur un écran Retina).
const SLOP: f32 = 8.0;

/// Le bureau : ses fenêtres (de la plus en avant à la plus en arrière), le curseur, la case
/// « S'asseoir sur les fenêtres », combien de fois la liste a été lue, et ce que le système dit de la
/// barre des menus et du Dock (`World::work_area`).
struct Desk {
    windows: Vec<Seen>,
    cursor: Option<Vec2>,
    perch: bool,
    reads: usize,
    work: Option<Rect>,
}

/// Ce que laissent la barre des menus et le Dock, selon la vie : rien de dit (ailleurs que sur
/// macOS), le Dock en bas, masqué, à gauche ; ou une bande trop basse pour ce qui se voit d'elle
/// (aucun bord de l'écran où guetter : sa vie d'avant, debout en bas de l'écran, et sa marche).
const WORKS: [Option<Rect>; 5] = [
    None,
    Some(Rect::new(Vec2::new(0.0, 66.0), Vec2::new(3024.0, 1758.0))),
    Some(Rect::new(Vec2::new(0.0, 66.0), Vec2::new(3024.0, 1898.0))),
    Some(Rect::new(Vec2::new(150.0, 66.0), Vec2::new(2874.0, 1898.0))),
    Some(Rect::new(Vec2::new(0.0, 800.0), Vec2::new(3024.0, 100.0))),
];

/// La part de l'écran où elle guette depuis ses bords, à la hauteur `height`.
fn area(desk: &Desk, height: f32) -> Rect {
    perch::edge_area(SCREEN, desk.work, height)
}

impl World for Desk {
    fn screen(&self) -> Rect {
        SCREEN
    }
    fn cursor(&self) -> Option<Vec2> {
        self.cursor
    }
    fn work_area(&self) -> Option<Rect> {
        self.work
    }
    fn perch_allowed(&self) -> bool {
        self.perch
    }
    fn seen(&mut self, _stature: Stature) -> Option<Vec<Seen>> {
        self.reads += 1;
        Some(self.windows.clone())
    }
    fn recheck(&mut self, capri: &mut Capri, stature: Stature, lurking: Option<LurkStature>) {
        ride(capri, self, stature, lurking);
    }
}

/// Posée, elle suit sa fenêtre ou la quitte, comme `perch_view` (à chaque pas : sa cadence ne
/// change rien à ce qui est vérifié ici) ; guettant, par la même veille que `perch_view`
/// (`perch::Watch::flank`, une neuve, qui relit tout de suite) : derrière une fenêtre, d'après la
/// liste et la case « S'asseoir » ; depuis un bord de l'écran, d'après l'écran seulement.
fn ride(capri: &mut Capri, desk: &Desk, stature: Stature, lurking: Option<LurkStature>) {
    if let Some(lurk) = capri.lurking() {
        let Some(lurking) = lurking else { return capri.take_off() };
        let area = || area(desk, stature.height);
        let windows = || Some(desk.windows.clone());
        match perch::Watch::new()
            .flank(lurk.spot, 0.0, false, 1.0, SCREEN, area, lurking, desk.perch, windows)
        {
            perch::Kept::Follows(lurk) => capri.ride_flank(lurk),
            perch::Kept::Waiting => unreachable!("une veille neuve relit tout de suite"),
            perch::Kept::Lost(_) | perch::Kept::Off => capri.take_off(),
        }
        return;
    }
    let Some(spot) = capri.perched() else { return };
    if !desk.perch {
        return capri.take_off();
    }
    match perch::follow(&desk.windows, SCREEN, stature, spot) {
        Ok(perch) => capri.ride(perch),
        Err(_) => capri.take_off(),
    }
}

fn carried(capri: &Capri) -> bool {
    matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. })
}

/// Le petit hasard des gestes, à part de celui de sa vie.
struct Dice(Rng);

impl Dice {
    fn chance(&mut self, one_in: u64) -> bool {
        self.0.next_u64().is_multiple_of(one_in)
    }
    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.0.unit() as f32
    }
    fn below(&mut self, n: usize) -> usize {
        (self.0.next_u64() % n as u64) as usize
    }
}

/// Ce que les vies ont exercé, pour s'assurer que l'essai passe bien par chaque chemin.
#[derive(Debug, Default)]
struct Tally {
    /// Le lot 7 : ses changements de côté (en prenant une place, pour parler), des pas dessinée
    /// tournée (debout, assise, allongée), ses planches assises ordinaires lâchées et rechargées.
    side_changes: usize,
    side_talks: usize,
    turned_standing: usize,
    turned_seated: usize,
    turned_lying: usize,
    ordinary_perch_released: usize,
    to_ledge: usize,
    to_floor: usize,
    stays: usize,
    arrived: usize,
    arrived_seated: usize,
    arrived_lost: usize,
    refused: usize,
    turned_back: usize,
    hidden_on_the_way: usize,
    grabbed_appearing: usize,
    /// Des pas où elle se balançait, où l'on se parlait, où le curseur était sur elle.
    grooving: usize,
    talking: usize,
    hovered: usize,
    /// Des gestes qui lui ont fait quitter son bord.
    touched_off: usize,
    /// Des clics (et ceux qui ont joué un geste), des fins de tour de Claude Code (et ses
    /// sourires), des fois où elle s'est relevée, des éclats d'elle-même.
    clicks: usize,
    clicked: usize,
    turn_ends: usize,
    cheers: usize,
    rises: usize,
    fidgets: usize,
    /// Des pas où elle pendait, où elle marchait ; ses marches, arrêtées en chemin ou non.
    dangling: usize,
    walking: usize,
    walks: usize,
    halted: usize,
    /// Des prises pendant un geste, pendant sa marche ; des fois où on lui parlait pendant un geste.
    grabbed_in_gesture: usize,
    grabbed_walking: usize,
    talked_in_gesture: usize,
    /// Ses marches allées au bout ; des pas tenue, loin des bords, où sa mèche s'est rapprochée ;
    /// des pas où elle s'est éloignée d'un bord avec le curseur.
    walks_arrived: usize,
    gliding: usize,
    off_an_edge: usize,
    /// Des prises nées d'un appui (par le pas, par le relâchement), des relâchements perdus, et des
    /// clics qui l'ont lâchée.
    grabs_by_step: usize,
    grabs_by_release: usize,
    stuck: usize,
    unstuck: usize,
    /// Ses intros jouées par elle : commencées (par intro), jouées jusqu'au bout, coupées (on la
    /// cache, on lui parle, on l'attrape) ; « Voir une intro » demandé, servi, refusé, et revenue
    /// sur ses pas avant l'intro.
    performed: [usize; 3],
    /// Le film : joué jusqu'au bout (l'entrée suit), coupé en la cachant, en lui parlant ; et
    /// joué pour « Voir une intro ».
    films: usize,
    film_cut_hidden: usize,
    film_cut_talked: usize,
    encore_films: usize,
    played: usize,
    cut_hidden: usize,
    cut_talked: usize,
    cut_grabbed: usize,
    cut_resized: usize,
    encores: usize,
    encores_started: usize,
    encores_refused: usize,
    encores_turned_back: usize,
    /// Des prises sans saut alors qu'elle dépassait de l'écran, des pas tenue en partie dehors où sa
    /// mèche s'est rapprochée, des pas hors d'une intro en partie dehors, des pas de marche entamés
    /// au-delà du bord droit.
    grabbed_outside: usize,
    gliding_outside: usize,
    outside: usize,
    walked_in: usize,
    /// Son repos : des moments où personne ne s'occupe d'elle ; allongée, endormie (allongée,
    /// debout), relevée d'elle-même, réveillée d'elle-même debout, réveillée par quelqu'un (dont
    /// Claude Code) ; des pas allongée, endormie ; son bord parti sous elle allongée, cachée
    /// allongée, attrapée allongée ou endormie, ses planches attendues, jamais venues, en échec.
    calm: usize,
    lay_downs: usize,
    dozes_lying: usize,
    dozes_standing: usize,
    sit_ups: usize,
    woke_alone: usize,
    woken: usize,
    woken_by_claude: usize,
    lying_steps: usize,
    asleep_steps: usize,
    ledge_gone_lying: usize,
    hidden_lying: usize,
    grabbed_resting: usize,
    waited_for_sheets: usize,
    sheets_failed: usize,
    /// Son repos allongée arrêté sans qu'on s'occupe d'elle (plus la place, plus posée).
    unsettled: usize,
    /// Elle guette : ses départs vers un côté, ses arrivées, des pas sortie, des pas à glisser ; son
    /// côté parti sous elle, cachée, attrapée, parlée en guettant, décochée ou trop grande.
    to_flank: usize,
    lurks: usize,
    lurk_steps: usize,
    glide_steps: usize,
    flank_gone: usize,
    hidden_lurking: usize,
    grabbed_lurking: usize,
    talked_lurking: usize,
    touched_lurking: usize,
    /// Depuis les bords de l'écran : ses départs vers eux, des pas là ; et, sans bord ni côté libre,
    /// ses départs debout et vers un bord de l'écran.
    to_edge: usize,
    edges_by_side: [usize; 2],
    edge_steps: usize,
    floor_with_edges: usize,
    floor_with_sides: usize,
    edge_with_edges: usize,
    /// Sa timidité : le curseur approché d'elle (sur elle, à côté), ses dérobades (vers ailleurs, ou
    /// là même, après avoir attendu derrière son bord), des pas à attendre, des prises pendant
    /// qu'elle se retire, et des dérobades refusées faute de le pouvoir (le curseur sur elle, à dire
    /// ou à montrer, déjà deux fois).
    approached: usize,
    dodges: usize,
    dodges_again: usize,
    lying_low_steps: usize,
    grabbed_retreating: usize,
    near_but_calm: usize,
    /// Sa plus longue suite de dérobades (le lot 17 : jamais plus que son niveau n'en permet).
    dodge_streak_most: usize,
    /// Sa téléportation : des pas où elle se défait ou se refait dans un glitch ; ses trajets d'un
    /// bord où elle est assise à un autre, dans un glitch et par les dessins de son artiste ; ses
    /// trajets dans un glitch cachée, ou parlée, en chemin.
    glitch_steps: usize,
    seated_glitch: usize,
    seated_drawn: usize,
    glitch_hidden: usize,
    glitch_turned: usize,
    /// Claude Code : ses appels, et ce qu'elle en a fait (venue, déjà là, trop tôt, retenue, sa vie
    /// décochée, écartée : cachée ou envoyée ailleurs, sans place) ; la fin de ses attentes (avant
    /// ou après cinq minutes) ;
    /// des pas à attendre avec lui ; des commandes qui échouent, et elle qui encaisse, debout,
    /// assise, allongée, guettant ; des pas de son glitch d'erreur.
    calls: usize,
    comes: usize,
    near: usize,
    again: usize,
    /// (et les fois où elle a suivi le curseur)
    follows: usize,
    held: usize,
    off: usize,
    dismissed: usize,
    no_room: usize,
    resumed: usize,
    resumed_long: usize,
    staying_steps: usize,
    /// (et les fois où on l'a posée pendant qu'elle attendait avec lui : une arrivée)
    put_down: usize,
    failures: usize,
    jolts: usize,
    jolts_by_pose: [usize; 4],
    jolt_steps: usize,
    /// Son élan (le lot 12) : des pas penchée, dont en vol ; des pas comparés au précédent ; le plus
    /// grand changement d'un pas au suivant (en degrés) ; des prises penchée ; des pas où son élan
    /// devait être retombé, et l'était.
    tilted_steps: usize,
    tilted_flying: usize,
    tilt_compared: usize,
    tilt_largest_step: f32,
    /// (et des coupes franches d'un dessin à un autre, de silhouettes différentes, près d'un bord,
    /// qui ont changé son inclinaison de plus)
    tilt_cuts: usize,
    /// (des pas comparés au plus près : en vol)
    tilt_strict: usize,
    /// En vol, ce que la place près d'un bord a changé son inclinaison d'un pas à l'autre, au plus,
    /// en plus de son élan (en degrés).
    flight_cut_most: f32,
    grabbed_tilted: usize,
    settled_checks: usize,
    /// On la caresse (le lot 15) : des va-et-vient commencés ; des pas où le curseur était sur ses
    /// cheveux ; des caresses reconnues, et ce qu'elle en a fait (elle sourit, ferme les yeux assise,
    /// allongée ; rien, dont endormie) ; des prises pendant un va-et-vient.
    strokings: usize,
    hair_steps: usize,
    caresses: usize,
    caress_grins: usize,
    caress_seated: usize,
    caress_lying: usize,
    caress_refused: usize,
    caress_asleep: usize,
    grabbed_stroking: usize,
    /// L'état des boutons du système demandé (pendant un va-et-vient), dont pendant un glissé commencé
    /// ailleurs ; les lignes du journal.
    buttons_asked: usize,
    dragged_elsewhere: usize,
    journal_lines: usize,
}

/// Un va-et-vient du curseur sur ses cheveux (le lot 15), à partir de l'instant `from` : `passages`
/// passages de `each` secondes, de `amplitude` de chaque côté du milieu de ses cheveux (suivi à chaque
/// pas, là où elle est dessinée) ; `crossing` : un passage, puis le curseur s'en va.
struct Stroking {
    from: f64,
    each: f64,
    passages: u32,
    amplitude: f32,
    crossing: bool,
}

impl Stroking {
    fn until(&self) -> f64 {
        self.from + self.each * f64::from(self.passages)
    }

    /// Où est le curseur à l'instant `now`, de part et d'autre de `hair`.
    fn at(&self, now: f64, hair: Vec2) -> Vec2 {
        let phase = ((now - self.from) / self.each).max(0.0);
        let k = phase.floor();
        let f = (phase - k) as f32;
        let s = if (k as u64).is_multiple_of(2) { -1.0 + 2.0 * f } else { 1.0 - 2.0 * f };
        hair + Vec2::new(self.amplitude * s, 0.0)
    }
}

/// Le milieu de ses cheveux, là où elle est dessinée (penchée comme elle) : au-dessus du haut de ses
/// yeux dans son dessin (ses masques d'essai sont pleins : toute sa case) ; `None` sur un dessin sans
/// yeux mesurés.
fn hair_point(look: &Look, capri: &Capri) -> Option<Vec2> {
    if look.is_gone() {
        return None;
    }
    let picture = look.picture(capri);
    let (u, line) = match picture.drawing {
        Drawing::Stand(_) => (0.5, stand::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32),
        Drawing::Perch(_) => (0.5, sheets::EYES.0.1 as f32 / sheets::CELL_HEIGHT as f32),
        Drawing::Lie(_) => (0.35, lie::EYES.0.1 as f32 / lie::CELL_HEIGHT as f32),
        _ => return None,
    };
    let p = picture.rect.min + Vec2::new(picture.rect.size.x * u, picture.rect.size.y * line * 0.5);
    Some(match (picture.lean, picture.tilt) {
        (Some(lean), _) => lean.turned(p),
        (None, Some(tilt)) => tilt.turned(p),
        (None, None) => p,
    })
}

/// Une entrée est-elle possible avec ses planches ?
fn possible(entry: &Entry, look: &Look, capri: &Capri) -> bool {
    match entry.play {
        Play::Plain => true,
        Play::Act(act) => look.can_perform(act, capri),
    }
}

/// Ce que la suite a fait en commençant son entrée (`Suite::begin_entry`, par `Suite::film_over`
/// ou directement, comme l'app) : jouée par elle, on la suit (sa place, `place`, prise juste
/// avant) ; « se matérialise », la suite est finie. Une entrée possible n'est jamais refusée.
fn entry_begun(
    suite: &Suite,
    look: &Look,
    place: Vec2,
    frame: u64,
    performing: &mut Option<(Act, u64, Vec2, bool)>,
    tally: &mut Tally,
) -> Result<(), String> {
    match suite.entry().play {
        Play::Act(act) if suite.part() == Part::Entry && look.is_performing() => {
            tally.performed[act_index(act)] += 1;
            *performing = Some((act, 0, place, false));
        }
        Play::Plain if suite.is_over() && suite.entry_end() == Some(End::Played { shown: 0 }) => {}
        _ => {
            return Err(format!(
                "image {frame} : l'entrée {:?} : {:?}",
                suite.entry().key,
                suite.entry_end()
            ));
        }
    }
    Ok(())
}

/// L'entrée qu'elle jouait a fini par `end` : la suite aussi (`Suite::entry_over`, comme l'app).
fn suite_over(
    suite: &mut Option<Suite>,
    end: End,
    look: &mut Look,
    capri: &mut Capri,
    frame: u64,
) -> Result<(), String> {
    let Some(playing) = suite.take() else {
        return Err(format!("image {frame} : une entrée finie hors d'une suite"));
    };
    let mut playing = playing;
    playing.entry_over(end, look, capri, frame);
    if !playing.is_over() || playing.entry_end() != Some(end) {
        return Err(format!("image {frame} : l'entrée finie ({end:?}), et la suite {playing:?}"));
    }
    if playing.hides() && !look.is_gone() {
        return Err(format!("image {frame} : l'entrée coupée en la cachant, et pas cachée"));
    }
    Ok(())
}

/// L'indice d'une intro jouée par elle, pour le décompte.
fn act_index(act: Act) -> usize {
    Act::ALL.iter().position(|&each| each == act).unwrap_or(0)
}

/// Une vie : `seed` pour ses gestes et sa vie ; `caresses` : on la caresse aussi (le lot 15 : des
/// va-et-vient du curseur sur ses cheveux, mêlés à ses gestes ; sans eux, chaque vie est exactement
/// celle d'avant le lot). Rend une empreinte de ce qui s'est passé, ou ce qui n'a pas tenu.
fn live(
    seed: u64,
    dressed: (bool, bool, bool, u8),
    caresses: bool,
    sides: Option<bool>,
    tally: &mut Tally,
) -> Result<u64, String> {
    live_shy(seed, dressed, caresses, sides, Shyness::Normal, tally)
}

/// Une vie à ce niveau de timidité (le lot 17 ; [`live`] : normale, celle d'avant le lot).
fn live_shy(
    seed: u64,
    dressed: (bool, bool, bool, u8),
    caresses: bool,
    sides: Option<bool>,
    shyness: Shyness,
    tally: &mut Tally,
) -> Result<u64, String> {
    let mut dice = Dice(Rng::new(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ 0x5eed));
    let mut look = Look::new(wardrobe(dressed), HEIGHTS[2]);
    let rests = dressed.3;
    look.offer(Wants { lying: rests & (1 << 6) != 0, sleeping: rests & (1 << 7) != 0 });
    // ses planches de repos : le plus souvent elles arrivent, plus ou moins vite ; parfois jamais,
    // parfois le chargement échoue
    let arrival = |n: u64| match n % 9 {
        0 => Arrival::Never,
        1 => Arrival::Fails,
        n => Arrival::After(n * 3),
    };
    let mut lying_sheets = Loader::new(arrival(seed));
    let mut sleeping_sheets = Loader::new(arrival(seed / 9 + 4));
    // le lot 7 : une vie sur cinq, une pose sans ses planches tournées ; elles arrivent plus ou moins
    // vite, parfois jamais, ou échouent ; sa pose assise ordinaire, là au lancement, se recharge de
    // même (parfois jamais, ou en échouant) ; debout, elle se tourne ou non (`STANDS_TURNED`)
    let mut sided = sides.map(|stands_turned| {
        look.set_stands_turned(stands_turned);
        let missing = seed % 5;
        look.offer_turned(Turns { stand: missing != 1, perch: missing != 2, lie: missing != 3 });
        Sided {
            stand: Loader::new(arrival(seed / 3 + 2)),
            perch: [Loader::ready(arrival(seed / 11 + 7)), Loader::new(arrival(seed / 5 + 5))],
            lie: Loader::new(arrival(seed / 7 + 3)),
        }
    });
    let sides = sides.is_some();
    let mut steps = 0u64;
    // personne ne s'occupe d'elle pendant tant de pas encore (le temps passe alors vite)
    let mut alone = 0u64;
    // depuis quand elle est allongée, endormie debout (en secondes)
    let mut lain_at: Option<f64> = None;
    let mut dozing_at: Option<f64> = None;
    let mut capri = Capri::new(look.standing_size(), SCREEN, Vec2::new(2400.0, 1200.0));
    capri.set_feet(look.standing_feet());
    capri.set_build(look.build());
    capri.set_leave_frames(look.leave_frames());
    // une vie sur trois, des fenêtres qui touchent presque le haut de l'écran : aucun bord, des côtés
    let windows = if seed % 3 == 1 {
        vec![
            Seen { id: 1, rect: Rect::new(Vec2::new(400.0, 30.0), Vec2::new(1000.0, 1800.0)) },
            Seen { id: 2, rect: Rect::new(Vec2::new(1700.0, 60.0), Vec2::new(900.0, 1700.0)) },
        ]
    } else {
        vec![
            Seen { id: 1, rect: Rect::new(Vec2::new(300.0, 900.0), Vec2::new(1400.0, 900.0)) },
            Seen { id: 2, rect: Rect::new(Vec2::new(1500.0, 700.0), Vec2::new(1200.0, 1000.0)) },
        ]
    };
    let mut desk = Desk {
        windows,
        cursor: Some(Vec2::new(100.0, 100.0)),
        perch: true,
        reads: 0,
        work: WORKS[(seed / 3 % 5) as usize],
    };
    // une vie sur sept, à sa taille d'origine, un seul bord de l'écran où elle tient (celui de sa pose la
    // plus étroite), trop court pour aller plus loin le long de lui : timide, elle n'a nulle part
    // ailleurs où ressortir
    if seed % 7 == 6 {
        let need = capri_core::look::lurking_stature(HEIGHTS[2]);
        let (thin, wide) = (need.right.right, need.left.left);
        let reach = if thin < wide { need.right } else { need.left };
        let tall = reach.up + reach.down + (2.0 * perch::CORNER + 0.5 * capri_core::roam::HOP) * HEIGHTS[2];
        desk.work = Some(Rect::new(Vec2::new(0.0, 500.0), Vec2::new((thin + wide) / 2.0, tall)));
    }
    let mut next_id = 3;
    let mut roamer = Roamer::new(seed, 0.0, true);
    roamer.set_shyness(shyness);
    let mut moving = false;
    let (mut hidden, mut talking, mut music) = (false, false, false);
    // elle a quelque chose à dire ou à montrer (au-dessus de sa tête, ou qui l'attend)
    let mut showing = false;
    // ses dérobades (leurs heures) ; depuis quand le curseur est près d'elle sans être dessus ; sa
    // dernière dérobade sans autre place
    let mut dodged: Vec<f64> = Vec::new();
    let mut near_since: Option<f64> = None;
    let mut again_at: Option<f64> = None;
    // après une dérobade, le curseur la poursuit un moment : il revient près d'elle dès qu'elle ressort
    let mut chasing = false;
    // sa téléportation : l'image où ce qui l'a fait commencer (un départ, une arrivée, revenir sur
    // ses pas, la cacher ou la montrer, un nouveau glitch) a eu lieu, et sa graine ; en train
    // d'arriver au bout d'un trajet ; la façon du trajet en cours d'un bord à un autre
    let mut glitch_anchor = 0u64;
    let mut glitch_seed: Option<u64> = None;
    let mut arriving_trip = false;
    let mut seated_trip: Option<Way> = None;
    // Claude Code : une session attend-elle l'utilisateur ; l'heure de sa dernière venue près du
    // curseur ; l'heure de sa dernière erreur encaissée
    let mut claude_waits = false;
    // depuis quand il attend sans interruption (une réponse à un appel n'arrive pas avant
    // `summon::WAITS_AT_LEAST`)
    let mut waiting_since: Option<f64> = None;
    // l'heure de sa dernière arrivée près du curseur (`FOLLOW_EVERY`), son lâcher pendant qu'elle
    // attend avec lui compris ; l'heure de ce lâcher ; depuis quand le curseur est loin d'elle pendant
    // qu'elle attend avec lui (`FOLLOW_AFTER`) ; l'heure où un geste de l'utilisateur (cachée,
    // « Changer de place » ; plus une prise, depuis le 9 décembre 2026) l'a écartée de cette attente ;
    // et si elle était tenue ou en vol au pas précédent de sa vie
    let mut last_arrival: Option<f64> = None;
    let mut put_at: Option<f64> = None;
    let mut far_since: Option<f64> = None;
    let mut dismissed_at: Option<f64> = None;
    let mut carried_seen = false;
    let mut last_jolt: Option<u64> = None;
    // on la caresse : le va-et-vient en cours, sa reconnaissance (comme l'app), sa dernière réaction,
    // un hasard à part pour ses va-et-vient, et un appui commencé pendant l'un d'eux
    let mut stroking: Option<Stroking> = None;
    let mut touch = Touch::new();
    // un glissé commencé dans une autre app pendant le va-et-vient en cours (le système dit un bouton
    // enfoncé ; l'app n'en sait rien d'elle-même)
    let mut dragging_elsewhere = false;
    let mut last_caress: Option<u64> = None;
    let mut feel = Dice(Rng::new(seed ^ 0x00ca_7e55));
    let mut pressed_stroking = false;
    let mut frame = 0u64;
    capri.step(0.0, frame);
    // une vie commence par la suite de l'intro : le film, quand ses images sont là (deux vies sur
    // trois), puis une entrée, chacune à son tour selon la graine (« se matérialise » si ses
    // planches ne la permettent pas) ; une sur cinq est coupée en la cachant tout de suite : partie
    // d'un coup, sans s'être jamais montrée (`Running::end_intro`, `Look::hide_unseen`,
    // `Look::vanish`). Le film se joue sans elle : ensuite, l'entrée
    let with_film = seed % 3 != 2;
    let opening = &intro::LIST[(seed / 5) as usize % intro::LIST.len()];
    let opening = if possible(opening, &look, &capri) { opening } else { intro::plain() };
    let mut shown_last = Some(opening.key);
    // l'entrée qu'elle joue : laquelle, depuis combien de pas, sa place, et si sa taille a changé
    // entre-temps
    let mut performing: Option<(Act, u64, Vec2, bool)> = None;
    // la suite qui se joue (`Running::intro`, par les mêmes méthodes que l'app) ; et le film :
    // l'image d'animation où il finit
    let mut suite = Some(Suite::new(opening, with_film, true));
    let mut film: Option<u64> = None;
    // combien elle dépassait de l'écran au pas précédent (hors d'une intro qu'elle joue)
    let mut last_out: Option<f32> = None;
    // depuis combien de pas elle glisse de derrière une fenêtre, ou s'y retire, vers où, et de quel
    // côté
    let mut gliding_for = 0u64;
    let mut glide_to: Option<(f32, perch::FlankSpot)> = None;
    if let Some(launch) = suite.as_mut() {
        if with_film {
            if seed % 5 == 4 {
                // cachée pendant le film : ni entrée, ni rien
                let cut = End::Cut { why: intro::Cut::Hidden, at: None };
                if launch.film_over(cut, &mut look, &mut capri, frame) != Some(After::Hidden)
                    || !look.is_gone()
                {
                    return Err("le film coupé en la cachant au lancement, et pas cachée".to_owned());
                }
                tally.film_cut_hidden += 1;
            } else {
                film = Some(frame + intro::FILM.frames());
            }
        } else if seed % 5 == 4 && opening.play == Play::Plain {
            // cachée tout de suite : partie d'un coup, sans s'être montrée
            launch.record_entry(End::Cut { why: intro::Cut::Hidden, at: None });
            look.hide_unseen(&mut capri, frame);
        } else {
            let place = capri_place(&capri);
            launch.begin_entry(&mut look, &mut capri, frame);
            entry_begun(launch, &look, place, frame, &mut performing, tally)?;
            if seed % 5 == 4 {
                look.vanish(&mut capri, frame);
            }
        }
    }
    if suite.as_ref().is_some_and(Suite::is_over) {
        suite = None;
    }
    if seed % 5 == 4 {
        hidden = true;
    }
    // « Voir une intro » demandé : celle qui se jouera une fois effacée
    let mut encore: Option<&'static Entry> = None;
    // depuis quand elle n'est pas là, montrée ; depuis quand on l'a cachée
    let mut away_since: Option<u64> = None;
    let mut toggled_at = 0u64;
    let mut decisions = 0usize;
    // « Changer de place » demandé et pas encore servi ; sa dernière arrivée debout en bas de l'écran
    let mut asked = false;
    let mut floor_arrival: Option<f64> = None;
    // sa dernière arrivée sur un côté, tant qu'elle y guette (son côté perdu, oubliée)
    let mut lurk_arrival: Option<f64> = None;
    // sa marche en cours : combien de pas de la boucle elle dure (chacun avance son corps d'un
    // vingt-quatrième de seconde, même quand le temps passe par à-coups), et d'où elle est partie
    let mut walk: Option<(u64, f32, f32)> = None;
    // une vie sur trois laisse ses marches aller au bout : rien ne la dérange pendant qu'elle marche
    let calm_life = seed.is_multiple_of(3);
    // sa marche dérangée quand même : un appui commencé avant qu'elle parte, devenu une prise en chemin
    let mut walk_disturbed = false;
    // la main ; l'appui en cours : quand le relâcher, et de combien le curseur bouge à chaque pas ;
    // le relâchement perdu (son menu ouvert pendant qu'on la tenait) : elle reste tenue
    let mut hand = Hand::new();
    let mut pressing: Option<(f64, Vec2)> = None;
    let mut stuck = false;
    // le curseur au pas précédent
    let mut last_cursor: Option<Vec2> = None;
    // son inclinaison dessinée à la fin du pas précédent (debout, ni guettant ni dans un glitch), et
    // ce qui l'a changée d'un coup depuis (une prise, une nouvelle taille, cachée ou montrée) ; depuis
    // combien de pas rien ne la bouscule (ni prise, ni lancer, ni sa posture ou son balancement qui
    // changent)
    let mut last_tilt: Option<(u64, f32, f32, bool)> = None;
    // la dernière inclinaison et la dernière place dont on a vérifié qu'aucune bande ne va plus loin
    // dehors (au repos, elles ne changent qu'un dessin de son flottement sur six)
    let mut checked: Option<(Tilt, Rect)> = None;
    let mut tilt_reset = false;
    // prise penchée debout : de combien son corps a pu bouger en se redressant (ce que son image peut
    // dépasser de l'écran de plus au pas suivant)
    let mut redressed = 0.0f32;
    let mut calm_tilt = 0u64;
    let mut last_lean: Option<(std::mem::Discriminant<Stance>, bool)> = None;
    let mut print = DefaultHasher::new();
    let mut story: Vec<String> = Vec::new();
    let fail = |what: String, story: &[String]| {
        Err(format!("{what} ; derniers gestes : {:?}", &story[story.len().saturating_sub(10)..]))
    };

    // le lot 7 : sa place à la fin du pas précédent
    let mut last_place: Option<Place> = None;
    for _ in 0..STEPS {
        steps += 1;
        let told = story.len();
        // le temps passe, par à-coups
        frame += 1 + dice.below(3) as u64;
        if dice.chance(400) {
            frame += 24 * (30 + dice.below(400) as u64);
            story.push(format!("{frame} : le temps passe"));
            // ce qui se jouait est fini : ce qui suit est nouveau
            away_since = None;
        }
        // de temps en temps, personne ne s'occupe d'elle pendant longtemps : on ne lui parle plus,
        // la musique s'arrête, et le temps passe à grandes enjambées (5 à 55 s par pas)
        if alone == 0 && !capri.is_held() && pressing.is_none() && !stuck && dice.chance(250) {
            alone = 20 + dice.below(140) as u64;
            talking = false;
            music = false;
            tally.calm += 1;
            story.push(format!("{frame} : personne pendant {alone} pas"));
        }
        let quiet_stretch = alone > 0;
        if quiet_stretch {
            alone -= 1;
            frame += 24 * (5 + dice.below(50) as u64);
            away_since = None;
        }
        let now = frame as f64 / 24.0;

        // --- le film de l'intro (`Running::intro_tick`) : elle n'est pas encore là, rien ne
        // s'attrape, sa vie ne bouge pas ; la cacher le coupe net, lui parler aussi ; fini à son
        // heure, l'entrée suit ; ce qui suit, la suite le fait (`Suite::film_over`, comme l'app) ---
        if let (Some(until), Some(playing)) = (film, suite.as_mut()) {
            if look.is_performing() || performing.is_some() || playing.part() != Part::Film {
                return fail(format!("image {frame} : pendant le film, elle joue déjà une entrée"), &story);
            }
            let place = capri_place(&capri);
            if !quiet_stretch && dice.chance(200) {
                film = None;
                hidden = true;
                toggled_at = frame;
                away_since = None;
                let cut = End::Cut { why: intro::Cut::Hidden, at: Some(3) };
                let after = playing.film_over(cut, &mut look, &mut capri, frame);
                if after != Some(After::Hidden) || !look.is_gone() || !playing.is_over() {
                    return fail(format!("image {frame} : cachée pendant le film, et {after:?}"), &story);
                }
                tally.film_cut_hidden += 1;
                story.push(format!("{frame} : cachée pendant le film"));
            } else if !quiet_stretch && dice.chance(200) {
                film = None;
                talking = true;
                away_since = None;
                let cut = End::Cut { why: intro::Cut::Talked, at: Some(3) };
                let after = playing.film_over(cut, &mut look, &mut capri, frame);
                if after != Some(After::Here) || !playing.is_over() || playing.entry_end().is_some() {
                    return fail(
                        format!("image {frame} : on lui parle pendant le film, et {after:?}"),
                        &story,
                    );
                }
                roamer.came_back(now, &capri);
                asked = false;
                tally.film_cut_talked += 1;
                story.push(format!("{frame} : on lui parle pendant le film"));
            } else if frame >= until {
                film = None;
                away_since = None;
                tally.films += 1;
                story.push(format!("{frame} : le film fini, l'entrée {}", playing.entry().key));
                if playing.film_over(End::Played { shown: 22 }, &mut look, &mut capri, frame)
                    != Some(After::Entry)
                {
                    return fail(format!("image {frame} : le film fini, et pas d'entrée"), &story);
                }
                if let Err(what) = entry_begun(playing, &look, place, frame, &mut performing, tally) {
                    return fail(what, &story);
                }
                if playing.is_over() {
                    roamer.came_back(now, &capri);
                    asked = false;
                }
            }
            if playing.is_over() {
                suite = None;
            }
            // le film fait partie de l'intro : ce qu'elle dépassait de l'écran avant ne compte plus ;
            // ni son inclinaison (son entrée la change sans qu'on la voie)
            last_out = None;
            (last_tilt, last_lean, calm_tilt) = (None, None, 0);
            continue;
        }

        // --- entre deux pas : le bureau, les menus, les raccourcis, la souris ---
        // (retirée à attendre qu'il s'éloigne, le curseur reste là le plus souvent)
        if dice.chance(if roamer.is_lying_low() { 150 } else { 20 }) {
            desk.cursor = Some(Vec2::new(dice.between(0.0, 3024.0), dice.between(0.0, 1964.0)));
        }
        if chasing && dice.chance(250) {
            chasing = false;
        }
        if !desk.windows.is_empty() && dice.chance(40) {
            let index = dice.below(desk.windows.len());
            let (dx, dy) = (dice.between(-200.0, 200.0), dice.between(-150.0, 150.0));
            desk.windows[index].rect.min += Vec2::new(dx, dy);
        }
        if !desk.windows.is_empty() && dice.chance(250) {
            let index = dice.below(desk.windows.len());
            desk.windows.remove(index);
            story.push(format!("{frame} : une fenêtre se ferme"));
        }
        if desk.windows.len() < 6 && dice.chance(150) {
            // parfois tout en haut de l'écran, et haute : sans bord, avec des côtés
            let top = dice.chance(3);
            let min = Vec2::new(
                dice.between(-200.0, 2800.0),
                if top { dice.between(0.0, 200.0) } else { dice.between(0.0, 1800.0) },
            );
            let size = Vec2::new(
                dice.between(200.0, 2000.0),
                if top { dice.between(900.0, 1900.0) } else { dice.between(100.0, 1200.0) },
            );
            desk.windows.insert(0, Seen { id: next_id, rect: Rect::new(min, size) });
            next_id += 1;
        }
        if desk.windows.len() > 1 && dice.chance(200) {
            let index = dice.below(desk.windows.len());
            let raised = desk.windows.remove(index);
            desk.windows.insert(0, raised);
        }
        // une vie calme : rien ne la dérange pendant qu'elle marche ; ni quand personne n'est là
        let calm = (calm_life && look.is_walking(&capri)) || quiet_stretch;
        if !calm && dice.chance(120) {
            talking = !talking;
            tally.talked_lurking += usize::from(talking && capri.lurking().is_some() && look.is_here());
            // on lui parle (`App::talk`, `Running::cut_intro`) : l'intro qu'elle joue s'arrête et
            // elle se matérialise ; en train de s'effacer pour une intro, elle revient sur ses pas
            if talking && look.is_performing() {
                look.cut_performance(&mut capri, frame);
                story.push(format!("{frame} : on lui parle pendant son intro"));
                // relevé tout de suite, comme l'app (`Running::cut_intro`), avant qu'une prise au
                // même passage ne la déplace
                if let Some(end) = look.take_performed() {
                    if let Err(what) = performed(end, &mut performing, &look, &capri, hidden, tally) {
                        return fail(format!("image {frame} : {what}"), &story);
                    }
                    if let Err(what) = suite_over(&mut suite, end, &mut look, &mut capri, frame) {
                        return fail(what, &story);
                    }
                    roamer.came_back(now, &capri);
                    asked = false;
                    away_since = None;
                }
            }
            if talking && encore.is_some() && look.is_bowing_out() {
                look.turn_back(&mut capri, frame);
                encore = None;
                tally.encores_turned_back += 1;
                story.push(format!("{frame} : on lui parle avant son intro"));
            }
        }
        if !calm && dice.chance(150) {
            music = !music;
        }
        // (quelques secondes de temps en temps : la ligne de Claude Code, un message de l'app)
        if !calm && dice.chance(if showing { 40 } else { 300 }) {
            showing = !showing;
        }
        // le Dock apparaît, disparaît, change de côté (pas dans les vies à un seul bord)
        if !calm && seed % 7 != 6 && dice.chance(400) {
            desk.work = WORKS[dice.below(WORKS.len())];
            story.push(format!("{frame} : le Dock change"));
        }
        // guettant, le curseur s'approche d'elle : à côté de ce qui se voit d'elle (moins que `SHY`), ou
        // dessus
        if !calm && capri.lurking().is_some() && look.is_here() && dice.chance(if chasing { 2 } else { 10 }) {
            let seen = look.visible(&capri);
            let mid = seen.min + seen.size * 0.5;
            let gap = dice.between(0.05, 0.95) * SHY * look.stature().height;
            // (poursuivie, le curseur la serre de près sans aller sur elle, le plus souvent)
            let at = match dice.below(if chasing { 12 } else { 5 }) {
                0 => mid,
                1 => Vec2::new(seen.min.x - gap, mid.y),
                2 => Vec2::new(mid.x, seen.min.y - gap),
                3 => Vec2::new(mid.x, seen.max().y + gap),
                _ => Vec2::new(seen.max().x + gap, mid.y),
            };
            desk.cursor = Some(on_screen(at));
            tally.approached += 1;
        }
        // un va-et-vient du curseur sur ses cheveux (le lot 15), de toutes sortes : assez de passages,
        // trop peu, un tremblement, un passage qui traverse ; un à la fois, pas pendant qu'on la tient
        // ni pendant un appui
        if caresses
            && stroking.is_none()
            && !calm
            && !hidden
            && pressing.is_none()
            && !capri.is_held()
            && look.is_here()
            && hair_point(&look, &capri).is_some()
            // (plus souvent sur son bord, où elle est moins souvent libre : la musique, ses éclats ;
            // et plus encore allongée ou endormie, plus rares)
            && feel.chance(match look.rest() {
                Rest::Lying | Rest::Asleep { .. } => 3,
                _ if look.is_seated(&capri) => 6,
                _ => 30,
            })
        {
            // des passages de 0,6 à 3 demi-tours de long de chaque côté : sur ses cheveux, ou au-delà, dans
            // la marge autour d'eux
            let turn = caress::TURN * look.stature().height;
            let each = f64::from(feel.between(0.2, 1.0));
            let (passages, amplitude, crossing) = match feel.below(6) {
                0..=2 => (5 + feel.below(6) as u32, turn * feel.between(0.6, 3.0), false),
                3 => (1 + feel.below(3) as u32, turn * feel.between(0.6, 3.0), false),
                4 => (12, turn * feel.between(0.05, 0.4), false),
                _ => (1, turn * feel.between(0.6, 3.0), true),
            };
            dragging_elsewhere = feel.chance(8);
            stroking = Some(Stroking { from: now, each, passages, amplitude, crossing });
            tally.strokings += 1;
            story.push(format!("{frame} : un va-et-vient ({passages} passages, {amplitude} px)"));
        }
        if let Some(session) = &stroking {
            if now >= session.until() || hidden || capri.is_held() {
                // il traverse, puis s'en va
                if session.crossing {
                    desk.cursor = Some(Vec2::new(feel.between(0.0, 3024.0), feel.between(0.0, 1964.0)));
                }
                stroking = None;
                dragging_elsewhere = false;
            } else if let Some(hair) = hair_point(&look, &capri) {
                desk.cursor = Some(on_screen(session.at(now, hair)));
                // un appui pendant le va-et-vient : le plus souvent une prise (tenu plus longtemps qu'un
                // clic), parfois un clic
                if pressing.is_none()
                    && feel.chance(25)
                    && let Some(cursor) = desk.cursor
                    && look.is_over(&capri, cursor)
                {
                    hand.press(cursor, now);
                    touch.press();
                    pressed_stroking = true;
                    let held_for = if feel.chance(4) { 0.0 } else { 0.4 };
                    pressing = Some((now + held_for, Vec2::ZERO));
                    stroking = None;
                    story.push(format!("{frame} : un appui pendant un va-et-vient"));
                }
            }
        }
        // « S'asseoir sur les fenêtres » (`App::toggle_perch` : `perch_view::set_enabled`, puis
        // `roam_view::touched`)
        if !calm && dice.chance(500) {
            desk.perch = !desk.perch;
            // la règle de l'app (`Capri::leave_windows`) : un bord, un côté de fenêtre, jamais un bord
            // de l'écran
            let lurked = capri.lurking().is_some_and(|lurk| lurk.spot.window().is_some());
            let was = capri.perched().is_some() || lurked;
            let on_edge = capri.lurking().filter(|lurk| lurk.spot.window().is_none());
            if !desk.perch {
                let left = capri.leave_windows();
                if left.is_some() != was {
                    return fail(format!("image {frame} : décochée, {left:?}"), &story);
                }
            }
            if on_edge.is_some() && capri.lurking() != on_edge {
                return fail(format!("image {frame} : décochée, elle a quitté son bord de l'écran"), &story);
            }
            roamer.touched(now, &capri);
            if was && capri.perched().is_none() && capri.lurking().is_none() {
                tally.touched_off += 1;
                tally.touched_lurking += usize::from(lurked);
                if (roamer.next() - (now + BY_HAND.min)).abs() > 1e-6 {
                    return fail(
                        format!("image {frame} : décochée, elle repartira à {}", roamer.next()),
                        &story,
                    );
                }
            }
            story.push(format!("{frame} : s'asseoir sur les fenêtres {}", desk.perch));
        }
        if !calm && dice.chance(600) {
            roamer.set_enabled(!roamer.is_enabled(), now);
            // décochée, elle n'attend plus avec lui, ni n'en est écartée : recochée, elle repart de zéro
            if !roamer.is_enabled() {
                dismissed_at = None;
            }
        }
        // cacher, montrer (`App::toggle_hidden`, `Running::vanish`, `Running::come_back`)
        if !calm && dice.chance(200) {
            hidden = !hidden;
            toggled_at = frame;
            away_since = None;
            glitch_anchor = frame;
            tilt_reset = true;
            arriving_trip = false;
            seated_trip = None;
            if hidden {
                hand.cancel();
                pressing = None;
                if look.is_traveling() {
                    tally.hidden_on_the_way += 1;
                }
                tally.glitch_hidden +=
                    usize::from((!look.is_gone()).then(|| look.picture(&capri).glitch).flatten().is_some());
                if matches!(look.rest(), Rest::Lying | Rest::Asleep { lying: true }) {
                    tally.hidden_lying += 1;
                }
                tally.hidden_lurking += usize::from(capri.lurking().is_some());
                look.vanish(&mut capri, frame);
            } else {
                if look.is_gone() {
                    capri.step(0.0, frame);
                    let stature = look.stature();
                    ride(&mut capri, &desk, stature, look.lurk_stature());
                }
                look.appear(&mut capri, frame);
                let waiting = roamer.next();
                roamer.came_back(now, &capri);
                asked = false;
                if roamer.next() < waiting {
                    return fail(format!("image {frame} : revenue, son attente raccourcie"), &story);
                }
            }
            story.push(format!("{frame} : cachée {hidden}"));
        }
        // sa taille (`Running::resize` : `perch_view::resized`, puis `roam_view::touched`) ; pas
        // pendant qu'on la tient (la molette l'ignore alors, et son menu ne s'ouvre pas sous un
        // bouton enfoncé)
        if !calm && !capri.is_held() && dice.chance(300) {
            look.set_height(HEIGHTS[dice.below(HEIGHTS.len())]);
            capri.set_size(look.standing_size());
            tilt_reset = true;

            let stature = look.stature();
            let lurked = capri.lurking().is_some();
            let was = capri.perched().is_some() || lurked;
            ride(&mut capri, &desk, stature, look.lurk_stature());
            look.set_room_to_lie(room_to_lie(&look, &capri, &desk));
            roamer.touched(now, &capri);
            if was && capri.perched().is_none() && capri.lurking().is_none() {
                tally.touched_off += 1;
                tally.touched_lurking += usize::from(lurked);
                if (roamer.next() - (now + BY_HAND.min)).abs() > 1e-6 {
                    return fail(
                        format!("image {frame} : trop grande, elle repartira à {}", roamer.next()),
                        &story,
                    );
                }
            }
            story.push(format!("{frame} : taille"));
        }
        // « Changer de place » (cachée, ou pendant une intro, l'app n'en fait rien)
        if !hidden && !calm && !look.is_performing() && dice.chance(80) {
            roamer.ask();
            asked = true;
            story.push(format!("{frame} : changer de place"));
        }
        // on se parle (`Running::tick` : `Look::set_conversing`, avant son pas)
        look.set_conversing(talking);
        // « Voir une intro » (`App::see_intro` ; cachée, ou une intro en cours, l'app n'en fait rien)
        if !hidden && !calm && encore.is_none() && !look.is_performing() && dice.chance(250) {
            let entry = intro::next(shown_last, |entry| possible(entry, &look, &capri));
            let (here, walking, held) = (look.is_here(), look.is_walking(&capri), carried(&capri));
            let before = (look.is_here(), look.is_traveling(), look.gesture().is_some(), capri.position());
            tally.encores += 1;
            match look.bow_out(&mut capri, frame) {
                Ok(()) => {
                    if !here || talking || walking || held {
                        return fail(format!("image {frame} : « Voir une intro » servi, retenue"), &story);
                    }
                    shown_last = Some(entry.key);
                    encore = Some(entry);
                    away_since = None;
                    story.push(format!("{frame} : voir l'intro {}", entry.key));
                }
                Err(hold) => {
                    tally.encores_refused += 1;
                    let fair = match hold {
                        Hold::Carried => held,
                        Hold::Away => !here,
                        Hold::Talking => talking,
                        Hold::Walking => walking,
                        Hold::Music => false,
                    };
                    let after =
                        (look.is_here(), look.is_traveling(), look.gesture().is_some(), capri.position());
                    if !fair || after != before {
                        return fail(format!("image {frame} : « Voir une intro » refusé : {hold:?}"), &story);
                    }
                }
            }
        }
        // Claude Code (`BannerView::take_signals`), relevé ici, fait juste avant sa vie, comme l'app
        // (`claude::react`, puis `Roamer::hear`) : une session se met à attendre l'utilisateur (un
        // appel ; plus souvent quand personne d'autre ne s'occupe d'elle), l'appelle encore en rafale,
        // ou reprend (plusieurs sessions : il attend encore) ; une commande échoue ; son tour finit
        let (mut called, mut failed, mut turn_end) = (false, false, false);
        if claude_waits {
            if dice.chance(120) {
                claude_waits = false;
                story.push(format!("{frame} : Claude Code n'attend plus"));
            } else if dice.chance(if quiet_stretch { 200 } else { 20 }) {
                called = true;
            }
        } else if dice.chance(match (quiet_stretch, seed % 7 == 6) {
            (true, _) => 40,
            // les vies à un seul bord de l'écran sont faites pour sa timidité sans autre place : à côté
            // du curseur pendant que Claude Code attend, elle n'est pas timide ; elles en voient dix fois
            // moins
            (false, true) => 6000,
            (false, false) => 600,
        }) {
            claude_waits = true;
            called = true;
        }
        if dice.chance(if claude_waits { 40 } else { 120 }) {
            failed = true;
        }
        if dice.chance(150) {
            turn_end = true;
        }
        waiting_since = if claude_waits { waiting_since.or(Some(now)) } else { None };
        // un appui sur elle, là où elle est dessinée, si quelque chose l'attrape (`handle_overlay`) :
        // relâché plus tard, le curseur immobile ou non ; ou appui, glissé et relâchement dans le
        // même passage. Restée tenue sans bouton (son relâchement perdu), un clic la lâche
        if !hidden && !calm && pressing.is_none() && (!capri.is_held() || stuck) && dice.chance(40) {
            let picture = look.picture(&capri);
            // sur la part d'elle qui se voit (une intro peut la mettre en partie hors de l'écran ;
            // guettant, ce qui se voit d'elle est autour de sa tête, dehors)
            let shown = if picture.lean.is_some() { look.shown(&capri) } else { picture.rect };
            let cursor = on_screen(shown.min + shown.size * 0.5);
            if look.is_over(&capri, cursor) {
                hand.press(cursor, now);
                // un appui sur elle (`handle_overlay`) : une caresse en cours ne compte plus
                touch.press();
                stroking = None;
                desk.cursor = Some(cursor);
                let drift = if dice.chance(3) { 12.0 } else { 1.0 };
                let drift = Vec2::new(dice.between(-drift, drift), dice.between(-drift, drift));
                let quick = dice.chance(6);
                pressing = Some((if quick { now } else { now + f64::from(dice.between(0.0, 0.5)) }, drift));
                if quick {
                    desk.cursor = Some(on_screen(cursor + Vec2::new(30.0, -10.0)));
                }
                story.push(format!("{frame} : un appui"));
            }
        }
        // l'appui en cours : le curseur bouge un peu, ou pas ; relâché à son heure
        if let Some((release_at, drift)) = pressing {
            if now < release_at {
                desk.cursor = desk.cursor.map(|c| on_screen(c + drift));
            } else {
                pressing = None;
                touch.press();
                let held = capri.is_held();
                let gesture = look.gesture();
                match hand.release(desk.cursor, now, SLOP, held) {
                    Let::Click => {
                        tally.clicks += 1;
                        if let Some(started) = look.poke(&mut capri, frame) {
                            tally.clicked += 1;
                            if gesture.is_some() {
                                return fail(
                                    format!("image {frame} : {started:?} par-dessus {gesture:?}"),
                                    &story,
                                );
                            }
                            story.push(format!("{frame} : un clic, {}", started.describe()));
                        }
                    }
                    Let::Go => {
                        // un clic sur elle restée tenue : elle est lâchée, sans geste ; ou elle
                        // était déjà prise (l'appui devenu prise au pas), et c'est le lâcher
                        capri.release(now);
                        if stuck {
                            tally.unstuck += 1;
                            stuck = false;
                            if look.gesture() != gesture {
                                return fail(
                                    format!("image {frame} : un clic qui la lâche et la fait sourire"),
                                    &story,
                                );
                            }
                        }
                        story.push(format!("{frame} : relâchée"));
                    }
                    Let::Grab(grab) => {
                        // un glissé plus court qu'un pas : prise maintenant, lâchée à la fin du pas
                        tally.grabs_by_release += 1;
                        stuck = false;
                        let (seated, before) = (look.is_seated(&capri), capri.position());
                        let held = held_point(&look, &capri, &grab);
                        let bound = redress_bound(&look, &capri, &grab);
                        // le curseur sur elle : la prise réussit toujours
                        let over = look.is_over(&capri, grab.at);
                        let walking_now = look.is_walking(&capri);
                        let caught = look.hold(&mut capri, &grab);
                        walk_disturbed |= caught && walking_now;
                        if over && !caught {
                            return fail(
                                format!("image {frame} : le curseur sur elle, et pas prise"),
                                &story,
                            );
                        }
                        tally.grabbed_stroking += usize::from(caught && pressed_stroking);
                        if caught {
                            story.push(format!("{frame} : prise et lâchée au même passage"));
                            tilt_reset = true;
                            tally.grabbed_tilted += usize::from(held.is_some() && capri.lurking().is_none());
                            let jumped = match held {
                                Some(held) => no_jump_lurking(&capri, &grab, held)
                                    .and_then(|()| redressed_within(&capri, &grab, before, bound)),
                                None => no_jump(&capri, &grab, seated, before, tally),
                            };
                            // redressée de derrière une fenêtre, son image peut dépasser de l'écran :
                            // c'est là que la mesure repart ; redressée debout, de ce que son
                            // inclinaison impose au plus
                            match bound {
                                Some(bound) => redressed = bound,
                                None if held.is_some() => last_out = None,
                                None => {}
                            }
                            if let Err(what) = jumped {
                                return fail(format!("image {frame} : {what}"), &story);
                            }
                        }
                    }
                }
                pressed_stroking = false;
                if capri.is_held() && !hand.is_letting_go() {
                    return fail(format!("image {frame} : relâchée, et toujours tenue"), &story);
                }
            }
        }
        // tenue : le curseur l'emmène, parfois près du haut d'une fenêtre ; puis lâchée (parfois le
        // relâchement se perd : elle reste tenue, jusqu'à un clic sur elle)
        if capri.is_held()
            && pressing.is_none()
            && !stuck
            && !hand.is_letting_go()
            && let Some(cursor) = desk.cursor
        {
            let grab = cursor - capri.position();
            let target = match desk.windows.first() {
                Some(window) if dice.chance(3) => {
                    Vec2::new(dice.between(window.rect.min.x, window.rect.max().x), window.rect.min.y - 20.0)
                }
                _ => capri.feet() + Vec2::new(dice.between(-80.0, 80.0), dice.between(-80.0, 80.0)),
            };
            let feet = capri.feet() - capri.position();
            desk.cursor = Some(on_screen(target - feet + grab));
            if dice.chance(8) {
                let fast = dice.chance(2);
                if fast {
                    let away = desk.cursor.map(|c| on_screen(c + Vec2::new(900.0, -300.0)));
                    if let Some(c) = away {
                        let out = outside(&capri);
                        capri.drag_to(c, now + 0.03);
                        desk.cursor = Some(c);
                        // le curseur que son corps connaît : celui-ci, s'il reste tenue
                        last_cursor = Some(c);
                        if outside(&capri) > out.max(0.0) + 0.01 {
                            return fail(format!("image {frame} : tenue, plus hors de l'écran"), &story);
                        }
                    }
                }
                if dice.chance(3) {
                    stuck = true;
                    tally.stuck += 1;
                    story.push(format!("{frame} : relâchement perdu"));
                } else {
                    touch.press();
                    match hand.release(desk.cursor, now + 0.03, SLOP, true) {
                        Let::Go => capri.release(now + 0.03),
                        other => return fail(format!("image {frame} : lâchée, et {other:?}"), &story),
                    }
                    story.push(format!("{frame} : lâchée{}", if fast { ", lancée" } else { "" }));
                }
            }
        }
        if hidden != look.is_hidden() {
            return fail(
                format!("image {frame} : cachée {hidden}, mais is_hidden {}", look.is_hidden()),
                &story,
            );
        }
        // cachée pendant qu'elle s'effaçait pour une intro : pas d'intro
        if look.is_hidden() {
            encore = None;
        }
        if let Some(end) = look.take_performed() {
            if let Err(what) = performed(end, &mut performing, &look, &capri, hidden, tally) {
                return fail(format!("image {frame} : {what}"), &story);
            }
            if let Err(what) = suite_over(&mut suite, end, &mut look, &mut capri, frame) {
                return fail(what, &story);
            }
            if !end.hides() {
                roamer.came_back(now, &capri);
                asked = false;
            }
            away_since = None;
        }

        // ses planches de repos, chargées quand elle en veut, reprises quand elle n'en veut plus
        // (`Figure::sync_rests`, aussi quand elle est partie)
        let wants = look.wants();
        if (wants.lying && !look.dressed().lying) || (wants.sleeping && !look.dressed().sleeping) {
            tally.waited_for_sheets += 1;
        }
        // reprises, jamais pendant qu'elle s'en sert : vu de ce qu'elle fait et de ce qui est
        // dessiné, pas de ce qu'elle en veut (`Look::wants`, que cet essai doit aussi surveiller)
        let shown = (!look.is_gone()).then(|| look.picture(&capri).drawing);
        let uses_lying = matches!(look.rest(), Rest::Lying | Rest::Asleep { lying: true })
            || matches!(shown, Some(Drawing::Lie(_)));
        let uses_sleeping = matches!(look.rest(), Rest::Asleep { lying: false } | Rest::Waking)
            || matches!(shown, Some(Drawing::Life(cell)) if life::Strip::NAP.contains(&cell.strip));
        // de chaque côté (le lot 7) : sa pose allongée de son côté seulement
        let side_wants = look.side_wants();
        let uses_lying = uses_lying && (!sides || look.aspect() == Aspect::Ordinary);
        match lying_sheets.step(if sides { side_wants.lie[0] } else { wants.lying }, steps, now) {
            Load::Nothing => {}
            Load::Dress => look.dress_lying(Some(lie_masks())),
            Load::Undress if uses_lying => {
                return fail(
                    format!("image {frame} : ses planches allongées reprises alors qu'elle s'en sert"),
                    &story,
                );
            }
            Load::Undress => look.dress_lying(None),
            Load::Fail => {
                tally.sheets_failed += 1;
                look.offer(Wants { lying: false, ..look.offered() });
            }
        }
        match sleeping_sheets.step(wants.sleeping, steps, now) {
            Load::Nothing => {}
            Load::Dress => look.dress_sleeping(Some(nap_masks())),
            Load::Undress if uses_sleeping => {
                return fail(
                    format!("image {frame} : son sommeil debout repris alors qu'elle s'en sert"),
                    &story,
                );
            }
            Load::Undress => look.dress_sleeping(None),
            Load::Fail => {
                tally.sheets_failed += 1;
                look.offer(Wants { sleeping: false, ..look.offered() });
            }
        }
        if let Some(sided) = sided.as_mut() {
            let picture = (!look.is_gone()).then(|| look.picture(&capri));
            let resting_lying = matches!(look.rest(), Rest::Lying | Rest::Asleep { lying: true });
            let uses = |pose: fn(Drawing) -> bool, aspect: Aspect| {
                picture.is_some_and(|p| pose(p.drawing) && p.aspect == aspect)
            };
            let perch_pose = |drawing: Drawing| matches!(drawing, Drawing::Perch(_));
            let lie_pose = |drawing: Drawing| matches!(drawing, Drawing::Lie(_));
            match sided.stand.step(side_wants.stand[1], steps, now) {
                Load::Nothing => {}
                Load::Dress => look.dress_stand_turned(Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT))),
                Load::Undress => {
                    return fail(format!("image {frame} : sa pose debout tournée lâchée"), &story);
                }
                Load::Fail => look.offer_turned(Turns { stand: false, ..look.turns() }),
            }
            for aspect in Aspect::ALL {
                let masks = || PerchMasks {
                    narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                    wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
                };
                match sided.perch[aspect.index()].step(side_wants.perch[aspect.index()], steps, now) {
                    Load::Nothing => {}
                    Load::Dress => look.dress_perch(aspect, Some(masks())),
                    Load::Undress if uses(perch_pose, aspect) => {
                        return fail(
                            format!(
                                "image {frame} : sa pose assise {aspect:?} reprise alors qu'elle s'en sert"
                            ),
                            &story,
                        );
                    }
                    Load::Undress => {
                        tally.ordinary_perch_released += usize::from(aspect == Aspect::Ordinary);
                        look.dress_perch(aspect, None);
                    }
                    // un échec : ce jeu n'existe plus pour elle (`Figure::sync_rests`)
                    Load::Fail => look.lose_perch(aspect),
                }
            }
            match sided.lie.step(side_wants.lie[1], steps, now) {
                Load::Nothing => {}
                Load::Dress => look.dress_lying_on(Aspect::Turned, Some(lie_masks())),
                Load::Undress
                    if uses(lie_pose, Aspect::Turned)
                        || (resting_lying && look.aspect() == Aspect::Turned) =>
                {
                    return fail(
                        format!("image {frame} : sa pose allongée tournée reprise alors qu'elle s'en sert"),
                        &story,
                    );
                }
                Load::Undress => look.dress_lying_on(Aspect::Turned, None),
                Load::Fail => {
                    look.dress_lying_on(Aspect::Turned, None);
                    look.offer_turned(Turns { lie: false, ..look.turns() });
                }
            }
        }

        // --- le pas (`Running::tick`) : la boucle n'en fait pas quand elle est partie ---
        if look.is_gone() {
            last_place = None;
            // cachée (le lot 7) : jamais ses deux côtés d'une pose lourde voulus et chargés à la fois
            let (wanted, dressed) = (look.side_wants(), look.sides_dressed());
            let both = |want: [bool; 2], there: [bool; 2]| want == [true, true] && there == [true, true];
            if sides && (both(wanted.perch, dressed.perch) || both(wanted.lie, dressed.lie)) {
                return fail(format!("image {frame} : cachée, ses deux côtés voulus : {wanted:?}"), &story);
            }
            continue;
        }
        // un appui qui dure ou se déplace devient une prise, faite là et quand il a commencé
        if let Some(grab) = hand.step(desk.cursor, now, SLOP) {
            tally.grabs_by_step += 1;
            if look.is_traveling() || !look.is_here() {
                tally.grabbed_appearing += 1;
            }
            tally.grabbed_in_gesture += usize::from(look.gesture().is_some());
            tally.grabbed_walking += usize::from(look.is_walking(&capri));
            tally.grabbed_resting += usize::from(look.is_resting());
            stuck = false;
            let (seated, before) = (look.is_seated(&capri), capri.position());
            let held = held_point(&look, &capri, &grab);
            let bound = redress_bound(&look, &capri, &grab);
            let lurking_now = capri.lurking().is_some();
            tally.grabbed_lurking += usize::from(capri.lurking().is_some() && !look.is_away());
            // le curseur sur elle : la prise réussit toujours
            let over = look.is_over(&capri, grab.at);
            let walking_now = look.is_walking(&capri);
            let caught = look.hold(&mut capri, &grab);
            walk_disturbed |= caught && walking_now;
            if over && !caught {
                return fail(format!("image {frame} : le curseur sur elle, et pas prise"), &story);
            }
            // un appui commencé pendant un va-et-vient, devenu une prise : elle est prise
            tally.grabbed_stroking += usize::from(caught && std::mem::take(&mut pressed_stroking));
            if caught {
                story.push(format!("{frame} : attrapée"));
                tilt_reset = true;
                tally.grabbed_tilted += usize::from(held.is_some() && !lurking_now);
                let jumped = match held {
                    Some(held) => no_jump_lurking(&capri, &grab, held)
                        .and_then(|()| redressed_within(&capri, &grab, before, bound)),
                    None => no_jump(&capri, &grab, seated, before, tally),
                };
                // redressée de derrière une fenêtre, son image peut dépasser de l'écran : c'est là
                // que la mesure repart ; redressée debout, de ce que son inclinaison impose au plus
                match bound {
                    Some(bound) => redressed = bound,
                    None if held.is_some() => last_out = None,
                    None => {}
                }
                if let Err(what) = jumped {
                    return fail(format!("image {frame} : {what}"), &story);
                }
                // le curseur que son corps connaît : le dernier relevé depuis l'appui
                last_cursor = grab.trail.last().map(|&(_, cursor)| cursor).or(Some(grab.at));
            }
        }
        // elle se retire derrière son bord pour changer de place : on la prend encore, là où elle se
        // voit, sans saut, et elle n'ira pas plus loin
        if look.is_retreating() && !capri.is_held() && pressing.is_none() && !stuck && dice.chance(20) {
            let seen = look.visible(&capri);
            let at = seen.min + seen.size * 0.5;
            if look.is_over(&capri, at) {
                touch.press();
                let grab = capri_core::input::Grab { at, since: now, trail: Vec::new() };
                let held = held_point(&look, &capri, &grab);
                // (encore sur son côté : « S'asseoir sur les fenêtres » décochée entre deux pas l'en a
                // peut-être déjà ôtée, debout, entière, avant que son pas ne le voie)
                let on_her_side = capri.lurking().is_some();
                if !look.hold(&mut capri, &grab) {
                    return fail(format!("image {frame} : sur elle en se retirant, et pas prise"), &story);
                }
                if let Some(held) = held
                    && let Err(what) = no_jump_lurking(&capri, &grab, held)
                {
                    return fail(format!("image {frame} : en se retirant, {what}"), &story);
                }
                if held.is_none() && on_her_side {
                    return fail(format!("image {frame} : en se retirant, pas penchée"), &story);
                }
                last_out = None;
                tilt_reset = true;
                desk.cursor = Some(at);
                last_cursor = Some(at);
                tally.grabbed_retreating += 1;
                story.push(format!("{frame} : attrapée en se retirant"));
            }
        }
        // tenue, le curseur l'emmène ; avec sa planche en l'air, elle glisse vers sa mèche sous lui
        let dangling = capri.is_held() && look.is_dangling(&capri);
        let cursor_before = last_cursor;
        // l'écart de sa mèche au curseur, là où il était au pas précédent
        let (from, gap, touching) = (
            capri.position(),
            look.grip(&capri).zip(cursor_before).map(|(grip, cursor)| (grip - cursor).length()),
            edges(&capri),
        );
        if capri.is_held()
            && !hand.is_letting_go()
            && let Some(cursor) = desk.cursor
        {
            let out = outside(&capri);
            capri.drag_to(cursor, now);
            // l'écran ne la laisse jamais sortir davantage (prise en partie dehors : pas plus loin)
            if outside(&capri) > out.max(0.0) + 0.01 {
                return fail(
                    format!("image {frame} : tenue, plus hors de l'écran ({out} → {})", outside(&capri)),
                    &story,
                );
            }
            if dangling
                && let Some(before) = cursor_before
                && (cursor - before).length() > 0.5
            {
                let way = cursor - before;
                let away = touching.iter().all(|n| way.x * n.x + way.y * n.y < 0.0);
                if !touching.is_empty() && away {
                    tally.off_an_edge += 1;
                    if capri.position() == from {
                        return fail(
                            format!(
                                "image {frame} : immobile pendant que le curseur s'éloigne du bord ({from:?}, taille {:?}, curseur {before:?} → {cursor:?}, bords {touching:?})",
                                capri.size()
                            ),
                            &story,
                        );
                    }
                }
                let now_gap = look.grip(&capri).map(|grip| (grip - cursor).length());
                // en partie hors de l'écran (prise pendant une intro) : le curseur va franchement vers
                // l'intérieur, elle le suit (son glissé vers sa mèche en prend au plus la moitié)
                for n in beyond(from, capri.size()) {
                    let inward = -(way.x * n.x + way.y * n.y);
                    if inward > way.length() * 0.75 + 0.5 {
                        tally.gliding_outside += 1;
                        let followed =
                            -((capri.position() - from).x * n.x + (capri.position() - from).y * n.y);
                        if followed <= 0.0 {
                            return fail(
                                format!("image {frame} : dehors, elle ne suit pas le curseur vers l'écran"),
                                &story,
                            );
                        }
                    }
                }
                if touching.is_empty()
                    && edges(&capri).is_empty()
                    && let (Some(g0), Some(g1)) = (gap, now_gap)
                {
                    tally.gliding += 1;
                    if g1 > (g0 - way.length() / 2.0).max(0.0) + 3.0 {
                        return fail(
                            format!(
                                "image {frame} : sa mèche à {g1} du curseur, à {g0} avant (curseur {})",
                                way.length()
                            ),
                            &story,
                        );
                    }
                }
            }
        }
        last_cursor = desk.cursor;
        let feet_before = capri.feet().x;
        let (stance_before, position_before) = (capri.stance(), capri.position());
        capri.step(1.0 / 24.0, frame);
        // ce que l'app voit au début de son pas : en train de s'effacer ou partie, ou une intro qui se
        // joue ; elle ne relève alors de Claude Code (`BannerView::listen_only`) qu'un appel, et
        // seulement en chemin vers une autre place (`Look::is_traveling` : jamais cachée)
        let deaf = look.is_away() || suite.is_some();
        let keeps_call = look.is_traveling();
        // son corps ne va jamais plus vite que ce qui la porte : sa marche, sa chute, son retour
        // dans l'écran ; immobile sinon (hors prise et lancer, qui suivent la main)
        let moved = capri.position() - position_before;
        let most = match stance_before {
            Stance::Walking { speed, .. } => speed / 24.0,
            Stance::Falling { from, to, t } => {
                let next = intro::act::fall_at(from, to, t + 1.0 / 24.0);
                (next - intro::act::fall_at(from, to, t)).abs()
            }
            Stance::Floating => capri_core::body::RETURN * capri.size().y / 24.0,
            Stance::Perched { .. } => 0.0,
            // sa glissade, adoucie (au plus 1,5 fois sa vitesse moyenne)
            Stance::Lurking { lurk, .. } => {
                let fit = capri.lurk_fit();
                1.5 * fit.slide[lurk.spot.side.index()] * capri.size().x / GLIDE / 24.0
            }
            Stance::Held { .. } | Stance::Thrown { .. } => f32::INFINITY,
        };
        if moved.length() > most + 0.01 {
            return fail(
                format!("image {frame} : un saut de {:?} en {stance_before:?} ({most} au plus)", moved),
                &story,
            );
        }
        tally.walked_in += usize::from(
            matches!(stance_before, Stance::Walking { .. })
                && position_before.x + capri.size().x > SCREEN.max().x,
        );
        let stature = look.stature();
        // `perch_view::tick` : lâchée doucement, ou au bout d'un lancer, elle se pose peut-être
        let now_moving = carried(&capri);
        if std::mem::replace(&mut moving, now_moving)
            && capri.stance() == Stance::Floating
            && desk.perch
            && let Some(perch) = perch::landing(&desk.windows, SCREEN, stature, capri.feet())
        {
            capri.land(perch);
        }
        let lying_before = matches!(look.rest(), Rest::Lying | Rest::Asleep { lying: true });
        let lurked = capri.lurking().is_some();
        let perched_at_start = capri.perched().is_some();
        ride(&mut capri, &desk, stature, look.lurk_stature());
        // son bord ou son côté parti sous elle à ce pas (sa vie l'en fera vite repartir)
        let place_lost =
            (lurked && capri.lurking().is_none()) || (perched_at_start && capri.perched().is_none());
        if lying_before && capri.perched().is_none() && !capri.is_held() {
            tally.ledge_gone_lying += 1;
            story.push(format!("{frame} : son bord parti sous elle allongée"));
        }
        if lurked && capri.lurking().is_none() {
            tally.flank_gone += 1;
            story.push(format!("{frame} : son côté parti sous elle"));
            // un côté perdu : elle se choisit vite une autre place, debout comprise
            lurk_arrival = None;
            floor_arrival = None;
            // debout, entière : dans l'écran
            if outside(&capri) > 0.01 {
                return fail(format!("image {frame} : son côté parti, et hors de l'écran"), &story);
            }
        }
        // la place pour elle allongée, d'après cette lecture (`perch_view::room_to_lie`)
        let room = room_to_lie(&look, &capri, &desk);
        look.set_room_to_lie(room);
        let music_on = music && look.wants_music(&capri);
        let acting = look.gesture();
        look.update(&mut capri, frame, talking, music_on);
        // le lot 7 : tenue, lancée ou tombant au moment de son pas (elle ne prend sa place, lâchée,
        // qu'au pas où son dessin la voit lâchée)
        let seen_carried =
            matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. } | Stance::Falling { .. });
        if talking && matches!(look.rest(), Rest::Asleep { .. }) {
            return fail(format!("image {frame} : endormie pendant qu'on lui parle"), &story);
        }
        if acting.is_some() && talking {
            tally.talked_in_gesture += 1;
            if look.gesture().is_some() {
                return fail(format!("image {frame} : on se parle, et {acting:?} continue"), &story);
            }
        }
        if look.gesture() == Some(Gesture::Rise) && acting != Some(Gesture::Rise) {
            tally.rises += 1;
        }
        // une intro qu'elle joue : finie ou pas (`Running::tick`, `Running::end_intro`)
        if let Some(end) = look.take_performed() {
            if let Err(what) = performed(end, &mut performing, &look, &capri, hidden, tally) {
                return fail(format!("image {frame} : {what}"), &story);
            }
            if let Err(what) = suite_over(&mut suite, end, &mut look, &mut capri, frame) {
                return fail(what, &story);
            }
            story.push(format!("{frame} : son intro finie : {end:?}"));
            roamer.came_back(now, &capri);
            asked = false;
            away_since = None;
        }
        if let Some((act, steps, _, _)) = performing.as_mut() {
            *steps += 1;
            if *steps > PERFORM_LONGEST || !look.is_performing() {
                return fail(format!("image {frame} : son intro {act:?} dure depuis {steps} pas"), &story);
            }
            let drawn = look.picture(&capri).drawing;
            let fits = match (look.performing(), drawn) {
                (Some(Act::Fall), Drawing::Life(cell)) => cell.strip == life::Strip::Dangle,
                (Some(Act::Walk), Drawing::Life(cell)) => {
                    matches!(cell.strip, life::Strip::Walk | life::Strip::Arrive)
                }
                (Some(Act::Gather), Drawing::Gather(_)) => true,
                _ => false,
            };
            if !fits || look.performing() != Some(*act) || capri.perched().is_some() {
                return fail(format!("image {frame} : son intro {act:?}, et {drawn:?}"), &story);
            }
        }
        // sa marche : jamais à reculons, toujours vers où elle regarde
        if look.is_walking(&capri) || walk.is_some() {
            let feet = capri.feet().x;
            if feet > feet_before + 1e-3 || (look.is_walking(&capri) && !life::FACING.allows(-1.0)) {
                return fail(
                    format!("image {frame} : elle marche à reculons ({feet_before} → {feet})"),
                    &story,
                );
            }
        }
        // on la caresse (`Running::caress`, après son dessin, avant Claude Code) : le curseur de ce pas,
        // sur ses cheveux ou non, un bouton enfoncé d'après la main
        tally.hair_steps += usize::from(desk.cursor.is_some_and(|cursor| look.on_hair(&capri, cursor)));
        let held_now = hand.is_pressing() || capri.is_held();
        let (rest, gesture, seated) = (look.rest(), look.gesture(), look.is_seated(&capri));
        let free = look.is_here()
            && !carried(&capri)
            && !talking
            && !look.is_walking(&capri)
            && capri.lurking().is_none()
            && gesture.is_none();
        // (l'état des boutons du système : jamais demandé hors d'un va-et-vient en cours)
        let stroking_before = touch.stroking();
        let mut consulted = false;
        let touched = if caresses {
            let buttons = || {
                consulted = true;
                dragging_elsewhere
            };
            touch.step(&mut look, &mut capri, desk.cursor, held_now, buttons, now, frame)
        } else {
            Touched { felt: Felt::Nothing, journal: None }
        };
        if consulted && !stroking_before {
            return fail(format!("image {frame} : l'état des boutons demandé hors d'un va-et-vient"), &story);
        }
        tally.buttons_asked += usize::from(consulted);
        tally.dragged_elsewhere += usize::from(consulted && dragging_elsewhere);
        if dragging_elsewhere && touched.felt != Felt::Nothing {
            return fail(format!("image {frame} : caressée pendant un glissé commencé ailleurs"), &story);
        }
        // le journal : quand elle commence vraiment à y répondre, sa réaction, sans un chiffre
        if let Some(line) = touched.journal {
            tally.journal_lines += 1;
            let started = match look.gesture() {
                Some(Gesture::Grin) => line == "caressée : elle sourit",
                Some(Gesture::PerchEyesShut | Gesture::LieEyesShut) => {
                    line == "caressée : elle ferme les yeux"
                }
                _ => false,
            };
            if !started || line.chars().any(|c| c.is_ascii_digit()) {
                return fail(
                    format!("image {frame} : « {line} » au journal, et {:?}", look.gesture()),
                    &story,
                );
            }
        }
        let felt = touched.felt;
        if felt != Felt::Nothing {
            tally.caresses += 1;
            match felt {
                Felt::Answered(played) => {
                    story.push(format!("{frame} : caressée, {}", played.describe()));
                    // libre, éveillée, jamais deux fois en vingt secondes ; ce qu'elle joue selon sa pose
                    let awake = matches!(rest, Rest::Awake | Rest::Lying);
                    let often = last_caress.is_some_and(|at| frame < at + CARESS_EVERY);
                    let fits = match played {
                        Gesture::Grin => !seated && rest == Rest::Awake,
                        Gesture::PerchEyesShut => seated && rest == Rest::Awake && !music_on,
                        Gesture::LieEyesShut => rest == Rest::Lying,
                        _ => false,
                    };
                    // debout, elle sourit tout de suite ; assise ou allongée, ses yeux se fermeront
                    let promised = match played {
                        Gesture::Grin => look.gesture() == Some(played),
                        _ => look.eyes_shut_due().map(|(gesture, _)| gesture) == Some(played),
                    };
                    if !free || !awake || often || !fits || hidden || !promised {
                        return fail(
                            format!(
                                "image {frame} : caressée, {played:?} (libre {free}, {rest:?}, assise {seated}, \
                                 musique {music_on}, dernière {last_caress:?})"
                            ),
                            &story,
                        );
                    }
                    match played {
                        Gesture::Grin => tally.caress_grins += 1,
                        Gesture::PerchEyesShut => tally.caress_seated += 1,
                        _ => tally.caress_lying += 1,
                    }
                    last_caress = Some(frame);
                }
                Felt::Unanswered | Felt::Nothing => {
                    tally.caress_refused += 1;
                    if look.gesture() != gesture {
                        return fail(format!("image {frame} : caressée sans réagir, et un geste"), &story);
                    }
                }
            }
            // endormie : elle dort encore
            if matches!(rest, Rest::Asleep { .. }) {
                tally.caress_asleep += 1;
                if look.rest() != rest {
                    return fail(format!("image {frame} : caressée, réveillée ({:?})", look.rest()), &story);
                }
            }
        }
        let hovered = desk.cursor.is_some_and(|cursor| look.is_over(&capri, cursor));
        // ce qui la retient, vu juste avant son pas
        let (here, grooving, held_back) = (look.is_here(), look.is_grooving(), carried(&capri));
        let walking_before = look.is_walking(&capri);
        let seated_before = look.is_seated(&capri) && capri.perched().is_some();
        // dessinée sur son bord (assise, allongée, ou en train de s'en effacer, sa fenêtre partie)
        let drawn_seated_before = look.is_seated(&capri);
        let perched_before = capri.perched().is_some();
        let rest_before = look.rest();
        let lurked_window_before = capri.lurking().filter(|lurk| lurk.spot.window().is_some());
        tally.grooving += usize::from(grooving);
        tally.talking += usize::from(talking && here);
        tally.hovered += usize::from(hovered && here);
        // guettant, là : ce qui se voit d'elle, le curseur près d'elle (sans être dessus), depuis quand
        let lurked_before = capri.lurking().filter(|_| here);
        let height_before = look.stature().height;
        let gap_before = lurked_before
            .and(desk.cursor)
            .map(|cursor| gap_to(look.visible(&capri), cursor))
            .filter(|gap| !hovered && *gap > 0.0 && *gap < SHY * height_before);
        if gap_before.is_some() {
            near_since.get_or_insert(now);
            tally.near_but_calm += usize::from(talking || showing);
        } else {
            near_since = None;
        }
        let busy = Busy { talking, hovered, showing };
        let heading_before = roamer.heading();
        // Claude Code, comme `claude::react` : une erreur, sa fin de tour, l'appel ; pendant qu'elle
        // s'efface, est partie, ou qu'une intro se joue (`BannerView::listen_only`), seulement un appel
        // arrivé en chemin vers une autre place ; et s'il attend encore
        if deaf {
            (failed, turn_end) = (false, false);
            called &= keeps_call;
        }
        let jolt_free =
            here && !held_back && !talking && !look.is_walking(&capri) && look.gesture().is_none();
        if failed {
            tally.failures += 1;
            let rest = look.rest();
            if look.jolt(&mut capri, frame) {
                tally.jolts += 1;
                let pose = match (capri.lurking().is_some(), rest, look.is_seated(&capri)) {
                    (true, _, _) => 3,
                    (false, Rest::Lying, _) => 2,
                    (false, _, true) => 1,
                    _ => 0,
                };
                tally.jolts_by_pose[pose] += 1;
                story.push(format!("{frame} : une commande échoue, elle encaisse"));
                // libre, éveillée, jamais deux fois en dix secondes
                let asleep = matches!(rest, Rest::Asleep { .. } | Rest::Waking);
                if !jolt_free || asleep || hidden || last_jolt.is_some_and(|at| frame < at + JOLT_EVERY) {
                    return fail(
                        format!("image {frame} : elle encaisse alors qu'elle n'est pas libre ({rest:?})"),
                        &story,
                    );
                }
                last_jolt = Some(frame);
            }
        }
        if turn_end {
            tally.turn_ends += 1;
            if look.cheer(&mut capri, frame) {
                tally.cheers += 1;
                story.push(format!("{frame} : Claude a fini, elle sourit"));
            }
        }
        if called {
            tally.calls += 1;
            let asleep = matches!(look.rest(), Rest::Asleep { .. });
            if look.stir(&mut capri, frame) {
                tally.woken_by_claude += 1;
                if !asleep {
                    return fail(format!("image {frame} : réveillée sans dormir"), &story);
                }
                story.push(format!("{frame} : Claude attend, elle se réveille"));
            }
        }
        roamer.hear(Calls { called, waiting: claude_waits });
        let venue_before = roamer.venue();
        let near_before = desk.cursor.is_some_and(|cursor| {
            !look.is_gone() && summon::near(look.visible(&capri), cursor, look.stature().height)
        });
        // le curseur loin d'elle pendant qu'elle attend avec lui (au moins chaque fois que sa vie le
        // compte : le compte d'ici ne commence jamais après le sien)
        let staying_before = matches!(venue_before, Venue::Staying { .. });
        let far_before = staying_before
            && !look.is_gone()
            && !near_before
            && desk.cursor.is_some_and(|cursor| summon::on_screen(cursor, SCREEN));
        far_since = if far_before { far_since.or(Some(now)) } else { None };
        // cachée pendant qu'elle attend avec lui : elle n'y revient pas (prise, elle n'est pas écartée)
        if !claude_waits {
            dismissed_at = None;
        } else if staying_before && look.is_hidden() {
            dismissed_at = Some(now);
        }
        // posée (ou retombée) pendant qu'elle attend avec lui : à ce pas, sa vie la voit lâchée
        let carried_now = carried(&capri);
        let put_down = staying_before && carried_seen && !carried_now;
        carried_seen = carried_now;
        let events = roamer.step(&mut look, &mut capri, &mut desk, busy, now, frame);
        // toujours avec lui après ce pas (l'attente n'a pas fini là) : c'est une arrivée près du curseur
        if put_down && matches!(roamer.venue(), Venue::Staying { .. }) {
            tally.put_down += 1;
            last_arrival = Some(now);
            put_at = Some(now);
            story.push(format!("{frame} : posée pendant qu'elle attend avec lui"));
        }
        // une prise faite au relâchement : tenue pendant ce pas, lâchée à sa fin
        if let Some(at) = hand.let_go() {
            capri.release(at);
        }

        // --- ce qui doit tenir ---
        for event in events.iter().copied() {
            story.push(format!("{frame} : {event:?}"));
            // elle part, ou apparaît : une nouvelle suite commence
            if matches!(event, Event::Leaves { .. } | Event::Arrived { .. } | Event::TurnedBack) {
                away_since = None;
            }
            // arrivée ailleurs (déplacée d'un coup, son élan oublié) : son inclinaison repart de là
            if matches!(event, Event::Arrived { .. }) {
                tilt_reset = true;
            }
            // sa téléportation : ce qui fait commencer un glitch, ou le fait finir
            if matches!(
                event,
                Event::Leaves { walking: false, .. }
                    | Event::Arrived { .. }
                    | Event::TurnedBack
                    | Event::Shies { .. }
            ) {
                glitch_anchor = frame;
            }
            match event {
                Event::Leaves { to: Choice::Ledge(_), walking: false, way, .. } if seated_before => {
                    match way {
                        Some(Way::Glitch) => tally.seated_glitch += 1,
                        Some(Way::Drawn) => tally.seated_drawn += 1,
                        None => {
                            return fail(format!("image {frame} : d'un bord à un autre, sans façon"), &story);
                        }
                    }
                    seated_trip = way;
                    // son départ, s'il n'est pas déjà fini : de la façon tirée
                    if look.is_traveling() && !look.is_gone() {
                        let departure = look.picture(&capri);
                        let glitched = departure.glitch.is_some();
                        let lying = matches!(departure.drawing, Drawing::Lie(_));
                        if !lying && glitched != (way == Some(Way::Glitch)) {
                            return fail(
                                format!("image {frame} : d'un bord, {way:?}, et dessinée {departure:?}"),
                                &story,
                            );
                        }
                    }
                }
                Event::Leaves { walking: false, way, .. } => {
                    seated_trip = None;
                    // dessinée debout là où elle est : toujours dans un glitch
                    if !drawn_seated_before && lurked_before.is_none() && way != Some(Way::Glitch) {
                        return fail(format!("image {frame} : partie debout, {way:?}"), &story);
                    }
                }
                Event::Arrived { seated: true, lost: false, .. } => {
                    arriving_trip = true;
                    // au bout d'un trajet d'un bord à un autre : de la même façon
                    if let Some(way) = seated_trip.take()
                        && !look.is_here()
                        && look.has_perch()
                    {
                        let arrival = look.picture(&capri);
                        if arrival.glitch.is_some() != (way == Way::Glitch) {
                            return fail(
                                format!("image {frame} : arrivée assise, {way:?}, et {arrival:?}"),
                                &story,
                            );
                        }
                    }
                }
                Event::Arrived { .. } => {
                    arriving_trip = true;
                    seated_trip = None;
                }
                Event::TurnedBack => {
                    arriving_trip = false;
                    seated_trip = None;
                    tally.glitch_turned += usize::from(look.picture(&capri).glitch.is_some());
                }
                _ => {}
            }
            format!("{event:?}").hash(&mut print);
            match event {
                Event::Shies { to, again } => {
                    decisions += 1;
                    chasing = true;
                    tally.dodges += 1;
                    tally.dodges_again += usize::from(again);
                    // seulement guettant, là, le curseur près d'elle depuis `STARTLE` au moins, rien à
                    // dire ni à montrer, sa vie cochée
                    let Some(was) = lurked_before else {
                        return fail(format!("image {frame} : dérobée sans guetter"), &story);
                    };
                    let lingered = near_since.is_some_and(|since| now - since >= STARTLE - 1e-9);
                    if gap_before.is_none() || !lingered || talking || showing || !roamer.is_enabled() {
                        return fail(
                            format!(
                                "image {frame} : dérobée (curseur à {gap_before:?}, depuis {near_since:?}, parole {talking},                                  à montrer {showing})"
                            ),
                            &story,
                        );
                    }
                    // jamais sans timidité ; jamais plus de fois de suite que son niveau le permet (sa
                    // trêve entre deux suites, et entre deux dérobades d'une même suite)
                    if shyness == Shyness::Off {
                        return fail(format!("image {frame} : dérobée sans timidité"), &story);
                    }
                    dodged.push(now);
                    let tame = shyness.tame();
                    let streak =
                        1 + dodged.windows(2).rev().take_while(|pair| pair[1] - pair[0] < tame).count();
                    tally.dodge_streak_most = tally.dodge_streak_most.max(streak);
                    if streak > shyness.dodges() as usize {
                        return fail(
                            format!("image {frame} : {streak} dérobades de suite, {shyness:?}"),
                            &story,
                        );
                    }
                    if shyness == Shyness::Normal && (DODGES, TAME) != (2, 180.0) {
                        return fail("le niveau normal n'est plus celui du lot 13".to_owned(), &story);
                    }
                    // ailleurs, là où elle tient, jamais sous le curseur ; sinon là où elle était
                    let lurking = look.lurk_stature().expect("ses planches debout");
                    let height = look.stature().height;
                    if again {
                        again_at = Some(now);
                        if to != was {
                            return fail(
                                format!("image {frame} : nulle part ailleurs, et vers {to:?}"),
                                &story,
                            );
                        }
                    } else {
                        let holds = match to.spot.support {
                            Support::Screen => perch::follow_edge(area(&desk, height), lurking, to.spot),
                            Support::Window(_) => {
                                perch::follow_flank(&desk.windows, SCREEN, lurking, to.spot)
                            }
                        };
                        if !holds.as_ref().is_ok_and(|l| (l.at - to.at).length() < 0.01) {
                            return fail(
                                format!("image {frame} : dérobée vers {to:?}, où {holds:?}"),
                                &story,
                            );
                        }
                        if under_cursor(desk.cursor, to.at, lurking.on(to.spot.side), height) {
                            return fail(format!("image {frame} : dérobée sous le curseur"), &story);
                        }
                    }
                    if !look.is_retreating() {
                        return fail(format!("image {frame} : dérobée, et elle ne se retire pas"), &story);
                    }
                    // jamais pendant qu'elle attend avec Claude Code ; ni juste après, le curseur
                    // n'ayant pas quitté ses abords
                    if matches!(venue_before, Venue::Staying { .. } | Venue::Coming { .. }) && claude_waits {
                        return fail(
                            format!("image {frame} : dérobée pendant que Claude Code attend"),
                            &story,
                        );
                    }
                }
                Event::Leaves { to, asked: by_hand, walking, .. } => {
                    decisions += 1;
                    if walking {
                        tally.walks += 1;
                        let Choice::Floor(to) = to else {
                            return fail(format!("image {frame} : en marchant vers un bord"), &story);
                        };
                        let feet = capri.feet();
                        let speed = look.walk_speed().unwrap_or(0.0);
                        if !look.is_walking(&capri)
                            || to.x >= feet.x
                            || (to.y - feet.y).abs() > 1.0
                            || f64::from((feet.x - to.x) / speed) > WALK_LONGEST
                        {
                            return fail(format!("image {frame} : une marche de {feet:?} à {to:?}"), &story);
                        }
                        walk = Some((0, feet.x, to.x));
                        walk_disturbed = false;
                    }
                    // jamais pendant qu'elle est retenue ; d'elle-même, jamais le curseur sur elle,
                    // jamais la case décochée
                    if !here
                        || talking
                        || grooving
                        || held_back
                        || (!by_hand && (hovered || !roamer.is_enabled()))
                    {
                        return fail(
                            format!(
                                "image {frame} : partie, retenue (là {here}, parole {talking}, musique {grooving}, \
                                 tenue {held_back}, curseur {hovered})"
                            ),
                            &story,
                        );
                    }
                    if by_hand && !std::mem::take(&mut asked) {
                        return fail(format!("image {frame} : partie « à la demande » sans demande"), &story);
                    }
                    // envoyée ailleurs pendant qu'elle attendait avec lui : elle n'y revient pas
                    if by_hand && staying_before && claude_waits {
                        dismissed_at = Some(now);
                    }
                    // d'elle-même, jamais pendant qu'elle attend avec Claude Code
                    if !by_hand && matches!(venue_before, Venue::Staying { .. }) && claude_waits {
                        let resumed = events.iter().any(|event| matches!(event, Event::Resumes { .. }));
                        if !resumed {
                            return fail(
                                format!("image {frame} : partie d'elle-même pendant que Claude Code attend"),
                                &story,
                            );
                        }
                    }
                    let height = look.stature().height;
                    match to {
                        Choice::Ledge(perch) => {
                            tally.to_ledge += 1;
                            // posée là, elle y resterait (au centième de pixel près : `Spot` garde
                            // une distance au côté de sa fenêtre, recalculée en flottants) ; de ce
                            // qu'il lui faut du côté qu'elle y prendra (le lot 7 : `Look::stature_at`,
                            // la même que la sienne sans ses planches tournées)
                            let need = look.stature_at(perch.feet.x, SCREEN);
                            let fits = perch::follow(&desk.windows, SCREEN, need, perch.spot);
                            let stays = |p: &perch::Perch| {
                                p.spot.window == perch.spot.window && (p.feet - perch.feet).length() < 0.01
                            };
                            if !fits.as_ref().is_ok_and(stays) {
                                return fail(
                                    format!("image {frame} : un bord où elle ne tient pas : {fits:?}"),
                                    &story,
                                );
                            }
                            if under_cursor(desk.cursor, perch.feet, look.stature().reach, height) {
                                return fail(format!("image {frame} : sur un bord, sous le curseur"), &story);
                            }
                        }
                        Choice::Floor(feet) => {
                            tally.to_floor += 1;
                            let Event::Leaves { benches, flanks, edges, .. } = event else { unreachable!() };
                            tally.floor_with_edges +=
                                usize::from(!by_hand && edges > 0 && benches + flanks == 0);
                            // et quand des côtés de fenêtres la porteraient, aussi
                            tally.floor_with_sides += usize::from(!by_hand && flanks > 0 && benches == 0);
                            let standing =
                                Stature::standing(look.standing_size(), look.standing_feet(), height);
                            let floor = SCREEN.max().y - FLOOR * height - standing.reach.down;
                            if (feet.y - floor).abs() > 0.5 {
                                return fail(format!("image {frame} : debout ailleurs qu'en bas"), &story);
                            }
                            if under_cursor(desk.cursor, feet, standing.reach, height) {
                                return fail(format!("image {frame} : debout, sous le curseur"), &story);
                            }
                            // d'elle-même, debout, de loin en loin seulement ; guettant, pas avant une
                            // attente ordinaire
                            if !by_hand && floor_arrival.is_some_and(|at| now - at < SEATED.min) {
                                return fail(format!("image {frame} : debout, elle saute trop tôt"), &story);
                            }
                            if !by_hand && lurk_arrival.is_some_and(|at| now - at < LURK_STAY.min) {
                                return fail(format!("image {frame} : guettant, debout trop tôt"), &story);
                            }
                        }
                        Choice::Flank(lurk) => {
                            tally.to_flank += 1;
                            // seulement sans aucun bord (où elle ne serait pas sous le curseur ; assise,
                            // sans autre que le sien, si on le lui demande), en vivant sa vie ; derrière
                            // une fenêtre, « S'asseoir » cochée ; depuis un bord de l'écran, sans côté de
                            // fenêtre libre non plus (derrière une fenêtre, sans autre, si on le demande)
                            let Event::Leaves { benches, flanks, edges, .. } = event else { unreachable!() };
                            // (le lot 7 : chaque morceau de bord mesuré du côté qu'elle y prendrait,
                            // comme `roam` ; sans ses planches tournées, comme avant)
                            let regions = look.seated_regions(SCREEN);
                            let widest = regions
                                .iter()
                                .map(|&(stature, _, _)| stature)
                                .reduce(capri_core::look::wider)
                                .expect("une part");
                            let open = capri_core::roam::benches_by_side(&desk.windows, SCREEN, &regions)
                                .iter()
                                .any(|bench| free_bench(bench, desk.cursor, widest));
                            let fair = benches == 0 || !open || (by_hand && perched_before);
                            let lurking = look.lurk_stature().expect("ses planches debout");
                            let on_window = lurked_window_before.is_some();
                            let fair = match lurk.spot.support {
                                Support::Window(_) => fair && desk.perch,
                                Support::Screen => {
                                    tally.to_edge += 1;
                                    tally.edges_by_side[lurk.spot.side.index()] += 1;
                                    tally.edge_with_edges += usize::from(!by_hand && benches + flanks == 0);
                                    let side_open = desk.perch
                                        && perch::flanks(&desk.windows, SCREEN, lurking)
                                            .iter()
                                            .any(|flank| free_flank(flank, desk.cursor, lurking));
                                    fair && edges > 0 && (by_hand || (!side_open && !on_window))
                                }
                            };
                            if !fair || !roamer.is_enabled() || !look.has_stand() {
                                return fail(
                                    format!(
                                        "image {frame} : guetter ({:?}), avec {benches} bords, {flanks} côtés, sa vie {}",
                                        lurk.spot.support,
                                        roamer.is_enabled()
                                    ),
                                    &story,
                                );
                            }
                            // d'elle-même, pas plus tôt que debout, ni, guettant, qu'une attente ordinaire
                            let early = floor_arrival.is_some_and(|at| now - at < SEATED.min)
                                || lurk_arrival.is_some_and(|at| now - at < LURK_STAY.min);
                            if !by_hand && early {
                                return fail(format!("image {frame} : vers un côté trop tôt"), &story);
                            }
                            // là, elle y resterait ; jamais sous le curseur
                            let stays = match lurk.spot.support {
                                Support::Screen => {
                                    perch::follow_edge(area(&desk, height), lurking, lurk.spot)
                                }
                                Support::Window(_) => {
                                    perch::follow_flank(&desk.windows, SCREEN, lurking, lurk.spot)
                                }
                            };
                            if !stays.as_ref().is_ok_and(|l| (l.at - lurk.at).length() < 0.01) {
                                return fail(
                                    format!("image {frame} : un côté où elle ne tient pas : {stays:?}"),
                                    &story,
                                );
                            }
                            if under_cursor(desk.cursor, lurk.at, lurking.on(lurk.spot.side), height) {
                                return fail(format!("image {frame} : sur un côté, sous le curseur"), &story);
                            }
                        }
                        Choice::Stay => {
                            return fail(format!("image {frame} : en chemin vers nulle part"), &story);
                        }
                    }
                }
                Event::Stays { asked: by_hand, .. } => {
                    decisions += 1;
                    tally.stays += 1;
                    // sur cet écran, le bas est toujours libre quelque part : une demande ne finit
                    // jamais en « nulle part où aller »
                    if by_hand {
                        return fail(format!("image {frame} : demandée, elle reste où elle est"), &story);
                    }
                }
                Event::Arrived { seated, lurking, lost } => {
                    let came = matches!(venue_before, Venue::Coming { .. })
                        || events.contains(&Event::Summoned(Answer::Comes))
                        || events.contains(&Event::Follows);
                    if came {
                        // posée pendant qu'elle attend avec lui : pas d'arrivée près de lui avant
                        // `FOLLOW_EVERY`
                        if put_at.is_some_and(|at| now - at < FOLLOW_EVERY - 1e-9) {
                            return fail(
                                format!("image {frame} : arrivée près du curseur, posée à {put_at:?}"),
                                &story,
                            );
                        }
                        // jamais deux arrivées près de lui à moins de `FOLLOW_EVERY`
                        if last_arrival.is_some_and(|at| now - at < FOLLOW_EVERY - 1e-9) {
                            return fail(
                                format!(
                                    "image {frame} : arrivée près du curseur, la précédente à {last_arrival:?}"
                                ),
                                &story,
                            );
                        }
                        last_arrival = Some(now);
                        let height = look.stature().height;
                        let standing = Stature::standing(look.standing_size(), look.standing_feet(), height);
                        let r = standing.reach;
                        let feet = capri.feet();
                        let her = Rect::new(
                            feet - Vec2::new(r.left, r.up),
                            Vec2::new(r.left + r.right, r.up + r.down),
                        );
                        let work = area(&desk, height);
                        let margin = summon::BESIDE * height - 0.5;
                        let under = desk.cursor.is_some_and(|c| {
                            her.min.x - margin < c.x
                                && c.x < her.max().x + margin
                                && her.min.y < c.y
                                && c.y < her.max().y
                        });
                        // entière dans la part libre de l'écran ; si elle n'y a plus la place à côté du
                        // curseur (le Dock a changé pendant son trajet), là où elle allait, dans l'écran
                        let room = desk.cursor.and_then(|c| summon::beside(c, standing, work, SCREEN));
                        let within = if room.is_some() { work } else { SCREEN };
                        // son vrai rectangle, celui qu'on dessine, pendant tout un tour de son
                        // flottement (arrondi au pixel compris)
                        let mut probe = capri.clone();
                        let whole = (0..=capri_core::look::TOUR).all(|f| {
                            probe.step(0.0, frame + f);
                            let drawn = probe.pose().rect;
                            drawn.min.x >= within.min.x
                                && drawn.max().x <= within.max().x
                                && drawn.min.y >= within.min.y
                                && drawn.max().y <= within.max().y
                        });
                        if under || !whole || seated || lurking || capri.stance() != Stance::Floating {
                            return fail(
                                format!(
                                    "image {frame} : venue près du curseur {:?}, elle en {her:?}",
                                    desk.cursor
                                ),
                                &story,
                            );
                        }
                    }
                    if lurking {
                        tally.lurks += 1;
                        let lurk = capri.lurking().expect("guettant");
                        let need = look.lurk_stature().expect("ses planches debout");
                        let holds = match lurk.spot.support {
                            Support::Screen => {
                                perch::follow_edge(area(&desk, look.stature().height), need, lurk.spot)
                                    .is_ok()
                            }
                            Support::Window(_) => {
                                perch::follow_flank(&desk.windows, SCREEN, need, lurk.spot).is_ok()
                            }
                        };
                        if seated || !holds {
                            return fail(
                                format!("image {frame} : arrivée sur un côté qui ne la porte pas"),
                                &story,
                            );
                        }
                    }
                    tally.arrived += 1;
                    // on lui parle : elle revient sur ses pas, elle n'apparaît pas ailleurs
                    if talking {
                        return fail(
                            format!("image {frame} : apparue ailleurs pendant qu'on lui parle"),
                            &story,
                        );
                    }
                    if seated {
                        tally.arrived_seated += 1;
                        let spot = capri.perched().expect("assise, donc posée");
                        if perch::follow(&desk.windows, SCREEN, look.stature(), spot).is_err() {
                            return fail(
                                format!("image {frame} : arrivée sur un bord qui ne la porte pas"),
                                &story,
                            );
                        }
                    } else if lurking {
                        // sur un côté : son attente de guetteuse remplace celle d'avant
                        lurk_arrival = Some(now);
                        floor_arrival = None;
                    } else if !lost {
                        floor_arrival = Some(now);
                    }
                    if lost {
                        tally.arrived_lost += 1;
                        // son côté parti pendant qu'elle y allait : elle se choisit vite une autre place
                        if matches!(heading_before, Some(Choice::Flank(_))) {
                            lurk_arrival = None;
                            floor_arrival = None;
                        }
                    }
                }
                Event::TurnedBack => {
                    tally.turned_back += 1;
                    if !talking {
                        return fail(
                            format!("image {frame} : revenue sur ses pas sans qu'on lui parle"),
                            &story,
                        );
                    }
                }
                Event::Halted => {
                    tally.halted += 1;
                    if !talking || !walking_before || look.is_walking(&capri) {
                        return fail(
                            format!("image {frame} : arrêtée en chemin sans qu'on lui parle"),
                            &story,
                        );
                    }
                }
                Event::Fidgeted => {
                    tally.fidgets += 1;
                    if !seated_before || talking || grooving || music_on || !roamer.is_enabled() {
                        return fail(
                            format!("image {frame} : un éclat alors qu'elle n'est pas libre"),
                            &story,
                        );
                    }
                    if look.gesture() != Some(Gesture::PerchGlitch) {
                        return fail(format!("image {frame} : un éclat qui ne se joue pas"), &story);
                    }
                }
                Event::LiesDown => {
                    tally.lay_downs += 1;
                    // assise, libre, sans musique, sa vie cochée, la place, ses planches là
                    if !seated_before
                        || rest_before != Rest::Awake
                        || talking
                        || music_on
                        || !roamer.is_enabled()
                        || !room
                        || !look.dressed().lying
                        || look.rest() != Rest::Lying
                    {
                        return fail(
                            format!("image {frame} : allongée alors qu'elle ne pouvait pas"),
                            &story,
                        );
                    }
                }
                Event::FallsAsleep { lying } => {
                    if lying {
                        tally.dozes_lying += 1
                    } else {
                        tally.dozes_standing += 1
                    }
                    if talking || music_on || !roamer.is_enabled() || look.rest() != (Rest::Asleep { lying })
                    {
                        return fail(
                            format!("image {frame} : endormie alors qu'elle ne pouvait pas"),
                            &story,
                        );
                    }
                }
                Event::WakesUp { lying, woken } => {
                    if woken {
                        tally.woken += 1
                    } else {
                        tally.woke_alone += 1
                    }
                    if matches!(look.rest(), Rest::Asleep { .. })
                        || (!lying && !woken && look.rest() != Rest::Waking)
                    {
                        return fail(format!("image {frame} : réveillée, et toujours endormie"), &story);
                    }
                }
                Event::Unsettled { why, .. } => {
                    tally.unsettled += 1;
                    // jamais pour rien : plus posée (pas cachée : c'est un geste), ou rassise sans la
                    // place
                    let fair = match why {
                        // (déjà en chemin au même pas, si Claude Code l'a fait venir près du curseur)
                        // (ou son bord parti sous elle allongée à ce pas, vu avant sa vie : « Changer de
                        // place » au même pas l'a peut-être déjà posée ailleurs, d'un coup sans ses
                        // planches de vie)
                        Unsettled::LedgeGone => {
                            ((!look.is_away() || look.is_traveling())
                                && (capri.perched().is_none() || !look.is_seated(&capri)))
                                || (place_lost && lying_before)
                        }
                        Unsettled::NoRoom => !room,
                        Unsettled::Undressed => !look.dressed().lying,
                    };
                    if !fair || look.rest() != Rest::Awake {
                        return fail(format!("image {frame} : {why:?} sans raison"), &story);
                    }
                }
                Event::SitsUp { .. } => {
                    tally.sit_ups += 1;
                    if look.rest() != Rest::Awake || capri.perched().is_none() {
                        return fail(format!("image {frame} : relevée, et {:?}", look.rest()), &story);
                    }
                }
                Event::Refused(hold) => {
                    tally.refused += 1;
                    let fair = match hold {
                        Hold::Carried => held_back,
                        Hold::Away => !here,
                        Hold::Talking => talking,
                        Hold::Music => grooving,
                        Hold::Walking => walking_before,
                    };
                    if !fair || !std::mem::take(&mut asked) {
                        return fail(format!("image {frame} : refus sans raison : {hold:?}"), &story);
                    }
                }
                Event::Summoned(answer) => {
                    match answer {
                        Answer::Comes => tally.comes += 1,
                        Answer::Near => tally.near += 1,
                        Answer::Again => tally.again += 1,
                        Answer::Held(_) => tally.held += 1,
                        Answer::Off => tally.off += 1,
                        Answer::Dismissed => tally.dismissed += 1,
                        Answer::NoRoom => tally.no_room += 1,
                    }
                    // seulement quand Claude Code attend (l'appel peut attendre qu'elle soit là), et sans
                    // interruption depuis au moins le délai
                    if !claude_waits {
                        return fail(
                            format!("image {frame} : {answer:?} sans que personne n'attende"),
                            &story,
                        );
                    }
                    if !waiting_since.is_some_and(|since| now - since >= summon::WAITS_AT_LEAST - 1e-9) {
                        return fail(
                            format!("image {frame} : {answer:?}, il n'attend que depuis {waiting_since:?}"),
                            &story,
                        );
                    }
                    let fair = match answer {
                        // là, ni tenue ni parlée, sa vie cochée, pas dans les dix secondes d'une
                        // arrivée près de lui, ni écartée de cette attente par l'utilisateur ; et pas
                        // déjà près du curseur
                        Answer::Comes => {
                            let fair = here
                                && !held_back
                                && !talking
                                && !hidden
                                && roamer.is_enabled()
                                && !near_before
                                && last_arrival.is_none_or(|at| now - at >= FOLLOW_EVERY - 1e-9)
                                && dismissed_at.is_none_or(|at| now - at >= WAIT_LONGEST - 1e-9);
                            // en chemin, ou déjà en train d'apparaître là-bas (partie d'un coup) ; jamais cachée
                            fair && !look.is_hidden()
                        }
                        // trop tôt après une arrivée : elle attend avec lui, et le rejoindra
                        Answer::Again => {
                            last_arrival.is_some_and(|at| now - at < FOLLOW_EVERY)
                                && matches!(roamer.venue(), Venue::Staying { .. })
                        }
                        Answer::Near => near_before,
                        Answer::Held(hold) => match hold {
                            Hold::Carried => held_back,
                            Hold::Away => !here,
                            Hold::Talking => talking,
                            Hold::Music | Hold::Walking => false,
                        },
                        Answer::Off => !roamer.is_enabled(),
                        Answer::Dismissed | Answer::NoRoom => true,
                    };
                    if !fair {
                        return fail(
                            format!(
                                "image {frame} : {answer:?} sans raison (dernière arrivée {last_arrival:?}, \
                                 écartée {dismissed_at:?}, près {near_before})"
                            ),
                            &story,
                        );
                    }
                }
                Event::Follows => {
                    tally.follows += 1;
                    // il attend encore, elle attendait avec lui, là, ni tenue, ni parlée, ni cachée, sa
                    // vie cochée ; le curseur loin d'elle depuis `FOLLOW_AFTER` au moins ; jamais dans
                    // les dix secondes d'une arrivée près de lui, ni écartée de cette attente
                    // (posée pendant qu'elle attend avec lui : pas avant `FOLLOW_EVERY`)
                    let fair = claude_waits
                        && put_at.is_none_or(|at| now - at >= FOLLOW_EVERY - 1e-9)
                        && staying_before
                        && here
                        && !held_back
                        && !talking
                        && !hidden
                        && roamer.is_enabled()
                        && far_since.is_some_and(|since| now - since >= FOLLOW_AFTER - 1e-9)
                        && last_arrival.is_none_or(|at| now - at >= FOLLOW_EVERY - 1e-9)
                        && dismissed_at.is_none_or(|at| now - at >= WAIT_LONGEST - 1e-9)
                        && !look.is_hidden()
                        && matches!(roamer.venue(), Venue::Coming { .. } | Venue::Staying { .. });
                    if !fair {
                        return fail(
                            format!(
                                "image {frame} : le suit sans raison (loin depuis {far_since:?}, dernière \
                                 arrivée {last_arrival:?}, écartée {dismissed_at:?})"
                            ),
                            &story,
                        );
                    }
                }
                Event::Resumes { long } => {
                    tally.resumed += 1;
                    tally.resumed_long += usize::from(long);
                    // il n'attend plus, ou depuis cinq minutes ; elle repart après une attente
                    // ordinaire (debout, assise, ou guettant ; vite, si son bord est parti sous elle au
                    // même pas), jamais plus tard : là, ou en train d'apparaître près du curseur (sa
                    // venue arrivée après la fin de l'attente) ; seulement tenue, cachée ou en chemin,
                    // ce qui suit en décide
                    if long != claude_waits {
                        return fail(
                            format!(
                                "image {frame} : reprend sa vie ({long}), Claude Code attend {claude_waits}"
                            ),
                            &story,
                        );
                    }
                    let waits = roamer.next() - now;
                    let lost = place_lost
                        || events.iter().any(|event| matches!(event, Event::Unsettled { .. }))
                        || (perched_before && capri.perched().is_none());
                    let least = if lost { 0.0 } else { STANDING.min - 1e-6 };
                    let free = !carried(&capri) && !look.is_hidden() && !look.is_traveling();
                    // posée à la main pendant cette attente et pas repartie depuis (aucune arrivée
                    // après son lâcher) : ses cinq minutes, comptées de son lâcher, tiennent ; jamais
                    // moins qu'une attente ordinaire
                    let by_hand = put_at
                        .filter(|&at| last_arrival == Some(at))
                        .map_or(0.0, |at| at + BY_HAND.max - now);
                    let most = SEATED.max.max(by_hand) + 1e-6;
                    put_at = None;
                    if free && !(least..=most).contains(&waits) {
                        return fail(
                            format!("image {frame} : reprend sa vie, et repart dans {waits} s"),
                            &story,
                        );
                    }
                }
            }
        }
        // effacée pour « Voir une intro » : la suite se joue, le film d'abord (s'il est là), puis
        // l'entrée (« se matérialise » : elle revient tout de suite)
        if let Some(entry) = encore.filter(|_| look.is_offstage()) {
            encore = None;
            tally.encores_started += 1;
            away_since = None;
            let mut playing = Suite::new(entry, with_film, false);
            if with_film {
                film = Some(frame + intro::FILM.frames());
                tally.encore_films += 1;
            } else {
                let place = capri_place(&capri);
                playing.begin_entry(&mut look, &mut capri, frame);
                if let Err(what) = entry_begun(&playing, &look, place, frame, &mut performing, tally) {
                    return fail(what, &story);
                }
                if playing.is_over() {
                    roamer.came_back(now, &capri);
                    asked = false;
                }
            }
            suite = (!playing.is_over()).then_some(playing);
            story.push(format!("{frame} : l'intro {} commence", entry.key));
        }
        // effacée entre deux places, elle est déplacée et apparaît dans le même pas ; sauf retirée sans
        // autre place, à attendre que le curseur s'éloigne, `LIE_LOW` au plus
        if look.is_between() {
            let waits = roamer.is_lying_low()
                && again_at.is_some_and(|at| now < at + f64::from(GLIDE) + LIE_LOW + 1e-6);
            if !waits {
                return fail(format!("image {frame} : effacée entre deux places, et pas déplacée"), &story);
            }
            tally.lying_low_steps += 1;
        }
        if hidden != look.is_hidden() {
            return fail(
                format!("image {frame} : cachée {hidden}, mais is_hidden {}", look.is_hidden()),
                &story,
            );
        }
        if roamer.heading().is_some() && !look.is_traveling() {
            return fail(format!("image {frame} : une destination, mais pas en chemin"), &story);
        }
        // sa téléportation : un glitch seulement en chemin, en train d'apparaître ou de s'effacer, jamais
        // là ; il finit toujours, moins d'une demi-seconde après ce qui l'a fait commencer (un nouveau
        // glitch, d'une autre graine, compris) ; et ses planches `arrive` et `leave` ne se montrent
        // jamais pendant un changement de place, ni à son départ, ni à son arrivée
        if look.is_here() || capri.is_held() {
            arriving_trip = false;
        }
        if !look.is_gone() {
            let picture = look.picture(&capri);
            match picture.glitch {
                Some(teleport) => {
                    tally.glitch_steps += 1;
                    if glitch_seed != Some(teleport.seed) {
                        glitch_seed = Some(teleport.seed);
                        glitch_anchor = glitch_anchor.max(frame);
                    }
                    if look.is_here() || teleport.drawing >= AWAY.len() || picture.mouth.is_some() {
                        return fail(format!("image {frame} : là, et dans un glitch : {picture:?}"), &story);
                    }
                    if frame >= glitch_anchor + AWAY.frames() {
                        return fail(
                            format!(
                                "image {frame} : un glitch qui ne finit pas (depuis l'image {glitch_anchor})"
                            ),
                            &story,
                        );
                    }
                }
                None => glitch_seed = None,
            }
            let old_drawing = matches!(
                picture.drawing,
                Drawing::Life(cell) if matches!(cell.strip, life::Strip::Arrive | life::Strip::Leave)
            );
            if old_drawing && (look.is_traveling() || arriving_trip) {
                return fail(format!("image {frame} : en chemin, son ancien dessin : {picture:?}"), &story);
            }
        }
        if desk.reads > decisions {
            return fail(format!("{} lectures pour {decisions} décisions", desk.reads), &story);
        }
        // ne guettant plus (son côté perdu, une prise, une intro…), son attente de guetteuse ne compte
        // plus (une prise : 5 minutes, plus longue)
        if capri.lurking().is_none() && !look.is_traveling() {
            lurk_arrival = None;
        }
        // elle guette : sortie tout entière une fois là, ce qui se voit d'elle dans l'écran et non
        // vide, son côté sous elle ; sa glissade finit ; ni geste (sauf une erreur) ni repos ; sa boucle, penchée
        if let Some(lurk) = capri.lurking() {
            if let Stance::Lurking { toward, .. } = capri.stance()
                && capri.is_gliding()
            {
                tally.glide_steps += 1;
                // une glissade : dans un sens, d'un côté (revenue sur ses pas, ou ailleurs, une autre)
                let same =
                    glide_to.is_some_and(|(to, spot)| to == toward && spot.support == lurk.spot.support);
                gliding_for = if same { gliding_for + 1 } else { 1 };
                glide_to = Some((toward, lurk.spot));
                if gliding_for > (GLIDE * 24.0).ceil() as u64 + 1 {
                    return fail(format!("image {frame} : elle glisse depuis {gliding_for} pas"), &story);
                }
            } else {
                gliding_for = 0;
                glide_to = None;
            }
            // (seul le glitch d'une erreur passe sur elle quand elle guette)
            if look.gesture().is_some_and(|gesture| gesture != Gesture::Jolt) || look.rest() != Rest::Awake {
                return fail(
                    format!("image {frame} : guettant, {:?} et {:?}", look.gesture(), look.rest()),
                    &story,
                );
            }
            if !look.is_gone() {
                let picture = look.picture(&capri);
                let leaning =
                    picture.lean.is_some_and(|lean| lean.wall == lurk.at.x && lean.side == lurk.spot.side);
                if !matches!(picture.drawing, Drawing::Stand(_)) || !leaning {
                    return fail(format!("image {frame} : guettant, dessinée {picture:?}"), &story);
                }
            }
            if look.is_here() {
                tally.lurk_steps += 1;
                let (seen, shown) = (look.visible(&capri), look.shown(&capri));
                // tout ce qui se voit d'elle dans l'écran, et la place de son bandeau dedans
                let within = |inner: Rect| {
                    inner.min.x >= seen.min.x - 0.01
                        && inner.max().x <= seen.max().x + 0.01
                        && inner.min.y >= seen.min.y - 0.01
                        && inner.max().y <= seen.max().y + 0.01
                };
                if capri.lurk_out() != Some(1.0)
                    || seen.size.x <= 0.0
                    || seen.size.y <= 0.0
                    || outside_seen(&capri, &look) > 0.01
                    || !within(shown)
                {
                    return fail(
                        format!(
                            "image {frame} : là, guettant, sortie {:?}, on voit {seen:?}, son bandeau sur {shown:?}",
                            capri.lurk_out()
                        ),
                        &story,
                    );
                }
                let need = look.lurk_stature().expect("ses planches debout");
                match lurk.spot.support {
                    Support::Window(_) => {
                        if !desk.perch || perch::follow_flank(&desk.windows, SCREEN, need, lurk.spot).is_err()
                        {
                            return fail(format!("image {frame} : guettant sans côté sous elle"), &story);
                        }
                    }
                    // depuis un bord de l'écran : son bord sous elle, et ce qui se voit d'elle dans
                    // la part de l'écran où elle guette (ni sous la barre des menus, ni dans le Dock)
                    Support::Screen => {
                        tally.edge_steps += 1;
                        let work = area(&desk, look.stature().height);
                        if perch::follow_edge(work, need, lurk.spot).is_err() {
                            return fail(
                                format!("image {frame} : guettant sans bord de l'écran sous elle"),
                                &story,
                            );
                        }
                        let inside = seen.min.x >= work.min.x - 0.5
                            && seen.max().x <= work.max().x + 0.5
                            && seen.min.y >= work.min.y - 0.5
                            && seen.max().y <= work.max().y + 0.5;
                        if !inside {
                            return fail(
                                format!(
                                    "image {frame} : depuis un bord de l'écran, on voit {seen:?} hors de {work:?}"
                                ),
                                &story,
                            );
                        }
                    }
                }
            }
        } else {
            gliding_for = 0;
            glide_to = None;
        }
        // un geste à la fois, et il finit ; ni en marchant, ni tenue
        if let (Some(gesture), Some(since)) = (look.gesture(), look.gesture_since()) {
            if frame >= since + gesture.frames() || gesture.frames() > LONGEST_GESTURE {
                return fail(format!("image {frame} : {gesture:?} depuis l'image {since}, pas fini"), &story);
            }
            if look.is_walking(&capri) || carried(&capri) || !look.is_here() {
                return fail(format!("image {frame} : {gesture:?} en marchant, tenue ou partie"), &story);
            }
        }
        let shown = look.picture(&capri);
        let drawn = match shown.drawing {
            Drawing::Life(cell) => match cell.strip {
                life::Strip::Glitch => Some(Gesture::Rise),
                life::Strip::Grin => Some(Gesture::Grin),
                _ => None,
            },
            Drawing::Perch(cell) if cell.strip == sheets::Strip::PerchGlitch => Some(Gesture::PerchGlitch),
            _ => None,
        };
        // le glitch d'une erreur : seulement pendant son geste, sur son dessin du moment, là, jamais avec
        // sa téléportation ni sa bouche, ni endormie ; il finit à son heure (plus bas)
        let drawn = match shown.jolt {
            Some(jolt) => {
                tally.jolt_steps += 1;
                let asleep = matches!(look.rest(), Rest::Asleep { .. } | Rest::Waking);
                if drawn.is_some()
                    || shown.glitch.is_some()
                    || shown.mouth.is_some()
                    || jolt.drawing >= HIT.len()
                    || asleep
                    || !look.is_here()
                    || carried(&capri)
                {
                    return fail(format!("image {frame} : le glitch d'une erreur, et {shown:?}"), &story);
                }
                Some(Gesture::Jolt)
            }
            None => drawn,
        };
        if drawn.is_some() && drawn != look.gesture() {
            return fail(format!("image {frame} : {drawn:?} dessiné, {:?} en cours", look.gesture()), &story);
        }
        if look.gesture() == Some(Gesture::Jolt) && shown.jolt.is_none() {
            return fail(format!("image {frame} : elle encaisse, et rien ne se voit"), &story);
        }
        // caressée, ses yeux fermés : son clignement de sa pose, sur son bord, rien d'autre
        let closing = match shown.drawing {
            Drawing::Perch(cell) => cell.strip == sheets::Strip::PerchBlink,
            Drawing::Lie(cell) => cell.strip == lie::Strip::LieBlink,
            _ => false,
        };
        if look.gesture().is_some_and(Gesture::shuts_her_eyes) && !closing {
            return fail(format!("image {frame} : les yeux fermés, et dessinée {shown:?}"), &story);
        }
        // tant qu'elle attend avec Claude Code
        tally.staying_steps += usize::from(matches!(roamer.venue(), Venue::Staying { .. }));
        // tenue, avec sa planche en l'air, elle pend (sa mèche vérifiée au glissé, plus haut)
        if look.is_dangling(&capri) {
            tally.dangling += 1;
        } else if capri.is_held() && look.is_here() && look.has_move(life::Strip::Dangle) {
            return fail(format!("image {frame} : tenue sans pendre"), &story);
        }
        // sa marche finit : elle arrive, ou elle s'arrête (on lui parle, une prise, cachée)
        if look.is_walking(&capri) {
            tally.walking += 1;
            if let Some((steps, _, _)) = walk.as_mut() {
                *steps += 1;
                if *steps > (WALK_LONGEST * 24.0) as u64 + 2 {
                    return fail(format!("image {frame} : elle marche depuis {steps} pas"), &story);
                }
            }
        } else if let Some((_, _, to)) = walk.take() {
            // une marche finie sans rien pour la déranger : elle arrive là où elle allait, ou au
            // bord de l'écran, et c'est une arrivée debout
            let arrived = events.contains(&Event::Arrived { seated: false, lurking: false, lost: false });
            if calm_life && !carried(&capri) && look.is_here() && !hidden && !walk_disturbed {
                if !arrived {
                    return fail(format!("image {frame} : sa marche finie sans arriver"), &story);
                }
                let feet = capri.feet().x;
                if (feet - to).abs() > 1.0 && edges(&capri).is_empty() {
                    return fail(format!("image {frame} : arrivée en {feet}, elle allait en {to}"), &story);
                }
                if capri.stance() != Stance::Floating {
                    return fail(format!("image {frame} : arrivée, et {:?}", capri.stance()), &story);
                }
            }
            tally.walks_arrived += usize::from(arrived);
        }
        // jamais coincée (une intro qu'elle joue est bornée plus haut)
        // (sa glissade de derrière une fenêtre se compte en pas, plus haut, pas en images : quand le
        // temps passe par à-coups, son corps n'avance que d'un pas)
        if !hidden && !look.is_here() && !look.is_performing() && !capri.is_gliding() {
            let since = *away_since.get_or_insert(frame);
            if frame - since > SETTLED_WITHIN && frame - toggled_at > SETTLED_WITHIN {
                return fail(format!("image {frame} : montrée, mais pas là depuis l'image {since}"), &story);
            }
        } else {
            away_since = None;
        }
        if hidden && !look.is_gone() && frame - toggled_at > SETTLED_WITHIN && !capri.is_gliding() {
            return fail(format!("image {frame} : cachée, mais à moitié effacée"), &story);
        }
        // son repos : jamais endormie pendant qu'on lui parle ; allongée, toujours sur un bord où elle
        // tient allongée, ses planches là ; endormie debout, immobile ; et elle finit toujours
        let rest = look.rest();
        if talking && matches!(rest, Rest::Asleep { .. }) {
            return fail(format!("image {frame} : endormie pendant qu'on lui parle"), &story);
        }
        match rest {
            Rest::Lying | Rest::Asleep { lying: true } => {
                tally.lying_steps += 1;
                tally.asleep_steps += usize::from(rest != Rest::Lying);
                if capri.perched().is_none() || !look.dressed().lying || !room_to_lie(&look, &capri, &desk) {
                    return fail(
                        format!(
                            "image {frame} : allongée hors d'un bord (posée {}, planches {}, place {})",
                            capri.perched().is_some(),
                            look.dressed().lying,
                            room_to_lie(&look, &capri, &desk)
                        ),
                        &story,
                    );
                }
                let since = *lain_at.get_or_insert(now);
                if now - since > LIE_LONGEST + 180.0 {
                    return fail(format!("image {frame} : allongée depuis {} s", now - since), &story);
                }
            }
            _ => lain_at = None,
        }
        match rest {
            Rest::Asleep { lying: false } | Rest::Waking => {
                tally.asleep_steps += usize::from(rest != Rest::Waking);
                if capri.stance() != Stance::Floating || capri.perched().is_some() || !look.dressed().sleeping
                {
                    return fail(format!("image {frame} : endormie debout, et {:?}", capri.stance()), &story);
                }
                let since = *dozing_at.get_or_insert(now);
                if now - since > UP_ASLEEP.max + 180.0 {
                    return fail(format!("image {frame} : endormie debout depuis {} s", now - since), &story);
                }
            }
            _ => dozing_at = None,
        }
        // jamais dessinée dans une planche qui n'est pas là
        match look.picture(&capri).drawing {
            Drawing::Lie(_) if !look.dressed().lying => {
                return fail(format!("image {frame} : allongée sans ses planches"), &story);
            }
            Drawing::Life(cell) if life::Strip::NAP.contains(&cell.strip) && !look.dressed().sleeping => {
                return fail(format!("image {frame} : endormie debout sans ses planches"), &story);
            }
            _ => {}
        }
        // là et debout, éveillée, son tour avance (un geste l'arrête au plus le temps du plus long)
        let upright = capri.stance() == Stance::Floating || capri.lurking().is_some();
        if !hidden && look.is_here() && upright && !look.is_resting() {
            let mut probe = capri.clone();
            probe.step(0.0, frame + LONGEST_GESTURE + 1);
            if probe.tour() == capri.tour() {
                return fail(format!("image {frame} : là, debout, son tour figé"), &story);
            }
        }
        // posée, avec ses planches assises : dessinée assise (sauf en train de s'effacer debout,
        // posée entre-temps), et toujours sur son bord, même en train d'y apparaître ou de s'en effacer
        if look.has_perch()
            && !capri.is_held()
            && let Some(seat) = capri.seat()
        {
            let picture = look.picture(&capri);
            // de son côté (le lot 7 : tournée, son point posé est le miroir de l'ordinaire). Ce calcul
            // reprend celui du code (`Strip::seat_on`) : il ne prouve que son dessin est posé là où son
            // côté le dit ; que ce point soit bien sur ce qui repose sur le bord, de chaque dessin de sa
            // boucle, de son arrivée et de son départ tournés, l'essai sur ses vraies planches le prouve
            // (`the_real_turned_sheets_match_their_description_when_present`, dans l'app)
            let seat_uv = match picture.drawing {
                Drawing::Perch(cell) => {
                    let ((x, y), (w, h)) = (cell.strip.seat_on(picture.aspect), cell.strip.cell());
                    Some(Vec2::new(x as f32 / w as f32, y as f32 / h as f32))
                }
                Drawing::Lie(cell) => {
                    let ((x, y), (w, h)) = (cell.strip.seat_on(picture.aspect), cell.strip.cell());
                    Some(Vec2::new(x / w as f32, y as f32 / h as f32))
                }
                _ => None,
            };
            match seat_uv {
                Some(uv) => {
                    let line =
                        picture.rect.min + Vec2::new(picture.rect.size.x * uv.x, picture.rect.size.y * uv.y);
                    if (line - seat).length() > 2.0 {
                        return fail(
                            format!("image {frame} : assise à {line:?}, son bord en {seat:?}"),
                            &story,
                        );
                    }
                }
                // sans aucun côté de sa pose assise chargé (ses planches assises ordinaires lâchées et
                // pas encore rechargées : le lot 7), elle se tient debout sur son bord
                _ if !look.is_away() => {
                    return fail(
                        format!("image {frame} : posée, mais dessinée debout : {picture:?}"),
                        &story,
                    );
                }
                _ => {}
            }
        }
        // hors d'une intro qu'elle joue, jamais plus hors de l'écran qu'au pas précédent ; et lâchée en
        // partie dehors, elle revient dedans à chaque pas (guettant : ce qui se voit d'elle)
        let out = outside_seen(&capri, &look);
        if look.is_performing() {
            last_out = None;
        } else {
            if let Some(last) = last_out
                && out > last + 0.01 + std::mem::take(&mut redressed)
            {
                return fail(format!("image {frame} : plus hors de l'écran ({last} → {out})"), &story);
            }
            if out > 0.5 {
                tally.outside += 1;
                // (au pas où son lancer finit, elle ne flotte que depuis la fin de ce pas : son retour
                // commence au suivant)
                if capri.stance() == Stance::Floating
                    && stance_before == Stance::Floating
                    && last_out.is_some_and(|last| out >= last)
                {
                    return fail(format!("image {frame} : lâchée dehors, elle n'y revient pas"), &story);
                }
            }
            last_out = Some(out);
        }
        // son élan (le lot 12)
        if let Err(what) = tilting(
            &look,
            &capri,
            frame,
            &mut last_tilt,
            &mut checked,
            std::mem::take(&mut tilt_reset),
            tally,
        ) {
            return fail(format!("image {frame} : {what}"), &story);
        }
        // rien ne la bouscule depuis une seconde et quart : son élan est retombé, son inclinaison est
        // celle de son balancement (bornée par la place)
        let leaning = (std::mem::discriminant(&capri.stance()), capri.is_swaying());
        let bustled = carried(&capri) || last_lean != Some(leaning);
        last_lean = Some(leaning);
        calm_tilt = if bustled { 0 } else { calm_tilt + 1 };
        if calm_tilt > 30 {
            tally.settled_checks += 1;
            let sway = Tilting::standard().sway;
            let angle =
                (!look.is_gone()).then(|| look.picture(&capri).tilt).flatten().map_or(0.0, |t| t.angle);
            if capri.heel() != 0.0 || angle.abs() > sway + 1e-6 {
                return fail(
                    format!(
                        "image {frame} : son élan pas retombé ({}°, penchée de {}°)",
                        capri.heel().to_degrees(),
                        angle.to_degrees()
                    ),
                    &story,
                );
            }
        }
        // ses deux côtés (le lot 7)
        if sides {
            let here = place(&look, &capri, seen_carried);
            let before = std::mem::replace(&mut last_place, here);
            // ce pas l'a fait partir, arriver, apparaître (montrée, une intro) : une place prise
            let moved = story[told.min(story.len())..].iter().any(|line| {
                ["Leaves", "Arrived", "Summoned", "intro", "film", "cachée"]
                    .iter()
                    .any(|word| line.contains(word))
            });
            let stayed = before.is_some() && before == here && !moved;
            if let Some(change) = look.take_side_change() {
                tally.side_changes += 1;
                story.push(format!("{frame} : {}", change.describe()));
                match change.why {
                    SideWhy::Talk => {
                        tally.side_talks += 1;
                        if !talking
                            || change.aspect != Aspect::Ordinary
                            || capri.perched().is_some_and(|_| look.is_seated(&capri))
                        {
                            return fail(format!("image {frame} : {change:?} sans parler debout"), &story);
                        }
                    }
                    _ if stayed => {
                        return fail(format!("image {frame} : {change:?} sans prendre une place"), &story);
                    }
                    _ => {}
                }
            }
            if !look.is_gone() {
                let picture = look.picture(&capri);
                let dressed = look.sides_dressed();
                let ready = match (picture.drawing, picture.aspect) {
                    (Drawing::Perch(_), aspect) => dressed.perch[aspect.index()],
                    (Drawing::Stand(_), Aspect::Turned) => dressed.stand[1],
                    (Drawing::Lie(_), aspect) => dressed.lie[aspect.index()],
                    (_, Aspect::Ordinary) => true,
                    // tournée, jamais autre chose que ses poses : aucun miroir d'une autre image
                    (_, Aspect::Turned) => false,
                };
                if !ready {
                    return fail(
                        format!("image {frame} : dessinée sans ses planches de ce côté : {picture:?}"),
                        &story,
                    );
                }
                if picture.aspect == Aspect::Turned {
                    if picture.mouth.is_some() || picture.lean.is_some() || capri.lurking().is_some() {
                        return fail(
                            format!("image {frame} : tournée avec sa bouche, ou guettant : {picture:?}"),
                            &story,
                        );
                    }
                    match picture.drawing {
                        Drawing::Stand(_) => tally.turned_standing += 1,
                        Drawing::Perch(_) => tally.turned_seated += 1,
                        _ => tally.turned_lying += 1,
                    }
                }
                // allongée de son côté, la place qu'il lui faut de ce côté-là
                if let Drawing::Lie(_) = picture.drawing {
                    let need = capri_core::look::lying_stature_on(look.stature().height, look.aspect());
                    if picture.aspect != look.aspect() || look.lying_stature() != Some(need) {
                        return fail(
                            format!(
                                "image {frame} : allongée {:?}, son côté {:?}",
                                picture.aspect,
                                look.aspect()
                            ),
                            &story,
                        );
                    }
                }
            }
            // au repos (ni tenue, ni en chemin, ni dans une intro), jamais ses deux côtés d'une pose lourde
            // voulus et chargés à la fois (son côté pas encore chargé, l'autre, qui l'est, reste voulu)
            let (wanted, dressed) = (look.side_wants(), look.sides_dressed());
            let restful = stayed;
            let both = |want: [bool; 2], there: [bool; 2]| want == [true, true] && there == [true, true];
            if restful && (both(wanted.perch, dressed.perch) || both(wanted.lie, dressed.lie)) {
                return fail(
                    format!(
                        "image {frame} : au repos, ses deux côtés voulus : {wanted:?} ; là {}, en chemin {}, {:?}, {:?}",
                        look.is_here(),
                        look.is_traveling(),
                        capri.stance(),
                        here
                    ),
                    &story,
                );
            }
        }
        // son empreinte : où elle est, ce qu'on dessine
        let picture = look.picture(&capri);
        (picture.rect.min.x as i64, picture.rect.min.y as i64, capri.perched().map(|spot| spot.window))
            .hash(&mut print);
    }
    Ok(print.finish())
}

/// Son élan, à la fin d'un pas (l'image `frame`). Seuls ses dessins qui penchent (`Look::leans`) sont
/// penchés, de ce que son corps penche avec ses silhouettes (`Look::build`) ; penchée, aucune bande
/// d'aucune de ses silhouettes (les coins de son rectangle, tournés) n'est plus loin hors de l'écran
/// que la même bande droite, au même endroit, ni le haut ou le bas d'aucune ; `Look::visible`
/// contient son dessin penché ; seul ce qui se voit d'elle penchée l'attrape (ses masques sont pleins
/// ici : le curseur l'attrape si et seulement si, redressé, il est sur son dessin). En marche, endormie
/// debout ou s'y réveillant, pendant une intro qu'elle joue, arrivant ou s'effaçant : droite. Et,
/// comparée à la fin du pas précédent (`last`), son inclinaison n'a pas changé de plus que sa borne,
/// sauf si quelque chose l'a changée d'un coup (`reset` : une prise, une nouvelle taille, cachée ou
/// montrée) : en vol (ou au pas où il s'arrête), que de ce que son élan a changé, son balancement
/// commençant au plus ; ailleurs, de son balancement en plus (il commence et cesse d'un coup), et de
/// ce que la place pour pencher change près d'un bord (son flottement, l'arrondi de sa place).
fn tilting(
    look: &Look,
    capri: &Capri,
    frame: u64,
    last: &mut Option<(u64, f32, f32, bool)>,
    checked: &mut Option<(Tilt, Rect)>,
    reset: bool,
    tally: &mut Tally,
) -> Result<(), String> {
    let picture = (!look.is_gone()).then(|| look.picture(capri));
    // (dans le glitch d'une erreur ou d'un trajet compris : il se calcule sur son dessin du moment)
    let Some(picture) = picture else {
        *last = None;
        return Ok(());
    };
    let leans = picture.lean.is_none() && Look::leans(picture.drawing);
    if !leans && picture.tilt.is_some() {
        return Err(format!("dessinée {:?}, penchée {:?}", picture.drawing, picture.tilt));
    }
    // tous ses dessins qui penchent portent ce que son corps penche, avec ses silhouettes (qu'il a
    // reçues : vérifié de temps en temps)
    if frame.is_multiple_of(64) && capri.build() != look.build() {
        return Err("son corps n'a pas ses silhouettes".to_owned());
    }
    if leans && picture.tilt != capri.tilt() {
        return Err(format!(
            "dessinée {:?}, penchée {:?} au lieu de son corps",
            picture.drawing, picture.tilt
        ));
    }
    let flying = matches!(capri.stance(), Stance::Thrown { .. });
    let angle = picture.tilt.map_or(0.0, |tilt| tilt.angle);
    let state = leans.then_some((angle, capri.heel(), flying));
    // en vol, son inclinaison montrée est son élan, que la place près d'un bord ne coupe jamais (son
    // élan s'y redresse lui-même, `Capri::flight_room`) : d'un pas au suivant, elle ne change donc
    // que de ce que son élan peut changer, `Tilting::heel_step_most` (vérifié plus bas)
    let slack = if capri.heel().abs() < 1e-4 { 1e-4 } else { 1e-6 };
    if leans && flying && (angle - capri.heel()).abs() > slack {
        return Err(format!(
            "en vol, montrée penchée de {}°, son élan de {}°",
            angle.to_degrees(),
            capri.heel().to_degrees()
        ));
    }
    if let (Some((now, heel, _)), Some((at, before, heel_before, flew))) = (state, *last)
        && !reset
        && frame - at <= 3
    {
        let (change, heel_change) = ((now - before).abs(), (heel - heel_before).abs());
        tally.tilt_compared += usize::from(now != 0.0 || before != 0.0);
        tally.tilt_largest_step = tally.tilt_largest_step.max(change.to_degrees());
        let standard = Tilting::standard();
        let eased = standard.heel_step_most(1.0 / 24.0);
        // en vol : rien d'autre ne change son inclinaison que son élan (et, au pas où son vol
        // s'arrête, son balancement qui commence), et la place pour pencher près d'un bord, de ce
        // qu'elle en retranchait à l'un ou l'autre pas (son élan s'y prépare : c'est peu) ; ailleurs,
        // près d'un bord, la place change aussi avec son image debout : de tout ce qu'elle voulait
        // pencher au plus
        let strict = flying || flew;
        let room = if strict {
            (heel_before - before).abs() + (heel - now).abs()
        } else {
            heel_before.abs() + standard.sway
        };
        tally.tilt_cuts += usize::from(!strict && change > heel_change + standard.sway + 1e-4);
        tally.tilt_strict += usize::from(strict);
        if flying && flew {
            let cut = (change - heel_change).max(0.0).to_degrees();
            tally.flight_cut_most = tally.flight_cut_most.max(cut);
            // la borne, tirée du code : ce que son élan lissé peut changer en un pas
            if change > eased + 1e-4 {
                return Err(format!(
                    "en vol, un saut d'inclinaison de {}° à {}° (au plus {}°)",
                    before.to_degrees(),
                    now.to_degrees(),
                    eased.to_degrees()
                ));
            }
        }
        if heel_change > eased + 1e-4 || change > heel_change + standard.sway + room + 1e-4 {
            return Err(format!(
                "un saut d'inclinaison de {}° à {}° (son élan de {}° à {}°, au plus {}°)",
                before.to_degrees(),
                now.to_degrees(),
                heel_before.to_degrees(),
                heel.to_degrees(),
                eased.to_degrees()
            ));
        }
    }
    // (au pas d'un changement d'un coup, rien à comparer au suivant)
    *last = state.filter(|_| !reset).map(|(angle, heel, flying)| (frame, angle, heel, flying));
    // en marche, endormie debout ou en train de s'y réveiller, pendant une intro qu'elle joue, en train
    // de se matérialiser ou de s'effacer : droite, dès le pas où elle s'y met
    let still = look.is_walking(capri)
        || look.is_performing()
        || matches!(look.rest(), Rest::Asleep { lying: false } | Rest::Waking)
        || matches!(picture.drawing, Drawing::Life(cell) if matches!(cell.strip, life::Strip::Arrive | life::Strip::Leave));
    if still && picture.tilt.is_some() {
        return Err(format!(
            "en marche, endormie, arrivant ou dans une intro, penchée de {}°",
            angle.to_degrees()
        ));
    }
    let Some(tilt) = picture.tilt else { return Ok(()) };
    tally.tilted_steps += 1;
    tally.tilted_flying += usize::from(flying);
    // ses silhouettes sur son image debout dessinée (sa hanche est le pivot) : aucune bande penchée plus
    // loin hors de l'écran que droite
    let size = capri.size();
    let hip = capri.build().hip;
    let rect = Rect::new(tilt.pivot - Vec2::new(size.x * hip.x, size.y * hip.y), size);
    if *checked != Some((tilt, rect)) {
        let beyond = further_out(&capri.build(), rect, tilt);
        if beyond > 0.01 {
            return Err(format!(
                "penchée de {}°, une bande va {beyond} px plus loin hors de l'écran",
                angle.to_degrees()
            ));
        }
        *checked = Some((tilt, rect));
    }
    // son dessin tel qu'il est dessiné (étiré en vol ; ses planches de vie plus larges), penché : ses
    // quatre coins tournés sont dans ce que `visible` dit
    let visible = look.visible(capri);
    for corner in corner_points(picture.rect) {
        let p = tilt.turned(corner);
        let inside = p.x >= visible.min.x - 0.01
            && p.y >= visible.min.y - 0.01
            && p.x <= visible.max().x + 0.01
            && p.y <= visible.max().y + 0.01;
        if !inside {
            return Err(format!("penchée, son coin en {p:?}, `visible` dit {visible:?}"));
        }
    }
    // ce qui l'attrape : son dessin redressé (près de ses coins, droits et penchés ; une image sur
    // quatre, ce qui suffit, et garde l'essai rapide)
    if look.is_here() && frame.is_multiple_of(4) {
        let rect = picture.rect;
        let inward = |corner: Vec2, toward: Vec2| {
            let way = toward - corner;
            corner + way * (1.5 / way.length().max(1.0))
        };
        let center = rect.min + rect.size * 0.5;
        let points = corner_points(rect).into_iter().map(|corner| inward(corner, center)).chain(
            corner_points(rect).into_iter().map(|corner| inward(tilt.turned(corner), tilt.turned(center))),
        );
        for p in points {
            let expected = rect.to_unit(tilt.upright(p)).is_some();
            if look.is_over(capri, p) != expected {
                return Err(format!(
                    "penchée de {}°, le curseur en {p:?} : {expected} attendu",
                    tilt.angle.to_degrees()
                ));
            }
        }
    }
    Ok(())
}

/// Penchée de `tilt`, ses silhouettes (`build`) sur son image debout `rect` : de combien, au plus, une
/// bande (les quatre coins de son rectangle, tournés) va plus loin hors de l'écran que la même bande
/// droite, et de même le haut et le bas de chacune. Calculé ici, à plat, sans le code du corps (l'essai
/// le fait des millions de fois en version de débogage).
fn further_out(build: &capri_core::body::Build, rect: Rect, tilt: Tilt) -> f32 {
    let (sin, cos) = tilt.angle.sin_cos();
    let turn = |(x, y): (f32, f32)| {
        let (dx, dy) = (x - tilt.pivot.x, y - tilt.pivot.y);
        (tilt.pivot.x + dx * cos - dy * sin, tilt.pivot.y + dx * sin + dy * cos)
    };
    // la boîte de toutes ses bandes, penchée, dans l'écran : aucune ne va dehors (le plus souvent)
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for shape in build.shapes.iter().flatten() {
        for (index, band) in shape.bands.iter().enumerate() {
            let Some((x0, x1)) = *band else { continue };
            let y = |at: f32| rect.min.y + rect.size.y * at / shape.bands.len() as f32;
            lo = (lo.0.min(rect.min.x + rect.size.x * x0), lo.1.min(y(index as f32)));
            hi = (hi.0.max(rect.min.x + rect.size.x * x1), hi.1.max(y(index as f32 + 1.0)));
        }
    }
    let corners = [lo, (hi.0, lo.1), hi, (lo.0, hi.1)].map(turn);
    let inside = corners
        .iter()
        .all(|&(x, y)| x >= SCREEN.min.x && x <= SCREEN.max().x && y >= SCREEN.min.y && y <= SCREEN.max().y);
    if inside {
        return 0.0;
    }
    let mut most = 0.0f32;
    for shape in build.shapes.iter().flatten() {
        let count = shape.bands.len() as f32;
        let (top, bottom) = (rect.min.y + rect.size.y * shape.top, rect.min.y + rect.size.y * shape.bottom);
        let (mut up, mut down) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (index, band) in shape.bands.iter().enumerate() {
            let Some((x0, x1)) = *band else { continue };
            let y0 = (rect.min.y + rect.size.y * index as f32 / count).max(top);
            let y1 = (rect.min.y + rect.size.y * (index + 1) as f32 / count).min(bottom);
            if y1 <= y0 {
                continue;
            }
            let (bx0, bx1) = (rect.min.x + rect.size.x * x0, rect.min.x + rect.size.x * x1);
            let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for (x, y) in [(bx0, y0), (bx1, y0), (bx1, y1), (bx0, y1)] {
                let (dx, dy) = (x - tilt.pivot.x, y - tilt.pivot.y);
                let (px, py) = (tilt.pivot.x + dx * cos - dy * sin, tilt.pivot.y + dx * sin + dy * cos);
                (lo_x, lo_y, hi_x, hi_y) = (lo_x.min(px), lo_y.min(py), hi_x.max(px), hi_y.max(py));
            }
            most = most.max(SCREEN.min.x.min(bx0) - lo_x).max(hi_x - SCREEN.max().x.max(bx1));
            up = (up.0.min(y0), up.1.min(lo_y));
            down = (down.0.max(y1), down.1.max(hi_y));
        }
        most = most.max(SCREEN.min.y.min(up.0) - up.1).max(down.1 - SCREEN.max().y.max(down.0));
    }
    most
}

/// Prise penchée debout (`Look::picture` penchée, pas guettant) : de combien son corps peut bouger en
/// se redressant autour du point tenu, au plus. Le curseur à `r` de sa hanche, penchée de `θ` : son
/// image tourne de `θ` autour du curseur, et sa hanche avec, de `2 · r · sin(|θ| / 2)`. Le point tenu
/// est pris sur son image debout telle qu'elle est dessinée, à proportion : décalée de sa place (son
/// flottement, qui cesse quand on la tient), et un peu étirée ou écrasée (un geste), ce qui déplace
/// d'autant plus le point tenu qu'il est loin de son coin. Et la prise rejoue le curseur. `None` hors
/// d'une telle prise.
fn redress_bound(look: &Look, capri: &Capri, grab: &capri_core::input::Grab) -> Option<f32> {
    let picture = look.picture(capri);
    let tilt = picture.tilt.filter(|_| picture.lean.is_none())?;
    let r = (grab.at - tilt.pivot).length();
    let (drawn, size) = (capri.pose().rect, capri.size());
    let held = tilt.upright(grab.at) - drawn.min;
    let rescaled =
        Vec2::new(held.x * (1.0 - size.x / drawn.size.x), held.y * (1.0 - size.y / drawn.size.y)).length();
    let offset = (drawn.min - capri.position()).length();
    Some(2.0 * r * (tilt.angle.abs() / 2.0).sin() + offset + rescaled + 1.5 * trail_length(grab) + 0.01)
}

/// Prise penchée debout : son corps n'a pas bougé de plus que se redresser ne l'impose (`bound`).
fn redressed_within(
    capri: &Capri,
    grab: &capri_core::input::Grab,
    before: Vec2,
    bound: Option<f32>,
) -> Result<(), String> {
    let Some(bound) = bound else { return Ok(()) };
    let moved = (capri.position() - before).length();
    if moved > bound {
        return Err(format!(
            "redressée à la prise, son corps bouge de {moved} px (au plus {bound}, curseur en {:?})",
            grab.at
        ));
    }
    Ok(())
}

/// Les quatre coins d'un rectangle.
fn corner_points(rect: Rect) -> [Vec2; 4] {
    let (lo, hi) = (rect.min, rect.max());
    [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)]
}

/// À la prise, son corps ne saute pas : debout, il ne bouge que de ce que la prise rejoue du
/// curseur (son glissé vers sa mèche compris), même en partie hors de l'écran ; assise, elle se
/// lève sous le curseur (ailleurs).
fn no_jump(
    capri: &Capri,
    grab: &capri_core::input::Grab,
    seated: bool,
    before: Vec2,
    tally: &mut Tally,
) -> Result<(), String> {
    if seated {
        return Ok(());
    }
    let moved = (capri.position() - before).length();
    if moved > 1.5 * trail_length(grab) + 1.0 {
        return Err(format!("un saut de {moved} px à la prise (curseur : {} px)", trail_length(grab)));
    }
    tally.grabbed_outside += usize::from(outside(capri) > 0.5);
    Ok(())
}

/// Dessinée penchée (guettant, ou avec son élan), le point de son image droite que tient le curseur
/// de la prise, depuis le coin haut gauche de son image debout telle qu'elle sera tenue (droite, à
/// sa taille, sans flottement ni étirement) ; `None` si elle n'est pas penchée. Penchée avec son
/// élan, d'après son image debout dessinée (`Capri::pose`), à proportion : ses planches de vie s'y
/// alignent.
fn held_point(look: &Look, capri: &Capri, grab: &capri_core::input::Grab) -> Option<Vec2> {
    let picture = look.picture(capri);
    if let Some(lean) = picture.lean {
        return Some(lean.upright(grab.at) - picture.rect.min);
    }
    let tilt = picture.tilt?;
    let drawn = capri.pose().rect;
    let held = tilt.upright(grab.at) - drawn.min;
    Some(Vec2::new(held.x / drawn.size.x * capri.size().x, held.y / drawn.size.y * capri.size().y))
}

/// Prise penchée (guettant, ou avec son élan) : elle se redresse autour de ce que tient le curseur,
/// qui reste sous lui ; il ne s'en écarte que de ce que la prise rejoue du curseur (son glissé vers
/// sa mèche compris), même en partie hors de l'écran (redressée, son image peut dépasser de l'écran,
/// comme une prise en partie dehors pendant une intro : ensuite, jamais plus, et lâchée, elle y
/// revient).
fn no_jump_lurking(capri: &Capri, grab: &capri_core::input::Grab, held: Vec2) -> Result<(), String> {
    let gap = (capri.position() + held - grab.at).length();
    if gap > 1.5 * trail_length(grab) + 0.01 {
        return Err(format!(
            "penchée, le point tenu à {gap} px du curseur (curseur : {} px)",
            trail_length(grab)
        ));
    }
    Ok(())
}

/// Sa place pour une intro qu'elle joue, telle que `Look::perform` la prend (ses pieds, debout).
fn capri_place(capri: &Capri) -> Vec2 {
    let mut probe = capri.clone();
    probe.set_at(probe.feet());
    probe.feet()
}

/// Une intro qu'elle jouait a fini par `end` : ce qui doit tenir alors.
fn performed(
    end: End,
    performing: &mut Option<(Act, u64, Vec2, bool)>,
    look: &Look,
    capri: &Capri,
    hidden: bool,
    tally: &mut Tally,
) -> Result<(), String> {
    let Some((act, _, place, _)) = performing.take() else {
        return Err(format!("une intro finie sans intro : {end:?}"));
    };
    if look.is_performing() {
        return Err(format!("{act:?} finie et toujours jouée"));
    }
    match end {
        End::Played { .. } => {
            tally.played += 1;
            // jouée jusqu'au bout : à sa place (une autre taille l'aurait coupée)
            if (capri.feet() - place).length() > 1.0 {
                return Err(format!("{act:?} jouée, et en {:?} au lieu de {place:?}", capri.feet()));
            }
        }
        End::Cut { why: intro::Cut::Hidden, .. } => {
            tally.cut_hidden += 1;
            if !hidden || !look.is_gone() {
                return Err(format!("{act:?} coupée en la cachant, et pas cachée"));
            }
        }
        End::Cut { why: intro::Cut::Talked, .. } => {
            tally.cut_talked += 1;
            // matérialisée à sa place
            if (capri.feet() - place).length() > 1.0 || capri.stance() != Stance::Floating {
                return Err(format!("{act:?} coupée en lui parlant, et en {:?}", capri.feet()));
            }
        }
        End::Cut { why: intro::Cut::Resized, .. } => {
            tally.cut_resized += 1;
            // à sa place, à sa nouvelle taille (dans l'écran), sans se relever
            let mut probe = capri.clone();
            probe.set_at(place);
            if (capri.feet() - probe.feet()).length() > 1.0 || capri.stance() != Stance::Floating {
                return Err(format!("{act:?} coupée par sa taille, et en {:?}", capri.feet()));
            }
            if look.gesture().is_some() {
                return Err(format!("{act:?} coupée par sa taille, et {:?}", look.gesture()));
            }
        }
        End::Cut { why: intro::Cut::Grabbed, .. } => {
            tally.cut_grabbed += 1;
            if !capri.is_held() && !matches!(capri.stance(), Stance::Thrown { .. }) {
                return Err(format!("{act:?} coupée en l'attrapant, et pas tenue : {:?}", capri.stance()));
            }
        }
        other => return Err(format!("{act:?} : une fin qui n'est pas celle d'une entrée, {other:?}")),
    }
    Ok(())
}

/// Un côté de fenêtre où elle pourrait guetter sans être sous le curseur (`roam::choose`, la marge
/// de `roam::AVOID`), quelque part entre ses deux bouts ?
fn free_flank(flank: &perch::Flank, cursor: Option<Vec2>, lurking: LurkStature) -> bool {
    let Some(c) = cursor else { return true };
    let (reach, margin) = (lurking.on(flank.side), AVOID * lurking.height);
    let x = flank.x();
    let level = x - reach.left - margin <= c.x && c.x <= x + reach.right + margin;
    !level || flank.lo <= c.y - reach.down - margin || flank.hi >= c.y + reach.up + margin
}

/// La distance du point `p` au rectangle `rect` (0 dedans), comme la mesure sa timidité.
fn gap_to(rect: Rect, p: Vec2) -> f32 {
    let dx = (rect.min.x - p.x).max(p.x - rect.max().x).max(0.0);
    let dy = (rect.min.y - p.y).max(p.y - rect.max().y).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// Un bord où elle pourrait aller sans être sous le curseur (`roam::choose`, la marge de
/// `roam::AVOID`), quelque part entre ses deux bouts ?
fn free_bench(bench: &perch::Bench, cursor: Option<Vec2>, stature: Stature) -> bool {
    let Some(c) = cursor else { return true };
    let (reach, margin) = (stature.reach, AVOID * stature.height);
    let y = bench.y();
    let level = y - reach.up - margin <= c.y && c.y <= y + reach.down + margin;
    !level || bench.lo <= c.x - reach.right - margin || bench.hi >= c.x + reach.left + margin
}

/// Le curseur serait-il sur elle, le point posé en `at`, la place `reach` autour, avec la marge de
/// `roam::AVOID` ?
fn under_cursor(cursor: Option<Vec2>, at: Vec2, reach: perch::Reach, height: f32) -> bool {
    let margin = AVOID * height - 0.5;
    cursor.is_some_and(|c| {
        at.x - reach.left - margin < c.x
            && c.x < at.x + reach.right + margin
            && at.y - reach.up - margin < c.y
            && c.y < at.y + reach.down + margin
    })
}

/// Debout, assise, ses planches de vie, ses gestes (bits de [`ALL_MOVES`]) et son repos (bits de
/// [`RESTS`]).
const WARDROBES: [(bool, bool, bool, u8); 10] = [
    (true, true, true, ALL_MOVES | RESTS),
    (true, true, true, 0),
    // sans pose assise : pas allongée ; sans pose debout : pas de sommeil debout
    (true, false, true, ALL_MOVES | RESTS),
    (false, true, true, ALL_MOVES | RESTS),
    (true, true, false, ALL_MOVES | RESTS),
    (false, false, false, RESTS),
    // la marche et sa planche en l'air seulement ; ses gestes seulement
    (true, true, true, 0b00_0011),
    (true, true, true, 0b11_1100 | RESTS),
    // sans sa planche en l'air ni se relever
    (true, true, true, 0b11_1001),
    // allongée seulement, sans l'éclat de sa pose assise (elle se rassoit d'un coup)
    (true, true, true, 0b0110_1111),
];

#[test]
fn random_gestures_never_leave_her_stuck_hidden_or_off_her_edge() {
    let mut failures = Vec::new();
    let mut total = Tally::default();
    for wardrobe in WARDROBES {
        let mut tally = Tally::default();
        let before = failures.len();
        for seed in 0..SEEDS {
            if let Err(what) = live(seed, wardrobe, false, None, &mut tally) {
                failures.push(format!("graine {seed}, garde-robe {wardrobe:?} : {what}"));
            }
        }
        println!("{wardrobe:?} : {tally:?}");
        // la cause d'un échec d'abord : les seuils ensuite
        for failure in failures[before..].iter().take(4) {
            println!("{failure}");
        }
        assert!(failures.is_empty(), "{} vies en échec ; voir plus haut", failures.len());
        // dans chaque garde-robe, des départs vérifiés, des arrivées, des retenues
        let (stand_sheets, perch_sheets, _, moves) = wardrobe;
        let on = |bit: u8| moves & (1 << bit) != 0;
        // et chacun de ses gestes, quand sa planche est là
        if stand_sheets {
            assert!(
                !on(0) || (tally.walks >= 3 && tally.walking > 100 && tally.walks_arrived >= 3),
                "{wardrobe:?} : {tally:?}"
            );
            assert!(!on(1) || (tally.gliding > 100 && tally.off_an_edge > 5), "{wardrobe:?} : {tally:?}");
            assert!(on(0) || tally.walks == 0, "{wardrobe:?} : {tally:?}");
            assert!(!on(1) || tally.dangling > 1000, "{wardrobe:?} : {tally:?}");
            assert!(on(1) || tally.dangling == 0, "{wardrobe:?} : {tally:?}");
            assert!(!on(2) || tally.rises > 50, "{wardrobe:?} : {tally:?}");
            assert!(!on(3) || (tally.cheers > 50 && tally.clicked > 50), "{wardrobe:?} : {tally:?}");
        }
        assert!(perch_sheets && on(4) || tally.fidgets == 0, "{wardrobe:?} : {tally:?}");
        assert!(tally.clicks > 100 && tally.turn_ends > 100, "{wardrobe:?} : {tally:?}");
        assert!(tally.grabs_by_step > 100 && tally.grabs_by_release > 10, "{wardrobe:?} : {tally:?}");
        assert!(tally.to_ledge > 50 && tally.to_floor > 10 && tally.arrived > 50, "{wardrobe:?} : {tally:?}");
        assert!(
            tally.talking > 1000 && tally.hovered > 100 && tally.turned_back + tally.refused > 50,
            "{tally:?}"
        );
        assert!(!perch_sheets || tally.grooving > 100, "{wardrobe:?} : {tally:?}");
        // son repos, quand ses planches et la pose qui les porte sont là ; jamais sinon
        let (lying, sleeping) = (perch_sheets && on(6), stand_sheets && on(7));
        assert!(
            // (se rasseoir : au moins une fois ; leur somme est vérifiée plus bas)
            !lying || (tally.lay_downs > 10 && tally.dozes_lying > 5 && tally.sit_ups > 0 && tally.woken > 3),
            "{wardrobe:?} : {tally:?}"
        );
        assert!(lying || tally.lay_downs + tally.dozes_lying == 0, "{wardrobe:?} : {tally:?}");
        assert!(!sleeping || tally.dozes_standing > 3, "{wardrobe:?} : {tally:?}");
        assert!(sleeping || tally.dozes_standing == 0, "{wardrobe:?} : {tally:?}");
        assert!(tally.calm > 100, "{wardrobe:?} : {tally:?}");
        // elle guette, avec ses planches debout ; jamais sans
        assert!(
            !stand_sheets
                || (tally.to_flank > 20
                    && tally.lurks > 20
                    && tally.lurk_steps > 500
                    && tally.glide_steps > 200),
            "{wardrobe:?} : {tally:?}"
        );
        assert!(stand_sheets || tally.to_flank + tally.lurks == 0, "{wardrobe:?} : {tally:?}");
        // depuis les bords de l'écran, debout de temps en temps sans bord ni côté, et timide : avec ses
        // planches debout ; jamais sans
        assert!(
            !stand_sheets
                || (tally.to_edge > 100
                    && tally.edge_steps > 1000
                    && tally.edge_with_edges > 50
                    && tally.floor_with_edges > 10
                    && tally.floor_with_sides > 3
                    && tally.approached > 100
                    && tally.dodges > 5
                    && tally.grabbed_retreating > 50
                    && tally.near_but_calm > 100),
            "{wardrobe:?} : {tally:?}"
        );
        assert!(stand_sheets || tally.to_edge + tally.dodges == 0, "{wardrobe:?} : {tally:?}");
        assert!(
            !stand_sheets || tally.edges_by_side.iter().all(|&count| count > 20),
            "{wardrobe:?} : {tally:?}"
        );
        total.to_ledge += tally.to_ledge;
        total.to_floor += tally.to_floor;
        total.stays += tally.stays;
        total.arrived_seated += tally.arrived_seated;
        total.arrived_lost += tally.arrived_lost;
        total.refused += tally.refused;
        total.turned_back += tally.turned_back;
        total.hidden_on_the_way += tally.hidden_on_the_way;
        total.grabbed_appearing += tally.grabbed_appearing;
        total.touched_off += tally.touched_off;
        total.grabbed_in_gesture += tally.grabbed_in_gesture;
        total.grabbed_walking += tally.grabbed_walking;
        total.talked_in_gesture += tally.talked_in_gesture;
        total.fidgets += tally.fidgets;
        total.halted += tally.halted;
        total.walks += tally.walks;
        total.walks_arrived += tally.walks_arrived;
        total.stuck += tally.stuck;
        total.unstuck += tally.unstuck;
        for (sum, count) in total.performed.iter_mut().zip(tally.performed) {
            *sum += count;
        }
        total.films += tally.films;
        total.film_cut_hidden += tally.film_cut_hidden;
        total.film_cut_talked += tally.film_cut_talked;
        total.encore_films += tally.encore_films;
        total.played += tally.played;
        total.cut_hidden += tally.cut_hidden;
        total.cut_talked += tally.cut_talked;
        total.cut_grabbed += tally.cut_grabbed;
        total.cut_resized += tally.cut_resized;
        total.encores += tally.encores;
        total.encores_started += tally.encores_started;
        total.encores_refused += tally.encores_refused;
        total.encores_turned_back += tally.encores_turned_back;
        total.grabbed_outside += tally.grabbed_outside;
        total.gliding_outside += tally.gliding_outside;
        total.outside += tally.outside;
        total.walked_in += tally.walked_in;
        total.lay_downs += tally.lay_downs;
        total.dozes_lying += tally.dozes_lying;
        total.dozes_standing += tally.dozes_standing;
        total.sit_ups += tally.sit_ups;
        total.woke_alone += tally.woke_alone;
        total.woken += tally.woken;
        total.woken_by_claude += tally.woken_by_claude;
        total.lying_steps += tally.lying_steps;
        total.asleep_steps += tally.asleep_steps;
        total.ledge_gone_lying += tally.ledge_gone_lying;
        total.hidden_lying += tally.hidden_lying;
        total.grabbed_resting += tally.grabbed_resting;
        total.waited_for_sheets += tally.waited_for_sheets;
        total.sheets_failed += tally.sheets_failed;
        total.unsettled += tally.unsettled;
        total.flank_gone += tally.flank_gone;
        total.hidden_lurking += tally.hidden_lurking;
        total.grabbed_lurking += tally.grabbed_lurking;
        total.talked_lurking += tally.talked_lurking;
        total.touched_lurking += tally.touched_lurking;
        total.to_edge += tally.to_edge;
        total.edge_steps += tally.edge_steps;
        total.floor_with_edges += tally.floor_with_edges;
        total.floor_with_sides += tally.floor_with_sides;
        total.edge_with_edges += tally.edge_with_edges;
        total.approached += tally.approached;
        total.dodges += tally.dodges;
        total.dodges_again += tally.dodges_again;
        total.lying_low_steps += tally.lying_low_steps;
        total.grabbed_retreating += tally.grabbed_retreating;
        total.near_but_calm += tally.near_but_calm;
        // « Voir une intro », servi et refusé, dans chaque garde-robe
        assert!(tally.encores_started > 30 && tally.encores_refused > 10, "{wardrobe:?} : {tally:?}");
        // sa téléportation dans chaque garde-robe, ses planches de vie là ou non ; et, assise, d'un bord
        // à un autre, les deux façons, chacune bien des fois
        assert!(tally.glitch_steps > 500, "{wardrobe:?} : {tally:?}");
        assert!(
            !perch_sheets || (tally.seated_glitch > 20 && tally.seated_drawn > 20),
            "{wardrobe:?} : {tally:?}"
        );
        assert!(perch_sheets || tally.seated_glitch + tally.seated_drawn == 0, "{wardrobe:?} : {tally:?}");
        // Claude Code, dans chaque garde-robe : elle vient, y est déjà, le suit (de 48 à 72 fois par
        // garde-robe le 9 décembre 2026),
        // retenue, sa vie décochée, écartée (cachée ou envoyée ailleurs : de 6 à 23 fois par
        // garde-robe le 9 décembre 2026, de 18 à 43 quand une prise l'écartait aussi), posée pendant
        // qu'elle attend avec lui (de 40 à 59 fois), sans place ; elle reprend sa vie, avant et après
        // cinq minutes ; elle encaisse, debout, assise (sa pose assise là), allongée (ses planches
        // allongées), guettant (ses planches debout)
        assert!(
            tally.comes > 100
                && tally.near > 50
                && tally.follows > 20
                && tally.held > 100
                && tally.off > 100
                && tally.dismissed > 3
                && tally.put_down > 20
                && tally.no_room > 50
                && tally.resumed > 100
                && tally.resumed_long > 50
                && tally.staying_steps > 1000,
            "{wardrobe:?} : {tally:?}"
        );
        assert!(
            tally.jolts > 500 && tally.jolt_steps > 2000 && tally.jolts_by_pose[0] > 300,
            "{wardrobe:?} : {tally:?}"
        );
        assert!(!perch_sheets || tally.jolts_by_pose[1] > 50, "{wardrobe:?} : {tally:?}");
        assert!(
            perch_sheets || tally.jolts_by_pose[1] + tally.jolts_by_pose[2] == 0,
            "{wardrobe:?} : {tally:?}"
        );
        assert!(!lying || tally.jolts_by_pose[2] > 5, "{wardrobe:?} : {tally:?}");
        assert!(!stand_sheets || tally.jolts_by_pose[3] > 10, "{wardrobe:?} : {tally:?}");
        assert!(stand_sheets || tally.jolts_by_pose[3] == 0, "{wardrobe:?} : {tally:?}");
        total.glitch_hidden += tally.glitch_hidden;
        total.again += tally.again;
        total.follows += tally.follows;
        total.glitch_turned += tally.glitch_turned;
        // son élan, dans chaque garde-robe (son dessin d'avant compris) : penchée, en vol, comparée d'un
        // pas à l'autre, prise penchée, et son élan retombé quand rien ne la bouscule
        assert!(
            tally.tilted_steps > 10_000
                && tally.tilted_flying > 1000
                && tally.tilt_compared > 10_000
                && tally.grabbed_tilted > 500
                && tally.settled_checks > 10_000,
            "{wardrobe:?} : {tally:?}"
        );
        // en vol, la place près d'un bord ne retranche jamais rien à son élan (vérifié à chaque pas) :
        // seul un élan de moins de 1e-4 rad se montre droit (`TILT_SETTLED`, dans `body`)
        assert!(tally.flight_cut_most < 1e-4f32.to_degrees(), "{wardrobe:?} : {tally:?}");
    }
    println!("en tout : {total:?}");
    assert!(failures.is_empty(), "{} vies en échec sur {}", failures.len(), SEEDS as usize * WARDROBES.len());
    // chaque chemin a bien été exercé
    assert!(total.stays > 5 && total.arrived_seated > 50 && total.arrived_lost > 0, "{total:?}");
    assert!(
        total.turned_back > 10 && total.hidden_on_the_way > 0 && total.grabbed_appearing > 0,
        "{total:?}"
    );
    assert!(total.touched_off > 10, "{total:?}");
    // une prise pendant un geste, pendant sa marche ; on lui parle pendant un geste
    assert!(
        total.grabbed_in_gesture > 20 && total.grabbed_walking > 5 && total.talked_in_gesture > 20,
        "{total:?}"
    );
    // ses éclats assise, des marches arrêtées en chemin parce qu'on lui parle, d'autres allées au
    // bout ; des relâchements perdus, et des clics qui l'ont lâchée
    assert!(
        total.fidgets > 5 && total.halted > 2 && total.walks > 20 && total.walks_arrived > 20,
        "{total:?}"
    );
    assert!(total.stuck > 20 && total.unstuck > 10, "{total:?}");
    // chacune de ses intros jouées, jusqu'au bout, et coupée de chaque façon
    assert!(total.performed.iter().all(|&count| count > 20), "{total:?}");
    assert!(
        total.played > 50 && total.cut_hidden > 3 && total.cut_talked > 3 && total.cut_grabbed > 3,
        "{total:?}"
    );
    assert!(total.encores_turned_back > 3 && total.cut_resized > 3, "{total:?}");
    // le film : joué puis l'entrée, coupé de chaque façon, et rejoué pour « Voir une intro »
    assert!(
        total.films > 200
            && total.film_cut_hidden > 50
            && total.film_cut_talked > 20
            && total.encore_films > 100,
        "{total:?}"
    );
    // son repos, par chaque chemin : réveillée d'elle-même et par quelqu'un (dont Claude Code),
    // relevée, son bord parti sous elle allongée, cachée allongée, attrapée au repos, ses planches
    // attendues, et en échec. Se rasseoir d'elle-même demande de dix minutes à une heure allongée sans
    // que personne ne s'occupe d'elle : une garde-robe de cent vies n'en voit qu'une poignée (de 2 à
    // 9 le 30 novembre 2026), et le moindre changement du hasard les déplace d'une garde-robe à
    // l'autre ; chaque garde-robe allongée en voit au moins une (plus haut), et c'est leur somme
    // (30 ce jour-là) qui dit que le chemin est bien exercé
    assert!(
        total.woke_alone > 3
            && total.woken_by_claude > 3
            && total.sit_ups > 20
            && total.ledge_gone_lying > 0
            && total.hidden_lying > 0
            && total.grabbed_resting > 0
            && total.waited_for_sheets > 100
            && total.sheets_failed > 0
            && total.unsettled > 10,
        "{total:?}"
    );
    // guettant : son côté parti sous elle, cachée, attrapée, on lui parle, décochée ou trop grande
    assert!(
        total.flank_gone > 10
            && total.hidden_lurking > 10
            && total.grabbed_lurking > 10
            && total.talked_lurking > 10
            && total.touched_lurking > 3,
        "{total:?}"
    );
    // timide sans autre place : elle a attendu derrière son bord
    assert!(total.dodges_again > 5 && total.lying_low_steps > 5, "{total:?}");
    // sa téléportation cachée, et parlée, en chemin
    assert!(total.glitch_hidden > 5 && total.glitch_turned > 5, "{total:?}");
    // Claude Code rappelle moins de dix secondes après son arrivée près du curseur, le curseur
    // ailleurs : elle attend avec lui, et le rejoindra
    // (45 fois, et 588 suivis, le 9 décembre 2026)
    assert!(total.again > 10 && total.follows > 300, "{total:?}");
    // prise en partie hors de l'écran sans saut, tenue dehors, revenue dedans ; entrée en marchant
    assert!(
        total.grabbed_outside > 10
            && total.gliding_outside > 3
            && total.outside > 10
            && total.walked_in > 100,
        "{total:?}"
    );
}

/// Combien de vies par garde-robe où on la caresse aussi.
const CARESSED_SEEDS: u64 = 100;

/// On la caresse (le lot 15), mêlé à tous ses gestes : les mêmes vérifications que plus haut, vie par
/// vie, et ce que ses caresses ont exercé. (Les vies d'avant le lot restent celles d'avant, à l'identique,
/// avec leurs seuils mesurés : celles-ci en sont d'autres.)
/// Le lot 17 : des vies sans timidité et farouches, dans les garde-robes où elle guette (ses planches
/// debout). Les règles de [`live`] tiennent à chaque niveau, dont : jamais une dérobade sans timidité,
/// jamais plus de dérobades de suite que le niveau n'en permet, une prise pendant qu'elle se retire
/// réussit toujours, jamais timide quand elle a à dire ou à montrer.
#[test]
fn random_gestures_at_each_shyness_never_break_a_rule() {
    let mut failures = Vec::new();
    for shyness in [Shyness::Off, Shyness::Wary] {
        let mut total = Tally::default();
        for wardrobe in WARDROBES.into_iter().filter(|wardrobe| wardrobe.0) {
            let before = failures.len();
            for seed in 0..SHY_SEEDS {
                if let Err(what) = live_shy(seed, wardrobe, seed % 2 == 1, None, shyness, &mut total) {
                    failures.push(format!("graine {seed}, garde-robe {wardrobe:?}, {shyness:?} : {what}"));
                }
            }
            for failure in failures[before..].iter().take(4) {
                println!("{failure}");
            }
        }
        println!(
            "{shyness:?} : {} approches, {} dérobades (suite la plus longue : {}), {} prises pendant qu'elle se retire, {} fois le curseur près d'elle sans dérobade",
            total.approached,
            total.dodges,
            total.dodge_streak_most,
            total.grabbed_retreating,
            total.near_but_calm
        );
        assert!(failures.is_empty(), "{} vies en échec ; voir plus haut", failures.len());
        assert!(total.approached > 100 && total.to_edge > 100, "{shyness:?} : {total:?}");
        match shyness {
            // (se retirer pour partir ailleurs, d'elle-même, reste : on l'y prend encore)
            Shyness::Off => assert!(total.dodges == 0 && total.grabbed_retreating > 20, "{total:?}"),
            // farouche : des suites (au hasard, le curseur la poursuit rarement assez pour la troisième ;
            // ses trois dérobades de suite sont essayées dans `roam`), et des prises pendant qu'elle se
            // retire
            _ => assert!(
                total.dodges > 20 && total.dodge_streak_most >= 2 && total.grabbed_retreating > 20,
                "{total:?}"
            ),
        }
    }
}

/// Combien de vies par garde-robe, à chaque niveau de timidité.
const SHY_SEEDS: u64 = 40;

#[test]
fn random_caresses_among_her_gestures_never_break_a_rule() {
    let mut failures = Vec::new();
    let mut total = Tally::default();
    for wardrobe in WARDROBES {
        let mut tally = Tally::default();
        let before = failures.len();
        for seed in 0..CARESSED_SEEDS {
            if let Err(what) = live(seed, wardrobe, true, None, &mut tally) {
                failures.push(format!("graine {seed}, garde-robe {wardrobe:?}, caressée : {what}"));
            }
        }
        println!(
            "{wardrobe:?} : {} va-et-vient, {} pas sur ses cheveux, {} caresses ({} sourires, {} assise, {} allongée, {} sans réaction, dont {} endormie), {} prises pendant un va-et-vient ; son élan en vol près d'un bord : {}°",
            tally.strokings,
            tally.hair_steps,
            tally.caresses,
            tally.caress_grins,
            tally.caress_seated,
            tally.caress_lying,
            tally.caress_refused,
            tally.caress_asleep,
            tally.grabbed_stroking,
            tally.flight_cut_most
        );
        for failure in failures[before..].iter().take(4) {
            println!("{failure}");
        }
        assert!(failures.is_empty(), "{} vies en échec ; voir plus haut", failures.len());
        // en vol, la place près d'un bord ne retranche jamais rien à son élan (vérifié à chaque pas) :
        // seul un élan de moins de 1e-4 rad se montre droit (`TILT_SETTLED`, dans `body`)
        assert!(tally.flight_cut_most < 1e-4f32.to_degrees(), "{wardrobe:?} : {tally:?}");
        let (stand_sheets, perch_sheets, _, moves) = wardrobe;
        let on = |bit: u8| moves & (1 << bit) != 0;
        // ses cheveux : sur sa pose debout ou assise (son dessin d'avant n'a pas de cheveux mesurés) ;
        // des caresses reconnues, la moitié environ pendant qu'on se parle (sans réaction)
        if stand_sheets || perch_sheets {
            assert!(
                tally.strokings > 150
                    && tally.hair_steps > 1500
                    && tally.caresses > 15
                    && tally.caress_refused > 5
                    && tally.grabbed_stroking > 30,
                "{wardrobe:?} : {tally:?}"
            );
        } else {
            assert!(tally.strokings + tally.caresses == 0, "{wardrobe:?} : {tally:?}");
        }
        // chaque réaction, avec ses planches ; jamais sans : elle sourit debout (sa planche de sourire),
        // ferme les yeux assise (sa pose assise), allongée (sa pose allongée)
        let grins = stand_sheets && on(3);
        let lying = perch_sheets && on(6);
        assert!(!grins || tally.caress_grins > 30, "{wardrobe:?} : {tally:?}");
        assert!(grins || tally.caress_grins == 0, "{wardrobe:?} : {tally:?}");
        assert!(!perch_sheets || tally.caress_seated > 4, "{wardrobe:?} : {tally:?}");
        assert!(perch_sheets || tally.caress_seated == 0, "{wardrobe:?} : {tally:?}");
        assert!(!lying || tally.caress_lying > 0, "{wardrobe:?} : {tally:?}");
        assert!(lying || tally.caress_lying == 0, "{wardrobe:?} : {tally:?}");
        // l'état des boutons du système demandé pendant ses va-et-vient, dont pendant des glissés commencés
        // ailleurs ; ses réactions au journal
        if stand_sheets || perch_sheets {
            assert!(
                tally.buttons_asked > 1000 && tally.dragged_elsewhere > 50 && tally.journal_lines > 0,
                "{wardrobe:?} : {tally:?}"
            );
        }
        total.caress_lying += tally.caress_lying;
        total.caress_asleep += tally.caress_asleep;
        total.caresses += tally.caresses;
        total.flight_cut_most = total.flight_cut_most.max(tally.flight_cut_most);
    }
    println!("en tout : {total:?}");
    // allongée (11 le 1er décembre 2026), et endormie sans réaction (6), plus rares : en tout
    assert!(total.caress_lying >= 8 && total.caress_asleep >= 4, "{total:?}");
}

#[test]
fn the_same_seed_gives_the_same_life() {
    let mut tally = Tally::default();
    for seed in [3, 17] {
        for caresses in [false, true] {
            let first = live(seed, WARDROBES[0], caresses, None, &mut tally).expect("une vie");
            assert_eq!(live(seed, WARDROBES[0], caresses, None, &mut tally), Ok(first), "graine {seed}");
        }
    }
    assert_ne!(
        live(3, WARDROBES[0], false, None, &mut tally),
        live(17, WARDROBES[0], false, None, &mut tally)
    );
}

/// Le lot 7 : ses deux côtés, au milieu de tous ses gestes (voir le module), dans quatre garde-robes
/// (tout ; sans ses gestes ; sans pose debout ; ses gestes sans sa planche en l'air) ; et la même graine
/// donne la même vie.
#[test]
fn random_gestures_with_her_two_sides_never_break_a_rule() {
    let mut failures = Vec::new();
    let mut total = Tally::default();
    for wardrobe in [WARDROBES[0], WARDROBES[1], WARDROBES[3], WARDROBES[7]] {
        let mut tally = Tally::default();
        for seed in 0..SEEDS {
            // debout, elle se tourne une vie sur deux (`STANDS_TURNED`, ses deux valeurs)
            if let Err(what) = live(seed, wardrobe, seed % 2 == 1, Some(seed % 4 < 2), &mut tally) {
                failures.push(format!("graine {seed}, garde-robe {wardrobe:?} : {what}"));
            }
        }
        println!(
            "{wardrobe:?} : {} changements de côté ({} pour parler), tournée debout {}, assise {}, allongée {} ; \
             sa pose assise ordinaire lâchée {} fois",
            tally.side_changes,
            tally.side_talks,
            tally.turned_standing,
            tally.turned_seated,
            tally.turned_lying,
            tally.ordinary_perch_released
        );
        for failure in failures.iter().take(4) {
            println!("{failure}");
        }
        assert!(failures.is_empty(), "{} vies en échec ; voir plus haut", failures.len());
        total.side_changes += tally.side_changes;
        total.side_talks += tally.side_talks;
        total.turned_standing += tally.turned_standing;
        total.turned_seated += tally.turned_seated;
        total.turned_lying += tally.turned_lying;
        total.ordinary_perch_released += tally.ordinary_perch_released;
    }
    // chaque chemin exercé
    assert!(total.side_changes > 200 && total.side_talks > 10, "{total:?}");
    assert!(
        total.turned_standing > 1000 && total.turned_seated > 1000 && total.turned_lying > 100,
        "{total:?}"
    );
    assert!(total.ordinary_perch_released > 10, "{total:?}");
    for seed in [3, 17] {
        let mut tally = Tally::default();
        let first = live(seed, WARDROBES[0], false, Some(true), &mut tally).expect("une vie");
        assert_eq!(live(seed, WARDROBES[0], false, Some(true), &mut tally), Ok(first), "graine {seed}");
    }
}
