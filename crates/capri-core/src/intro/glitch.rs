//! L'effet de glitch de « de tout près » : calculé à l'affichage, sur les vrais dessins de son
//! artiste, sans aucune image de plus. Ce module le **décrit** pour chaque dessin du film ;
//! `capri-app` le dessine (la toile du film en bandes, chacune décalée, avec ses doubles teintés).
//!
//! **Ce qu'il fait** ([`Glitch`]), à chaque dessin :
//! - des **déchirures** : des bandes horizontales de l'image ([`Band`], leurs lignes dans
//!   l'image), décalées de côté, au plus de [`SHIFT`] de sa largeur ; au plus [`MAX_TORN`] par
//!   dessin ;
//! - des **bandes manquantes**, par instants : une déchirure sur trois environ à pleine force
//!   ([`MISSING`]), où rien n'est dessiné ; jamais pendant que son visage est collé à la vitre
//!   ([`Envelope::face`]) : là, seulement de rares déchirures fines ([`FACE_ROWS`]) ;
//! - deux **doubles colorés** ([`Double`]), décalés à gauche et à droite, derrière elle, dans le
//!   violet ([`VIOLET`]) et le vert ([`GREEN`]) des doubles de ses propres dessins (mesurés sur sa
//!   planche `arrive` : le violet au bord gauche de sa silhouette, le vert au bord droit) ;
//! - un **tremblement** bref de toute l'image ([`SHAKE`]), sur certains dessins seulement.
//!
//! **Sa force** suit une enveloppe nommée ([`Envelope`], [`UP_CLOSE`]) : forte sur les premiers
//! dessins (elle surgit) et les derniers (elle repart), moins au milieu, légère mais visible quand
//! elle colle son visage à la vitre (surtout ses doubles colorés, qu'il reste lisible), avec **une
//! ou deux rafales** au milieu, tirées au sort ([`Envelope::bursts`]), jamais sur son visage.
//! **Une seule constante la règle** : [`STRENGTH`] (0 : aucun glitch, l'image exactement telle
//! qu'elle est dessinée).
//!
//! **Déterministe** : la même graine (celle de sa vie, donc une autre à chaque lancement) et le même
//! dessin donnent le même glitch ([`Glitch::of`]) ; il ne change donc que quand le dessin change
//! (tenu deux images, comme tous ses dessins). Rien n'est tiré à l'affichage.
//!
//! **Borné** : tout est en pixels entiers de l'image ; rien n'est décalé de plus que [`reach`]
//! (une déchirure, un tremblement et un double ensemble), et ses bandes couvrent toujours toute la
//! hauteur de l'image, sans trou ni chevauchement ; deux bandes voisines qui ne bougent ni ne
//! manquent n'en font qu'une (pas de bord droit dessiné pour rien).
//!
//! **Sa téléportation** ([`Glitch::teleport`], décidé le 29 novembre 2026) : quand elle change de
//! place, elle se défait dans un glitch là où elle est, et se refait de même là où elle va
//! (`crate::look`). Le même effet, avec les mêmes doubles violet et vert (ce sont ceux de ses propres
//! dessins), calculé sur **son dessin du moment** (une case de ses planches, ou son dessin d'avant),
//! jamais sur une image de plus. Il ne le déchire pas de place en place comme le film : toute la
//! hauteur de son dessin est découpée en bandes ([`TELEPORT_BANDS`] au plus), dont une part de plus
//! en plus grande manque, dessin après dessin, jusqu'à ce qu'il n'en reste rien ; ses doubles et son
//! tremblement suivent la force de chaque dessin. Son enveloppe : [`AWAY`] (lisible : d'abord à
//! peine déchirée, elle entière, puis en lambeaux, puis plus rien) ; à l'envers, elle se refait. Ses
//! décalages se mesurent sur la hauteur de son dessin (ses cases n'ont pas toutes la même largeur),
//! bornés par [`teleport_reach`]. **Sa force a sa propre constante**, [`TELEPORT_STRENGTH`] (à zéro,
//! elle disparaît et apparaît d'un coup), à part de celle du film, [`STRENGTH`], qui ne change rien à
//! la sienne. Déterministe de même : une graine (celle de sa vie, mêlée à l'image où ce bout de son
//! trajet a commencé) et le numéro du dessin, rien d'autre. Ses bandes, ses doubles et son tremblement
//! sont tirés par le même code que ceux du film ; le film, lui, est exactement celui d'avant (une
//! empreinte de ses glitchs, relevée avant, le vérifie).

use super::Film;
use crate::roam::Rng;

/// **La force de l'effet** : la seule constante qui la règle. 1 : l'effet tel qu'écrit ici ; 0 :
/// aucun, et chaque dessin est exactement l'image ; plus de 1 : plus fort, chaque dessin plafonnant
/// à la force de ses premiers et derniers dessins (les bornes ne changent pas).
pub const STRENGTH: f32 = 1.0;

/// Le violet de ses doubles, mesuré sur sa planche `arrive` (le bord gauche de sa silhouette, de la
/// case 4 à la case 11 : de 341 à 485 pixels par case, la couleur la plus fréquente).
pub const VIOLET: [u8; 3] = [122, 57, 252];
/// Le vert de ses doubles, mesuré de même au bord droit (cases 4 et 5 : 263 et 143 pixels). Un peu
/// plus sombre que le vert de son masque (1, 249, 110).
pub const GREEN: [u8; 3] = [1, 236, 109];

/// Le plus grand décalage d'une déchirure, en part de la largeur de l'image (à pleine force).
pub const SHIFT: f32 = 0.05;
/// Au plus tant de déchirures par dessin (à pleine force, de la moitié à toutes).
pub const MAX_TORN: usize = 6;
/// Au plus tant de bandes par dessin : ses déchirures, et ce qui reste entre elles.
pub const MAX_BANDS: usize = 2 * MAX_TORN + 1;
/// La hauteur d'une déchirure, en part de la hauteur de l'image : de la plus fine à la plus haute.
pub const ROWS: (f32, f32) = (0.01, 0.14);
/// La chance qu'une déchirure manque, à pleine force.
pub const MISSING: f32 = 0.35;
/// Son visage à la vitre : au plus une déchirure, d'au plus tant de la hauteur de l'image, et
/// jamais manquante.
pub const FACE_ROWS: f32 = 0.02;
/// Son visage à la vitre : la chance de cette déchirure, fois la force.
pub const FACE_TEAR: f32 = 2.0;
/// Le décalage de côté d'un double, en part de la largeur de l'image (à pleine force ; il suit la
/// racine de la force, pour que ses doubles se voient encore quand le reste se tait).
pub const DOUBLE: (f32, f32) = (0.004, 0.016);
/// Son décalage vers le haut ou le bas, au plus, en part de la hauteur de l'image.
pub const DOUBLE_RISE: f32 = 0.004;
/// L'opacité d'un double, à force 1/3 et au-delà (moins en dessous : la racine de trois fois la
/// force).
pub const DOUBLE_OPACITY: f32 = 0.85;
/// Le tremblement de toute l'image, au plus : en part de sa largeur, de sa hauteur.
pub const SHAKE: (f32, f32) = (0.012, 0.008);
/// La chance d'un tremblement sur un dessin, à pleine force.
pub const SHAKE_CHANCE: f32 = 0.6;

