//! Capri elle-même : où elle est, ce qu'elle fait, et la pose qu'on dessine.
//!
//! Les vitesses et seuils sont exprimés en fractions de sa hauteur, pour qu'elle se comporte
//! pareil sur un écran Retina et sur un écran standard, quelle que soit sa taille.
//!
//! **Elle penche avec son élan** (le lot 12 ; [`Capri::tilt`]), sans aucun nouveau dessin : ses images
//! sont tournées à l'affichage autour de sa hanche ([`Build`], que `look` donne d'après ses planches).
//! En vol, c'est du mouvement : son élan ([`Capri::heel`]) suit sa vitesse horizontale à la cadence
//! de l'écran ([`TILT_PER_SPEED`], borné par [`TILT_MOST`]), par un rappel amorti ([`TILT_EASE`]) :
//! jamais de saut, ni au lâcher, ni à un rebond, ni quand son vol s'arrête ; il retombe tout seul,
//! et seulement lui presse la boucle. En flottant, c'est du dessin : un balancement ([`SWAY`],
//! [`SWAY_DEGREES`]) tenu six images par position, en phase avec [`FLOAT`] ; il ne passe jamais
//! dans son élan : il commence et cesse d'un coup, quand son dessin change (comme la hauteur de son
//! flottement). Près d'un bord, ce qu'elle penche est réduit d'autant qu'il le faut : penchée, aucune
//! partie d'elle n'est plus loin hors de l'écran que la même partie droite, au même endroit
//! (`Capri::bands_fit`) ; en vol, son élan s'y prépare ([`TILT_AHEAD`]). Sa course, elle, ne change
//! pas. Tenue, posée, guettant, en train de tomber du ciel : droite. À zéro ([`Tilting::NONE`]), tout
//! est comme avant.

use std::cell::Cell;
use std::collections::VecDeque;

use crate::anim::Sheet;
use crate::geom::{Rect, Vec2};
use crate::perch::{Lurk, Perch, Spot};

/// Ce qu'elle est en train de faire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance {
    /// Elle flotte sur place.
    Floating,
    /// Tenue par la souris ; `grab` est l'écart entre le curseur et son coin haut gauche.
    Held { grab: Vec2 },
    /// Lancée : elle file, ralentit et rebondit sur les bords de l'écran.
    Thrown { vel: Vec2 },
    /// Posée sur le bord supérieur d'une fenêtre (`spot` dit laquelle et où, voir
    /// [`crate::perch`]), le point posé sur le bord en `seat` : elle ne flotte plus, et suit le bord.
    Perched { spot: Spot, seat: Vec2 },
    /// Elle marche, ses pieds vers `to` (en x), à `speed` pixels par seconde, à la cadence de
    /// l'écran ; arrivée, elle flotte de nouveau. Son flottement reste à la hauteur où il était
    /// (`look` arrête son tour le temps de la marche).
    Walking { to: f32, speed: f32 },
    /// Elle tombe du ciel (une intro, voir `crate::intro::act`) : ses pieds descendent de `from` à
    /// `to` (en y), `t` secondes après le début de sa chute, de plus en plus vite
    /// (`act::fall_at`), à la cadence de l'écran ; le haut de l'écran ne la retient pas. Arrivée,
    /// elle flotte de nouveau.
    Falling { from: f32, to: f32, t: f32 },
    /// Elle guette de derrière le côté d'une fenêtre, ou depuis un bord de l'écran (`lurk` dit ce qui
    /// la porte, dans quelle pose, et son point d'accroche, sur le bord à la hauteur de sa hanche,
    /// voir [`crate::perch`]) : elle ne flotte pas, suit son bord, et sa hanche est placée d'après
    /// [`LurkFit`] ; `look` la dessine penchée et coupée net au bord (son corps peut alors dépasser
    /// de l'écran, ce qui se voit d'elle jamais). `out` dit combien elle est sortie de derrière la fenêtre (0 : rien ne se
    /// voit d'elle ; 1 : penchée dehors), et elle glisse vers `toward` (0 ou 1) à la cadence de
    /// l'écran, en [`GLIDE`] secondes d'un bout à l'autre.
    Lurking { lurk: Lurk, out: f32, toward: f32 },
}

/// Ce qu'elle quitte quand on lui interdit les fenêtres ([`Capri::leave_windows`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsLeft {
    /// Le bord où elle était posée.
    Ledge,
    /// Le côté de fenêtre derrière lequel elle guettait.
    Side,
}

/// Guettant, elle sort de derrière la fenêtre, ou s'y retire, en tant de secondes d'un bout à
/// l'autre (sa position, à la cadence de l'écran, pas ses dessins).
pub const GLIDE: f32 = 0.6;

/// Comment son image se place quand elle guette, d'après ses planches debout (`look` le calcule) :
/// sa hanche dans son image (coordonnées normalisées), et, pour chaque côté
/// ([`crate::perch::Side::index`]),
/// de combien sa hanche est dehors, de l'autre côté du bord que la fenêtre (négatif : derrière la
/// fenêtre), et de combien elle glisse pour être cachée tout entière, en fractions de la largeur de
/// son image (elle grandit et rapetisse avec elle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LurkFit {
    pub hip: Vec2,
    pub hip_out: [f32; 2],
    pub slide: [f32; 2],
}

/// Sa glissade, adoucie au départ et à l'arrivée (0 et 1 aux bouts, et au milieu à mi-chemin) : de
/// quoi revenir sur ses pas à tout moment sans saut, sa place ne dépendant que de `out`.
fn eased(out: f32) -> f32 {
    let t = out.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ce que le rendu doit dessiner à une image donnée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Où et à quelle taille dessiner le sprite (pixels entiers : pas de scintillement).
    pub rect: Rect,
    /// Graine du « boil », la légère vibration d'un trait redessiné à la main.
    pub boil_seed: u32,
    /// Décalage de sa copie violette, mal repérée, comme dans l'anime.
    pub ghost: Vec2,
}

/// Flottement au repos : dix positions tenues six images chacune, en fraction de sa hauteur
/// (négatif : plus haut). Pas une sinusoïde qui glisse : des poses clés, comme en anime.
///
/// Un tour dure 60 images (2,5 s), comme la boucle de sa pose debout (`sheets::stand`), dont les
/// cheveux montent et retombent sans qu'elle bouge. Les deux tournent sur le même tour
/// ([`Capri::tour`]) : elle est au plus bas (images 24 à 29 du tour) quand ses cheveux sont le plus
/// bas (dessins 24 à 30, poussés vers le bas quand elle remonte), et au plus haut (images 54 à 59)
/// quand ils sont relevés (dessins 54 à 8). Le tour s'arrête le temps qu'elle apparaisse ou
/// s'efface : elle ne flotte pas pendant ce temps-là.
const FLOAT: [(f32, u32); 10] = [
    (-0.0172, 6),
    (-0.0124, 6),
    (-0.0066, 6),
    (-0.0018, 6),
    (0.0, 6),
    (-0.0018, 6),
    (-0.0066, 6),
    (-0.0124, 6),
    (-0.0172, 6),
    (-0.019, 6),
];

/// Au plus haut de son flottement, elle monte de tant de la hauteur de son image (le plus haut de
/// [`FLOAT`] ; un essai le vérifie) : la place qu'il lui faut au-dessus d'elle, avant l'arrondi de sa
/// pose au pixel (`crate::summon`).
pub const FLOAT_RISE: f32 = 0.019;

/// **Elle penche avec son élan** (le lot 12, sans aucun nouveau dessin : calculé à l'affichage). En
/// vol, elle penche dans le sens de sa course, de tant de degrés par hauteur par seconde de sa
/// vitesse horizontale, comptée au-dessus de [`STOP_BELOW`] : à la vitesse où son vol s'arrête, elle
/// ne penche plus. Positif : sa tête vers la droite (le sens des aiguilles d'une montre à l'écran).
/// À zéro, elle ne penche jamais en vol.
pub const TILT_PER_SPEED: f32 = 2.0;
/// En vol, elle ne penche jamais de plus de tant de degrés : dès 5,25 hauteurs par seconde. Assez
/// pour qu'on voie son élan, jamais assez pour la déformer. À zéro, elle ne penche jamais en vol.
pub const TILT_MOST: f32 = 10.0;
/// En flottant, son balancement : tant de degrés au plus, de part et d'autre ([`SWAY`]) ; sa tête
/// bouge alors d'environ 2 % de sa hauteur de chaque côté. À 0,8°, sa première valeur, il était
/// là mais ne se voyait pas à l'écran (l'utilisateur, le 7 décembre 2026). À zéro, elle ne se
/// balance pas.
pub const SWAY_DEGREES: f32 = 2.0;
/// Son inclinaison suit ce qu'elle vise (son élan en vol, rien sinon) avec ce temps de réponse, en
/// secondes : un rappel amorti du premier ordre, à la cadence de l'écran. Il borne ce qu'elle change
/// d'un pas à l'autre (jamais plus que l'écart fois `dt / TILT_EASE`) : au lâcher, à un rebond (sa
/// vitesse s'y retourne d'un coup), quand son vol s'arrête, elle va d'une inclinaison à l'autre en
/// douceur, sans jamais la dépasser.
pub const TILT_EASE: f32 = 0.12;
/// En vol, son élan se prépare à la place qu'elle aura dans tant de secondes (sa course freinée par
/// l'air, jusqu'au bord de l'écran au plus) : s'il lui faudra s'y redresser, elle s'y met déjà, en
/// douceur, plutôt que de se redresser d'un coup en y arrivant. Trois fois [`TILT_EASE`] et un peu
/// plus : arrivée là, il ne lui reste qu'un vingt-cinquième de ce qu'elle avait à rattraper.
pub const TILT_AHEAD: f32 = 0.4;
/// Plus près que ça de ce qu'elle vise (en radians, 0,006°), elle y est : son inclinaison ne bouge
/// plus, et la boucle peut se reposer.
const TILT_SETTLED: f32 = 1e-4;

/// Son balancement en flottant : dix inclinaisons, chacune tenue six images comme les positions de
/// [`FLOAT`] et sur le même tour ([`Capri::tour`]), en fractions de [`SWAY_DEGREES`] (positif : sa
/// tête vers la droite). Pas une sinusoïde qui glisse : des poses clés. Droite au plus bas (dessin 4)
/// et au plus haut (dessin 9) de son flottement, penchée d'un côté quand elle descend, de l'autre
/// quand elle remonte, et tenue au plus penché deux dessins de suite, comme un balancier.
const SWAY: [(f32, u32); 10] =
    [(0.6, 6), (1.0, 6), (1.0, 6), (0.6, 6), (0.0, 6), (-0.6, 6), (-1.0, 6), (-1.0, 6), (-0.6, 6), (0.0, 6)];

/// Sa façon de pencher avec son élan, en radians : [`Tilting::standard`] (les constantes du module),
/// ou [`Tilting::NONE`], qui la rend exactement comme avant (pour les essais).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tilting {
    /// En vol, par hauteur par seconde de sa vitesse horizontale ([`TILT_PER_SPEED`]).
    pub gain: f32,
    /// En vol, jamais plus ([`TILT_MOST`]).
    pub most: f32,
    /// En flottant, son balancement au plus penché ([`SWAY_DEGREES`]).
    pub sway: f32,
}

impl Tilting {
    /// Elle ne penche jamais.
    pub const NONE: Self = Self { gain: 0.0, most: 0.0, sway: 0.0 };

    /// Les constantes du module.
    pub fn standard() -> Self {
        Self {
            gain: TILT_PER_SPEED.to_radians(),
            most: TILT_MOST.to_radians(),
            sway: SWAY_DEGREES.to_radians(),
        }
    }

    /// Ce que son élan change au plus en un pas de `dt` secondes, en rejoignant ce qu'il vise
    /// (`Capri::heel`) : son écart le plus grand (`2 · most` : d'une inclinaison la plus grande à
    /// l'autre, à un rebond) fois `1 − e^(−dt / TILT_EASE)`. Pour les essais.
    pub fn heel_step_most(&self, dt: f32) -> f32 {
        2.0 * self.most.abs() * (1.0 - (-dt.max(0.0) / TILT_EASE).exp())
    }
}

/// En combien de bandes horizontales une silhouette est décrite ([`Shape::bands`]) : 24 lignes de ses
/// planches chacune.
pub const BANDS: usize = 16;
/// Combien de silhouettes, au plus, bornent ensemble son inclinaison ([`Build::shapes`]) : son dessin
/// debout (sa boucle, ou son dessin d'avant), sa planche en l'air, celle où elle se relève, son sourire.
pub const SHAPES: usize = 4;

/// La silhouette d'un dessin, ou de plusieurs qui tiennent tous dans son image debout, bande par bande,
/// en coordonnées normalisées (0..1) de son image debout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// La bande n° `i` couvre la hauteur de son image de `i / BANDS` à `(i + 1) / BANDS` : ce qui y est
    /// dessiné, de `x0` à `x1` (en largeurs de son image : moins de 0 ou plus de 1 pour ses planches de
    /// vie, plus larges) ; rien, `None`.
    pub bands: [Option<(f32, f32)>; BANDS],
    /// Le haut et le bas de ce qui est dessiné (en hauteurs de son image) : ses bandes s'y arrêtent.
    pub top: f32,
    pub bottom: f32,
}

impl Shape {
    /// Toute son image debout.
    pub const WHOLE: Self = Self { bands: [Some((0.0, 1.0)); BANDS], top: 0.0, bottom: 1.0 };

    /// La bande n° `index` sur son image debout `rect`, droite ; `None` si elle est vide (ou hors de son
    /// haut et de son bas).
    pub fn band(&self, rect: Rect, index: usize) -> Option<Rect> {
        let (x0, x1) = (*self.bands.get(index)?)?;
        let height = rect.size.y / BANDS as f32;
        let top = (rect.min.y + height * index as f32).max(rect.min.y + rect.size.y * self.top);
        let bottom = (rect.min.y + height * (index + 1) as f32).min(rect.min.y + rect.size.y * self.bottom);
        (bottom > top).then(|| {
            Rect::new(
                Vec2::new(rect.min.x + rect.size.x * x0, top),
                Vec2::new(rect.size.x * (x1 - x0), bottom - top),
            )
        })
    }
}

/// Où elle se penche dans son image debout, et ce qui se voit d'elle, donnés par `look` d'après ses
/// planches : sa hanche, autour de laquelle elle tourne (en coordonnées normalisées de son image
/// debout), et les silhouettes de tous les dessins qu'elle peut montrer penchée ([`SHAPES`] au plus) :
/// son inclinaison les borne toutes ensemble, pour qu'elle ne change pas quand son dessin passe de l'un
/// à l'autre. Par défaut : le milieu de son image à 60 % de sa hauteur, et toute son image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub hip: Vec2,
    pub shapes: [Option<Shape>; SHAPES],
}

impl Default for Build {
    fn default() -> Self {
        Self { hip: Vec2::new(0.5, 0.6), shapes: [Some(Shape::WHOLE), None, None, None] }
    }
}

impl Build {
    /// Ses silhouettes, sur son image debout `rect`, penchées comme `tilt` le dit (`None` : droites) :
    /// la boîte de toutes leurs bandes, chacune un rectangle dont on tourne les quatre coins (un peu
    /// plus que ce qui se voit vraiment, jamais moins). `None` : rien de dessiné.
    pub fn bounds(&self, rect: Rect, tilt: Option<Tilt>) -> Option<Rect> {
        let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let turn = tilt.map(|tilt| (tilt, tilt.angle.sin_cos()));
        for shape in self.shapes.iter().flatten() {
            for index in 0..BANDS {
                let Some(band) = shape.band(rect, index) else { continue };
                let band = match turn {
                    Some((tilt, sin_cos)) => tilt.bounds_with(band, sin_cos),
                    None => band,
                };
                lo_x = lo_x.min(band.min.x);
                lo_y = lo_y.min(band.min.y);
                hi_x = hi_x.max(band.min.x + band.size.x);
                hi_y = hi_y.max(band.min.y + band.size.y);
            }
        }
        (lo_x <= hi_x).then(|| Rect::new(Vec2::new(lo_x, lo_y), Vec2::new(hi_x - lo_x, hi_y - lo_y)))
    }
}

/// Penchée : de `angle` radians autour de `pivot` (sa hanche, en pixels de l'overlay, sur son image
/// debout là où elle est dessinée, flottement compris ; à l'écran, positif dans le sens des
/// aiguilles d'une montre). Ses images ne sont jamais modifiées : la carte graphique les tourne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tilt {
    pub angle: f32,
    pub pivot: Vec2,
}

impl Tilt {
    /// Le point de son image droite qui se dessine en `p`.
    pub fn upright(&self, p: Vec2) -> Vec2 {
        turn(p, self.pivot, -self.angle)
    }

    /// Où se dessine le point `p` de son image droite.
    pub fn turned(&self, p: Vec2) -> Vec2 {
        turn(p, self.pivot, self.angle)
    }

    /// La boîte de `rect` penché : ses quatre coins tournés, et ce qui les contient.
    pub fn bounds(&self, rect: Rect) -> Rect {
        self.bounds_with(rect, self.angle.sin_cos())
    }

    /// [`Tilt::bounds`], le sinus et le cosinus de son angle (`sin_cos`) déjà calculés. Écrit à plat :
    /// elle s'en sert à chaque dessin (et les essais en version de débogage le font des millions de
    /// fois).
    fn bounds_with(&self, rect: Rect, (sin, cos): (f32, f32)) -> Rect {
        let (x0, y0) = (rect.min.x - self.pivot.x, rect.min.y - self.pivot.y);
        let (x1, y1) = (x0 + rect.size.x, y0 + rect.size.y);
        // chaque coordonnée tournée est la somme d'un terme en x et d'un terme en y : ses extrêmes sont
        // ceux de chacun des deux termes
        let (ax, bx) = ((x0 * cos).min(x1 * cos), (x0 * cos).max(x1 * cos));
        let (ay, by) = ((-y0 * sin).min(-y1 * sin), (-y0 * sin).max(-y1 * sin));
        let (cx, dx) = ((x0 * sin).min(x1 * sin), (x0 * sin).max(x1 * sin));
        let (cy, dy) = ((y0 * cos).min(y1 * cos), (y0 * cos).max(y1 * cos));
        Rect::new(
            Vec2::new(self.pivot.x + ax + ay, self.pivot.y + cx + cy),
            Vec2::new(bx - ax + by - ay, dx - cx + dy - cy),
        )
    }
}

/// Le point `p` tourné de `angle` radians autour de `pivot` (à l'écran, y vers le bas : positif dans
/// le sens des aiguilles d'une montre), comme `sheets::stand::turn`.
fn turn(p: Vec2, pivot: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    let d = p - pivot;
    pivot + Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
}

/// Combien de dessins de « boil » tournent (un nouveau toutes les deux images).
const BOIL_DRAWINGS: u64 = 3;
/// En dessous de cette vitesse au lâcher (hauteurs par seconde), elle reste où on la pose.
const THROW_MIN: f32 = 1.5;
/// En dessous de cette vitesse, un lancer s'arrête.
const STOP_BELOW: f32 = 0.25;
/// Freinage de l'air (par seconde) : elle flotte, elle ne tombe pas.
const AIR_DRAG: f32 = 2.2;
/// Ce qu'elle garde de sa vitesse en rebondissant.
const BOUNCE: f32 = 0.6;
/// Durée de l'écrasement à l'impact, en images.
const SQUASH_FRAMES: u64 = 4;
/// Fenêtre de temps (s) pour mesurer la vitesse du lancer.
const VELOCITY_WINDOW: f64 = 0.08;
/// Tenue, elle glisse vers l'écart voulu ([`Capri::hold_toward`]) de cette part du chemin du
/// curseur à chaque pas, au plus : elle le suit toujours d'au moins l'autre moitié.
const TOWARD: f32 = 0.5;
/// Lâchée en partie hors de l'écran (une intro l'y avait mise), elle y revient à cette vitesse, en
/// hauteurs par seconde, sans saut.
pub const RETURN: f32 = 2.5;
/// Elle se pose sur un bord : écrasée sur ses pieds (3 images), un rebond étiré (2 images), puis
/// immobile. Échelles (largeur, hauteur), tenues un nombre entier d'images, ancrées à ses pieds.
const LANDING: [((f32, f32), u32); 2] = [((1.14, 0.84), 3), ((0.95, 1.06), 2)];
/// Elle quitte un bord : étirée vers le haut (2 images), puis elle flotte de nouveau.
const LIFTING: [((f32, f32), u32); 1] = [((0.93, 1.08), 2)];

/// Son tour : celui de son flottement, que partage la boucle de sa pose debout (`look`). Il peut
/// s'arrêter un moment, puis reprendre là où il s'était arrêté : à l'image `frame`, il en est à
/// `at + (frame - from)`, et reste à `at` avant `from`. Sans arrêt, il suit l'image d'animation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tour {
    at: u64,
    from: u64,
}

impl Tour {
    fn at(self, frame: u64) -> u64 {
        self.at + frame.saturating_sub(self.from)
    }
}

/// Un geste joué une fois, à partir d'une image donnée.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    Landing,
    Lifting,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug)]
pub struct Capri {
    pos: Vec2,
    size: Vec2,
    bounds: Rect,
    stance: Stance,
    float: Sheet<f32>,
    /// Image d'animation courante, mise à jour par [`Capri::step`].
    frame: u64,
    squash: Option<(u64, Axis)>,
    /// Le geste en cours (se poser, repartir) et l'image où il a commencé.
    gesture: Option<(u64, Gesture)>,
    /// Où sont ses pieds dans son image (coordonnées normalisées).
    feet: Vec2,
    samples: VecDeque<(f64, Vec2)>,
    /// Combien d'images dure son départ d'un bord avant qu'elle flotte de nouveau, debout (le
    /// temps que s'efface sa pose assise, s'il y en a une ; 0 sinon).
    leave_frames: u64,
    /// Son tour, qui s'arrête le temps qu'elle apparaisse ou s'efface ([`Capri::still`]).
    tour: Tour,
    /// Tenue : l'écart entre le curseur et son coin haut gauche vers lequel elle glisse à mesure
    /// que le curseur bouge ([`Capri::hold_toward`]) ; aucun, elle garde l'écart de la prise.
    toward: Option<Vec2>,
    /// Guettant : comment son image se place ([`Capri::lurk_on`]).
    fit: LurkFit,
    /// Sa façon de pencher ([`Tilting::standard`], ou rien pour les essais).
    tilting: Tilting,
    /// Son balancement en flottant, sur son tour ([`SWAY`]).
    sway: Sheet<f32>,
    /// La part de son inclinaison qui suit son élan, en radians, à la cadence de l'écran : en vol,
    /// vers ce que sa vitesse demande ; sinon vers rien ([`Capri::heel`]).
    heel: f32,
    /// Se balance-t-elle (debout, éveillée, sa boucle ou ses planches de vie : `look` le dit à chaque
    /// pas, [`Capri::set_swaying`]) ?
    swaying: bool,
    /// Sa hanche et sa silhouette dans son image debout ([`Capri::set_build`]).
    build: Build,
    /// Le dernier calcul de ce qu'elle penche (oublié quand ses silhouettes ou sa façon de pencher
    /// changent), et sa réponse : son dessin est relu plusieurs fois à chaque pas.
    fitted: Cell<Option<Fitted>>,
    /// Son dernier état relu, et ce qu'elle y penchait (oublié de même).
    seen: Cell<Option<Seen>>,
    /// La boîte de toutes ses silhouettes ([`Capri::outline_of`]), faite quand elles changent.
    outline: Option<(Vec2, Vec2)>,
    /// Qui lui a donné ses silhouettes en dernier ([`Capri::set_build_from`] ; 0 : on ne sait pas).
    built_by: u64,
}

/// Un calcul de ce qu'elle penche : son image debout dessinée, l'écran, ce qu'elle voulait pencher ; et
/// ce qui en est sorti.
type Fitted = ((Rect, Rect, f32), Option<Tilt>);
/// Son dernier état relu (sa place, sa taille, l'écran, son élan, son balancement, si elle flotte, son
/// tour), et ce qu'elle y penchait.
type Seen = ((Vec2, Vec2, Rect, f32, bool, bool, u64), Option<Tilt>);

impl Capri {
    /// `size` : taille affichée ; `bounds` : zone où elle peut aller ; `pos` : coin haut gauche.
    pub fn new(size: Vec2, bounds: Rect, pos: Vec2) -> Self {
        let mut capri = Self {
            pos,
            size,
            bounds,
            stance: Stance::Floating,
            float: Sheet::new(&FLOAT),
            frame: 0,
            squash: None,
            gesture: None,
            feet: Vec2::new(0.5, 1.0),
            samples: VecDeque::new(),
            leave_frames: 0,
            tour: Tour { at: 0, from: 0 },
            toward: None,
            fit: LurkFit::default(),
            tilting: Tilting::standard(),
            sway: Sheet::new(&SWAY),
            heel: 0.0,
            swaying: false,
            build: Build::default(),
            fitted: Cell::new(None),
            seen: Cell::new(None),
            outline: Self::outline_of(&Build::default()),
            built_by: 0,
        };
        capri.clamp();
        capri
    }

    pub fn stance(&self) -> Stance {
        self.stance
    }

    pub fn is_held(&self) -> bool {
        matches!(self.stance, Stance::Held { .. })
    }