/// Une rafale dure tant de dessins.
pub const BURST_LENGTH: u32 = 2;
/// Sa force.
pub const BURST: f32 = 0.9;

/// La graine de ses rafales, et celle de chaque dessin : celle de sa vie, mêlée à ces nombres.
const BURST_SEED: u64 = 0x7261_6661_6c65;
const DRAWING_SEED: u64 = 0x676c_6974_6368;

/// **La force de sa téléportation** (voir le module) : la seule constante qui la règle, à part de
/// celle du film. 1 : l'effet tel qu'écrit ici ; 0 : aucun glitch, elle disparaît là où elle est et
/// apparaît là où elle va d'un coup (`crate::look`) ; plus de 1 : plus fort, chaque dessin plafonnant
/// à pleine force (les bornes ne changent pas). Sa part qui manque, dessin après dessin, ne dépend
/// pas d'elle : c'est la téléportation même.
pub const TELEPORT_STRENGTH: f32 = 1.0;
/// Chaque dessin de sa téléportation est tenu tant d'images, comme ses apparitions et ses départs
/// (`crate::sheets::HOLD`) : 12 par seconde.
pub const TELEPORT_HOLD: u32 = 2;
/// Toute la hauteur de son dessin est découpée en tant de bandes au plus (autant que le film : ses
/// calques sont bornés de même, trois par bande).
pub const TELEPORT_BANDS: usize = MAX_BANDS;
/// Leurs hauteurs : chacune tirée entre ces deux poids, puis toutes ramenées à la hauteur du dessin
/// (la plus fine fait au moins le tiers de la plus haute).
pub const TELEPORT_ROWS: (f32, f32) = (0.3, 1.0);
/// Le plus grand décalage d'une de ses bandes, en part de la hauteur de son dessin (à pleine force) :
/// 27 pixels de ses planches debout, 47 à l'écran à sa taille d'origine sur un écran Retina.
pub const TELEPORT_SHIFT: f32 = 0.07;
/// La chance qu'une de ses bandes soit décalée : de la première valeur (force nulle) à la seconde
/// (pleine force).
pub const TELEPORT_TORN: (f32, f32) = (0.3, 1.0);
/// Le décalage de côté de ses doubles, en part de la hauteur de son dessin (à pleine force, comme
/// ceux du film : il suit la racine de la force).
pub const TELEPORT_DOUBLE: (f32, f32) = (0.01, 0.03);
/// Leur décalage vers le haut ou le bas, au plus, en part de la hauteur de son dessin.
pub const TELEPORT_DOUBLE_RISE: f32 = 0.006;
/// Son tremblement, au plus : de côté, en hauteur, en part de la hauteur de son dessin (sa chance,
/// celle du film : [`SHAKE_CHANCE`]).
pub const TELEPORT_SHAKE: (f32, f32) = (0.025, 0.01);
/// La graine de chaque dessin de sa téléportation : celle qu'on lui donne, mêlée à ce nombre
/// (« teleport »).
const TELEPORT_SEED: u64 = 0x7465_6c65_706f_7274;

/// L'enveloppe de sa téléportation quand elle se défait, dessin par dessin (à l'envers quand elle se
/// refait) : la force de ses déchirures, de ses doubles et de son tremblement, et la part de ses
/// bandes qui manque.
#[derive(Debug, PartialEq)]
pub struct Dissolve {
    pub force: &'static [f32],
    pub gone: &'static [f32],
}

impl Dissolve {
    /// Combien de dessins.
    pub fn len(&self) -> u32 {
        self.force.len().min(self.gone.len()) as u32
    }

    /// Jamais vide ([`AWAY`] a six dessins) ; pour `clippy`.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Combien d'images dure un bout de son trajet : chaque dessin tenu [`TELEPORT_HOLD`].
    pub fn frames(&self) -> u64 {
        u64::from(self.len() * TELEPORT_HOLD)
    }
}

/// Elle se défait (regardés un à un sur ses portraits) : d'abord à peine déchirée, entière, ses
/// doubles qui apparaissent ; puis déchirée de partout, un peu d'elle qui manque ; puis en lambeaux ;
/// puis plus rien (le dernier dessin est vide : quand on la cache pendant son trajet, rien d'elle ne
/// reste à l'écran). Six dessins tenus en deux : une demi-seconde à chaque bout de son trajet.
pub const AWAY: Dissolve =
    Dissolve { force: &[0.5, 0.8, 1.0, 1.0, 1.0, 1.0], gone: &[0.0, 0.12, 0.35, 0.6, 0.85, 1.0] };

/// L'enveloppe du glitch d'un film : sa force à chaque dessin de sa feuille, où ses rafales peuvent
/// tomber, et où son visage doit rester lisible.
#[derive(Debug, PartialEq)]
pub struct Envelope {
    /// La force à chaque dessin de sa feuille, de 0 à 1 (au-delà de la liste : 0).
    pub force: &'static [f32],
    /// Les dessins où une rafale peut tomber : le premier et le dernier, compris.
    pub bursts: (u32, u32),
    /// Les dessins où son visage est collé à la vitre (le premier et le dernier, compris) : ni
    /// rafale, ni bande manquante, au plus une déchirure fine.
    pub face: (u32, u32),
}

/// L'enveloppe de « de tout près », dessin par dessin (regardés un à un) : elle surgit (l'écran
/// rouge de ses cheveux, puis elle regarde autour d'elle), elle colle son visage à la vitre avec un
/// grand sourire (dessins 13 à 19 : léger, surtout ses doubles), puis elle repart (ses cheveux).
/// Ses rafales tombent entre les dessins 6 et 11, avant son visage.
pub const UP_CLOSE: Envelope = Envelope { force: &UP_CLOSE_FORCE, bursts: (5, 10), face: (12, 18) };

#[rustfmt::skip]
const UP_CLOSE_FORCE: [f32; 22] = [
    // elle surgit (dessins 1 à 6)
    1.0, 0.95, 0.85, 0.75, 0.65, 0.55,
    // elle regarde autour d'elle (7 à 12)
    0.45, 0.42, 0.4, 0.36, 0.33, 0.3,
    // son visage contre la vitre (13 à 19)
    0.15, 0.13, 0.12, 0.12, 0.12, 0.14, 0.18,
    // elle repart (20 à 22)
    0.7, 0.92, 1.0,
];

impl Envelope {
    /// Où commencent ses rafales pour la graine `seed` : une, ou deux (une fois sur deux, quand la
    /// place le permet), de [`BURST_LENGTH`] dessins chacune, dans sa plage, sans se toucher.
    pub fn bursts(&self, seed: u64) -> [Option<u32>; 2] {
        let (first, last) = self.bursts;
        if last + 1 < first + BURST_LENGTH {
            return [None, None];
        }
        // les débuts possibles : de `first` à `last + 1 - BURST_LENGTH`
        let starts = last + 2 - first - BURST_LENGTH;
        let mut rng = Rng::new(seed ^ BURST_SEED);
        let pick = |rng: &mut Rng, count: u32| ((rng.unit() * f64::from(count)) as u32).min(count - 1);
        let one = first + pick(&mut rng, starts);
        // la seconde, une fois sur deux : séparée de la première d'au moins un dessin, s'il y a la place
        let apart: Vec<u32> =
            (first..first + starts).filter(|&start| start.abs_diff(one) > BURST_LENGTH).collect();
        let two = (rng.unit() < 0.5 && !apart.is_empty())
            .then(|| apart[pick(&mut rng, apart.len() as u32) as usize]);
        [Some(one), two]
    }

    /// Sa force au dessin `position` pour la graine `seed`, ses rafales comprises (jamais sur son
    /// visage).
    pub fn at(&self, position: u32, seed: u64) -> f32 {
        let base = self.force.get(position as usize).copied().unwrap_or(0.0);
        let bursting = !self.is_face(position)
            && self
                .bursts(seed)
                .into_iter()
                .flatten()
                .any(|start| (start..start + BURST_LENGTH).contains(&position));
        if bursting { base.max(BURST) } else { base }
    }

    /// Son visage est-il collé à la vitre au dessin `position` ?
    pub fn is_face(&self, position: u32) -> bool {
        (self.face.0..=self.face.1).contains(&position)
    }
}

/// Une bande de l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    /// Ses lignes dans l'image : la première, et combien.
    pub rows: (u32, u32),
    /// Son décalage de côté, en pixels de l'image (vers la droite s'il est positif).
    pub shift: i32,
    /// Manquante : rien n'en est dessiné, ni elle ni ses doubles.
    pub missing: bool,
}

impl Band {
    /// Ni décalée ni manquante.
    pub fn is_plain(&self) -> bool {
        self.shift == 0 && !self.missing
    }
}

/// Un double coloré : sa silhouette, d'un aplat de sa couleur, dessinée derrière elle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Double {
    pub color: [u8; 3],
    /// Son décalage, en pixels de l'image.
    pub offset: (i32, i32),
    /// Son opacité : 0, pas de double.
    pub opacity: f32,
}

impl Double {
    const NONE: [Double; 2] = [
        Double { color: VIOLET, offset: (0, 0), opacity: 0.0 },
        Double { color: GREEN, offset: (0, 0), opacity: 0.0 },
    ];
}

/// Le glitch d'un dessin du film.
#[derive(Clone, Debug, PartialEq)]
pub struct Glitch {
    /// Sa force, de 0 à 1 : 0, aucun glitch.
    pub force: f32,
    /// Le tremblement de toute l'image, en pixels de l'image.
    pub shake: (i32, i32),
    /// Ses bandes, de haut en bas : toute la hauteur de l'image, sans trou ni chevauchement ; au
    /// plus [`MAX_BANDS`].
    pub bands: Vec<Band>,
    /// Ses doubles : le violet (à gauche), puis le vert (à droite).
    pub doubles: [Double; 2],
}

/// Tant de la dimension `size`, en pixels entiers.
fn limit(fraction: f32, size: u32) -> i32 {
    (fraction * size as f32).round() as i32
}

/// Le plus loin que va quoi que ce soit du glitch, sur une image de `size` pixels : de côté (une
/// déchirure, un tremblement et un double ensemble), et en hauteur (un tremblement et un double).
pub fn reach(size: (u32, u32)) -> (i32, i32) {
    let (w, h) = size;
    (limit(SHIFT, w) + limit(SHAKE.0, w) + limit(DOUBLE.1, w), limit(SHAKE.1, h) + limit(DOUBLE_RISE, h))
}

/// De même pour sa téléportation, sur son dessin de `size` pixels (tout s'y mesure sur sa hauteur).
pub fn teleport_reach(size: (u32, u32)) -> (i32, i32) {
    let h = size.1.max(1);
    (
        limit(TELEPORT_SHIFT, h) + limit(TELEPORT_SHAKE.0, h) + limit(TELEPORT_DOUBLE.1, h),
        limit(TELEPORT_SHAKE.1, h) + limit(TELEPORT_DOUBLE_RISE, h),
    )
}

/// Ajoute `band` sous les bandes déjà là : deux bandes voisines qui ne bougent ni ne manquent n'en
/// font qu'une.
fn push_band(bands: &mut Vec<Band>, band: Band) {
    match bands.last_mut() {
        Some(last) if last.is_plain() && band.is_plain() => last.rows.1 += band.rows.1,
        _ => bands.push(band),
    }
}

/// Ses doubles, le violet à gauche puis le vert à droite, à la force `force`, tirés par `unit` : de
/// côté, au plus `far` pixels (au moins `near` fois autant), et en hauteur au plus `rise` ; ils
/// suivent la racine de la force, pour se voir encore quand le reste se tait.
fn doubles(unit: &mut impl FnMut() -> f32, force: f32, far: i32, near: f32, rise: i32) -> [Double; 2] {
    let presence = force.sqrt();
    let opacity = DOUBLE_OPACITY * (force * 3.0).min(1.0).sqrt();
    let mut double = |color: [u8; 3], side: i32| {
        let x = side * (far as f32 * presence * (near + (1.0 - near) * unit())).round() as i32;
        let y = (rise as f32 * presence * (2.0 * unit() - 1.0)).round() as i32;
        let opacity = if (x, y) == (0, 0) { 0.0 } else { opacity };
        Double { color, offset: (x, y), opacity }
    };
    [double(VIOLET, -1), double(GREEN, 1)]
}