    pub fn position(&self) -> Vec2 {
        self.pos
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// La zone où elle peut aller (l'écran).
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Où sont ses pieds dans son image (coordonnées normalisées, voir `AlphaMask::feet`). Par
    /// défaut : au milieu du bas de l'image.
    pub fn set_feet(&mut self, feet: Vec2) {
        self.feet = feet;
    }

    /// Sa hanche et ses silhouettes dans son image debout (voir [`Build`] ; `look` les donne, d'après
    /// ses planches : `Look::build`).
    pub fn set_build(&mut self, build: Build) {
        self.built_by = 0;
        if self.build != build {
            self.build = build;
            self.outline = Self::outline_of(&build);
            self.fitted.set(None);
            self.seen.set(None);
        }
    }

    /// Comme [`Capri::set_build`], de la part de qui les fait une fois pour toutes (`look`, à chaque
    /// pas) : `maker`, un numéro qui n'est qu'à lui (jamais 0). Les mêmes que la dernière fois, rien à
    /// comparer.
    pub fn set_build_from(&mut self, maker: u64, build: &Build) {
        if maker == 0 || self.built_by != maker {
            self.set_build(*build);
            self.built_by = maker;
        }
    }

    /// La boîte de toutes ses silhouettes, en coordonnées normalisées de son image debout : du coin haut
    /// gauche au coin bas droit (`None` : rien de dessiné).
    fn outline_of(build: &Build) -> Option<(Vec2, Vec2)> {
        build.bounds(Rect::new(Vec2::ZERO, Vec2::new(1.0, 1.0)), None).map(|r| (r.min, r.max()))
    }

    /// Sa hanche et ses silhouettes dans son image debout.
    pub fn build(&self) -> Build {
        self.build
    }

    /// Plus rien de son élan, d'un coup : `look` le dit à chaque pas où son dessin ne penche jamais et
    /// où elle ne doit rien en garder ensuite (en arrivant ou en s'effaçant), pour qu'elle reparte
    /// droite, sans saut.
    pub fn straighten(&mut self) {
        self.heel = 0.0;
    }

    /// Sa façon de pencher : [`Tilting::standard`] (l'app n'en change jamais) ; [`Tilting::NONE`] la
    /// rend exactement comme avant. Pour les essais. Son élan est oublié.
    pub fn set_tilting(&mut self, tilting: Tilting) {
        self.tilting = tilting;
        self.heel = 0.0;
        self.fitted.set(None);
        self.seen.set(None);
    }

    /// La part de son inclinaison qui suit son élan, en radians : en vol, ce que sa vitesse demande,
    /// atteint en douceur ([`TILT_EASE`]) ; ensuite, elle revient à rien de même. Rien quand elle est
    /// tenue, posée, guettant, en marche ou en train de tomber du ciel. Son balancement n'y passe
    /// jamais : seul son élan presse la boucle.
    pub fn heel(&self) -> f32 {
        self.heel
    }

    /// Son élan mis à `heel` radians, pour les essais de `look`.
    #[cfg(test)]
    pub(crate) fn heel_for_tests(&mut self, heel: f32) {
        self.heel = heel;
    }

    /// Son élan rejoint d'un coup ce qu'il vise (en vol, ce que sa vitesse demande ; sinon rien) :
    /// pour les portraits de l'app, qui la montrent arrêtée image par image, telle qu'elle serait un
    /// instant plus tard. L'app ne s'en sert pas.
    pub fn settle_tilt(&mut self) {
        self.heel = match self.stance {
            Stance::Thrown { vel } => self.flight_target(vel),
            _ => 0.0,
        };
    }

    /// Se balance-t-elle en flottant ? `look` le dit à chaque pas (debout, éveillée, sa boucle, son
    /// dessin d'avant ou ses gestes debout ; ni en marche, ni endormie, ni pendant une intro, ni en se
    /// matérialisant ou en s'effaçant). Son balancement est du dessin : il commence et cesse d'un
    /// coup, au pas où son dessin le dit, sans jamais passer dans son élan ni presser la boucle.
    pub fn set_swaying(&mut self, on: bool) {
        self.swaying = on;
    }

    /// Se balance-t-elle (ce que `look` a dit en dernier) ?
    pub fn is_swaying(&self) -> bool {
        self.swaying
    }

    /// Peut-elle pencher, dans sa posture : debout, en vol ; jamais en marche, tenue, posée, guettant
    /// ou en train de tomber du ciel.
    fn leans(&self) -> bool {
        match self.stance {
            Stance::Floating | Stance::Thrown { .. } => true,
            Stance::Walking { .. }
            | Stance::Held { .. }
            | Stance::Perched { .. }
            | Stance::Falling { .. }
            | Stance::Lurking { .. } => false,
        }
    }

    /// Penchée maintenant : de combien et autour de quoi (voir [`Tilt`]) ; `None` si elle est droite.
    /// En vol, son élan ; en flottant, son élan qui retombe et son balancement ; en marche, tenue,
    /// posée, guettant, en train de tomber : jamais. Toujours borné par la place qui reste : penchée,
    /// aucune partie d'elle n'est plus loin hors de l'écran que la même partie droite, au même endroit
    /// ([`Capri::bands_fit`]).
    pub fn tilt(&self) -> Option<Tilt> {
        if !self.leans() || (self.heel == 0.0 && !self.swaying) {
            return None;
        }
        // son dessin est relu plusieurs fois à chaque pas : dans le même état (sa place, sa taille,
        // l'écran, son élan, son balancement, si elle flotte, son tour), sa réponse d'alors
        let floats = matches!(self.stance, Stance::Floating | Stance::Walking { .. });
        let state = (self.pos, self.size, self.bounds, self.heel, self.swaying, floats, self.tour());
        if let Some((known, tilt)) = self.seen.get()
            && known == state
        {
            return tilt;
        }
        let tilt = self.fitted_tilt();
        self.seen.set(Some((state, tilt)));
        tilt
    }

    /// [`Capri::tilt`], sans regarder son dernier état. Le même calcul qu'au dernier appel (son image
    /// debout dessinée, l'écran, ce qu'elle veut pencher : au repos, ces trois-là ne changent qu'avec
    /// son flottement), ses silhouettes inchangées : sa réponse d'alors.
    fn fitted_tilt(&self) -> Option<Tilt> {
        let wanted = self.wanted_tilt();
        if wanted == 0.0 || !wanted.is_finite() {
            return None;
        }
        let rect = self.drawn_rect();
        let key = (rect, self.bounds, wanted);
        if let Some((known, tilt)) = self.fitted.get()
            && known == key
        {
            return tilt;
        }
        let angle = self.fit_tilt_at(&self.build, wanted, rect);
        // moins que ça (0,006°, moins d'un dixième de pixel à sa tête) : droite
        let tilt =
            (angle.abs() >= TILT_SETTLED).then(|| Tilt { angle, pivot: Self::pivot_on(&self.build, rect) });
        self.fitted.set(Some((key, tilt)));
        tilt
    }

    /// Ce que son inclinaison serait sans borne : son élan, et son balancement s'il compte.
    fn wanted_tilt(&self) -> f32 {
        if !self.leans() {
            return 0.0;
        }
        let sway = if self.swaying { self.tilting.sway * self.sway.at(self.tour()) } else { 0.0 };
        self.heel + sway
    }

    /// Son image debout là où elle est dessinée, son flottement compris (avant l'écrasement ou
    /// l'étirement de ses gestes, et l'arrondi au pixel de sa pose) : ce que son inclinaison borne.
    fn drawn_rect(&self) -> Rect {
        Rect::new(self.pos + Vec2::new(0.0, self.float_offset()), self.size)
    }

    /// Sa hanche (`build`) sur son image debout `rect`.
    fn pivot_on(build: &Build, rect: Rect) -> Vec2 {
        rect.min + Vec2::new(rect.size.x * build.hip.x, rect.size.y * build.hip.y)
    }

    /// [`Capri::bands_fit`], ses silhouettes `build` sur son image debout `rect`. Pour les essais.
    #[cfg(test)]
    fn tilt_fits(&self, build: &Build, angle: f32, rect: Rect) -> bool {
        self.bands_fit(&Self::bands_on(build, rect), Self::pivot_on(build, rect), angle)
    }

    /// Les bandes de ses silhouettes (`build`) sur son image debout `rect`, droites (elles ne dépendent
    /// pas de l'angle : faites une fois pour toute une recherche).
    fn bands_on(build: &Build, rect: Rect) -> [[Option<Rect>; BANDS]; SHAPES] {
        let mut bands = [[None; BANDS]; SHAPES];
        for (shape, bands) in build.shapes.iter().zip(&mut bands) {
            if let Some(shape) = shape {
                for (index, band) in bands.iter_mut().enumerate() {
                    *band = shape.band(rect, index);
                }
            }
        }
        bands
    }

    /// Penchée de `angle` autour de `pivot` (sa hanche), chacune de ses silhouettes, leurs bandes droites
    /// déjà faites ([`Capri::bands_on`]) : **aucune
    /// partie d'elle n'est plus loin hors de l'écran que la même partie droite, au même endroit.**
    /// Chaque bande penchée reste entre le plus à gauche du bord gauche de l'écran et du bord gauche de
    /// la même bande droite, et le plus à droite des deux bords droits (une bande déjà hors de l'écran,
    /// droite, ses bras écartés contre un bord, ne va pas plus loin) ; de même le haut et le bas de
    /// chaque silhouette. À un millième de pixel près (l'arrondi des calculs).
    fn bands_fit(&self, bands: &[[Option<Rect>; BANDS]; SHAPES], pivot: Vec2, angle: f32) -> bool {
        // (à plat : elle s'en sert à chaque dessin près d'un bord, et les essais en version de débogage
        // des millions de fois)
        let slack = 1e-3;
        let tilt = Tilt { angle, pivot };
        let sin_cos = angle.sin_cos();
        let (min, max) = (self.bounds.min, self.bounds.max());
        for shape in bands {
            let (mut up, mut down) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for band in shape.iter().flatten() {
                let turned = tilt.bounds_with(*band, sin_cos);
                if turned.min.x < min.x.min(band.min.x) - slack
                    || turned.max().x > max.x.max(band.max().x) + slack
                {
                    return false;
                }
                up = (up.0.min(band.min.y), up.1.min(turned.min.y));
                down = (down.0.max(band.max().y), down.1.max(turned.max().y));
            }
            if up.1 < min.y.min(up.0) - slack || down.1 > max.y.max(down.0) + slack {
                return false;
            }
        }
        true
    }

    /// `angle`, réduit d'autant qu'il le faut pour que ses silhouettes `build`, sur son image debout
    /// `rect`, tiennent ([`Capri::bands_fit`] ; droites, elles tiennent toujours). À une place donnée,
    /// ce qu'elle penche reste une fonction continue de ce qu'elle voudrait pencher.
    fn fit_tilt_at(&self, build: &Build, angle: f32, rect: Rect) -> f32 {
        // loin des bords, la boîte de ses silhouettes, élargie de ce que l'angle en déplace au plus
        // chaque point (sa distance à sa hanche fois l'angle), est dans l'écran : elles tiennent
        if let Some((lo, hi)) = self.outline {
            let pivot = Self::pivot_on(build, rect);
            let (x0, y0) = (rect.min.x + rect.size.x * lo.x, rect.min.y + rect.size.y * lo.y);
            let (x1, y1) = (rect.min.x + rect.size.x * hi.x, rect.min.y + rect.size.y * hi.y);
            let (dx, dy) = ((pivot.x - x0).max(x1 - pivot.x), (pivot.y - y0).max(y1 - pivot.y));
            let sweep = (dx * dx + dy * dy).sqrt() * angle.abs();
            let (min, max) = (self.bounds.min, self.bounds.max());
            if x0 - sweep >= min.x && y0 - sweep >= min.y && x1 + sweep <= max.x && y1 + sweep <= max.y {
                return angle;
            }
        }
        let (bands, pivot) = (Self::bands_on(build, rect), Self::pivot_on(build, rect));
        if self.bands_fit(&bands, pivot, angle) {
            return angle;
        }
        // pas même ce qui compte pour pencher (contre un bord, déjà droite au plus près) : droite
        if !self.bands_fit(&bands, pivot, TILT_SETTLED.copysign(angle)) {
            return 0.0;
        }
        // la part de `angle` qui tient, par dichotomie (au dix-millième près : moins d'un millième de
        // degré) : `lo` tient toujours
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..14 {
            let mid = (lo + hi) / 2.0;
            if self.bands_fit(&bands, pivot, angle * mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        angle * lo
    }

    /// En vol à la vitesse `vel`, l'inclinaison que son élan demande : dans le sens de sa course,
    /// d'après sa vitesse horizontale au-dessus de celle où son vol s'arrête, et bornée.
    fn flight_tilt(&self, vel: Vec2) -> f32 {
        let height = self.size.y.max(1.0);
        let speed = vel.length() / height;
        if speed.is_nan() || speed <= STOP_BELOW {
            return 0.0;
        }
        let horizontal = vel.x / height * (1.0 - STOP_BELOW / speed);
        let most = self.tilting.most.max(0.0);
        (self.tilting.gain * horizontal).clamp(-most, most)
    }

    /// Un pas de son élan, de `dt` secondes : il rejoint ce qu'elle vise (son vol, sinon rien) en
    /// douceur ([`TILT_EASE`]) ; un pas qui n'est pas un nombre n'y change rien. En vol, il ne dépasse
    /// jamais ce qui tiendra là où ce pas la mène, ni ce dont il pourra se redresser à temps pour les
    /// pas suivants ([`Capri::flight_room`]) : c'est son élan qui se redresse près d'un bord, jamais
    /// la place qui le coupe ; son inclinaison montrée en vol est son élan, et ne change donc jamais
    /// d'un pas au suivant de plus que [`Tilting::heel_step_most`].
    fn ease_heel(&mut self, dt: f32) {
        let (target, flight) = match self.stance {
            Stance::Thrown { vel } => (self.flight_target(vel), Some(vel)),
            _ => (0.0, None),
        };
        if dt > 0.0 {
            self.heel += (target - self.heel) * (1.0 - (-dt / TILT_EASE).exp());
        }
        if (target - self.heel).abs() < TILT_SETTLED || !self.heel.is_finite() {
            self.heel = target;
        }
        if let Some(vel) = flight
            && dt > 0.0
            && self.heel != 0.0
        {
            let room = self.flight_room(vel, dt, self.heel);
            let heel = self.heel.signum() * room.min(self.heel.abs());
            // ce que son dessin montrera là, exactement (la même recherche que son dessin)
            let (next, _, _) = self.fly(self.pos, vel, dt);
            self.heel = self.fit_tilt_at(&self.build, heel, Rect::new(next, self.size));
        }
    }

    /// En vol à la vitesse `vel`, de combien elle peut pencher du côté de `heel` après ce pas de `dt`
    /// secondes (au plus `|heel|`, en radians) : ce qui tiendra là où ce pas la mène, et, à chacun des
    /// pas suivants (de même durée, sa course prévue par le même calcul que son pas, [`Capri::fly`]),
    /// ce qui y tiendra plus ce que son élan peut perdre d'ici là (`k` pas :
    /// `k · Tilting::heel_step_most(dt)`). Le moins de tout cela : penchée de moins, à ce pas, rien
    /// d'elle ne va plus loin hors de l'écran que droite, et aux suivants, son élan n'a jamais à se
    /// redresser de plus que ce qu'il peut en un pas (le moins de ces bornes ne perd jamais plus
    /// qu'un `heel_step_most` d'un pas au suivant). Seuls comptent les pas d'ici à ce que cet écart
    /// dépasse `|heel|` (à 1/120 s, huit au plus), et jusqu'à l'arrêt de son vol.
    fn flight_room(&self, vel: Vec2, dt: f32, heel: f32) -> f32 {
        let step = self.tilting.heel_step_most(dt);
        let (mut pos, mut vel, mut room) = (self.pos, vel, heel.abs());
        let mut ahead = 0.0f32;
        // (borné, par prudence : un pas qui n'avancerait pas)
        for _ in 0..64 {
            let (next, after, _) = self.fly(pos, vel, dt);
            (pos, vel) = (next, after);
            let fits = self.fit_tilt_at(&self.build, heel, Rect::new(pos, self.size)).abs();
            room = room.min(fits + ahead);
            ahead += step;
            // arrêtée là, plus rien ne change ; et au-delà, plus rien ne peut la retenir davantage
            if vel.length() < STOP_BELOW * self.size.y || ahead >= room || step <= 0.0 {
                break;
            }
        }
        room
    }

    /// Un pas de `dt` secondes de son vol, depuis `pos` à la vitesse `vel` : où elle arrive, sa vitesse
    /// ensuite, et si elle a rebondi sur un bord vertical ou horizontal de l'écran ; lancée d'en partie
    /// dehors (une intro), seulement si elle allait en sortir davantage. Le même calcul pour son pas
    /// ([`Capri::step`]) et pour prévoir sa course ([`Capri::flight_room`]).
    fn fly(&self, pos: Vec2, vel: Vec2, dt: f32) -> (Vec2, Vec2, [bool; 2]) {
        let before = pos;
        let mut pos = pos + vel * dt;
        let mut vel = vel * (-AIR_DRAG * dt).exp();
        let (lo, hi) = self.reach(before);
        let mut hit = [false; 2];
        if pos.x < lo.x || pos.x > hi.x {
            pos.x = pos.x.clamp(lo.x, hi.x);
            vel.x = -vel.x * BOUNCE;
            hit[0] = true;
        }
        if pos.y < lo.y || pos.y > hi.y {
            pos.y = pos.y.clamp(lo.y, hi.y);
            vel.y = -vel.y * BOUNCE;
            hit[1] = true;
        }
        (pos, vel, hit)
    }

    /// En vol à la vitesse `vel`, ce que son élan vise : ce que sa vitesse demande, réduit à ce qui
    /// tient là où elle est et là où elle sera dans [`TILT_AHEAD`] secondes (sa course freinée par
    /// l'air, ramenée dans l'écran) ; le moins des deux.
    fn flight_target(&self, vel: Vec2) -> f32 {
        let wanted = self.flight_tilt(vel);
        if wanted == 0.0 {
            return 0.0;
        }
        let here = self.fit_tilt_at(&self.build, wanted, self.drawn_rect());
        let travel = (1.0 - (-AIR_DRAG * TILT_AHEAD).exp()) / AIR_DRAG;
        let (min, max) = (self.bounds.min, self.bounds.max() - self.size);
        let ahead = self.pos + vel * travel;
        let ahead = Vec2::new(ahead.x.clamp(min.x, max.x.max(min.x)), ahead.y.clamp(min.y, max.y.max(min.y)));
        let there = self.fit_tilt_at(&self.build, wanted, Rect::new(ahead, self.size));
        if here.abs() < there.abs() { here } else { there }
    }

    /// Son flottement, en pixels (négatif : plus haut) : debout, ou en marche à la hauteur où il
    /// s'est arrêté.
    fn float_offset(&self) -> f32 {
        match self.stance {
            Stance::Floating | Stance::Walking { .. } => self.float.at(self.tour()) * self.size.y,
            _ => 0.0,
        }
    }

    /// Le milieu de ses pieds, là où elle touche un bord ; posée, le point posé sur le bord.
    pub fn feet(&self) -> Vec2 {
        match self.stance {
            Stance::Perched { seat, .. } => seat,
            _ => self.standing_feet(),
        }
    }

    /// Le milieu des pieds de son image debout, où qu'elle soit.
    fn standing_feet(&self) -> Vec2 {
        self.pos + Vec2::new(self.size.x * self.feet.x, self.size.y * self.feet.y)
    }

    /// Où elle est posée, si elle l'est.
    pub fn perched(&self) -> Option<Spot> {
        match self.stance {
            Stance::Perched { spot, .. } => Some(spot),
            _ => None,
        }
    }

    /// Posée, le point posé sur le bord (ses pieds debout, ou sa ligne d'assise).
    pub fn seat(&self) -> Option<Vec2> {
        match self.stance {
            Stance::Perched { seat, .. } => Some(seat),
            _ => None,
        }
    }

    /// Où elle guette, si elle guette.
    pub fn lurking(&self) -> Option<Lurk> {
        match self.stance {
            Stance::Lurking { lurk, .. } => Some(lurk),
            _ => None,
        }
    }

    /// Guettant, combien elle est sortie de derrière la fenêtre (0 : rien ne se voit d'elle ; 1 :
    /// penchée dehors).
    pub fn lurk_out(&self) -> Option<f32> {
        match self.stance {
            Stance::Lurking { out, .. } => Some(out),
            _ => None,
        }
    }

    /// Guettant, glisse-t-elle (sort-elle de derrière la fenêtre, ou s'y retire-t-elle) ? Sa position
    /// change alors à chaque rafraîchissement de l'écran.
    pub fn is_gliding(&self) -> bool {
        matches!(self.stance, Stance::Lurking { out, toward, .. } if out != toward)
    }

    /// Son corps suit-il quelque chose à la cadence de l'écran (voir `crate::pace`) : tenue,
    /// lancée, en marche, en chute, ou en train de glisser de derrière une fenêtre ; ou ce qui reste
    /// de l'élan d'un vol, qui retombe ([`Capri::heel`]) ? Guettant immobile, posée, flottant : non
    /// (sa fenêtre qui bouge, c'est la veille de `perch` qui le dit) ; son balancement ne change
    /// qu'avec ses dessins, et ne presse jamais la boucle.
    pub fn follows_screen(&self) -> bool {
        if self.heel != 0.0 {
            return true;
        }
        match self.stance {
            Stance::Held { .. } | Stance::Thrown { .. } | Stance::Walking { .. } | Stance::Falling { .. } => {
                true
            }
            Stance::Lurking { .. } => self.is_gliding(),
            Stance::Floating | Stance::Perched { .. } => false,
        }
    }

    /// Comment son image se place quand elle guette (la dernière donnée par [`Capri::lurk_on`]).
    pub fn lurk_fit(&self) -> LurkFit {
        self.fit
    }

    /// Combien d'images dure son départ d'un bord, avant qu'elle flotte de nouveau, debout.
    pub fn set_leave_frames(&mut self, frames: u64) {
        self.leave_frames = frames;
    }

    /// Où en est son tour à l'image courante (60 images par tour) : son flottement, et la boucle
    /// de sa pose debout que `look` dessine, qui partagent ce tour.
    pub fn tour(&self) -> u64 {
        self.tour.at(self.frame)
    }

    /// Elle cesse de flotter, à la hauteur où elle est, jusqu'à l'image `until` (`None` : jusqu'à
    /// ce qu'on la reprenne) ; puis son tour reprend là où il s'était arrêté, sans saut. Appelée
    /// alors qu'elle ne flotte déjà plus, elle garde cette hauteur-là et change seulement la fin.
    /// Un geste qui attendait son tour (l'étirement d'après un départ de son bord) est oublié : elle
    /// apparaît ou s'efface à sa place.
    pub fn still(&mut self, until: Option<u64>) {
        let at = self.tour();
        self.tour = Tour { at, from: until.unwrap_or(u64::MAX).max(self.frame) };
        if self.gesture.is_some_and(|(start, _)| start > self.frame) {
            self.gesture = None;
        }
    }

    /// Son tour reprend tout de suite, là où il s'était arrêté.
    pub fn unstill(&mut self) {
        self.still(Some(self.frame));
    }

    /// Elle se pose sur un bord, en `perch.feet`, avec un écrasement à l'atterrissage.
    pub fn land(&mut self, perch: Perch) {
        self.place_feet(perch.feet);
        self.stance = Stance::Perched { spot: perch.spot, seat: perch.feet };
        self.squash = None;
        self.gesture = Some((self.frame, Gesture::Landing));
        // posée, elle ne penche pas : son atterrissage est un autre dessin
        self.heel = 0.0;
        self.swaying = false;
    }

    /// Posée, elle suit son bord : en `perch.feet`, sans nouvel atterrissage. Sans effet si elle
    /// n'est pas posée.
    pub fn ride(&mut self, perch: Perch) {
        if let Stance::Perched { .. } = self.stance {
            self.place_feet(perch.feet);
            self.stance = Stance::Perched { spot: perch.spot, seat: perch.feet };
        }
    }

    /// Elle se retrouve posée sur un bord, en `perch.feet`, d'un coup et sans geste : elle y
    /// change de place en s'y matérialisant (`crate::roam`), elle n'y atterrit pas.
    pub fn set_on(&mut self, perch: Perch) {
        self.set_at(perch.feet);
        self.stance = Stance::Perched { spot: perch.spot, seat: perch.feet };
    }

    /// Elle se retrouve derrière le côté d'une fenêtre, en `lurk`, d'un coup et sans geste, cachée
    /// tout entière derrière (rien ne se voit d'elle) ; `fit` : comment son image s'y place (`look`).
    /// Pour qu'elle en sorte : [`Capri::emerge`].
    pub fn lurk_on(&mut self, lurk: Lurk, fit: LurkFit) {
        self.fit = fit;
        self.stance = Stance::Lurking { lurk, out: 0.0, toward: 0.0 };
        self.squash = None;
        self.gesture = None;
        self.samples.clear();
        self.heel = 0.0;
        self.swaying = false;
        self.place_lurking();
    }

    /// Guettant, elle suit le côté de sa fenêtre : en `lurk`, sans rien changer à sa glissade. Sans
    /// effet si elle ne guette pas.
    pub fn ride_flank(&mut self, lurk: Lurk) {
        if let Stance::Lurking { out, toward, .. } = self.stance {
            self.stance = Stance::Lurking { lurk, out, toward };
            self.place_lurking();
        }
    }

    /// Guettant, elle sort de derrière la fenêtre (vers sa pose penchée), d'où elle en est. Sans
    /// effet si elle ne guette pas.
    pub fn emerge(&mut self) {
        if let Stance::Lurking { lurk, out, .. } = self.stance {
            self.stance = Stance::Lurking { lurk, out, toward: 1.0 };
        }
    }

    /// Guettant, elle se retire derrière la fenêtre (jusqu'à ce que rien ne se voie d'elle), d'où
    /// elle en est. Sans effet si elle ne guette pas.
    pub fn withdraw(&mut self) {
        if let Stance::Lurking { lurk, out, .. } = self.stance {
            self.stance = Stance::Lurking { lurk, out, toward: 0.0 };
        }
    }

    /// Guettant, sa place : sa hanche à la hauteur de son point d'accroche, dehors de ce que dit
    /// [`LurkFit`] une fois sortie, et d'autant plus vers l'intérieur qu'elle est cachée. Son image
    /// n'est pas ramenée dans l'écran : ce qui se voit d'elle y est (le côté choisi le garantit),
    /// ce qui est derrière la fenêtre n'est pas dessiné.
    fn place_lurking(&mut self) {
        let Stance::Lurking { lurk, out, .. } = self.stance else { return };
        let (fit, side) = (self.fit, lurk.spot.side);
        let i = side.index();
        let dx = (fit.hip_out[i] - (1.0 - eased(out)) * fit.slide[i]) * self.size.x;
        let hip = Vec2::new(lurk.at.x + side.outward() * dx, lurk.at.y);
        self.pos = hip - Vec2::new(self.size.x * fit.hip.x, self.size.y * fit.hip.y);
    }

    /// Elle se retrouve debout, ses pieds en `feet`, d'un coup et sans geste ; elle y flotte.
    pub fn set_at(&mut self, feet: Vec2) {
        // debout d'abord : guettant, son image n'est pas ramenée dans l'écran
        self.stance = Stance::Floating;
        self.place_feet(feet);
        self.squash = None;
        self.gesture = None;
        self.samples.clear();
    }

    /// Elle marche jusqu'à ce que ses pieds soient en x = `to`, à `speed` pixels par seconde, à la
    /// hauteur où elle est. Seulement si elle flotte : rend `false` sinon, et rien ne change.
    pub fn walk_to(&mut self, to: f32, speed: f32) -> bool {
        if self.stance != Stance::Floating || speed.is_nan() || speed <= 0.0 || !to.is_finite() {
            return false;
        }
        self.stance = Stance::Walking { to, speed };
        self.squash = None;
        self.gesture = None;
        self.samples.clear();
        // elle marche droite : ce qui restait de son élan (un vol qui vient de finir) cesse avec son
        // dessin, qui passe à sa marche
        self.heel = 0.0;
        true
    }

    /// Marche-t-elle ?
    pub fn is_walking(&self) -> bool {
        matches!(self.stance, Stance::Walking { .. })
    }

    /// Elle se retrouve debout, ses pieds en `feet`, d'un coup et sans geste, **même hors de
    /// l'écran** (une intro l'y fait entrer, voir `crate::intro::act`) ; elle y flotte. Prise en
    /// partie dehors, elle ne saute pas : elle suit le curseur, l'écran l'empêchant seulement d'en
    /// sortir davantage ; lâchée encore en partie dehors, elle y revient d'elle-même ([`RETURN`]).
    /// Une nouvelle taille, un autre écran l'y ramènent d'un coup.
    pub fn set_beyond(&mut self, feet: Vec2) {
        self.pos = feet - Vec2::new(self.size.x * self.feet.x, self.size.y * self.feet.y);
        self.stance = Stance::Floating;
        self.squash = None;
        self.gesture = None;
        self.samples.clear();
    }

    /// Elle tombe du ciel : ses pieds partent de `from` (hors de l'écran, au-dessus) et tombent
    /// jusqu'en y = `to` (`crate::intro::act::fall_at`). Seulement si elle flotte : rend `false`
    /// sinon, et rien ne change.
    pub fn fall(&mut self, from: Vec2, to: f32) -> bool {
        if self.stance != Stance::Floating || !from.x.is_finite() || !from.y.is_finite() || !to.is_finite() {
            return false;
        }
        self.set_beyond(from);
        self.stance = Stance::Falling { from: from.y, to, t: 0.0 };
        // tombant du ciel, droite : rien de son élan
        self.heel = 0.0;
        true
    }

    /// Tombe-t-elle ?
    pub fn is_falling(&self) -> bool {
        matches!(self.stance, Stance::Falling { .. })
    }

    /// Elle s'arrête là où elle est, et flotte. Sans effet si elle ne marche pas.
    pub fn halt(&mut self) {
        if self.is_walking() {
            self.stance = Stance::Floating;
        }
    }

    /// « S'asseoir sur les fenêtres » décochée : posée sur un bord, ou guettant derrière le côté
    /// d'une fenêtre, elle les quitte ([`Capri::take_off`]) ; depuis un bord de l'écran, ou debout,
    /// rien ne change (la case ne concerne que les fenêtres). Rend ce qu'elle a quitté. La règle,
    /// écrite une fois pour l'app (`perch_view`) et les essais.
    pub fn leave_windows(&mut self) -> Option<WindowsLeft> {
        let left = match self.stance {
            Stance::Perched { .. } => WindowsLeft::Ledge,
            Stance::Lurking { lurk, .. } if lurk.spot.window().is_some() => WindowsLeft::Side,
            _ => return None,
        };
        self.take_off();
        Some(left)
    }

    /// Elle quitte son bord et se remet à flotter sur place, avec un petit étirement une fois son
    /// départ joué ([`Capri::set_leave_frames`]). Guettant, elle ne guette plus : debout, entière et
    /// dans l'écran, là où est son image, sans geste. Sans effet si elle n'est ni posée ni ne guette.
    pub fn take_off(&mut self) {
        match self.stance {
            Stance::Perched { seat, .. } => {
                self.place_feet(seat);
                self.stance = Stance::Floating;
                self.gesture = Some((self.frame + self.leave_frames, Gesture::Lifting));
            }
            Stance::Lurking { .. } => {
                self.stance = Stance::Floating;
                self.clamp();
            }
            _ => {}
        }
    }

    /// Nouvelle zone (écran redimensionné, changement d'écran) : elle reste dedans.
    pub fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
        self.clamp();
    }

    /// Nouvelle taille, en gardant ses pieds au même endroit. En marche, elle s'arrête là : sa
    /// vitesse était celle de son ancienne taille ; en train de tomber, de même, ramenée dans
    /// l'écran. La même taille ne change rien.
    pub fn set_size(&mut self, size: Vec2) {
        // la même taille n'est pas une nouvelle taille : rien ne s'arrête
        if size == self.size {
            return;
        }
        // guettant, sa hanche reste sur son point d'accroche
        if self.lurking().is_some() {
            self.size = size;
            return self.place_lurking();
        }
        let feet = self.feet();
        self.size = size;
        self.place_feet(feet);
        self.halt();
        if self.is_falling() {
            self.stance = Stance::Floating;
        }
    }

    /// On l'attrape avec le curseur en `cursor` à l'instant `t` (secondes), debout, son image
    /// debout replacée d'abord en `origin` (coin haut gauche) : on l'attrape assise, elle se lève
    /// sous le curseur, ramenée dans l'écran ; guettant, ou penchée (ce qu'elle voudrait pencher),
    /// elle se redresse sous lui, **exactement** là, même en partie hors de l'écran (ce que tient le
    /// curseur reste sous lui) : comme une prise ordinaire en partie dehors, l'écran l'empêche ensuite
    /// seulement d'en sortir davantage, et, lâchée, elle y revient d'elle-même ([`RETURN`]).
    pub fn grab_at(&mut self, cursor: Vec2, origin: Vec2, t: f64) {
        // guettant, ou penchée : redressée autour de ce que tient le curseur, exactement là
        let exact = self.lurking().is_some() || self.wanted_tilt() != 0.0;
        self.pos = origin;
        self.stance = Stance::Floating;
        if !exact {
            self.clamp();
        }
        self.grab(cursor, t);
    }

    /// On l'attrape avec le curseur en `cursor` à l'instant `t` (secondes), là où elle est : son
    /// corps ne bouge pas. Si son tour était arrêté (elle apparaissait), il reprend ; si elle
    /// rebondissait, elle n'est plus écrasée ; penchée, elle est droite (pour qu'elle se redresse
    /// autour du curseur, sans saut : [`Capri::grab_at`]).
    pub fn grab(&mut self, cursor: Vec2, t: f64) {
        self.unstill();
        self.stance = Stance::Held { grab: cursor - self.pos };
        self.squash = None;
        self.gesture = None;
        self.toward = None;
        self.samples.clear();
        self.samples.push_back((t, cursor));
        // tenue, elle est droite : son élan et son balancement s'arrêtent là
        self.heel = 0.0;
        self.swaying = false;
    }

    /// Tenue, elle glisse vers l'écart `offset` entre le curseur et son coin haut gauche (sa mèche
    /// sous le curseur), à mesure que le curseur bouge : à chaque pas, l'écart se réduit au plus de
    /// la moitié du chemin du curseur ([`TOWARD`]), et elle le suit toujours de l'autre moitié au
    /// moins ; curseur immobile, elle ne bouge pas. Et le bord de l'écran ne la retient jamais
    /// au-delà : dès que le curseur s'en éloigne, elle le suit. Sans effet si on ne la tient pas.
    pub fn hold_toward(&mut self, offset: Vec2) {
        if self.is_held() {
            self.toward = Some(offset);
        }
    }

    /// Le curseur bouge pendant qu'on la tient. Prise en partie hors de l'écran (une intro),
    /// l'écran l'empêche seulement d'en sortir davantage ; entièrement dedans, il l'y retient.
    pub fn drag_to(&mut self, cursor: Vec2, t: f64) {
        let Stance::Held { mut grab } = self.stance else { return };
        if let (Some(toward), Some(&(_, last))) = (self.toward, self.samples.back()) {
            let gap = toward - grab;
            let (room, length) = ((cursor - last).length() * TOWARD, gap.length());
            grab += if length <= room { gap } else { gap * (room / length) };
        }
        let before = self.pos;
        self.pos = cursor - grab;
        // prise en partie hors de l'écran (une intro) : l'écran l'empêche seulement d'en sortir
        // davantage ; entièrement dedans, il l'y retient comme toujours
        self.contain(before);
        if self.toward.is_some() {
            // le bord l'arrête : l'écart suit, pour qu'elle reparte dès que le curseur s'en éloigne
            grab = cursor - self.pos;
        }
        self.stance = Stance::Held { grab };
        self.samples.push_back((t, cursor));
        while self.samples.len() > 2 && self.samples[1].0 < t - VELOCITY_WINDOW {
            self.samples.pop_front();
        }
    }

    /// On la lâche à l'instant `t` : assez vite, c'est un lancer ; sinon elle reste là.
    pub fn release(&mut self, t: f64) {
        if !self.is_held() {
            return;
        }
        let vel = match (self.samples.front(), self.samples.back()) {
            (Some(&(t0, p0)), Some(&(t1, p1))) if t1 > t0 && t - t1 < VELOCITY_WINDOW => {
                (p1 - p0) * (1.0 / (t1 - t0) as f32)
            }
            _ => Vec2::ZERO,
        };
        self.samples.clear();
        self.stance =
            if vel.length() > THROW_MIN * self.size.y { Stance::Thrown { vel } } else { Stance::Floating };
    }

    /// Avance la simulation de `dt` secondes, à l'image d'animation `frame`.
    pub fn step(&mut self, dt: f32, frame: u64) {
        self.frame = frame;
        if let Some((until, _)) = self.squash
            && frame >= until
        {
            self.squash = None;
        }
        // un geste fini est oublié ; un geste à venir (après un départ) attend son tour
        if self.gesture.is_some_and(|(start, _)| frame >= start) && self.gesture_scale().is_none() {
            self.gesture = None;
        }
        // son élan, à la cadence de l'écran : en vol, il suit sa vitesse d'avant ce pas
        self.ease_heel(dt);
        if let Stance::Walking { to, speed } = self.stance {
            return self.walk(to, speed * dt.max(0.0));
        }
        if let Stance::Lurking { lurk, out, toward } = self.stance {
            // un pas qui n'est pas un nombre ne la fait pas glisser
            let room = if dt > 0.0 { dt / GLIDE } else { 0.0 };
            let out = if out < toward { (out + room).min(toward) } else { (out - room).max(toward) };
            self.stance = Stance::Lurking { lurk, out, toward };
            return self.place_lurking();
        }
        if let Stance::Falling { from, to, t } = self.stance {
            return self.drop_by(from, to, t + dt.max(0.0));
        }
        if self.stance == Stance::Floating {
            return self.come_in(dt.max(0.0));
        }
        let Stance::Thrown { vel } = self.stance else { return };

        // elle rebondit sur un bord de l'écran ([`Capri::fly`])
        let (pos, vel, hit) = self.fly(self.pos, vel, dt);
        self.pos = pos;
        if hit[0] {
            self.squash = Some((frame + SQUASH_FRAMES, Axis::Horizontal));
        }
        if hit[1] {
            self.squash = Some((frame + SQUASH_FRAMES, Axis::Vertical));
        }

        self.stance =
            if vel.length() < STOP_BELOW * self.size.y { Stance::Floating } else { Stance::Thrown { vel } };
    }

    /// Un pas de sa marche : ses pieds avancent de `step` pixels vers `to`, sans le dépasser ; elle
    /// flotte de nouveau une fois arrivée, ou si le bord de l'écran vers lequel elle va l'arrête.
    /// Partie de hors de l'écran (une intro), elle y entre : seul ce bord-là la retient.
    fn walk(&mut self, to: f32, step: f32) {
        let gap = to - self.standing_feet().x;
        let before = self.pos.x;
        if gap.abs() <= step {
            self.pos.x += gap;
        } else {
            self.pos.x += step * gap.signum();
        }
        let (min, max) = (self.bounds.min.x, (self.bounds.max().x - self.size.x).max(self.bounds.min.x));
        if gap < 0.0 {
            self.pos.x = self.pos.x.max(min);
        } else {
            self.pos.x = self.pos.x.min(max);
        }
        let moved = (self.pos.x - before).abs();
        if gap.abs() <= step || moved + 1e-3 < step.min(gap.abs()) {
            self.stance = Stance::Floating;
        }
    }

    /// Un pas de sa chute : ses pieds là où `crate::intro::act::fall_at` les met `t` secondes
    /// après son début ; arrivés, elle flotte de nouveau, dans l'écran.
    fn drop_by(&mut self, from: f32, to: f32, t: f32) {
        let y = crate::intro::act::fall_at(from, to, t);
        self.pos.y = y - self.size.y * self.feet.y;
        if y >= to {
            self.stance = Stance::Floating;
            self.clamp();
        } else {
            self.stance = Stance::Falling { from, to, t };
        }
    }

    /// La pose à dessiner pour l'image courante. Tant qu'elle flotte, la pose ne change
    /// qu'avec les dessins : inutile de redessiner entre deux.
    pub fn pose(&self) -> Pose {
        let frame = self.frame;
        let mut offset = Vec2::ZERO;
        let mut scale = Vec2::new(1.0, 1.0);
        let unit = self.size.y / 420.0; // le sprite d'origine fait 420 px de haut
        let mut ghost = Vec2::new(4.0, 3.0) * unit;

        match self.stance {
            // en marche, son tour est arrêté : elle garde la hauteur de son flottement
            Stance::Floating | Stance::Walking { .. } => offset.y = self.float_offset(),
            // posée, guettant, ou en train de tomber : sans flotter, seul son trait continue de bouillir
            Stance::Held { .. }
            | Stance::Perched { .. }
            | Stance::Falling { .. }
            | Stance::Lurking { .. } => {}
            Stance::Thrown { vel } => {
                // étirée dans le sens de la course, sa copie violette traîne derrière
                let speed = vel.length() / self.size.y;
                let stretch = (speed / 20.0).min(0.15);
                if vel.x.abs() > vel.y.abs() {
                    scale = Vec2::new(1.0 + stretch, 1.0 - stretch * 0.6);
                } else {
                    scale = Vec2::new(1.0 - stretch * 0.6, 1.0 + stretch);
                }
                let dir = vel * (1.0 / vel.length().max(1.0));
                ghost += dir * (-18.0 * unit * stretch / 0.15);
            }
        }
        if let Some((_, axis)) = self.squash {
            scale = match axis {
                Axis::Horizontal => Vec2::new(0.84, 1.1),
                Axis::Vertical => Vec2::new(1.12, 0.86),
            };
        }
        // se poser ou repartir : déformée autour de ses pieds, qui ne bougent pas
        let gesture = self.gesture_scale();
        if let Some(gesture) = gesture {
            scale = gesture;
        }

        let size = Vec2::new(self.size.x * scale.x, self.size.y * scale.y);
        let min = if gesture.is_some() {
            self.standing_feet() - Vec2::new(size.x * self.feet.x, size.y * self.feet.y) + offset
        } else {
            self.pos + self.size * 0.5 + offset - size * 0.5
        };
        Pose {
            rect: Rect::new(
                Vec2::new(min.x.round(), min.y.round()),
                Vec2::new(size.x.round(), size.y.round()),
            ),
            boil_seed: ((frame / 2) % BOIL_DRAWINGS) as u32,
            ghost: Vec2::new(ghost.x.round(), ghost.y.round()),
        }
    }

    /// L'échelle du geste en cours à l'image courante, s'il n'est pas fini.
    fn gesture_scale(&self) -> Option<Vec2> {
        let (start, gesture) = self.gesture?;
        let keys: &[((f32, f32), u32)] = match gesture {
            Gesture::Landing => &LANDING,
            Gesture::Lifting => &LIFTING,
        };
        let mut t = self.frame.checked_sub(start)?;
        for &((x, y), hold) in keys {
            if t < u64::from(hold) {
                return Some(Vec2::new(x, y));
            }
            t -= u64::from(hold);
        }
        None
    }

    fn place_feet(&mut self, feet: Vec2) {
        self.pos = feet - Vec2::new(self.size.x * self.feet.x, self.size.y * self.feet.y);
        self.clamp();
    }

    /// Où son coin haut gauche peut aller, venant de `before` : dans l'écran, ou, si elle en était
    /// en partie dehors, pas plus dehors qu'elle ne l'était (une intro l'y avait mise).
    fn reach(&self, before: Vec2) -> (Vec2, Vec2) {
        let max = self.bounds.max() - self.size;
        let max = Vec2::new(max.x.max(self.bounds.min.x), max.y.max(self.bounds.min.y));
        let lo = Vec2::new(self.bounds.min.x.min(before.x), self.bounds.min.y.min(before.y));
        let hi = Vec2::new(max.x.max(before.x), max.y.max(before.y));
        (lo, hi)
    }

    /// Ramenée là où elle peut aller, venant de `before` (voir [`Capri::reach`]).
    fn contain(&mut self, before: Vec2) {
        let (lo, hi) = self.reach(before);
        self.pos = Vec2::new(self.pos.x.clamp(lo.x, hi.x), self.pos.y.clamp(lo.y, hi.y));
    }

    /// Lâchée en partie hors de l'écran (une intro l'y avait mise), elle y revient d'elle-même, à
    /// [`RETURN`] hauteurs par seconde, sans saut ; dans l'écran, rien ne change.
    fn come_in(&mut self, dt: f32) {
        let max = self.bounds.max() - self.size;
        let inside = Vec2::new(
            self.pos.x.clamp(self.bounds.min.x, max.x.max(self.bounds.min.x)),
            self.pos.y.clamp(self.bounds.min.y, max.y.max(self.bounds.min.y)),
        );
        let gap = inside - self.pos;
        let room = RETURN * self.size.y * dt;
        let length = gap.length();
        self.pos += if length <= room { gap } else { gap * (room / length) };
    }

    fn clamp(&mut self) {
        // guettant, sa place est celle de son point d'accroche (voir `place_lurking`)
        if self.lurking().is_some() {
            return;
        }
        let max = self.bounds.max() - self.size;
        self.pos.x = self.pos.x.clamp(self.bounds.min.x, max.x.max(self.bounds.min.x));
        self.pos.y = self.pos.y.clamp(self.bounds.min.y, max.y.max(self.bounds.min.y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_float_rises_at_most_float_rise_of_her_image() {
        let highest = FLOAT.iter().map(|&(y, _)| -y).fold(0.0f32, f32::max);
        assert_eq!(highest, FLOAT_RISE);
    }

    fn capri() -> Capri {
        let screen = Rect::new(Vec2::ZERO, Vec2::new(1920.0, 1080.0));
        Capri::new(Vec2::new(160.0, 300.0), screen, Vec2::new(800.0, 400.0))
    }

    /// Guettant : sa hanche au milieu de son image, 20 % de sa largeur derrière la fenêtre une fois
    /// sortie, et une glissade de 70 % de sa largeur, des deux côtés.
    const FIT: LurkFit = LurkFit { hip: Vec2::new(0.5, 0.6), hip_out: [-0.2, -0.2], slide: [0.7, 0.7] };

    /// Sur le côté `side` d'une fenêtre dont le bord est en x = 1000, son point d'accroche en y = 500.
    fn lurk(side: crate::perch::Side) -> Lurk {
        let spot = crate::perch::FlankSpot {
            support: crate::perch::Support::Window(3),
            side,
            along: 300.0,
            top: 200.0,
            height: 800.0,
        };
        Lurk { spot, at: Vec2::new(1000.0, 500.0) }
    }

    /// Sa hanche, d'après son image.
    fn hip(c: &Capri) -> Vec2 {
        c.position() + Vec2::new(c.size().x * FIT.hip.x, c.size().y * FIT.hip.y)
    }

    #[test]
    fn lurking_she_glides_out_from_behind_the_window_and_back_at_the_pace_of_the_screen() {
        use crate::perch::Side;
        for side in Side::ALL {
            let mut c = capri();
            c.lurk_on(lurk(side), FIT);
            assert_eq!(c.lurk_out(), Some(0.0));
            assert!(!c.is_gliding(), "elle attend qu'on la fasse sortir");
            // cachée : sa hanche à 90 % de sa largeur derrière le bord
            let o = side.outward();
            assert!((hip(&c) - Vec2::new(1000.0 - o * 0.9 * 160.0, 500.0)).length() < 1e-3, "{side:?}");
            assert_eq!(c.pose().rect.min, Vec2::new(c.position().x.round(), c.position().y.round()));
            // elle sort, à pas de 120 Hz : sans à-coup, toujours vers l'extérieur, en GLIDE secondes
            c.emerge();
            let mut last = hip(&c).x;
            let mut steps = 0;
            while c.is_gliding() {
                steps += 1;
                c.step(1.0 / 120.0, steps / 5);
                let x = hip(&c).x;
                assert!((x - last) * o >= 0.0, "{side:?} : elle ne recule pas");
                assert!((x - last).abs() <= 1.5 * 0.7 * 160.0 / GLIDE / 120.0 + 1e-3, "{side:?} : un saut");
                last = x;
                assert!(steps < 200);
            }
            assert!((steps as f32 / 120.0 - GLIDE).abs() < 0.02, "{side:?} : {steps}");
            assert_eq!(c.lurk_out(), Some(1.0));
            assert!((hip(&c) - Vec2::new(1000.0 - o * 0.2 * 160.0, 500.0)).length() < 1e-3);
            // elle ne flotte pas, et suit son côté
            c.step(1.0, 600);
            assert!((hip(&c) - Vec2::new(1000.0 - o * 0.2 * 160.0, 500.0)).length() < 1e-3);
            let moved = Lurk { at: Vec2::new(1100.0, 450.0), ..lurk(side) };
            c.ride_flank(moved);
            assert!((hip(&c) - Vec2::new(1100.0 - o * 0.2 * 160.0, 450.0)).length() < 1e-3);
            // à mi-chemin de son retrait, elle revient sur ses pas sans saut
            c.withdraw();
            c.step(GLIDE / 2.0, 610);
            assert!((c.lurk_out().unwrap() - 0.5).abs() < 1e-4);
            let before = hip(&c);
            c.emerge();
            c.step(0.0, 611);
            assert_eq!(hip(&c), before);
            // une nouvelle taille : sa hanche reste sur son point d'accroche, à sa place dans la glissade
            c.set_size(Vec2::new(80.0, 150.0));
            assert!((hip(&c) - Vec2::new(1100.0 - o * (0.2 + 0.5 * 0.7) * 80.0, 450.0)).length() < 1e-3);
            // un pas qui n'est pas un nombre ne la fait pas glisser
            c.step(f32::NAN, 612);
            assert!((c.lurk_out().unwrap() - 0.5).abs() < 1e-4);
        }
    }

    #[test]
    fn only_a_moving_body_follows_the_screen_and_lurking_only_while_she_glides() {
        use crate::perch::Side;
        let mut c = capri();
        assert!(!c.follows_screen(), "elle flotte");
        c.lurk_on(lurk(Side::Left), FIT);
        assert!(!c.follows_screen(), "cachée, immobile");
        c.emerge();
        assert!(c.follows_screen(), "elle glisse");
        c.step(GLIDE / 2.0, 1);
        assert!(c.follows_screen());
        c.step(GLIDE, 2);
        assert!(!c.follows_screen(), "sortie, immobile : la boucle au repos");
        c.withdraw();
        assert!(c.follows_screen(), "elle se retire");
        c.grab(Vec2::new(900.0, 500.0), 0.0);
        assert!(c.follows_screen(), "tenue");
        c.release(0.0);
        assert!(!c.follows_screen());
        assert!(c.walk_to(100.0, 50.0) && c.follows_screen(), "en marche");
    }

    #[test]
    fn she_stops_lurking_whole_and_on_screen_where_she_is_or_when_grabbed() {
        use crate::perch::Side;
        // près du haut de l'écran : son image dépasse un peu (sa case a de la marge au-dessus)
        let mut c = capri();
        c.lurk_on(Lurk { at: Vec2::new(1000.0, 120.0), ..lurk(Side::Right) }, FIT);
        assert!(c.position().y < 0.0, "{:?}", c.position());
        // une nouvelle zone ne la déplace pas
        let before = c.position();
        c.set_bounds(Rect::new(Vec2::ZERO, Vec2::new(1920.0, 1080.0)));
        assert_eq!(c.position(), before);
        // son côté parti : debout, entière, dans l'écran, là où elle est, sans geste
        c.take_off();
        assert_eq!(c.stance(), Stance::Floating);
        assert_eq!(c.position(), Vec2::new(before.x, 0.0));
        assert_eq!(c.lurking(), None);
        // attrapée guettant, son image replacée : tenue, exactement là, même en partie hors de
        // l'écran (ce que tient le curseur reste sous lui) ; puis comme une prise ordinaire en
        // partie dehors : l'écran l'empêche seulement d'en sortir davantage, et lâchée, elle y revient
        for (cursor, origin) in [
            (Vec2::new(1100.0, 400.0), Vec2::new(1050.0, -20.0)),
            (Vec2::new(30.0, 400.0), Vec2::new(-47.0, 250.0)),
            (Vec2::new(1900.0, 400.0), Vec2::new(1790.0, 250.0)),
        ] {
            let mut c = capri();
            c.lurk_on(lurk(Side::Left), FIT);
            c.emerge();
            c.step(1.0, 30);
            c.grab_at(cursor, origin, 0.0);
            assert!(c.is_held() && c.lurking().is_none());
            assert_eq!(c.position(), origin, "pas de saut à la prise");
            let out =
                |c: &Capri| (0.0 - c.position().x).max(c.position().x + 160.0 - 1920.0).max(-c.position().y);
            let before = out(&c);
            c.drag_to(cursor + Vec2::new(-30.0, -30.0), 0.02);
            assert!(out(&c) <= before + 1e-3, "pas plus dehors");
            c.release(1.0);
            for frame in 31..80 {
                c.step(1.0 / 24.0, frame);
            }
            assert!(out(&c) <= 1e-3, "revenue dans l'écran : {:?}", c.position());
        }
        // seulement en guettant
        let mut c = capri();
        c.emerge();
        c.ride_flank(lurk(Side::Left));
        assert_eq!(c.stance(), Stance::Floating);
    }

    #[test]
    fn unchecking_the_windows_takes_her_off_a_ledge_or_a_window_side_never_off_an_edge_of_the_screen() {
        use crate::perch::{FlankSpot, Side, Support};
        // posée : elle quitte son bord
        let mut c = capri();
        c.land(perch_at(900.0, 700.0));
        assert_eq!(c.leave_windows(), Some(WindowsLeft::Ledge));
        assert_eq!((c.stance(), c.perched()), (Stance::Floating, None));
        // derrière le côté d'une fenêtre : elle ne guette plus, debout
        let mut c = capri();
        c.lurk_on(lurk(Side::Left), FIT);
        assert_eq!(c.leave_windows(), Some(WindowsLeft::Side));
        assert_eq!((c.stance(), c.lurking()), (Stance::Floating, None));
        // depuis un bord de l'écran, des deux côtés : rien ne change
        for side in Side::ALL {
            let mut c = capri();
            let spot = FlankSpot { support: Support::Screen, ..lurk(side).spot };
            c.lurk_on(Lurk { spot, at: Vec2::new(0.0, 500.0) }, FIT);
            c.emerge();
            let before = c.stance();
            assert_eq!(c.leave_windows(), None, "{side:?}");
            assert_eq!(c.stance(), before);
        }
        // debout : rien
        let mut c = capri();
        assert_eq!(c.leave_windows(), None);
        assert_eq!(c.stance(), Stance::Floating);
    }

    #[test]
    fn she_falls_from_above_the_screen_to_her_place_then_floats() {
        let mut c = capri();
        let place = c.feet();
        let from = Vec2::new(place.x, -40.0);
        assert!(c.fall(from, place.y));
        assert!(c.is_falling() && c.position().y < 0.0, "au-dessus de l'écran : {:?}", c.position());
        assert_eq!(c.feet(), from);
        let mut last = c.feet().y;
        let mut frame = 0;
        while c.is_falling() {
            frame += 1;
            c.step(1.0 / 60.0, frame / 2);
            assert!(c.feet().y > last || !c.is_falling(), "elle descend");
            assert!(c.feet().y <= place.y + 1e-3, "jamais plus bas que sa place");
            last = c.feet().y;
            assert!(frame < 200, "elle finit de tomber");
        }
        assert_eq!(c.stance(), Stance::Floating);
        assert!((c.feet() - place).length() < 1e-3, "à sa place : {:?}", c.feet());
        assert!((frame as f32 / 60.0 - crate::intro::act::FALL_SECONDS).abs() < 0.05, "{frame}");
        // tenue en tombant : tenue, comme d'habitude ; une nouvelle taille l'arrête dans l'écran
        let mut c = capri();
        assert!(c.fall(Vec2::new(500.0, -40.0), 700.0));
        c.grab(Vec2::new(500.0, 10.0), 0.0);
        assert!(c.is_held());
        let mut c = capri();
        assert!(c.fall(Vec2::new(500.0, -40.0), 700.0));
        c.step(0.3, 1);
        c.set_size(Vec2::new(80.0, 150.0));
        assert_eq!(c.stance(), Stance::Floating);
        assert!(c.position().y >= 0.0);
        // seulement en flottant
        c.grab(Vec2::new(500.0, 10.0), 0.0);
        assert!(!c.fall(Vec2::new(500.0, -40.0), 700.0));
    }

    #[test]
    fn landing_where_the_screen_no_longer_reaches_she_is_brought_into_it() {
        let mut c = capri();
        assert!(c.fall(Vec2::new(880.0, -40.0), 1000.0));
        c.step(0.5, 1);
        // l'écran rapetisse pendant sa chute : sa place est maintenant hors de l'écran
        c.set_bounds(Rect::new(Vec2::ZERO, Vec2::new(1920.0, 800.0)));
        c.step(1.0, 2);
        assert_eq!(c.stance(), Stance::Floating);
        assert!(c.position().y + c.size().y <= 800.0 + 1e-3, "dans l'écran à l'arrivée : {:?}", c.position());
    }

    #[test]
    fn grabbed_partly_off_the_screen_she_does_not_jump_and_never_goes_further_out() {
        // au-dessus de l'écran, 200 px de son image dehors (sa chute)
        let mut c = capri();
        assert!(c.fall(Vec2::new(880.0, 100.0), 700.0));
        assert_eq!(c.position(), Vec2::new(800.0, -200.0));
        c.grab(Vec2::new(880.0, 50.0), 0.0);
        assert_eq!(c.position(), Vec2::new(800.0, -200.0), "pas de saut à la prise");
        // le curseur descend un peu : elle le suit, toujours en partie dehors
        c.drag_to(Vec2::new(880.0, 60.0), 0.02);
        assert_eq!(c.position(), Vec2::new(800.0, -190.0), "elle suit le curseur");
        // il remonte : l'écran l'empêche de sortir davantage ; elle garde l'écart de la prise,
        // comme contre un bord, et repart quand le curseur le retrouve
        c.drag_to(Vec2::new(880.0, 20.0), 0.04);
        assert_eq!(c.position().y, -190.0, "pas plus dehors");
        c.drag_to(Vec2::new(870.0, 40.0), 0.06);
        assert_eq!(c.position(), Vec2::new(790.0, -190.0));
        c.drag_to(Vec2::new(870.0, 80.0), 0.07);
        assert_eq!(c.position(), Vec2::new(790.0, -170.0));
        // entièrement dedans : la règle ordinaire reprend
        c.drag_to(Vec2::new(870.0, 300.0), 0.08);
        assert_eq!(c.position().y, 50.0);
        c.drag_to(Vec2::new(870.0, 100.0), 0.10);
        assert_eq!(c.position().y, 0.0, "le bord haut l'arrête de nouveau");
        // au-delà du bord droit (sa marche d'entrée), de même
        let mut c = capri();
        c.set_beyond(Vec2::new(1960.0, 700.0));
        assert_eq!(c.position().x, 1880.0, "sa moitié gauche dans l'écran");
        c.grab(Vec2::new(1900.0, 600.0), 0.0);
        assert_eq!(c.position().x, 1880.0, "pas de saut à la prise");
        c.drag_to(Vec2::new(1910.0, 600.0), 0.02);
        assert_eq!(c.position().x, 1880.0, "ni plus à droite");
        c.drag_to(Vec2::new(1880.0, 600.0), 0.04);
        assert_eq!(c.position().x, 1860.0, "elle suit vers l'intérieur");
        // tenue par sa mèche : arrêtée, elle repart dès que le curseur revient vers l'écran
        let mut c = capri();
        assert!(c.fall(Vec2::new(880.0, 100.0), 700.0));
        c.grab(Vec2::new(880.0, 50.0), 0.0);
        c.hold_toward(Vec2::new(80.0, 250.0));
        c.drag_to(Vec2::new(880.0, 20.0), 0.02);
        assert_eq!(c.position().y, -200.0, "pas plus dehors");
        c.drag_to(Vec2::new(880.0, 30.0), 0.04);
        assert!(c.position().y > -200.0, "sans temps mort : {:?}", c.position());
    }

    #[test]
    fn let_go_partly_off_the_screen_she_glides_back_into_it_without_a_jump() {
        for thrown in [false, true] {
            let mut c = capri();
            assert!(c.fall(Vec2::new(880.0, 100.0), 700.0));
            c.grab(Vec2::new(880.0, 50.0), 0.0);
            if thrown {
                // lancée vers le bas, d'au-dessus de l'écran
                c.drag_to(Vec2::new(880.0, 90.0), 0.02);
                c.release(0.03);
                assert!(matches!(c.stance(), Stance::Thrown { .. }), "{:?}", c.stance());
            } else {
                c.release(1.0);
                assert_eq!(c.stance(), Stance::Floating);
            }
            let mut last = c.position();
            let mut frame = 0;
            while c.position().y < 0.0 {
                frame += 1;
                c.step(1.0 / 60.0, frame);
                let moved = c.position() - last;
                assert!(moved.y >= 0.0, "jamais vers le dehors : {moved:?}");
                assert!(moved.length() <= RETURN * 300.0 / 60.0 + 1e-3 || thrown, "sans saut : {moved:?}");
                last = c.position();
                assert!(frame < 120, "elle revient dans l'écran");
            }
            // dedans, elle y reste, et finit par flotter
            for more in 0..600 {
                c.step(1.0 / 60.0, frame + more);
                assert!(c.position().y >= 0.0 && c.position().y <= 780.0, "{:?}", c.position());
            }
            assert_eq!(c.stance(), Stance::Floating);
        }
    }

    #[test]
    fn she_walks_in_from_beyond_the_right_edge() {
        let mut c = capri();
        let start = Vec2::new(2100.0, 700.0);
        c.set_beyond(start);
        assert_eq!(c.feet(), start, "hors de l'écran, sans être ramenée dedans");
        assert!(c.walk_to(1500.0, 300.0));
        let mut frame = 0;
        let mut last = c.feet().x;
        while c.is_walking() {
            frame += 1;
            c.step(1.0 / 60.0, frame);
            // à sa vitesse, sans saut, dès le premier pas (pas ramenée contre le bord)
            let moved = last - c.feet().x;
            assert!(moved > 0.0, "elle avance : pas {frame}");
            assert!((moved - 5.0).abs() < 1e-2 || !c.is_walking(), "pas {frame} : {moved} px au lieu de 5");
            last = c.feet().x;
            assert!(frame < 1000);
        }
        assert_eq!(frame, 120, "600 px à 300 px par seconde : 2 s");
        assert!((c.feet().x - 1500.0).abs() < 1e-3);
        // dans l'écran, le bord vers lequel elle marche l'arrête toujours
        assert!(c.walk_to(-500.0, 3000.0));
        for frame in 0..100 {
            c.step(1.0 / 60.0, frame);
        }
        assert_eq!((c.position().x, c.stance()), (0.0, Stance::Floating));
    }

    #[test]
    fn holds_each_float_drawing_for_several_frames() {
        let mut c = capri();
        c.step(0.0, 0);
        let a = c.pose();
        c.step(0.0, 1);
        assert_eq!(a, c.pose(), "même dessin tenu : rien à redessiner");
        c.step(0.0, 6);
        assert_ne!(a.rect, c.pose().rect, "dessin suivant du flottement");
    }

    #[test]
    fn follows_the_cursor_where_it_was_grabbed() {
        let mut c = capri();
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        c.drag_to(Vec2::new(950.0, 520.0), 0.1);
        assert_eq!(c.position(), Vec2::new(900.0, 420.0));
    }

    #[test]
    fn slow_release_stays_put_fast_release_throws() {
        let mut c = capri();
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        c.drag_to(Vec2::new(852.0, 500.0), 0.05);
        c.release(0.06);
        assert_eq!(c.stance(), Stance::Floating);

        c.grab(Vec2::new(850.0, 500.0), 1.0);
        c.drag_to(Vec2::new(900.0, 500.0), 1.04);
        c.drag_to(Vec2::new(950.0, 500.0), 1.06);
        c.release(1.07);
        assert!(matches!(c.stance(), Stance::Thrown { vel } if vel.x > 0.0));
    }

    #[test]
    fn a_throw_bounces_inside_the_screen_then_settles() {
        let mut c = capri();
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        c.drag_to(Vec2::new(1050.0, 400.0), 0.05);
        c.release(0.05);
        let mut bounced = false;
        for f in 0..2400u64 {
            c.step(1.0 / 120.0, f / 5);
            let p = c.position();
            assert!(p.x >= 0.0 && p.x <= 1920.0 - 160.0 && p.y >= 0.0 && p.y <= 1080.0 - 300.0);
            bounced |= c.squash.is_some();
        }
        assert!(bounced, "elle a tapé un bord");
        assert_eq!(c.stance(), Stance::Floating);
    }

    const SPOT: Spot = Spot { window: 7, along: 120.0, left: 780.0, width: 600.0 };

    fn perch_at(x: f32, y: f32) -> Perch {
        Perch { spot: SPOT, feet: Vec2::new(x, y) }
    }

    #[test]
    fn landing_puts_her_feet_on_the_edge_with_a_squash_held_whole_frames() {
        let mut c = capri();
        c.set_feet(Vec2::new(0.6, 1.0));
        c.step(0.0, 10);
        c.land(perch_at(900.0, 700.0));
        assert_eq!(c.perched(), Some(SPOT));
        assert_eq!(c.feet(), Vec2::new(900.0, 700.0));
        assert_eq!(c.position(), Vec2::new(900.0 - 96.0, 400.0));

        // l'écrasement, ses pieds au même endroit : 3 images, puis le rebond 2 images
        let bottom = |p: Pose| p.rect.min.y + p.rect.size.y;
        let squashed = c.pose();
        assert!(squashed.rect.size.y < 300.0 && squashed.rect.size.x > 160.0, "{squashed:?}");
        assert_eq!(bottom(squashed), 700.0);
        for frame in 11..13 {
            c.step(0.0, frame);
            assert_eq!(c.pose().rect, squashed.rect, "tenu, image {frame}");
        }
        c.step(0.0, 13);
        let rebound = c.pose();
        assert!(rebound.rect.size.y > 300.0, "{rebound:?}");
        assert_eq!(bottom(rebound), 700.0);
        c.step(0.0, 14);
        assert_eq!(c.pose().rect, rebound.rect);
        // puis immobile : ni flottement ni écrasement, image après image
        c.step(0.0, 15);
        let rest = c.pose().rect;
        assert_eq!(rest, Rect::new(Vec2::new(804.0, 400.0), Vec2::new(160.0, 300.0)));
        for frame in 16..80 {
            c.step(1.0 / 24.0, frame);
            assert_eq!(c.pose().rect, rest, "posée, elle ne flotte pas (image {frame})");
        }
    }

    #[test]
    fn she_rides_her_edge_and_takes_off_floating_in_place() {
        let mut c = capri();
        c.step(0.0, 0);
        c.land(perch_at(900.0, 700.0));
        c.ride(Perch { spot: Spot { along: 150.0, ..SPOT }, feet: Vec2::new(930.0, 720.0) });
        assert_eq!(c.feet(), Vec2::new(930.0, 720.0));
        assert_eq!(c.perched().map(|spot| spot.along), Some(150.0));

        c.take_off();
        assert_eq!(c.stance(), Stance::Floating);
        assert_eq!(c.feet(), Vec2::new(930.0, 720.0), "elle flotte sur place");
        // un dernier geste, étirée sur ses pieds, puis le flottement
        assert!(c.pose().rect.size.y > 300.0);
        c.step(0.0, 2);
        assert_eq!(c.pose().rect.size.y, 300.0);
        // suivre un bord sans y être posée ne fait rien
        c.ride(perch_at(100.0, 100.0));
        assert_eq!(c.feet(), Vec2::new(930.0, 720.0));
        assert_eq!(c.perched(), None);
    }

    #[test]
    fn after_a_leave_of_some_frames_she_stretches_then_floats() {
        let mut c = capri();
        c.set_leave_frames(24);
        c.step(0.0, 100);
        c.land(perch_at(900.0, 700.0));
        assert_eq!(c.seat(), Some(Vec2::new(900.0, 700.0)));
        c.take_off();
        assert_eq!(c.seat(), None);
        // le temps qu'elle s'efface : ni étirement, ni geste oublié
        for frame in 100..124 {
            c.step(0.0, frame);
            assert_eq!(c.pose().rect.size, Vec2::new(160.0, 300.0), "image {frame}");
        }
        c.step(0.0, 124);
        assert!(c.pose().rect.size.y > 300.0, "puis étirée");
        c.step(0.0, 126);
        assert_eq!(c.pose().rect.size.y, 300.0);
    }

    #[test]
    fn grabbed_where_she_was_drawn_seated_she_stands_under_the_cursor() {
        let mut c = capri();
        c.land(perch_at(900.0, 700.0));
        c.grab_at(Vec2::new(950.0, 720.0), Vec2::new(880.0, 600.0), 0.0);
        assert!(c.is_held());
        assert_eq!(c.position(), Vec2::new(880.0, 600.0));
        c.drag_to(Vec2::new(960.0, 720.0), 0.1);
        assert_eq!(c.position(), Vec2::new(890.0, 600.0), "elle suit le curseur d'où on l'a prise");
        // jamais hors de l'écran, et elle suit le curseur tout de suite (comme avant sa planche
        // en l'air)
        c.grab_at(Vec2::new(10.0, 10.0), Vec2::new(-500.0, -500.0), 0.2);
        assert_eq!(c.position(), Vec2::ZERO);
        c.drag_to(Vec2::new(11.0, 12.0), 0.3);
        assert_eq!(c.position(), Vec2::new(1.0, 2.0));
    }

    #[test]
    fn held_toward_her_grip_she_glides_with_the_cursor_and_never_waits_at_an_edge() {
        // debout au bas de l'écran, prise aux pieds ; sa mèche est à (124, 58) de son coin
        let screen = Rect::new(Vec2::ZERO, Vec2::new(1920.0, 2000.0));
        let size = Vec2::new(200.0, 664.0);
        let mut c = Capri::new(size, screen, Vec2::new(800.0, 2000.0 - 664.0));
        let start = c.position();
        let cursor = start + Vec2::new(100.0, 630.0);
        let grip = Vec2::new(124.0, 58.0);
        c.grab(cursor, 0.0);
        c.hold_toward(grip);
        assert_eq!(c.position(), start, "à la prise, son corps ne bouge pas");
        // curseur immobile : rien ne bouge
        c.drag_to(cursor, 0.05);
        assert_eq!(c.position(), start);
        // le curseur monte : elle monte aussitôt, d'au moins la moitié du chemin, et sa mèche
        // s'approche du curseur
        let mut cursor = cursor;
        let mut gap = (cursor - (c.position() + grip)).length();
        for step in 1..=400 {
            let before = c.position();
            cursor += Vec2::new(0.0, -3.0);
            c.drag_to(cursor, 0.05 + f64::from(step) * 0.01);
            let moved = before.y - c.position().y;
            assert!(moved >= 1.5 - 1e-3, "pas {step} : elle n'a monté que de {moved}");
            let now = (cursor - (c.position() + grip)).length();
            assert!(now <= gap + 1e-3, "pas {step} : sa mèche s'éloigne ({gap} → {now})");
            gap = now;
        }
        assert!(gap < 1e-3, "sa mèche sous le curseur : {gap}");
        // poussée contre le haut de l'écran, puis le curseur redescend : elle suit aussitôt
        for step in 0..100 {
            cursor += Vec2::new(0.0, -10.0);
            c.drag_to(cursor, 5.0 + f64::from(step) * 0.01);
        }
        assert_eq!(c.position().y, 0.0);
        let top = c.position();
        c.drag_to(cursor + Vec2::new(0.0, 4.0), 6.5);
        assert!(c.position().y > top.y, "elle redescend dès le premier pas");
        // une nouvelle prise oublie l'écart voulu : son corps ne bouge plus vers la mèche
        let here = c.position();
        let at = here + Vec2::new(50.0, 500.0);
        c.grab(at, 7.0);
        c.drag_to(at + Vec2::new(0.0, 40.0), 7.1);
        assert_eq!(c.position(), here + Vec2::new(0.0, 40.0));
    }

    #[test]
    fn a_new_size_stops_her_walk_where_she_is() {
        let mut c = capri();
        c.step(0.0, 0);
        let feet = c.feet();
        assert!(c.walk_to(feet.x - 300.0, 100.0));
        c.step(0.5, 1);
        let walked = c.feet();
        c.set_size(Vec2::new(240.0, 450.0));
        assert_eq!(c.stance(), Stance::Floating);
        assert_eq!(c.feet(), walked, "ses pieds là où ils étaient");
    }

    #[test]
    fn grabbing_her_takes_her_off_her_edge() {
        let mut c = capri();
        c.land(perch_at(900.0, 700.0));
        c.grab(Vec2::new(880.0, 600.0), 0.0);
        assert!(c.is_held());
        assert_eq!(c.perched(), None);
        assert_eq!(c.pose().rect.size, Vec2::new(160.0, 300.0), "aucun geste pendant qu'on la tient");
    }

    #[test]
    fn a_new_size_keeps_her_feet_where_they_were() {
        let mut c = capri();
        c.set_feet(Vec2::new(0.6, 1.0));
        c.land(perch_at(900.0, 700.0));
        c.set_size(Vec2::new(320.0, 600.0));
        assert_eq!(c.feet(), Vec2::new(900.0, 700.0));
    }

    #[test]
    fn a_new_size_keeps_her_whole_on_screen() {
        // en haut de l'écran, elle grandit : ses pieds descendent juste assez pour que sa tête reste
        // dedans ; elle ne déborde ni en haut ni sur le côté
        let screen = Rect::new(Vec2::ZERO, Vec2::new(1920.0, 1080.0));
        let mut c = Capri::new(Vec2::new(160.0, 300.0), screen, Vec2::new(1700.0, 0.0));
        c.set_size(Vec2::new(320.0, 600.0));
        assert_eq!(c.position(), Vec2::new(1600.0, 0.0));
        assert_eq!(c.feet(), Vec2::new(1760.0, 600.0));
        // elle rapetisse : ses pieds restent où ils sont
        c.set_size(Vec2::new(64.0, 120.0));
        assert_eq!(c.feet(), Vec2::new(1760.0, 600.0));
        assert_eq!(c.size(), Vec2::new(64.0, 120.0));
    }

    #[test]
    fn her_tour_stands_still_then_resumes_where_it_stopped_without_a_jump() {
        let mut c = capri();
        let at = |c: &mut Capri, frame: u64| {
            c.step(0.0, frame);
            (c.tour(), c.pose().rect)
        };
        // sans arrêt, son tour suit l'image d'animation
        assert_eq!(at(&mut c, 10).0, 10);
        // arrêtée à l'image 10 jusqu'à l'image 40 : ni flottement, ni tour qui avance
        let (tour, still) = at(&mut c, 10);
        c.still(Some(40));
        for frame in 10..40 {
            assert_eq!(at(&mut c, frame), (tour, still), "image {frame}");
        }
        // puis il reprend là où il s'était arrêté : à l'image 40, le dessin de l'image 10
        assert_eq!(at(&mut c, 40), (10, still));
        assert_eq!(at(&mut c, 41).0, 11);
        // le flottement suit le tour, pas l'image : 6 images plus tard, le dessin suivant
        assert_ne!(at(&mut c, 46).1, still);

        // arrêtée sans fin, puis une fin fixée plus tard : la même hauteur jusque-là
        let (tour, still) = at(&mut c, 100);
        c.still(None);
        assert_eq!(at(&mut c, 500), (tour, still));
        c.still(Some(530));
        assert_eq!(at(&mut c, 529), (tour, still));
        assert_eq!(at(&mut c, 531).0, tour + 1);

        // l'étirement qui attendait la fin d'un départ de son bord est oublié ; pas celui en cours
        c.set_leave_frames(24);
        c.land(perch_at(900.0, 700.0));
        c.take_off();
        c.still(Some(560));
        for frame in 532..570 {
            assert_eq!(at(&mut c, frame).1.size, Vec2::new(160.0, 300.0), "image {frame}");
        }
        c.step(0.0, 600);
        c.land(perch_at(900.0, 700.0));
        c.take_off();
        c.step(0.0, 624);
        c.still(None);
        assert!(c.pose().rect.size.y > 300.0, "l'étirement déjà commencé continue");

        // on l'attrape alors qu'elle est arrêtée : son tour reprend tout de suite
        let tour = c.tour();
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        c.release(0.01);
        assert_eq!(at(&mut c, 700).0, tour + 76);
    }

    #[test]
    fn set_somewhere_else_she_is_there_at_once_without_a_gesture() {
        let mut c = capri();
        c.set_leave_frames(24);
        c.step(0.0, 10);
        // en plein lancer, puis posée ailleurs d'un coup : ni écrasement, ni rebond
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        c.drag_to(Vec2::new(1050.0, 500.0), 0.05);
        c.release(0.05);
        assert!(matches!(c.stance(), Stance::Thrown { .. }));
        c.set_on(perch_at(500.0, 700.0));
        assert_eq!((c.perched(), c.seat()), (Some(SPOT), Some(Vec2::new(500.0, 700.0))));
        assert_eq!(c.pose().rect.size, Vec2::new(160.0, 300.0), "pas d'écrasement à l'arrivée");
        // repartie de son bord, puis debout ailleurs : l'étirement qui attendait est oublié
        c.take_off();
        c.set_at(Vec2::new(300.0, 900.0));
        assert_eq!((c.stance(), c.feet()), (Stance::Floating, Vec2::new(300.0, 900.0)));
        for frame in 10..60 {
            c.step(0.0, frame);
            assert_eq!(c.pose().rect.size, Vec2::new(160.0, 300.0), "image {frame}");
        }
        // jamais hors de l'écran
        c.set_at(Vec2::new(5000.0, 5000.0));
        assert_eq!(c.position(), Vec2::new(1920.0 - 160.0, 1080.0 - 300.0));
    }

    #[test]
    fn she_walks_to_where_she_goes_at_her_speed_then_floats() {
        let mut c = capri();
        c.set_feet(Vec2::new(0.5, 1.0));
        c.step(0.0, 0);
        let feet = c.feet();
        assert!(c.walk_to(feet.x - 100.0, 60.0));
        assert!(c.is_walking() && !c.is_held());
        // une seconde à 60 pas : 60 px, à la hauteur où elle était
        for frame in 1..=60 {
            c.step(1.0 / 60.0, frame);
        }
        assert!((c.feet().x - (feet.x - 60.0)).abs() < 0.01, "{:?}", c.feet());
        assert_eq!(c.feet().y, feet.y);
        assert!(c.is_walking());
        // elle ne dépasse pas là où elle va
        c.step(1.0, 61);
        assert_eq!(c.feet().x, feet.x - 100.0);
        assert_eq!(c.stance(), Stance::Floating);
        // déjà en marche, ou pas en flottant : refusé
        assert!(c.walk_to(feet.x, 60.0));
        assert!(!c.walk_to(feet.x - 10.0, 60.0), "déjà en marche");
        c.halt();
        assert_eq!(c.stance(), Stance::Floating, "elle s'arrête là où elle est");
        assert!(!c.walk_to(feet.x, 0.0) && !c.walk_to(f32::NAN, 60.0));
        c.grab(Vec2::new(850.0, 500.0), 0.0);
        assert!(!c.walk_to(feet.x, 60.0), "tenue");
        // attrapée en marche : elle ne marche plus
        c.release(0.01);
        assert!(c.walk_to(feet.x - 50.0, 60.0));
        c.grab(Vec2::new(850.0, 500.0), 1.0);
        assert!(c.is_held() && !c.is_walking());
    }

    #[test]
    fn walking_she_keeps_the_height_of_her_float_and_stops_at_the_edge_of_the_screen() {
        let mut c = capri();
        c.step(0.0, 30);
        c.still(None);
        let floating = c.pose().rect;
        assert!(c.walk_to(-500.0, 600.0));
        c.step(0.05, 31);
        let walking = c.pose().rect;
        assert_eq!(walking.min.y, floating.min.y, "son flottement arrêté, à la même hauteur");
        assert_eq!(walking.size, floating.size, "ni écrasée ni étirée");
        // le bord de l'écran l'arrête : elle flotte de nouveau, là
        for frame in 32..200 {
            c.step(0.05, frame);
        }
        assert_eq!(c.position().x, 0.0);
        assert_eq!(c.stance(), Stance::Floating);
    }

    // --- son élan (le lot 12) ---

    /// Lancée de `from` à la vitesse `vel` (pixels par seconde), à l'instant 0.
    fn thrown(c: &mut Capri, from: Vec2, vel: Vec2) {
        c.grab(from, 0.0);
        c.drag_to(from + vel * 0.05, 0.05);
        c.release(0.05);
        assert!(matches!(c.stance(), Stance::Thrown { .. }), "{:?}", c.stance());
    }

    /// Penchée comme elle l'est, de combien, au plus, une bande de ses silhouettes (les quatre coins de
    /// son rectangle, tournés) va plus loin hors de l'écran que la même bande droite ; et de même le haut
    /// et le bas de chacune. Zéro : jamais plus loin. Calculé à part de `tilt_fits`.
    fn further_out(c: &Capri) -> f32 {
        let Some(tilt) = c.tilt() else { return 0.0 };
        let rect = c.drawn_rect();
        let (min, max) = (c.bounds.min, c.bounds.max());
        let mut most = 0.0f32;
        for shape in c.build.shapes.iter().flatten() {
            let (mut top, mut bottom) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for index in 0..BANDS {
                let Some(band) = shape.band(rect, index) else { continue };
                let corners = [
                    band.min,
                    Vec2::new(band.max().x, band.min.y),
                    Vec2::new(band.min.x, band.max().y),
                    band.max(),
                ]
                .map(|p| tilt.turned(p));
                let (xs, ys) = (corners.map(|p| p.x), corners.map(|p| p.y));
                let (left, right) =
                    (xs.into_iter().fold(f32::MAX, f32::min), xs.into_iter().fold(f32::MIN, f32::max));
                most = most.max(min.x.min(band.min.x) - left).max(right - max.x.max(band.max().x));
                top = (top.0.min(band.min.y), top.1.min(ys.into_iter().fold(f32::MAX, f32::min)));
                bottom = (bottom.0.max(band.max().y), bottom.1.max(ys.into_iter().fold(f32::MIN, f32::max)));
            }
            most = most.max(min.y.min(top.0) - top.1).max(bottom.1 - max.y.max(bottom.0));
        }
        most
    }

    /// Une silhouette d'essai : ses bandes de `x0` à `x1` (en largeurs de son image), de la deuxième à
    /// l'avant-dernière, et `wide` de plus de chaque côté pour la bande n° `arms` (ses bras écartés).
    fn shape(x0: f32, x1: f32, arms: Option<(usize, f32)>) -> Shape {
        let mut bands = [Some((x0, x1)); BANDS];
        (bands[0], bands[BANDS - 1]) = (None, None);
        if let Some((band, wide)) = arms {
            bands[band] = Some((x0 - wide, x1 + wide));
        }
        Shape { bands, top: 1.0 / BANDS as f32, bottom: 1.0 - 1.0 / BANDS as f32 }
    }

    /// Lancée contre chacun des quatre bords et dans chacun des coins, de près, de loin, ou lâchée
    /// son image en partie hors de l'écran, vers le bord, le long de lui ou en s'en éloignant, à 120,
    /// 60 et 24 pas par seconde, avec trois silhouettes (étroite ; ses bras écartés hors de son image ;
    /// de toute sa hauteur, contre le haut et le bas de son image). En vol : son inclinaison montrée
    /// est son élan, que rien ne coupe ; elle ne change jamais d'un pas au suivant de plus que
    /// `Tilting::heel_step_most(dt)` ; aucune bande ne va plus loin hors de l'écran que droite ; et sa
    /// course est exactement celle qu'elle a droite (ses trois constantes à zéro).
    #[test]
    fn in_flight_against_every_edge_and_corner_her_lean_is_her_elan_never_cut() {
        let standard = Tilting::standard();
        let tall = Shape { bands: [Some((0.2, 0.8)); BANDS], top: 0.0, bottom: 1.0 };
        let shapes = [shape(0.25, 0.75, None), shape(0.1, 0.9, Some((5, 0.4))), tall];
        let (w, h, size) = (1920.0f32, 1080.0f32, Vec2::new(160.0, 300.0));
        // un bord ou un coin : la direction vers lui
        let anchors = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        let (mut flights, mut tilted, mut cut_back) = (0, 0, 0);
        for dt in [1.0f32 / 120.0, 1.0 / 60.0, 1.0 / 24.0] {
            let step_most = standard.heel_step_most(dt);
            for shape in shapes {
                let build = Build { hip: Vec2::new(0.5, 0.6), shapes: [Some(shape), None, None, None] };
                for (ax, ay) in anchors {
                    // à 300 px du bord, contre lui, ou 40 px dehors (lâchée là)
                    for out in [-300.0f32, 0.0, 40.0] {
                        let at = |a: i32, room: f32, side: f32| match a {
                            -1 => -out,
                            1 => room - side + out,
                            _ => (room - side) / 2.0,
                        };
                        let from = Vec2::new(at(ax, w, size.x), at(ay, h, size.y));
                        let toward = Vec2::new(ax as f32, ay as f32);
                        let along = Vec2::new(-toward.y, toward.x) + toward * 0.2;
                        for (way, speed) in
                            [(toward, 2500.0f32), (along, 1800.0), (toward * -1.0, 2500.0), (toward, 500.0)]
                        {
                            let vel = way * (speed / way.length().max(1e-3));
                            let mut c = capri();
                            c.set_build(build);
                            let mut upright = capri();
                            upright.set_build(build);
                            upright.set_tilting(Tilting::NONE);
                            for c in [&mut c, &mut upright] {
                                c.pos = from;
                                c.stance = Stance::Thrown { vel };
                            }
                            flights += 1;
                            let mut last: Option<f32> = Some(0.0);
                            for n in 0..(4.0 / dt) as u64 {
                                c.step(dt, n);
                                upright.step(dt, n);
                                assert_eq!(c.position(), upright.position(), "pas {n} : la même course");
                                assert_eq!(c.stance(), upright.stance(), "pas {n}");
                                let Stance::Thrown { vel } = c.stance() else { break };
                                let what =
                                    format!("dt {dt}, bord {ax} {ay}, à {out} px, vitesse {vel:?}, pas {n}");
                                let angle = c.tilt().map_or(0.0, |tilt| tilt.angle);
                                // son inclinaison montrée est son élan
                                let slack = if c.heel().abs() < TILT_SETTLED { TILT_SETTLED } else { 1e-6 };
                                assert!(
                                    (angle - c.heel()).abs() <= slack,
                                    "{what} : montrée {}°, son élan {}°",
                                    angle.to_degrees(),
                                    c.heel().to_degrees()
                                );
                                if let Some(last) = last {
                                    assert!(
                                        (angle - last).abs() <= step_most + 1e-6,
                                        "{what} : de {}° à {}° (au plus {}°)",
                                        last.to_degrees(),
                                        angle.to_degrees(),
                                        step_most.to_degrees()
                                    );
                                }
                                last = Some(angle);
                                assert!(
                                    further_out(&c) <= 1e-2,
                                    "{what} : {} px plus loin dehors",
                                    further_out(&c)
                                );
                                tilted += usize::from(angle != 0.0);
                                cut_back += usize::from(angle.abs() + 1e-3 < c.flight_tilt(vel).abs());
                            }
                        }
                    }
                }
            }
        }
        assert!(flights > 800 && tilted > 10_000 && cut_back > 1_000, "{flights} {tilted} {cut_back}");
    }

    /// Deux sauts relevés après le lot (le 1er décembre 2026), refaits à la main sur `145bc7a` : lancée
    /// vers le haut et la gauche, elle arrive au bord haut penchée de 0,6° et se montre droite d'une
    /// image à la suivante, son élan ne passant que de 0,6° à 0,42° ; lâchée son image dépassant de
    /// 61 px du bord droit et lancée vers la gauche, de même contre le bord gauche (0,58° puis 0°).
    /// Ses silhouettes : son dessin debout, et une planche de vie de toute sa case (comme les essais
    /// de `look`). En vol, son inclinaison montrée ne change jamais plus que son élan.
    #[test]
    fn near_the_top_edge_or_let_go_beyond_the_right_one_her_lean_is_never_cut() {
        let stand = Shape { bands: [Some((0.37, 0.71)); BANDS], top: 0.05, bottom: 0.96 };
        let full = Shape { bands: [Some((-0.63, 1.44)); BANDS], top: 0.0, bottom: 1.0 };
        let build = Build { hip: Vec2::new(0.59, 0.625), shapes: [Some(stand), Some(full), None, None] };
        for (from, vel) in [
            (Vec2::new(1419.137, 547.60443), Vec2::new(-3433.2236, -1387.2107)),
            (Vec2::new(1820.8523, 274.1997), Vec2::new(-4175.102, 439.439)),
        ] {
            let mut c = capri();
            c.set_build(build);
            c.pos = from;
            c.stance = Stance::Thrown { vel };
            let (mut shown, mut heel) = (0.0f32, 0.0f32);
            for n in 0..96u64 {
                c.step(1.0 / 24.0, n);
                if !matches!(c.stance(), Stance::Thrown { .. }) {
                    break;
                }
                let now = c.tilt().map_or(0.0, |tilt| tilt.angle);
                assert!(
                    (now - shown).abs() <= (c.heel() - heel).abs() + 1e-6,
                    "{from:?}, pas {n} : montrée de {}° à {}°, son élan de {}° à {}°",
                    shown.to_degrees(),
                    now.to_degrees(),
                    heel.to_degrees(),
                    c.heel().to_degrees()
                );
                assert!(further_out(&c) <= 1e-2, "{from:?}, pas {n}");
                (shown, heel) = (now, c.heel());
            }
        }
    }

    #[test]
    fn in_flight_she_leans_toward_where_she_goes_bounded_without_a_jump_then_stands_up_straight() {
        let standard = Tilting::standard();
        for (vel, sign) in [(Vec2::new(2400.0, -300.0), 1.0f32), (Vec2::new(-2400.0, 200.0), -1.0)] {
            let mut c = capri();
            // sa silhouette, plus étroite que son image (comme ses dessins debout)
            c.set_build(Build {
                hip: Vec2::new(0.5, 0.6),
                shapes: [Some(shape(0.25, 0.75, None)), None, None, None],
            });
            assert_eq!(c.tilt(), None, "droite avant qu'on la lance");
            thrown(&mut c, Vec2::new(950.0, 500.0), vel);
            // au lâcher, elle est encore droite : son élan la penche en douceur
            assert_eq!(c.tilt(), None, "pas de saut au lâcher");
            let (mut last, mut most, mut bounced, mut stopped) = (0.0f32, 0.0f32, false, None);
            let mut heel = 0.0f32;
            for step in 0..1200u64 {
                c.step(1.0 / 120.0, step / 5);
                let angle = c.tilt().map_or(0.0, |tilt| tilt.angle);
                // jamais plus de son angle le plus grand ; son élan rejoint ce qu'il vise en douceur, et
                // près d'un bord, ce qu'elle penche ne change pas plus vite que lui
                assert!(angle.abs() <= standard.most + 1e-6, "pas {step} : {}°", angle.to_degrees());
                let eased = standard.heel_step_most(1.0 / 120.0);
                assert!((c.heel() - heel).abs() <= eased + 1e-6, "pas {step} : son élan saute");
                assert!((angle - last).abs() <= eased + 1e-6, "pas {step} : un saut ({last} → {angle})");
                // penchée, aucune partie d'elle plus loin hors de l'écran que droite
                assert!(further_out(&c) <= 1e-2, "pas {step} : {}", further_out(&c));
                if !bounced {
                    // dans le sens de sa course, d'abord
                    assert!(angle * sign >= 0.0, "pas {step} : {}°", angle.to_degrees());
                }
                bounced |= c.squash.is_some();
                most = most.max(angle.abs());
                last = angle;
                if c.stance() == Stance::Floating && stopped.is_none() {
                    stopped = Some(step);
                    // elle s'arrête presque droite (son élan était déjà retombé avec sa vitesse)
                    assert!(angle.abs() < 1.0f32.to_radians(), "à l'arrêt : {}°", angle.to_degrees());
                }
                // arrêtée, son élan retombe en douceur, jamais d'un coup (sauf ses derniers
                // millièmes de degré)
                if stopped.is_some() && heel.abs() > TILT_SETTLED {
                    let least = heel.abs() * (-1.0f32 / 120.0 / TILT_EASE).exp() - 1e-6;
                    let snapped = c.heel() == 0.0 && least < TILT_SETTLED;
                    assert!(c.heel().abs() >= least || snapped, "pas {step} : {heel} → {}", c.heel());
                }
                heel = c.heel();
                // la boucle reste pressée tant que son élan n'est pas retombé, et seulement par lui
                assert_eq!(
                    c.follows_screen(),
                    c.heel() != 0.0 || c.stance() != Stance::Floating,
                    "pas {step}"
                );
            }
            assert!(bounced, "elle a tapé un bord");
            assert!(most > 8.0f32.to_radians(), "elle penche franchement : {}°", most.to_degrees());
            assert!(stopped.is_some(), "son vol s'arrête");
            // arrêtée, droite : ni élan, ni redessin de plus
            assert_eq!((c.tilt(), c.heel(), c.follows_screen()), (None, 0.0, false));
        }
    }

    #[test]
    fn her_lean_never_changes_her_course_and_against_an_edge_she_goes_no_further_out_than_upright() {
        // lancée vers un bord, vite, avec ses bras écartés hors de son image (sa planche en l'air) : sa
        // course est exactement celle d'avant le lot, et, penchée, aucune de ses bandes ne va plus loin
        // hors de l'écran que droite (ses bras, déjà dehors droits, pas plus loin ; son corps, dans
        // l'écran droit, pas dehors)
        for vel in [Vec2::new(-6000.0, 300.0), Vec2::new(6000.0, -300.0)] {
            let arms = Build {
                hip: Vec2::new(0.5, 0.6),
                shapes: [Some(shape(0.25, 0.75, Some((5, 0.4)))), None, None, None],
            };
            let mut leaning = capri();
            let mut upright = capri();
            upright.set_tilting(Tilting::NONE);
            for c in [&mut leaning, &mut upright] {
                c.set_build(arms);
                thrown(c, Vec2::new(950.0, 500.0), vel);
            }
            let (mut cut, mut out, mut bounces) = (0, 0, 0);
            for step in 0..600u64 {
                leaning.step(1.0 / 120.0, step / 5);
                upright.step(1.0 / 120.0, step / 5);
                assert_eq!(leaning.position(), upright.position(), "pas {step} : la même course");
                assert_eq!(leaning.stance(), upright.stance(), "pas {step}");
                assert_eq!(leaning.pose(), upright.pose(), "pas {step}");
                assert!(further_out(&leaning) <= 1e-2, "pas {step} : {}", further_out(&leaning));
                let seen = arms.bounds(leaning.drawn_rect(), None).expect("sa silhouette");
                let outside = seen.min.x < 0.0 || seen.max().x > 1920.0;
                out += usize::from(outside);
                let wanted = leaning.wanted_tilt();
                let angle = leaning.tilt().map_or(0.0, |tilt| tilt.angle);
                assert!(angle * wanted >= 0.0 && angle.abs() <= wanted.abs() + 1e-6, "pas {step}");
                // ses bras dehors, droite plutôt que penchée comme sa vitesse le demande
                if let Stance::Thrown { vel } = leaning.stance() {
                    let demand = leaning.flight_tilt(vel);
                    cut += usize::from(outside && angle.abs() + 1.0f32.to_radians() < demand.abs());
                }
                bounces += usize::from(leaning.squash.is_some());
            }
            assert!(bounces > 0 && out > 0, "ses bras sont passés hors de l'écran : {out}");
            assert!(cut > 0, "réduite près du bord : {cut}");
        }
    }

    #[test]
    fn near_an_edge_her_lean_is_cut_down_band_by_band() {
        // debout contre le bord gauche, à son plus fort balancement (et un élan) : sa silhouette
        // touche presque le bord (un pixel de marge dans son image), puis toute son image ; puis ses
        // bras écartés, une bande hors de l'écran, penchée vers le bord : ses bras ne vont pas plus
        // loin dehors, ni son corps, qui a pourtant de la place, au-delà du bord
        for (shape, heel) in [
            (shape(1.0 / 160.0, 1.0 - 1.0 / 160.0, None), 0.0),
            (shape(1.0 / 160.0, 1.0 - 1.0 / 160.0, None), 0.1),
            (shape(0.0, 1.0, None), 0.0),
            (shape(0.1, 0.9, Some((6, 0.5))), -0.1),
        ] {
            let mut c = capri();
            let build = Build { hip: Vec2::new(0.5, 0.6), shapes: [Some(shape), None, None, None] };
            c.set_build(build);
            c.set_at(Vec2::new(80.0, 900.0));
            assert_eq!(c.position().x, 0.0);
            c.set_swaying(true);
            c.step(1.0, 0);
            c.heel = heel;
            let mut cut = 0;
            for frame in 0..60 {
                c.step(0.0, frame);
                let wanted = c.wanted_tilt();
                let angle = c.tilt().map_or(0.0, |tilt| tilt.angle);
                // jamais plus que voulu, du même côté ; aucune bande plus loin hors de l'écran que
                // droite ; et le plus qui tienne
                assert!(angle * wanted >= 0.0 && angle.abs() <= wanted.abs(), "image {frame}");
                assert!(further_out(&c) <= 1e-3, "image {frame} : {}", further_out(&c));
                if angle.abs() < wanted.abs() {
                    cut += 1;
                    let more = angle * 1.01 + wanted.signum() * TILT_SETTLED;
                    assert!(!c.tilt_fits(&c.build, more, c.drawn_rect()), "image {frame}");
                }
            }
            assert!(cut > 10, "réduite près du bord : {cut}");
            if shape.bands[1] == Some((0.0, 1.0)) {
                // sans marge, tout pencher la ferait sortir : droite
                for frame in 0..60 {
                    c.step(0.0, frame);
                    assert_eq!(c.tilt(), None, "image {frame}");
                }
            }
        }
    }

    #[test]
    fn floating_she_sways_in_whole_drawings_in_step_with_her_float_and_only_then() {
        let mut c = capri();
        c.set_swaying(true);
        c.step(1.0, 0);
        assert_eq!(c.heel(), 0.0, "son balancement ne passe jamais dans son élan");
        let float = |c: &Capri| c.pose().rect.min.y;
        let mut angles = Vec::new();
        for frame in 0..120u64 {
            // cinq pas par image (un écran à 120 Hz) : rien ne change entre deux images
            let mut seen = None;
            for _ in 0..5 {
                c.step(1.0 / 120.0, frame);
                let now = (c.tilt(), c.pose());
                assert!(seen.is_none_or(|was| was == now), "image {frame} : changée entre deux images");
                seen = Some(now);
                assert!(!c.follows_screen(), "image {frame} : au repos");
            }
            angles.push((c.tilt().map_or(0.0, |tilt| tilt.angle), float(&c)));
        }
        for frame in 1..120usize {
            let (changed, moved) =
                (angles[frame].0 != angles[frame - 1].0, angles[frame].1 != angles[frame - 1].1);
            // ses inclinaisons tenues six images, en même temps que son flottement
            if changed {
                assert_eq!(frame % 6, 0, "image {frame}");
            }
            if frame % 6 != 0 {
                assert!(!changed && !moved, "image {frame}");
            }
            let key = SWAY[frame % 60 / 6].0;
            assert!((angles[frame].0 - key * SWAY_DEGREES.to_radians()).abs() < 1e-6, "image {frame}");
        }
        // tenue comme son flottement, et jamais plus que son balancement
        assert_eq!(SWAY.map(|(_, hold)| hold), FLOAT.map(|(_, hold)| hold));
        assert!(
            SWAY.iter().all(|&(key, _)| key.abs() <= 1.0) && SWAY.iter().any(|&(key, _)| key.abs() == 1.0)
        );
        // son tour arrêté : son balancement aussi
        c.still(None);
        let held = c.tilt();
        for frame in 120..200 {
            c.step(1.0 / 24.0, frame);
            assert_eq!(c.tilt(), held);
        }
    }

    #[test]
    fn her_sway_starts_and_stops_at_once_never_in_her_elan_and_never_presses_the_loop() {
        let sway = SWAY_DEGREES.to_radians();
        for frame in [6u64, 24, 42] {
            let mut c = capri();
            c.step(0.0, frame);
            assert_eq!(c.tilt(), None, "sans balancement, droite");
            // elle s'y met : tout de suite son inclinaison du moment, rien dans son élan, rien de pressé
            c.set_swaying(true);
            let key = SWAY[(frame % 60 / 6) as usize].0 * sway;
            assert_eq!(c.tilt().map_or(0.0, |tilt| tilt.angle), key, "image {frame}");
            assert_eq!((c.heel(), c.follows_screen()), (0.0, false), "image {frame}");
            for step in 0..12 {
                c.step(1.0 / 120.0, frame);
                assert_eq!((c.heel(), c.follows_screen()), (0.0, false), "image {frame}, pas {step}");
            }
            // elle cesse : droite tout de suite, de même
            c.set_swaying(false);
            assert_eq!((c.tilt(), c.heel(), c.follows_screen()), (None, 0.0, false), "image {frame}");
            c.step(1.0 / 120.0, frame);
            assert_eq!((c.tilt(), c.heel(), c.follows_screen()), (None, 0.0, false), "image {frame}");
        }
        // en marche, jamais penchée, même juste après un vol : elle part droite
        let mut c = capri();
        thrown(&mut c, Vec2::new(950.0, 500.0), Vec2::new(500.0, 0.0));
        while c.stance() != Stance::Floating {
            c.step(1.0 / 120.0, 1);
        }
        c.set_swaying(true);
        assert!(c.heel() != 0.0 && c.tilt().is_some(), "encore un peu de son élan");
        assert!(c.walk_to(100.0, 1.0));
        c.set_swaying(false);
        assert_eq!((c.tilt(), c.heel()), (None, 0.0));
        for frame in 2..40 {
            c.step(1.0 / 24.0, frame);
            assert_eq!(c.tilt(), None, "image {frame}");
        }
    }

    #[test]
    fn held_seated_lurking_or_falling_she_never_leans_and_a_grab_straightens_her_where_she_is_held() {
        use crate::perch::Side;
        let mut c = capri();
        c.set_swaying(true);
        c.step(1.0, 6);
        assert!(c.tilt().is_some());
        // tenue : droite, son balancement arrêté
        c.grab(Vec2::new(880.0, 500.0), 0.0);
        assert_eq!((c.tilt(), c.is_swaying(), c.heel()), (None, false, 0.0));
        // prise en plein vol, penchée de tout son élan : droite tout de suite, et lâchée aussitôt,
        // droite encore (son élan d'avant est oublié, rien ne revient d'un coup)
        let mut flying = capri();
        thrown(&mut flying, Vec2::new(950.0, 500.0), Vec2::new(2400.0, 0.0));
        flying.step(0.2, 1);
        assert!(flying.heel().abs() > 5.0f32.to_radians());
        flying.grab(Vec2::new(950.0, 500.0), 1.0);
        assert_eq!((flying.tilt(), flying.heel()), (None, 0.0));
        flying.release(1.0);
        assert_eq!((flying.tilt(), flying.heel()), (None, 0.0), "lâchée sans vitesse");
        c.set_swaying(true);
        assert_eq!(c.tilt(), None, "tenue, jamais");
        // en vol, penchée, puis posée sur un bord, guettant, ou tombant du ciel : droite
        for put in 0..3 {
            let mut c = capri();
            thrown(&mut c, Vec2::new(950.0, 500.0), Vec2::new(2400.0, 0.0));
            c.step(0.1, 1);
            assert!(c.tilt().is_some());
            match put {
                0 => c.land(perch_at(900.0, 700.0)),
                1 => c.lurk_on(lurk(Side::Left), FIT),
                _ => {
                    c.stance = Stance::Floating;
                    assert!(c.fall(Vec2::new(900.0, -40.0), 700.0));
                }
            }
            c.set_swaying(true);
            c.step(1.0 / 24.0, 2);
            assert_eq!((c.tilt(), c.heel()), (None, 0.0), "{put}");
        }
        // prise penchée : redressée exactement là où l'origine la met, même en partie hors de l'écran
        let mut c = capri();
        c.set_at(Vec2::new(300.0, 900.0));
        c.set_swaying(true);
        c.step(1.0, 6);
        assert!(c.tilt().is_some());
        c.grab_at(Vec2::new(40.0, 700.0), Vec2::new(-3.0, 590.0), 0.0);
        assert_eq!(c.position(), Vec2::new(-3.0, 590.0), "pas de saut à la prise");
        // droite, la même prise la ramène dans l'écran, comme avant
        let mut c = capri();
        c.set_at(Vec2::new(80.0, 900.0));
        c.grab_at(Vec2::new(40.0, 700.0), Vec2::new(-3.0, 590.0), 0.0);
        assert_eq!(c.position(), Vec2::new(0.0, 590.0));
    }

    #[test]
    fn with_its_three_constants_at_zero_she_never_leans() {
        let mut c = capri();
        c.set_tilting(Tilting::NONE);
        assert_eq!(Tilting::NONE.heel_step_most(1.0), 0.0);
        c.set_swaying(true);
        thrown(&mut c, Vec2::new(950.0, 500.0), Vec2::new(5000.0, -800.0));
        for step in 0..1200u64 {
            c.step(1.0 / 120.0, step / 5);
            assert_eq!((c.tilt(), c.heel()), (None, 0.0));
        }
        c.set_swaying(true);
        for frame in 240..400 {
            c.step(1.0 / 24.0, frame);
            assert_eq!(c.tilt(), None);
            assert!(!c.follows_screen());
        }
    }

    #[test]
    fn stays_on_screen_when_bounds_shrink() {
        let mut c = capri();
        c.set_bounds(Rect::new(Vec2::ZERO, Vec2::new(600.0, 400.0)));
        let p = c.position();
        assert!(p.x <= 440.0 && p.y <= 100.0);
    }
}