/// Un tremblement de toute l'image, une fois sur tant (`chance` fois la force), tiré par `unit` : au
/// plus `most` pixels, de côté et en hauteur.
fn shaken(unit: &mut impl FnMut() -> f32, force: f32, chance: f32, most: (i32, i32)) -> (i32, i32) {
    let sign = |u: f32| if u < 0.5 { -1 } else { 1 };
    if unit() < chance * force {
        let x = sign(unit()) * (most.0 as f32 * force * (0.5 + 0.5 * unit())).round() as i32;
        let y = (most.1 as f32 * force * (2.0 * unit() - 1.0)).round() as i32;
        (x, y)
    } else {
        (0, 0)
    }
}

impl Glitch {
    /// Aucun glitch, sur une image de `size` pixels : une seule bande, toute l'image.
    pub fn none(size: (u32, u32)) -> Self {
        Self {
            force: 0.0,
            shake: (0, 0),
            bands: vec![Band { rows: (0, size.1.max(1)), shift: 0, missing: false }],
            doubles: Double::NONE,
        }
    }

    /// Rien ne bouge, rien ne manque, aucun double : l'image telle quelle.
    pub fn is_still(&self) -> bool {
        self.shake == (0, 0)
            && self.bands.iter().all(Band::is_plain)
            && self.doubles.iter().all(|double| double.opacity <= 0.0)
    }

    /// Le glitch du dessin n° `position` de `film`, pour la graine `seed` (celle de sa vie), à la
    /// force `strength` ([`STRENGTH`] dans l'app) : sa force est celle de l'enveloppe du film à ce
    /// dessin, fois `strength`, plafonnée à 1. Sans enveloppe, ou à force nulle : aucun.
    pub fn of(film: &Film, position: u32, seed: u64, strength: f32) -> Self {
        let force = film.glitch.map_or(0.0, |envelope| envelope.at(position, seed)) * strength;
        let face = film.glitch.is_some_and(|envelope| envelope.is_face(position));
        let drawing = seed ^ DRAWING_SEED ^ u64::from(position).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        Self::with_force(force, film.size, drawing, face)
    }

    /// Un glitch de force `force` (ramenée de 0 à 1) sur une image de `size` pixels, tiré avec la
    /// graine `seed` ; `face` : son visage est collé à la vitre (aucune bande manquante, au plus une
    /// déchirure fine).
    pub fn with_force(force: f32, size: (u32, u32), seed: u64, face: bool) -> Self {
        let force = if force.is_nan() { 0.0 } else { force.clamp(0.0, 1.0) };
        if force <= 0.0 {
            return Self::none(size);
        }
        let (w, h) = (size.0.max(1), size.1.max(1));
        let mut rng = Rng::new(seed);
        let mut unit = move || rng.unit() as f32;
        let sign = |u: f32| if u < 0.5 { -1 } else { 1 };

        // ses déchirures : où, combien de lignes, de combien, et si elles manquent ; sur son
        // visage, au plus une, fine, jamais manquante
        let torn = if face {
            usize::from(unit() < FACE_TEAR * force)
        } else {
            ((MAX_TORN as f32 * force * (0.5 + 0.5 * unit())).round() as usize).min(MAX_TORN)
        };
        let tallest = if face { FACE_ROWS } else { ROWS.1 };
        let mut cuts: Vec<Band> = (0..torn)
            .map(|_| {
                let start = ((unit() * h as f32) as u32).min(h - 1);
                let rows = ((ROWS.0 + (tallest - ROWS.0) * unit()) * h as f32).round().max(1.0) as u32;
                let side = sign(unit());
                let shift = side * (limit(SHIFT, w) as f32 * force * (0.35 + 0.65 * unit())).round() as i32;
                let missing = unit() < MISSING * force && !face;
                Band { rows: (start, rows), shift, missing }
            })
            .collect();
        cuts.sort_by_key(|band| band.rows.0);
        // toute la hauteur, de haut en bas : ce qui reste entre elles ne bouge pas
        let mut bands: Vec<Band> = Vec::with_capacity(MAX_BANDS);
        let mut y = 0;
        for cut in cuts {
            let start = cut.rows.0.max(y);
            let end = (cut.rows.0 + cut.rows.1).min(h);
            if end <= start {
                continue;
            }
            if start > y {
                push_band(&mut bands, Band { rows: (y, start - y), shift: 0, missing: false });
            }
            push_band(&mut bands, Band { rows: (start, end - start), ..cut });
            y = end;
        }
        if y < h {
            push_band(&mut bands, Band { rows: (y, h - y), shift: 0, missing: false });
        }

        // ses doubles : le violet à gauche, le vert à droite
        let doubles =
            doubles(&mut unit, force, limit(DOUBLE.1, w), DOUBLE.0 / DOUBLE.1, limit(DOUBLE_RISE, h));
        // un tremblement de toute l'image, sur certains dessins
        let shake = shaken(&mut unit, force, SHAKE_CHANCE, (limit(SHAKE.0, w), limit(SHAKE.1, h)));
        Self { force, shake, bands, doubles }
    }

    /// Le dessin n° `drawing` de sa téléportation ([`AWAY`] : 0, à peine déchirée ; le dernier, plus
    /// rien), sur son dessin du moment de `size` pixels, tiré avec la graine `seed`, à la force
    /// `strength` ([`TELEPORT_STRENGTH`] dans l'app) : la force du dessin dans l'enveloppe, fois
    /// `strength`, plafonnée à 1. Toute la hauteur découpée en bandes, dont exactement la part de
    /// l'enveloppe manque (arrondie au nombre de bandes) ; les autres décalées de côté au hasard,
    /// d'autant plus souvent et plus loin que la force est grande ; ses doubles et son tremblement
    /// comme ceux du film, mesurés sur sa hauteur. Un numéro au-delà de l'enveloppe vaut son dernier
    /// dessin.
    pub fn teleport(drawing: u32, size: (u32, u32), seed: u64, strength: f32) -> Self {
        let step = drawing.min(AWAY.len().saturating_sub(1)) as usize;
        let strength = if strength.is_nan() { 0.0 } else { strength.max(0.0) };
        let force = (AWAY.force[step] * strength).min(1.0);
        let gone = AWAY.gone[step].clamp(0.0, 1.0);
        if force <= 0.0 && gone <= 0.0 {
            return Self::none(size);
        }
        let h = size.1.max(1);
        let mut rng = Rng::new(seed ^ TELEPORT_SEED ^ u64::from(drawing).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut unit = move || rng.unit() as f32;

        // toute sa hauteur, découpée en bandes de hauteurs tirées au sort
        let count = TELEPORT_BANDS.min(h as usize);
        let weights: Vec<f32> =
            (0..count).map(|_| TELEPORT_ROWS.0 + (TELEPORT_ROWS.1 - TELEPORT_ROWS.0) * unit()).collect();
        let total: f32 = weights.iter().sum();
        let mut edges = Vec::with_capacity(count + 1);
        edges.push(0u32);
        let mut sum = 0.0;
        for weight in &weights {
            sum += weight;
            edges.push(((sum / total) * h as f32).round().clamp(0.0, h as f32) as u32);
        }
        edges[count] = h;
        // celles qui manquent : exactement la part de l'enveloppe, tirées au sort
        let missing_count = ((gone * count as f32).round() as usize).min(count);
        let mut order: Vec<(f32, usize)> = (0..count).map(|index| (unit(), index)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut missing = vec![false; count];
        for &(_, index) in &order[..missing_count] {
            missing[index] = true;
        }
        // les autres, décalées de côté au hasard
        let torn = TELEPORT_TORN.0 + (TELEPORT_TORN.1 - TELEPORT_TORN.0) * force;
        let reach = limit(TELEPORT_SHIFT, h) as f32;
        let mut bands: Vec<Band> = Vec::with_capacity(count);
        for index in 0..count {
            // trois tirages par bande, toujours : la suite ne dépend pas de ce qui manque
            let (chance, side, length) = (unit(), unit(), unit());
            let rows = (edges[index], edges[index + 1].saturating_sub(edges[index]));
            if rows.1 == 0 {
                continue;
            }
            let shift = if missing[index] || force <= 0.0 || chance >= torn {
                0
            } else {
                let side = if side < 0.5 { -1 } else { 1 };
                side * (reach * force * (0.3 + 0.7 * length)).round() as i32
            };
            push_band(&mut bands, Band { rows, shift, missing: missing[index] });
        }

        // ses doubles (aucun quand il ne reste rien d'elle), et son tremblement
        let near = TELEPORT_DOUBLE.0 / TELEPORT_DOUBLE.1;
        let doubles = if gone >= 1.0 {
            Double::NONE
        } else {
            doubles(&mut unit, force, limit(TELEPORT_DOUBLE.1, h), near, limit(TELEPORT_DOUBLE_RISE, h))
        };
        let shake =
            shaken(&mut unit, force, SHAKE_CHANCE, (limit(TELEPORT_SHAKE.0, h), limit(TELEPORT_SHAKE.1, h)));
        Self { force, shake, bands, doubles }
    }

    /// Rien d'elle ne se voit : toutes ses bandes manquent.
    pub fn is_empty(&self) -> bool {
        self.bands.iter().all(|band| band.missing)
    }

    /// La part de la hauteur de l'image qui se voit encore (ses bandes qui ne manquent pas), de 0 à 1.
    pub fn shown(&self, size: (u32, u32)) -> f32 {
        let rows: u32 = self.bands.iter().filter(|band| !band.missing).map(|band| band.rows.1).sum();
        rows as f32 / size.1.max(1) as f32
    }

    /// Ce que ses déchirures et ses bandes manquantes dérangent de l'image, de 0 à 1 environ : la
    /// part de ses lignes touchées, pondérée par leur décalage ; pour comparer deux dessins.
    pub fn disorder(&self, size: (u32, u32)) -> f32 {
        let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
        let bands: f32 = self
            .bands
            .iter()
            .map(|band| {
                let weight = if band.missing { 1.0 } else { band.shift.unsigned_abs() as f32 / (SHIFT * w) };
                weight * band.rows.1 as f32 / h
            })
            .sum();
        let doubles: f32 = self
            .doubles
            .iter()
            .map(|double| double.opacity * double.offset.0.unsigned_abs() as f32 / (DOUBLE.1 * w))
            .sum();
        bands + 0.1 * doubles + 0.1 * self.shake.0.unsigned_abs() as f32 / (SHAKE.0 * w)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{FILM, UP_CLOSE as FILM_UP_CLOSE};
    use super::*;

    const SIZE: (u32, u32) = (1920, 1080);

    fn glitches(seed: u64, strength: f32) -> Vec<Glitch> {
        (0..FILM.len()).map(|position| Glitch::of(FILM, position, seed, strength)).collect()
    }

    #[test]
    fn the_same_seed_and_drawing_give_the_same_glitch_and_another_launch_another() {
        for seed in [0u64, 7, 1_763_900_000_000_000_123] {
            assert_eq!(glitches(seed, STRENGTH), glitches(seed, STRENGTH), "graine {seed}");
        }
        // deux lancements : pas le même glitch sur ses dessins les plus forts
        let (one, two) = (glitches(1, STRENGTH), glitches(2, STRENGTH));
        for position in [0usize, 1, 20, 21] {
            assert_ne!(one[position], two[position], "dessin {}", position + 1);
        }
        // d'un dessin au suivant, il change
        let first = glitches(5, STRENGTH);
        assert!(first.windows(2).filter(|pair| pair[0] != pair[1]).count() >= 18);
    }

    #[test]
    fn it_changes_only_from_one_drawing_to_the_next() {
        // à chaque image d'animation, le dessin du film ; le glitch suit le dessin, pas l'image
        let seed = 42;
        let mut previous: Option<(u32, Glitch)> = None;
        for frame in 0..FILM.frames() {
            let position = FILM.at(frame).expect("dans le film");
            let glitch = Glitch::of(FILM, position, seed, STRENGTH);
            if let Some((before, ref was)) = previous
                && before == position
            {
                assert_eq!(&glitch, was, "image {frame} : le même dessin, le même glitch");
            }
            previous = Some((position, glitch));
        }
        // chaque dessin est tenu deux images : le glitch aussi
        assert!(FILM.sheet.iter().all(|&(_, hold)| hold == 2));
    }

    #[test]
    fn it_is_bounded_and_its_bands_cover_the_image_without_gap_or_overlap() {
        let (reach_x, reach_y) = reach(SIZE);
        assert_eq!((reach_x, reach_y), (96 + 23 + 31, 9 + 4));
        let mut torn_seen = 0;
        let mut missing_seen = 0;
        let mut shaken = 0;
        for seed in 0..300u64 {
            for strength in [STRENGTH, 3.0] {
                for (position, glitch) in glitches(seed, strength).iter().enumerate() {
                    let at = format!("graine {seed}, force {strength}, dessin {}", position + 1);
                    assert!((0.0..=1.0).contains(&glitch.force), "{at}");
                    assert!(!glitch.bands.is_empty() && glitch.bands.len() <= MAX_BANDS, "{at}");
                    let mut y = 0;
                    for pair in glitch.bands.windows(2) {
                        assert!(!(pair[0].is_plain() && pair[1].is_plain()), "{at} : deux bandes immobiles");
                    }
                    for band in &glitch.bands {
                        assert_eq!(band.rows.0, y, "{at} : sans trou ni chevauchement");
                        assert!(band.rows.1 > 0, "{at}");
                        y += band.rows.1;
                        assert!(band.shift.abs() <= limit(SHIFT, SIZE.0), "{at} : {band:?}");
                        torn_seen += usize::from(band.shift != 0);
                        missing_seen += usize::from(band.missing);
                    }
                    assert_eq!(y, SIZE.1, "{at} : toute la hauteur");
                    let torn = glitch.bands.iter().filter(|band| !band.is_plain()).count();
                    assert!(torn <= MAX_TORN, "{at}");
                    assert_eq!(glitch.doubles[0].color, VIOLET);
                    assert_eq!(glitch.doubles[1].color, GREEN);
                    for (index, double) in glitch.doubles.iter().enumerate() {
                        assert!((0.0..=1.0).contains(&double.opacity), "{at}");
                        assert!(double.offset.0.abs() <= limit(DOUBLE.1, SIZE.0), "{at}");
                        assert!(double.offset.1.abs() <= limit(DOUBLE_RISE, SIZE.1), "{at}");
                        // le violet à gauche, le vert à droite
                        let side = if index == 0 { -1 } else { 1 };
                        assert!(double.offset.0 * side >= 0, "{at} : {double:?}");
                    }
                    assert!(glitch.shake.0.abs() <= limit(SHAKE.0, SIZE.0), "{at}");
                    assert!(glitch.shake.1.abs() <= limit(SHAKE.1, SIZE.1), "{at}");
                    shaken += usize::from(glitch.shake != (0, 0));
                    // tout ensemble, jamais plus loin que `reach`
                    let widest = glitch.bands.iter().map(|band| band.shift.abs()).max().unwrap_or(0)
                        + glitch.shake.0.abs()
                        + glitch.doubles.iter().map(|double| double.offset.0.abs()).max().unwrap_or(0);
                    assert!(widest <= reach_x, "{at}");
                }
            }
        }
        // chaque chose se voit
        assert!(
            torn_seen > 1000 && missing_seen > 100 && shaken > 500,
            "{torn_seen} {missing_seen} {shaken}"
        );
    }

    #[test]
    fn at_zero_strength_there_is_none_and_the_image_is_as_drawn() {
        for seed in 0..100u64 {
            for glitch in glitches(seed, 0.0) {
                assert_eq!(glitch, Glitch::none(SIZE));
                assert!(glitch.is_still());
            }
        }
        let none = Glitch::none(SIZE);
        assert_eq!(none.bands, [Band { rows: (0, 1080), shift: 0, missing: false }]);
        assert_eq!(Glitch::with_force(f32::NAN, SIZE, 3, false), none);
        assert_eq!(Glitch::with_force(-1.0, SIZE, 3, true), none);
        // un film sans enveloppe : aucun glitch, quelle que soit la force
        let plain = Film { glitch: None, ..FILM_UP_CLOSE };
        assert!(Glitch::of(&plain, 0, 9, 5.0).is_still());
        // à pleine force, jamais immobile
        for seed in 0..100u64 {
            assert!(!Glitch::of(FILM, 0, seed, STRENGTH).is_still(), "graine {seed}");
        }
    }

    #[test]
    fn it_is_strong_at_the_start_and_the_end_lighter_in_the_middle_and_lightest_on_her_face() {
        // l'enveloppe, dessin par dessin
        let force = UP_CLOSE.force;
        assert_eq!(force.len(), FILM.len() as usize);
        assert!(force[..6].iter().all(|&f| f >= 0.5), "elle surgit : forte longtemps");
        assert!(force[6..12].iter().all(|&f| (0.3..=0.45).contains(&f)), "elle regarde autour d'elle");
        assert!(force[12..19].iter().all(|&f| (0.12..=0.18).contains(&f)), "son visage à la vitre");
        assert!(force[19..].iter().all(|&f| (0.7..=1.0).contains(&f)), "elle repart");
        assert_eq!((UP_CLOSE.face, BURST), ((12, 18), 0.9));
        // ses premiers et ses derniers dessins plus forts que le milieu, rafales comprises
        for edge in [force[0], force[1], force[20], force[21]] {
            assert!(force[6..19].iter().all(|&m| m < edge) && BURST <= edge, "{edge}");
        }
        // mesuré sur les glitchs eux-mêmes, sur beaucoup de lancements
        let seeds = 400u64;
        let mut disorder = vec![0.0f32; FILM.len() as usize];
        for seed in 0..seeds {
            for (position, glitch) in glitches(seed, STRENGTH).iter().enumerate() {
                disorder[position] += glitch.disorder(SIZE) / seeds as f32;
            }
        }
        let mean =
            |range: std::ops::Range<usize>| disorder[range.clone()].iter().sum::<f32>() / range.len() as f32;
        let (start, middle, face, end) = (mean(0..3), mean(6..12), mean(12..19), mean(19..22));
        assert!(start > 1.5 * middle && end > 1.5 * middle, "{disorder:?}");
        assert!(middle > 3.0 * face && face > 0.0, "{disorder:?}");
    }

    #[test]
    fn on_her_face_mostly_her_doubles_rare_thin_tears_and_never_a_missing_band() {
        let (mut drawings, mut tears) = (0, 0);
        let mut doubles = (0.0f32, 0.0f32);
        for seed in 0..1000u64 {
            // quelle que soit la force : son visage n'est jamais rayé d'une bande manquante
            for strength in [STRENGTH, 5.0] {
                for position in UP_CLOSE.face.0..=UP_CLOSE.face.1 {
                    let glitch = Glitch::of(FILM, position, seed, strength);
                    let at = format!("graine {seed}, force {strength}, dessin {}", position + 1);
                    assert!(glitch.bands.iter().all(|band| !band.missing), "{at}");
                    let torn: Vec<&Band> = glitch.bands.iter().filter(|band| !band.is_plain()).collect();
                    assert!(torn.len() <= 1, "{at}");
                    let thinnest = (FACE_ROWS * SIZE.1 as f32).round() as u32;
                    assert!(torn.iter().all(|band| band.rows.1 <= thinnest), "{at} : {torn:?}");
                    if strength == STRENGTH {
                        drawings += 1;
                        tears += torn.len();
                        doubles.0 += glitch.doubles.iter().map(|double| double.opacity).sum::<f32>() / 2.0;
                        doubles.1 +=
                            glitch.doubles.iter().map(|double| double.offset.0.abs() as f32).sum::<f32>()
                                / 2.0;
                    }
                }
            }
        }
        let (opacity, offset) = (doubles.0 / drawings as f32, doubles.1 / drawings as f32);
        println!(
            "son visage : {tears} déchirures sur {drawings} dessins ; doubles à {opacity:.2}, à {offset:.1} px"
        );
        // de rares déchirures (de l'ordre d'un dessin sur quatre), des doubles qui se voient
        assert!(tears * 8 > drawings && tears * 2 < drawings, "{tears} sur {drawings}");
        assert!(opacity > 0.45 && offset > 4.0, "{opacity} {offset}");
    }

    #[test]
    fn one_or_two_bursts_fall_in_the_middle_never_on_her_face() {
        let (mut one, mut two) = (0, 0);
        for seed in 0..1000u64 {
            let bursts = UP_CLOSE.bursts(seed);
            let first = bursts[0].expect("au moins une");
            for start in bursts.into_iter().flatten() {
                assert!(start >= UP_CLOSE.bursts.0 && start + BURST_LENGTH - 1 <= UP_CLOSE.bursts.1);
                // jamais sur son visage collé à la vitre (dessins 13 à 19)
                assert!(start + BURST_LENGTH - 1 < UP_CLOSE.face.0, "graine {seed}");
                for position in start..start + BURST_LENGTH {
                    assert!(UP_CLOSE.at(position, seed) >= BURST);
                }
            }
            match bursts[1] {
                Some(second) => {
                    two += 1;
                    assert!(second.abs_diff(first) > BURST_LENGTH, "graine {seed} : elles se touchent");
                }
                None => one += 1,
            }
            // hors de ses rafales, l'enveloppe telle quelle
            let bursting = |position: u32| {
                bursts.into_iter().flatten().any(|start| (start..start + BURST_LENGTH).contains(&position))
            };
            for position in 0..FILM.len() {
                if !bursting(position) {
                    assert_eq!(UP_CLOSE.at(position, seed), UP_CLOSE.force[position as usize]);
                }
            }
        }
        assert!(one > 300 && two > 200, "{one} {two}");
        // au-delà de sa feuille, rien
        assert_eq!(UP_CLOSE.at(99, 0), 0.0);
    }

    /// Ses cases debout et assises, larges ou non, et son dessin d'avant (420 px de haut) ; et des
    /// tailles qui n'existent pas, pour les bornes.
    const HER: [(u32, u32); 6] = [(116, 384), (148, 384), (288, 384), (220, 420), (3, 2), (1, 1)];

    #[test]
    fn her_teleport_comes_apart_from_whole_to_nothing_in_half_a_second() {
        // l'enveloppe : six dessins tenus en deux, de plus en plus forts, de plus en plus absents
        assert_eq!((AWAY.len(), AWAY.frames(), TELEPORT_HOLD), (6, 12, 2));
        assert!(!AWAY.is_empty() && AWAY.force.len() == AWAY.gone.len());
        assert!(AWAY.force.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(AWAY.gone.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!((AWAY.gone[0], AWAY.gone[5]), (0.0, 1.0));
        let size = HER[0];
        let mut shown = [0.0f32; 6];
        let mut tears = [0usize; 6];
        let mut doubled = [0usize; 6];
        let seeds = 500u64;
        for seed in 0..seeds {
            for drawing in 0..AWAY.len() {
                let glitch = Glitch::teleport(drawing, size, seed, TELEPORT_STRENGTH);
                let at = drawing as usize;
                shown[at] += glitch.shown(size) / seeds as f32;
                if drawing == 0 {
                    assert!(glitch.bands.iter().all(|band| !band.missing), "graine {seed} : entière");
                }
                tears[at] += glitch.bands.iter().filter(|band| band.shift != 0).count();
                doubled[at] += usize::from(glitch.doubles.iter().any(|double| double.opacity > 0.0));
            }
        }
        println!("ce qui se voit d'elle, dessin par dessin : {shown:?} ; déchirures : {tears:?}");
        // d'abord entière et déchirée, ses doubles là : on voit que c'est elle qui se défait
        assert!((shown[0] - 1.0).abs() < 1e-4, "{shown:?}");
        assert!(tears[0] as u64 > 3 * seeds && doubled[0] as u64 == seeds, "{tears:?} {doubled:?}");
        // puis de moins en moins d'elle, puis plus rien
        assert!(shown.windows(2).all(|pair| pair[1] < pair[0]), "{shown:?}");
        assert!(shown[2] > 0.5 && shown[4] < 0.3, "{shown:?}");
        assert_eq!((shown[5], doubled[5]), (0.0, 0));
        for seed in 0..seeds {
            let last = Glitch::teleport(5, size, seed, TELEPORT_STRENGTH);
            assert!(last.is_empty() && !last.is_still(), "rien d'elle, et pas l'image telle quelle");
            // au-delà de l'enveloppe : son dernier dessin
            assert!(Glitch::teleport(99, size, seed, TELEPORT_STRENGTH).is_empty());
        }
    }

    #[test]
    fn her_teleport_is_bounded_and_its_bands_cover_her_drawing_without_gap_or_overlap() {
        let mut most = 0;
        for size in HER {
            let (reach_x, reach_y) = teleport_reach(size);
            for seed in 0..200u64 {
                for strength in [TELEPORT_STRENGTH, 0.4, 5.0] {
                    for drawing in 0..AWAY.len() {
                        let glitch = Glitch::teleport(drawing, size, seed, strength);
                        let at = format!("{size:?}, graine {seed}, force {strength}, dessin {drawing}");
                        assert!((0.0..=1.0).contains(&glitch.force), "{at}");
                        assert!(!glitch.bands.is_empty() && glitch.bands.len() <= TELEPORT_BANDS, "{at}");
                        most = most.max(glitch.bands.len());
                        let mut y = 0;
                        for band in &glitch.bands {
                            assert_eq!(band.rows.0, y, "{at} : sans trou ni chevauchement");
                            assert!(band.rows.1 > 0, "{at}");
                            y += band.rows.1;
                            assert!(band.shift.abs() <= limit(TELEPORT_SHIFT, size.1), "{at} : {band:?}");
                            assert!(
                                !(band.missing && band.shift != 0),
                                "{at} : une bande manquante ne bouge pas"
                            );
                        }
                        assert_eq!(y, size.1, "{at} : toute la hauteur");
                        for pair in glitch.bands.windows(2) {
                            assert!(
                                !(pair[0].is_plain() && pair[1].is_plain()),
                                "{at} : deux bandes immobiles"
                            );
                        }
                        for (index, double) in glitch.doubles.iter().enumerate() {
                            assert_eq!(double.color, [VIOLET, GREEN][index], "{at}");
                            assert!((0.0..=1.0).contains(&double.opacity), "{at}");
                            let side = if index == 0 { -1 } else { 1 };
                            assert!(double.offset.0 * side >= 0, "{at} : {double:?}");
                        }
                        let widest = glitch.bands.iter().map(|band| band.shift.abs()).max().unwrap_or(0)
                            + glitch.shake.0.abs()
                            + glitch.doubles.iter().map(|double| double.offset.0.abs()).max().unwrap_or(0);
                        let tallest = glitch.shake.1.abs()
                            + glitch.doubles.iter().map(|double| double.offset.1.abs()).max().unwrap_or(0);
                        assert!(widest <= reach_x && tallest <= reach_y, "{at}");
                    }
                }
            }
        }
        assert_eq!(most, TELEPORT_BANDS, "toute la hauteur, découpée au plus fin");
        // et jusqu'à ses bornes, mesurées sur la hauteur de son dessin (pas sur sa largeur, plus
        // étroite) : à pleine force, ses déchirures, ses doubles et son tremblement vont presque
        // jusqu'au bout, et ses doubles jamais moins que leur plus près
        for size in &HER[..4] {
            let h = size.1;
            let (mut shift, mut double, mut shake) = (0, 0, 0);
            for seed in 0..300u64 {
                for drawing in 1..AWAY.len() - 1 {
                    let glitch = Glitch::teleport(drawing, *size, seed, TELEPORT_STRENGTH);
                    shift = shift.max(glitch.bands.iter().map(|band| band.shift.abs()).max().unwrap_or(0));
                    shake = shake.max(glitch.shake.0.abs());
                    for found in glitch.doubles {
                        double = double.max(found.offset.0.abs());
                        if glitch.force >= 1.0 {
                            let nearest = (TELEPORT_DOUBLE.0 * h as f32).floor() as i32;
                            assert!(found.offset.0.abs() >= nearest, "{size:?}, graine {seed} : {found:?}");
                        }
                    }
                }
            }
            let near_end = |found: i32, most: i32| found * 10 >= most * 9;
            assert!(near_end(shift, limit(TELEPORT_SHIFT, h)), "{size:?} : {shift}");
            assert!(near_end(double, limit(TELEPORT_DOUBLE.1, h)), "{size:?} : {double}");
            assert!(near_end(shake, limit(TELEPORT_SHAKE.0, h)), "{size:?} : {shake}");
        }
        // ses cases debout : 27 pixels de côté au plus pour une bande, 49 en tout
        assert_eq!(teleport_reach(HER[0]), (27 + 10 + 12, 4 + 2));
    }

    #[test]
    fn her_teleport_is_the_same_for_the_same_seed_and_drawing_and_its_strength_is_its_own() {
        for seed in [0u64, 3, 1_763_900_000_000_000_123] {
            for drawing in 0..AWAY.len() {
                let one = Glitch::teleport(drawing, HER[0], seed, TELEPORT_STRENGTH);
                assert_eq!(one, Glitch::teleport(drawing, HER[0], seed, TELEPORT_STRENGTH));
            }
        }
        // chaque dessin tire son propre hasard : ses bandes ne sont pas découpées aux mêmes lignes
        // d'un dessin à l'autre (le dernier, où toutes manquent, les montre toutes)
        let mut same = 0;
        for seed in 0..200u64 {
            let lines = |glitch: &Glitch| glitch.bands.iter().map(|band| band.rows.0).collect::<Vec<_>>();
            let all = lines(&Glitch::teleport(5, HER[0], seed, 1.0));
            for drawing in 2..5 {
                let some = lines(&Glitch::teleport(drawing, HER[0], seed, 1.0));
                same += usize::from(some.iter().all(|line| all.contains(line)));
            }
        }
        assert!(same < 30, "{same} dessins sur 600 découpés comme le dernier");
        // d'une graine à l'autre, et d'un dessin au suivant, un autre glitch
        assert_ne!(Glitch::teleport(1, HER[0], 1, 1.0), Glitch::teleport(1, HER[0], 2, 1.0));
        assert_ne!(Glitch::teleport(1, HER[0], 1, 1.0), Glitch::teleport(2, HER[0], 1, 1.0));
        // sa force : à zéro, rien ne bouge (sa part qui manque, c'est la téléportation même) ; au-delà
        // de 1, plafonnée ; pas un nombre, comme zéro
        for drawing in 0..AWAY.len() {
            for strength in [0.0, -2.0, f32::NAN] {
                let calm = Glitch::teleport(drawing, HER[0], 5, strength);
                assert!(calm.bands.iter().all(|band| band.shift == 0) && calm.shake == (0, 0));
                assert!(calm.doubles.iter().all(|double| double.opacity == 0.0));
                assert_eq!(calm.shown(HER[0]), Glitch::teleport(drawing, HER[0], 5, 1.0).shown(HER[0]));
            }
            assert_eq!(
                Glitch::teleport(drawing, HER[0], 5, 9.0).force,
                1.0f32.min(9.0 * AWAY.force[drawing as usize])
            );
        }
        assert_eq!(
            Glitch::teleport(0, HER[0], 5, 0.0),
            Glitch::none(HER[0]),
            "entière : l'image telle quelle"
        );
        // le film ne dépend pas de sa force, ni elle de celle du film
        assert_eq!(TELEPORT_STRENGTH, 1.0);
        assert_eq!(STRENGTH, 1.0);
    }

    /// L'empreinte (FNV-1a sur 64 bits) d'un texte.
    fn fingerprint(text: &str) -> u64 {
        text.bytes()
            .fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3))
    }

    /// Le glitch du film n'a pas changé d'un pixel quand sa téléportation est venue s'ajouter à ce
    /// module : chacun de ses dessins, pour 64 graines et trois forces, décrit exactement comme avant
    /// (l'empreinte relevée le 30 novembre 2026 sur le code d'avant, `b9b0c9c`). La façon dont l'app
    /// le dessine est vérifiée de même dans `intro_view`, et ses portraits, pixel à pixel.
    #[test]
    fn the_film_glitch_is_exactly_what_it_was_before_her_teleport() {
        let mut all = String::new();
        for seed in 0..64u64 {
            for strength in [STRENGTH, 0.5, 3.0] {
                for glitch in glitches(seed, strength) {
                    all.push_str(&format!("{glitch:?}"));
                }
            }
        }
        assert_eq!((fingerprint(&all), all.len()), (0xf564_63c5_31ab_66f2, 1_896_670));
    }
}
