//! Les planches de sa pose assise : elle s'assoit sur le bord d'une fenêtre, jambes pendantes,
//! cligne des yeux, parle, se balance sur ta musique, arrive et repart ; et, facultatives, un éclat
//! ([`Strip::PerchGlitch`]) et une variante de son clignement ([`Strip::PerchBlinkGlitch`]).
//! Celles de sa pose debout,
//! du même artiste, sont décrites dans [`stand`], celles de sa pose allongée (chargées à la
//! demande) dans [`lie`], et celles de sa vie debout hors de sa boucle (elle se matérialise, elle
//! s'efface, elle dort debout) dans [`life`].
//!
//! **D'où elles viennent.** Dessinées par l'artiste du projet
//! [lachydotmcg/capri-desktop](https://github.com/lachydotmcg/capri-desktop) (voir `CREDITS.md`),
//! téléchargées par `tools/fetch-assets.sh` dans `assets/capri/perch/`. Ce module ne contient
//! aucune image ni aucune ligne de leur code : seulement la description de leurs planches.
//!
//! **D'où viennent les nombres.** Tous ont été mesurés sur les images elles-mêmes (canal alpha,
//! colonne par colonne et ligne par ligne), sauf la cadence d'origine, qu'une image ne dit pas :
//! 30 images par seconde pour les boucles, 15 pour l'arrivée, le départ et l'éclat, d'après le code du
//! dépôt d'origine, lu sans rien en reprendre. Ici, chaque dessin est tenu un nombre entier d'images
//! à 24 i/s (voir [`crate::anim`]) : ses boucles montrent chacun de leurs 60 dessins, une image
//! chacun ([`LOOP_HOLD`] : 24 dessins par seconde, 2,5 s par tour), l'arrivée, le départ et l'éclat
//! sont tenus « en deux » ([`HOLD`] : 12 dessins par seconde).
//!
//! **Les planches** sont des bandes horizontales de 384 px de haut, une image à côté de l'autre.
//! Les boucles (assise, clignement, parole, musique) ont des cases de 196 px de large ;
//! l'arrivée, le départ et l'éclat, plus larges à cause de leurs éclats, des cases de 288 px, où le
//! même dessin est décalé de [`WIDE_SHIFT`] px vers la droite (mesuré : la dernière image de
//! l'arrivée et la première du départ recouvrent l'image 0 de l'assise, à ce décalage près ; la
//! dernière de l'éclat aussi, au même décalage, glitch en plus).
//!
//! **Les planches facultatives** ([`Strip::EXTRA`]) : sans elles, sa pose assise est entière (pas
//! d'éclat, ses clignements d'avant) ; sans les six autres ([`Strip::SET`]), il n'y a pas de pose
//! assise du tout.
//!
//! **Le bord de la fenêtre** passe à [`SEAT_Y`] px du haut de chaque case : c'est la ligne d'où
//! l'arrivée naît et où le départ s'efface (tous deux commencent ou finissent en un trait
//! horizontal sur les lignes 264 à 268), et le milieu du dessous de sa cuisse, qui descend de la
//! ligne 256 (fesse) à la ligne 270 (genou). Sa main gauche et ses jambes pendent devant la
//! fenêtre, jusqu'à [`HANG`] px sous le bord ; ses cheveux montent jusqu'à [`HEADROOM`] px
//! au-dessus.
//!
//! Le texte est en pixels des planches (y vers le bas, origine en haut à gauche de la case) ;
//! [`Strip::seat_uv`] le donne en coordonnées normalisées, comme `AlphaMask::feet`.
//!
//! **Ses deux côtés** ([`Aspect`], le lot 7, décidé par l'utilisateur le 2 décembre 2026). Son
//! artiste a dessiné son côté gauche à part : ses planches `*_flipped.png`, rangées **déjà
//! retournées**, sur les mêmes cases que ses planches ordinaires, pour être affichées en miroir.
//! Affichée telle quelle, une de ces planches la montrerait du même côté que l'ordinaire, les
//! couleurs de ses membres échangées (son dessin n'est pas symétrique) ; retournée, c'est le vrai
//! dessin de son artiste, tournée de l'autre côté. **Le seul miroir permis est celui d'une planche
//! `_flipped`** ([`mirror_cells`], fait au chargement, case par case) : jamais celui d'une planche
//! ordinaire, de ses planches de vie, de son dessin d'avant ni de sa bouche (il n'existe pas de
//! bouche retournée). Mesuré le 2 décembre 2026 sur les vraies planches, une fois retournées : leurs
//! dessins sont exactement à la place du miroir des dessins ordinaires (le meilleur décalage qui les
//! rapproche est nul, dans chaque case de chaque planche), et leurs silhouettes n'en diffèrent que
//! de 0,1 à 0,7 % de leurs pixels pleins (debout et assise ; 6,6 % allongée, où son autre bras pend
//! devant la fenêtre) : ce qui en est mesuré sur ses planches ordinaires vaut, retourné
//! ([`Aspect::x`], [`Aspect::columns`]), pour son côté tourné, sauf ce qui ne le vaut pas et a sa
//! propre mesure ([`TURNED_SPAN`], `stand::TURNED_OUTLINE`, `lie::TURNED_CLOSEST`). L'essai des vraies
//! planches de l'app le vérifie, mesure par mesure.

use crate::anim::Sheet;
use crate::geom::Vec2;

pub mod lie;
pub mod life;
pub mod stand;

/// Le dossier des planches, dans celui des images (`assets/`).
pub const DIR: &str = "capri/perch";
/// Hauteur d'une case, pour toutes les planches.
pub const CELL_HEIGHT: u32 = 384;
/// Largeur d'une case des boucles (assise, clignement, parole, musique).
pub const NARROW: u32 = 196;
/// Largeur d'une case de l'arrivée, du départ et de l'éclat.
pub const WIDE: u32 = 288;
/// Dans une case large, le dessin est décalé d'autant vers la droite.
pub const WIDE_SHIFT: u32 = 46;
/// Le bord de la fenêtre, en px depuis le haut d'une case.
pub const SEAT_Y: u32 = 266;
/// Ce qui repose sur le bord, dans une case étroite : de sa main (à gauche) à son genou (à
/// droite), mesuré sur la ligne 266 des 60 images de l'assise (en musique, sa main est sur sa
/// tête : de 49 à 142).
pub const REST: (u32, u32) = (10, 142);
/// Le milieu de [`REST`] : le point de la case qui se pose sur le bord.
pub const SEAT_X: u32 = (REST.0 + REST.1) / 2;
/// Ce qui pend sous le bord : ses pieds descendent jusqu'à la ligne 379 (image 33 de l'assise,
/// la plus basse de toutes les planches), soit 114 px sous [`SEAT_Y`].
pub const HANG: u32 = 380 - SEAT_Y;
/// La place qu'elle prend au-dessus du bord : ses cheveux montent jusqu'à la ligne 29 (musique),
/// soit 237 px au-dessus de [`SEAT_Y`].
pub const HEADROOM: u32 = SEAT_Y - 29;
/// Ce qu'elle occupe en largeur dans une case étroite, de la colonne 7 à la colonne 192 incluse :
/// mesuré sur l'union des quatre boucles (assise, clignement, parole, musique), alpha non nul.
/// L'arrivée et le départ, plus larges, débordent un instant de leurs éclats.
pub const SPAN: (u32, u32) = (7, 193);
/// Ce qui n'est pas une de ses boucles de 60 dessins est tenu « en deux » : 12 dessins par seconde
/// à 24 i/s. Ici, son arrivée, son départ et son éclat assise ; ailleurs, les mêmes suites
/// allongée ([`lie`]), ses planches de vie ([`life`]) et sa bouche debout ([`stand::talking`]).
pub const HOLD: u32 = 2;
/// Ses boucles de 60 dessins (assise, debout, allongée, et leurs clignements, qui en remplacent une
/// plage) montrent **chacun** de leurs dessins, dans l'ordre de la planche, tenu une seule image :
/// 24 dessins par seconde à 24 i/s, un tour de 60 images, 2,5 s (debout, exactement sa cadence
/// d'origine ; assise et allongée, 2 s à la leur, 30 par seconde, qu'on ne tiendrait à 24 i/s qu'en
/// sautant des dessins). Décidé par l'utilisateur le 29
/// novembre 2026, après avoir comparé à l'écran avec ce qu'elles montraient avant : un dessin sur
/// deux, tenu deux images (12 par seconde), qu'il trouvait manquer de fluidité.
pub const LOOP_HOLD: u32 = 1;
/// Le clignement remplace, dans la boucle de l'assise, les dessins 28 à 35 (comptés depuis 0).
/// Mesuré : chaque case du clignement est la plus proche de ces dessins-là, dans l'ordre ; de même
/// chaque case de sa variante glitchée ([`Strip::PerchBlinkGlitch`]). Ses cases 1 à 6 ont les yeux
/// fermés, 0 et 7 ouverts (regardé), dans les deux.
pub const BLINK_FROM: u32 = 28;
/// Ses yeux, dans une case étroite : le masque vert autour de son œil, de (124, 149) à (142, 172)
/// inclus, dans chaque dessin de sa boucle, de son clignement et de sa parole (mesuré comme ceux de
/// sa pose debout, `stand::EYES` : le vert, rouge sous 140, vert au-dessus de 150, bleu sous 190,
/// opaque, autour de sa tête ; le vert de sa tenue, plus bas à gauche, n'en est pas). Au-dessus de
/// leur haut, rien d'elle que ses cheveux : c'est là qu'on la caresse (`crate::caress`).
pub const EYES: ((u32, u32), (u32, u32)) = ((124, 149), (142, 172));
/// Ses cheveux au-dessus de ses yeux, dans une case étroite : de (37, 35) à (181, 148) inclus, ce qui
/// est dessiné (alpha au-dessus de 96, comme le masque de clic) au-dessus de [`EYES`] dans sa boucle,
/// son clignement et sa parole. Autour d'eux, une caresse continue (`crate::caress::MARGIN`).
pub const HAIR: ((u32, u32), (u32, u32)) = ((37, 35), (181, 148));
/// Le dessin de son clignement ([`Strip::PerchBlink`]) où ses yeux sont le plus fermés : le 4. Ses
/// dessins 1 à 6 ont tous l'œil fermé, à un ou deux pixels près. Mesuré dans la boîte de ses yeux
/// ([`EYES`]) : son œil, là où il se voit quand il est ouvert (aux dessins 0 et 7, ce qui n'est pas
/// vert entre le premier et le dernier pixel vert de chaque ligne : 132 pixels), et combien en couvre
/// sa paupière (le vert) : 121 aux dessins 1, 2, 4 et 5, 120 au 3, 119 au 6 (où des bandes de sa
/// paupière se décalent déjà, comme un glitch, avant de se rouvrir), 17 et 22 aux dessins 0 et 7 ; à
/// égalité, le plus immobile (ce qui change dans la boîte de lui à ses deux voisins : la paupière au
/// repos) : 70 pixels au 4, 73 au 5, 140 au 2, 271 au 1. Caressée, elle ferme les yeux jusqu'à lui,
/// et le tient ([`shutting`]).
pub const CLOSEST: u32 = 4;
/// Ce qu'elle occupe en largeur dans une case étroite, de son côté tourné : de la colonne 3 à la 190
/// incluse, mesuré comme [`SPAN`] sur ses quatre boucles tournées. Le miroir de [`SPAN`] s'arrêterait
/// à la 188 : ses cheveux dépassent de deux pixels de plus de ce côté-là.
pub const TURNED_SPAN: (u32, u32) = (3, 191);

/// Son côté (voir le module) : l'ordinaire, celui de ses planches ordinaires (assise, elle regarde
/// vers la droite ; allongée, sa tête est à gauche), ou le tourné, celui de ses planches `_flipped`
/// retournées (assise, elle regarde vers la gauche ; allongée, sa tête est à droite).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Aspect {
    #[default]
    Ordinary,
    Turned,
}

impl Aspect {
    pub const ALL: [Aspect; 2] = [Aspect::Ordinary, Aspect::Turned];

    /// 0 pour l'ordinaire, 1 pour le tourné (pour ranger ce qui va par côté).
    pub fn index(self) -> usize {
        match self {
            Aspect::Ordinary => 0,
            Aspect::Turned => 1,
        }
    }

    /// L'autre côté.
    pub fn other(self) -> Aspect {
        match self {
            Aspect::Ordinary => Aspect::Turned,
            Aspect::Turned => Aspect::Ordinary,
        }
    }

    /// Pour le journal.
    pub fn describe(self) -> &'static str {
        match self {
            Aspect::Ordinary => "son côté ordinaire",
            Aspect::Turned => "son côté tourné",
        }
    }

    /// Le nom du fichier de la planche `ordinary` (celui de sa planche ordinaire, `perch.png`) de ce
    /// côté : tourné, celui que son artiste lui a donné, `perch_flipped.png`.
    pub fn file(self, ordinary: &str) -> String {
        match self {
            Aspect::Ordinary => ordinary.to_owned(),
            Aspect::Turned => match ordinary.strip_suffix(".png") {
                Some(stem) => format!("{stem}_flipped.png"),
                None => format!("{ordinary}_flipped"),
            },
        }
    }

    /// Le point d'abscisse `x` de son dessin ordinaire (en pixels d'une case de `width` px, une
    /// coordonnée continue : le bord gauche de la case vaut 0, le droit `width`), à sa place dans son
    /// dessin de ce côté : le même, ou son miroir.
    pub fn x(self, x: f32, width: u32) -> f32 {
        match self {
            Aspect::Ordinary => x,
            Aspect::Turned => width as f32 - x,
        }
    }

    /// Les colonnes `x0` à `x1` incluses de son dessin ordinaire (une case de `width` px), à leur place
    /// dans son dessin de ce côté : les mêmes, ou leur miroir.
    pub fn columns(self, (x0, x1): (u32, u32), width: u32) -> (u32, u32) {
        match self {
            Aspect::Ordinary => (x0, x1),
            Aspect::Turned => (width - 1 - x1, width - 1 - x0),
        }
    }
}

/// Retourne de gauche à droite, sur place, chaque case d'une bande RGBA 8 bits (`width` × `height`,
/// des cases de `cell` px de large côte à côte) : ce qui fait d'une planche `_flipped` le vrai dessin
/// de son artiste (voir le module). Rien d'autre ne change : la case `i` reste la case `i`. Une bande
/// qui n'a pas cette taille, ou dont la largeur n'est pas un nombre entier de cases, est laissée telle
/// quelle (rend `false`).
pub fn mirror_cells(rgba: &mut [u8], width: u32, height: u32, cell: u32) -> bool {
    let (w, h, c) = (width as usize, height as usize, cell as usize);
    if c == 0 || !w.is_multiple_of(c) || rgba.len() != w * h * 4 {
        return false;
    }
    for row in rgba.chunks_exact_mut(w * 4) {
        for case in row.chunks_exact_mut(c * 4) {
            let (mut left, mut right) = (0, c - 1);
            while left < right {
                let (a, b) = case.split_at_mut(right * 4);
                a[left * 4..left * 4 + 4].swap_with_slice(&mut b[..4]);
                left += 1;
                right -= 1;
            }
        }
    }
    true
}

/// Une planche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strip {
    /// Assise, immobile (elle respire) : 60 dessins.
    Perch,
    /// Les yeux qui se ferment et se rouvrent : 8 dessins, à la place des dessins 28 à 35.
    PerchBlink,
    /// Elle parle : la même boucle que [`Strip::Perch`], dessin pour dessin, la bouche en plus.
    PerchTalk,
    /// Elle se balance sur la musique, les yeux fermés : 60 dessins.
    PerchMusic,
    /// Elle apparaît sur le bord, à partir d'un trait : 14 dessins, une seule fois.
    PerchArrive,
    /// Elle s'efface jusqu'à un trait, puis plus rien : 12 dessins, une seule fois.
    PerchLeave,
    /// Un éclat : elle se brouille en bandes de couleurs décalées, puis se reforme sur son dessin
    /// 0. 10 dessins, une seule fois. Facultative.
    PerchGlitch,
    /// Une variante de son clignement, l'œil brouillé : 8 dessins, à la place des dessins 28 à 35.
    /// Facultative.
    PerchBlinkGlitch,
}

impl Strip {
    pub const ALL: [Strip; 8] = [
        Strip::Perch,
        Strip::PerchBlink,
        Strip::PerchTalk,
        Strip::PerchMusic,
        Strip::PerchArrive,
        Strip::PerchLeave,
        Strip::PerchGlitch,
        Strip::PerchBlinkGlitch,
    ];
    /// Sa pose assise : toutes ensemble, ou pas de pose assise.
    pub const SET: [Strip; 6] = [
        Strip::Perch,
        Strip::PerchBlink,
        Strip::PerchTalk,
        Strip::PerchMusic,
        Strip::PerchArrive,
        Strip::PerchLeave,
    ];
    /// Facultatives, chacune à part (et seulement avec [`Strip::SET`]).
    pub const EXTRA: [Strip; 2] = [Strip::PerchGlitch, Strip::PerchBlinkGlitch];

    /// Le nom du fichier, dans [`DIR`] (le même que dans le dépôt d'origine).
    pub fn file(self) -> &'static str {
        match self {
            Strip::Perch => "perch.png",
            Strip::PerchBlink => "perch_blink.png",
            Strip::PerchTalk => "perch_talk.png",
            Strip::PerchMusic => "perch_music.png",
            Strip::PerchArrive => "perch_arrive.png",
            Strip::PerchLeave => "perch_leave.png",
            Strip::PerchGlitch => "perch_glitch.png",
            Strip::PerchBlinkGlitch => "perch_blink_glitch.png",
        }
    }

    /// Le nombre de dessins.
    pub fn count(self) -> u32 {
        match self {
            Strip::Perch | Strip::PerchTalk | Strip::PerchMusic => 60,
            Strip::PerchBlink | Strip::PerchBlinkGlitch => 8,
            Strip::PerchArrive => 14,
            Strip::PerchLeave => 12,
            Strip::PerchGlitch => 10,
        }
    }

    /// Taille d'une case.
    pub fn cell(self) -> (u32, u32) {
        match self {
            Strip::PerchArrive | Strip::PerchLeave | Strip::PerchGlitch => (WIDE, CELL_HEIGHT),
            _ => (NARROW, CELL_HEIGHT),
        }
    }

    /// Taille de la planche telle qu'elle est téléchargée : une bande horizontale.
    pub fn strip_size(self) -> (u32, u32) {
        (self.cell().0 * self.count(), CELL_HEIGHT)
    }

    /// Combien de cases par ligne une fois remise en grille ([`repack`]) : assez peu pour
    /// qu'aucun côté ne dépasse 2 304 px (une bande de 11 760 px dépasse la taille de texture
    /// que bien des cartes graphiques acceptent).
    pub fn columns(self) -> u32 {
        match self {
            Strip::Perch | Strip::PerchTalk | Strip::PerchMusic => 10,
            Strip::PerchBlink | Strip::PerchBlinkGlitch => 8,
            Strip::PerchArrive => 7,
            Strip::PerchLeave => 6,
            Strip::PerchGlitch => 5,
        }
    }

    /// Taille de la grille ([`repack`]).
    pub fn grid_size(self) -> (u32, u32) {
        let (w, h) = self.cell();
        let columns = self.columns();
        (w * columns, h * self.count().div_ceil(columns))
    }

    /// Le coin haut gauche de la case `index` dans la grille, en px.
    pub fn cell_origin(self, index: u32) -> (u32, u32) {
        let (w, h) = self.cell();
        let index = index.min(self.count() - 1);
        (index % self.columns() * w, index / self.columns() * h)
    }

    /// Le point de la case qui se pose sur le bord, en px de la case.
    pub fn seat(self) -> (u32, u32) {
        let shift = if self.cell().0 == WIDE { WIDE_SHIFT } else { 0 };
        (SEAT_X + shift, SEAT_Y)
    }

    /// [`Strip::seat_uv`] en coordonnées normalisées de la case (0..1).
    pub fn seat_uv(self) -> Vec2 {
        let ((x, y), (w, h)) = (self.seat(), self.cell());
        Vec2::new(x as f32 / w as f32, y as f32 / h as f32)
    }

    /// [`Strip::seat`] de son côté `aspect` : le même point d'elle dans son dessin de ce côté, son
    /// miroir (120 dans une case étroite, 166 dans une large : ses cases larges y sont décalées
    /// d'autant, 288 − 196 − 46 = 46, mesuré). Mesuré sur ses planches tournées : ce qui repose sur le
    /// bord y va des colonnes 53 à 185, le miroir exact de [`REST`] ; son milieu, à un pixel près.
    pub fn seat_on(self, aspect: Aspect) -> (u32, u32) {
        let ((x, y), w) = (self.seat(), self.cell().0);
        match aspect {
            Aspect::Ordinary => (x, y),
            Aspect::Turned => (w - x, y),
        }
    }
}

/// Ce qu'elle occupe en largeur dans une case étroite, de son côté `aspect` : [`SPAN`], ou
/// [`TURNED_SPAN`] (la première colonne, et celle qui suit la dernière).
pub fn span(aspect: Aspect) -> (u32, u32) {
    match aspect {
        Aspect::Ordinary => SPAN,
        Aspect::Turned => TURNED_SPAN,
    }
}

/// Un dessin : quelle planche, quelle case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub strip: Strip,
    pub index: u32,
}

/// Une planche lue n'a pas la taille attendue : ce n'est pas le bon fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongSize {
    pub expected: (u32, u32),
    pub found: (u32, u32),
}

/// Remet une bande horizontale (RGBA 8 bits, `strip.strip_size()`) en grille de
/// `strip.columns()` cases par ligne ; les cases manquantes de la dernière ligne restent
/// transparentes.
pub fn repack(strip: Strip, width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, WrongSize> {
    Layout::of(strip).repack(width, height, rgba)
}

/// Les pixels de la case `index` d'une planche remise en grille ([`repack`]), de taille
/// `strip.cell()`, par exemple pour faire le masque de clic d'un dessin. `None` si la grille n'a
/// pas la bonne taille ou si la case n'existe pas.
pub fn cell_pixels(strip: Strip, grid: &[u8], index: u32) -> Option<Vec<u8>> {
    Layout::of(strip).cell_pixels(grid, index)
}

/// Les dessins montrés d'une planche ([`Strip::step`]), dans la grille confiée à la carte
/// graphique : tous, depuis que ses boucles montrent chacun de leurs dessins ([`LOOP_HOLD`]) ; la
/// grille même de [`repack`] (sa boucle : 1 960 × 2 304 px).
pub fn shown(strip: Strip) -> Shown {
    Shown { full: Layout::of(strip), step: strip.step(), columns: strip.columns() }
}

impl Strip {
    /// Un dessin sur combien est montré : tous, ses boucles et ses clignements ([`LOOP_HOLD`])
    /// comme l'arrivée, le départ et l'éclat.
    pub fn step(self) -> u32 {
        1
    }
}

/// Une grille de dessins montrés ([`shown`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    full: Layout,
    step: u32,
    columns: u32,
}

impl Shown {
    pub(crate) fn new(full: Layout, step: u32, columns: u32) -> Self {
        Self { full, step, columns }
    }

    /// Combien de dessins elle garde.
    pub fn count(self) -> u32 {
        self.full.count.div_ceil(self.step)
    }

    /// Garde-t-elle tous les dessins, chacun à sa place dans la grille de [`repack`] ? Alors cette
    /// grille-là se confie telle quelle, sans être recopiée ([`Shown::pack`] la recopierait à
    /// l'identique).
    pub fn is_whole(self) -> bool {
        self.step == 1 && self.columns == self.full.columns
    }

    /// Sa taille, en pixels.
    pub fn grid_size(self) -> (u32, u32) {
        let (cw, ch) = self.full.cell;
        (cw * self.columns, ch * self.count().div_ceil(self.columns))
    }

    /// Le coin haut gauche du dessin n° `index` (de la planche) dans cette grille ; `None` s'il
    /// n'est jamais montré.
    pub fn origin(self, index: u32) -> Option<(u32, u32)> {
        let (cw, ch) = self.full.cell;
        let shown = index < self.full.count && index.is_multiple_of(self.step);
        let slot = index / self.step;
        shown.then_some((slot % self.columns * cw, slot / self.columns * ch))
    }

    /// La taille d'une case.
    pub fn cell(self) -> (u32, u32) {
        self.full.cell
    }

    /// Combien de dessins a la planche entière (montrés ou non).
    pub fn drawings(self) -> u32 {
        self.full.count
    }

    /// La taille de la planche telle qu'elle est téléchargée : une bande horizontale.
    pub fn strip_size(self) -> (u32, u32) {
        self.full.strip_size()
    }

    /// Cette grille, faite directement à partir de la bande telle qu'elle est téléchargée (RGBA 8
    /// bits, `width` × `height`), sans passer par la grille complète : de quoi n'avoir en mémoire,
    /// en route, que la bande et cette grille (pour les planches chargées à la demande, hors du
    /// thread principal). `Err` si la bande n'a pas la taille attendue.
    pub fn pack_strip(self, width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, WrongSize> {
        let expected = self.full.strip_size();
        if (width, height) != expected || rgba.len() != (width as usize) * (height as usize) * 4 {
            return Err(WrongSize { expected, found: (width, height) });
        }
        let (cw, ch) = self.full.cell;
        let (gw, gh) = self.grid_size();
        let mut packed = vec![0u8; (gw * gh * 4) as usize];
        let row = (cw * 4) as usize;
        for index in (0..self.full.count).step_by(self.step as usize) {
            let Some((px, py)) = self.origin(index) else { continue };
            for y in 0..ch {
                let from = ((y * width + index * cw) * 4) as usize;
                let to = (((py + y) * gw + px) * 4) as usize;
                packed[to..to + row].copy_from_slice(&rgba[from..from + row]);
            }
        }
        Ok(packed)
    }

    /// [`Shown::pack_strip`], la bande donnée et non prêtée : quand la grille garde tous ses
    /// dessins sans case vide (elle pèse alors exactement ce que pèse la bande), les cases sont
    /// rangées **dans la bande même**, sans une seconde allocation de sa taille, et c'est elle qui
    /// revient ; sinon (des dessins non montrés, ou une dernière ligne incomplète), la grille est
    /// faite à part, plus petite, et la bande lâchée. Pour ses planches chargées à la demande : une
    /// seule grande allocation à la fois.
    pub fn pack_strip_owned(self, width: u32, height: u32, mut rgba: Vec<u8>) -> Result<Vec<u8>, WrongSize> {
        let (gw, gh) = self.grid_size();
        let whole = self.step == 1 && u64::from(gw) * u64::from(gh) == u64::from(width) * u64::from(height);
        if !whole {
            return self.pack_strip(width, height, &rgba);
        }
        let expected = self.full.strip_size();
        if (width, height) != expected || rgba.len() != (width as usize) * (height as usize) * 4 {
            return Err(WrongSize { expected, found: (width, height) });
        }
        // la bande et la grille sont faites des mêmes morceaux : une ligne d'une case (`cw` pixels),
        // numérotés dans la bande ligne par ligne (`y * count + index`) ; chacun va à sa place dans la
        // grille, en suivant les cycles de cette permutation, un morceau de côté à la fois
        let (cw, ch) = self.full.cell;
        let count = self.full.count;
        let piece = (cw * 4) as usize;
        let to = |from: u32| {
            let (y, index) = (from / count, from % count);
            let (gx, gy) = (index % self.columns, index / self.columns);
            (gy * ch + y) * self.columns + gx
        };
        let pieces = ch * count;
        let mut placed = vec![false; pieces as usize];
        let mut carried = vec![0u8; piece];
        for start in 0..pieces {
            if placed[start as usize] {
                continue;
            }
            let at = start as usize * piece;
            carried.copy_from_slice(&rgba[at..at + piece]);
            let mut from = start;
            loop {
                let next = to(from);
                let at = next as usize * piece;
                rgba[at..at + piece].swap_with_slice(&mut carried);
                placed[next as usize] = true;
                if next == start {
                    break;
                }
                from = next;
            }
        }
        Ok(rgba)
    }

    /// Cette grille, faite à partir de la grille complète de la planche ([`repack`]) ; `None` si
    /// celle-ci n'a pas la bonne taille.
    pub fn pack(self, grid: &[u8]) -> Option<Vec<u8>> {
        let (fw, fh) = self.full.grid_size();
        if grid.len() != (fw * fh * 4) as usize {
            return None;
        }
        let (cw, ch) = self.full.cell;
        let (gw, gh) = self.grid_size();
        let mut packed = vec![0u8; (gw * gh * 4) as usize];
        let row = (cw * 4) as usize;
        for index in (0..self.full.count).step_by(self.step as usize) {
            let ((fx, fy), (px, py)) = (self.full.cell_origin(index), self.origin(index)?);
            for y in 0..ch {
                let from = (((fy + y) * fw + fx) * 4) as usize;
                let to = (((py + y) * gw + px) * 4) as usize;
                packed[to..to + row].copy_from_slice(&grid[from..from + row]);
            }
        }
        Some(packed)
    }
}

/// Le découpage d'une planche, commun aux poses assise et debout : la taille d'une case, le
/// nombre de dessins, et combien de cases par ligne une fois remise en grille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Layout {
    pub cell: (u32, u32),
    pub count: u32,
    pub columns: u32,
}

impl Layout {
    fn of(strip: Strip) -> Self {
        Self { cell: strip.cell(), count: strip.count(), columns: strip.columns() }
    }

    pub fn strip_size(self) -> (u32, u32) {
        (self.cell.0 * self.count, self.cell.1)
    }

    pub fn grid_size(self) -> (u32, u32) {
        (self.cell.0 * self.columns, self.cell.1 * self.count.div_ceil(self.columns))
    }

    pub fn cell_origin(self, index: u32) -> (u32, u32) {
        let index = index.min(self.count - 1);
        (index % self.columns * self.cell.0, index / self.columns * self.cell.1)
    }

    fn repack(self, width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, WrongSize> {
        let expected = self.strip_size();
        if (width, height) != expected || rgba.len() != (width * height * 4) as usize {
            return Err(WrongSize { expected, found: (width, height) });
        }
        let (cw, ch) = self.cell;
        let (gw, gh) = self.grid_size();
        let mut grid = vec![0u8; (gw * gh * 4) as usize];
        let row = (cw * 4) as usize;
        for index in 0..self.count {
            let (gx, gy) = self.cell_origin(index);
            for y in 0..ch {
                let from = ((y * width + index * cw) * 4) as usize;
                let to = (((gy + y) * gw + gx) * 4) as usize;
                grid[to..to + row].copy_from_slice(&rgba[from..from + row]);
            }
        }
        Ok(grid)
    }

    /// Les pixels d'une seule case d'une grille (RGBA 8 bits, ligne par ligne), par exemple pour en
    /// faire un `AlphaMask`. `None` si la grille n'a pas la taille de `grid_size`.
    fn cell_pixels(self, grid: &[u8], index: u32) -> Option<Vec<u8>> {
        let (gw, gh) = self.grid_size();
        if grid.len() != (gw * gh * 4) as usize || index >= self.count {
            return None;
        }
        let (cw, ch) = self.cell;
        let (gx, gy) = self.cell_origin(index);
        let row = (cw * 4) as usize;
        let mut cell = Vec::with_capacity(row * ch as usize);
        for y in 0..ch {
            let from = (((gy + y) * gw + gx) * 4) as usize;
            cell.extend_from_slice(&grid[from..from + row]);
        }
        Some(cell)
    }
}

/// Une boucle de 60 dessins : chacun, dans l'ordre, tenu [`LOOP_HOLD`] image.
fn looped(strip: Strip, cell: impl Fn(u32) -> Cell) -> Sheet<Cell> {
    let keys: Vec<(Cell, u32)> = (0..strip.count()).map(|i| (cell(i), LOOP_HOLD)).collect();
    Sheet::new(&keys)
}

/// Une suite jouée une fois : chaque dessin tenu [`HOLD`] images. Elle boucle comme toute
/// [`Sheet`] : à l'appelant de s'arrêter après `len()` images.
fn once(strip: Strip) -> Sheet<Cell> {
    let keys: Vec<(Cell, u32)> = (0..strip.count()).map(|index| (Cell { strip, index }, HOLD)).collect();
    Sheet::new(&keys)
}

/// Assise, en boucle. Avec `blink`, elle cligne des yeux au milieu du tour (les dessins 28 à 35
/// viennent du clignement) ; sans, les yeux restent ouverts. À l'appelant de choisir les tours où
/// elle cligne, pour qu'elle ne le fasse pas toutes les 2,5 s.
pub fn sitting(blink: bool) -> Sheet<Cell> {
    blinking(blink.then_some(Strip::PerchBlink))
}

/// Assise, en boucle, et elle cligne avec la variante glitchée de son clignement
/// ([`Strip::PerchBlinkGlitch`]), aux mêmes dessins.
pub fn sitting_glitchy() -> Sheet<Cell> {
    blinking(Some(Strip::PerchBlinkGlitch))
}

/// Sa boucle assise, les dessins 28 à 35 pris dans `blink` s'il y en a un.
fn blinking(blink: Option<Strip>) -> Sheet<Cell> {
    looped(Strip::Perch, |index| match blink {
        Some(strip) if (BLINK_FROM..BLINK_FROM + strip.count()).contains(&index) => {
            Cell { strip, index: index - BLINK_FROM }
        }
        _ => Cell { strip: Strip::Perch, index },
    })
}

/// Caressée, assise, elle ferme les yeux un moment : son clignement ([`Strip::PerchBlink`]) joué
/// jusqu'à son dessin le plus fermé ([`CLOSEST`]), chacun tenu une image, comme dans sa boucle
/// ([`LOOP_HOLD`]) ; celui-là tenu `hold` images ; puis le reste, qui les rouvre. Il commence sur le
/// dessin de son clignement qui remplace le dessin 28 de sa boucle, et finit sur celui du 35 : sa
/// boucle reprend au 36 ([`AFTER_BLINK`]). Rien d'autre que ses dessins, tenus.
pub fn shutting(hold: u32) -> Sheet<Cell> {
    let strip = Strip::PerchBlink;
    let keys: Vec<(Cell, u32)> = (0..strip.count())
        .map(|index| (Cell { strip, index }, if index == CLOSEST { hold } else { LOOP_HOLD }))
        .collect();
    Sheet::new(&keys)
}

/// Le dessin de sa boucle qui suit son clignement : le 36, assise comme allongée (leurs clignements,
/// de huit dessins, remplacent tous deux les dessins 28 à 35 ; vérifié plus bas).
pub const AFTER_BLINK: u32 = BLINK_FROM + 8;

/// Elle parle, assise : la même boucle que [`sitting`], image pour image ; on peut passer de
/// l'une à l'autre à n'importe quelle image sans saut.
pub fn talking() -> Sheet<Cell> {
    looped(Strip::PerchTalk, |index| Cell { strip: Strip::PerchTalk, index })
}

/// Elle se balance sur la musique, en boucle.
pub fn music() -> Sheet<Cell> {
    looped(Strip::PerchMusic, |index| Cell { strip: Strip::PerchMusic, index })
}

/// Elle apparaît sur le bord (une fois, 28 images : 1,17 s).
pub fn arriving() -> Sheet<Cell> {
    once(Strip::PerchArrive)
}

/// Elle s'efface du bord (une fois, 24 images : 1 s ; les deux dernières cases sont vides).
pub fn leaving() -> Sheet<Cell> {
    once(Strip::PerchLeave)
}

/// Son éclat, assise (une fois, 20 images : 0,83 s ; 15 dessins par seconde à l'origine, tenus en
/// deux ici, comme son arrivée). Il finit sur son dessin 0, d'où sa boucle repart.
pub fn glitching() -> Sheet<Cell> {
    once(Strip::PerchGlitch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::FRAME_RATE;

    #[test]
    fn strips_have_the_measured_sizes() {
        let sizes: Vec<(u32, u32)> = Strip::ALL.iter().map(|s| s.strip_size()).collect();
        assert_eq!(
            sizes,
            [
                (11760, 384),
                (1568, 384),
                (11760, 384),
                (11760, 384),
                (4032, 384),
                (3456, 384),
                (2880, 384),
                (1568, 384)
            ]
        );
        // les deux listes, sans rien de commun, font toutes les planches
        assert!(Strip::SET.iter().all(|strip| !Strip::EXTRA.contains(strip)));
        assert_eq!(Strip::SET.len() + Strip::EXTRA.len(), Strip::ALL.len());
    }

    #[test]
    fn grids_stay_small_and_hold_every_cell() {
        for strip in Strip::ALL {
            let (gw, gh) = strip.grid_size();
            assert!(gw <= 2304 && gh <= 2304, "{strip:?} : {gw} × {gh}");
            let (cw, ch) = strip.cell();
            let mut seen = std::collections::HashSet::new();
            for index in 0..strip.count() {
                let (x, y) = strip.cell_origin(index);
                assert!(x + cw <= gw && y + ch <= gh, "{strip:?} {index}");
                assert!(seen.insert((x, y)), "{strip:?} {index} : case déjà prise");
            }
        }
    }

    #[test]
    fn repack_moves_each_cell_into_its_place() {
        let strip = Strip::PerchArrive;
        let (w, h) = strip.strip_size();
        let (cw, _) = strip.cell();
        // chaque pixel porte le numéro de sa case
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [((i % w) / cw) as u8, 0, 0, 255]).collect();
        let grid = repack(strip, w, h, &rgba).unwrap();
        let (gw, gh) = strip.grid_size();
        assert_eq!(grid.len(), (gw * gh * 4) as usize);
        for index in 0..strip.count() {
            let (x, y) = strip.cell_origin(index);
            for (dx, dy) in [(0, 0), (cw - 1, CELL_HEIGHT - 1), (cw / 2, 100)] {
                let at = (((y + dy) * gw + x + dx) * 4) as usize;
                assert_eq!(grid[at..at + 4], [index as u8, 0, 0, 255], "case {index}");
            }
        }
    }

    #[test]
    fn cell_pixels_gives_back_the_cell_as_it_was_in_the_strip() {
        let strip = Strip::PerchBlink;
        let (w, h) = strip.strip_size();
        let (cw, ch) = strip.cell();
        // chaque pixel porte sa case et sa ligne
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [((i % w) / cw) as u8, (i / w) as u8, 0, 255]).collect();
        let grid = repack(strip, w, h, &rgba).unwrap();
        for index in 0..strip.count() {
            let cell = cell_pixels(strip, &grid, index).unwrap();
            assert_eq!(cell.len(), (cw * ch * 4) as usize);
            for y in [0, 100, ch - 1] {
                let at = ((y * cw + cw / 2) * 4) as usize;
                assert_eq!(cell[at..at + 2], [index as u8, y as u8], "case {index}, ligne {y}");
            }
        }
        assert!(cell_pixels(strip, &grid, strip.count()).is_none(), "une case de trop");
        assert!(cell_pixels(strip, &grid[4..], 0).is_none(), "une grille de la mauvaise taille");
    }

    #[test]
    fn repack_refuses_a_wrong_image() {
        let rgba = vec![0u8; 220 * 420 * 4];
        assert_eq!(
            repack(Strip::Perch, 220, 420, &rgba),
            Err(WrongSize { expected: (11760, 384), found: (220, 420) })
        );
        assert!(repack(Strip::PerchBlink, 1568, 384, &[0; 16]).is_err(), "trop peu d'octets");
    }

    #[test]
    fn the_seat_is_the_same_point_of_her_in_every_strip() {
        assert_eq!(Strip::Perch.seat(), (76, 266));
        assert_eq!(Strip::PerchArrive.seat(), (76 + 46, 266));
        assert_eq!(Strip::PerchGlitch.seat(), Strip::PerchArrive.seat());
        assert_eq!(Strip::PerchBlinkGlitch.seat(), Strip::Perch.seat());
        for strip in Strip::ALL {
            let (x, y) = strip.seat();
            let (w, h) = strip.cell();
            assert!(x < w && y < h);
            let uv = strip.seat_uv();
            assert!((uv.x * w as f32 - x as f32).abs() < 1e-3 && (uv.y * h as f32 - y as f32).abs() < 1e-3);
        }
        // ce qui pend et ce qui monte tient dans la case
        assert_eq!((HANG, HEADROOM), (114, 237));
        const { assert!(SEAT_Y + HANG <= CELL_HEIGHT && HEADROOM <= SEAT_Y) };
    }

    #[test]
    fn each_loop_shows_its_sixty_drawings_in_order_one_per_frame_in_two_and_a_half_seconds() {
        for (sheet, strip) in [
            (sitting(false), Strip::Perch),
            (sitting(true), Strip::Perch),
            (sitting_glitchy(), Strip::Perch),
            (talking(), Strip::PerchTalk),
            (music(), Strip::PerchMusic),
        ] {
            // un tour : 60 images, 2,5 s, comme avant
            assert_eq!(sheet.len(), 60);
            assert_eq!(sheet.len() as f64 / FRAME_RATE, 2.5);
            for frame in 0..60 {
                // à l'image `frame`, son dessin n° `frame` (ou la case du clignement qui le remplace)
                let cell = sheet.at(frame);
                let drawing = frame as u32;
                if cell.strip == strip {
                    assert_eq!(cell.index, drawing, "{strip:?}, image {frame}");
                } else {
                    assert!((BLINK_FROM..BLINK_FROM + 8).contains(&drawing), "{cell:?} à l'image {frame}");
                    assert_eq!(cell.index, drawing - BLINK_FROM, "{cell:?} à l'image {frame}");
                }
                // tenu une seule image : l'image suivante montre le dessin suivant
                assert_ne!(cell, sheet.at(frame + 1), "{strip:?}, image {frame}");
                // et le tour suivant, le même
                assert_eq!(cell, sheet.at(frame + 60), "{strip:?}, image {frame}");
            }
        }
    }

    #[test]
    fn she_blinks_only_where_her_artist_drew_it() {
        let open = sitting(false);
        let blink = sitting(true);
        let mut shut = 0;
        for frame in 0..60 {
            let (o, b) = (open.at(frame), blink.at(frame));
            let drawing = frame as u32;
            assert_eq!(o, Cell { strip: Strip::Perch, index: drawing });
            if (28..36).contains(&drawing) {
                assert_eq!(b, Cell { strip: Strip::PerchBlink, index: drawing - 28 });
                // cases 1 à 6 : yeux fermés
                shut += u32::from((1..7).contains(&b.index));
            } else {
                assert_eq!(b, o);
            }
        }
        // ses yeux fermés 6 images, 0,25 s, comme quand ses cases 2, 4 et 6 étaient tenues deux images
        assert_eq!(shut, 6);
    }

    #[test]
    fn her_glitchy_blink_takes_the_same_drawings() {
        let (blink, glitchy) = (sitting(true), sitting_glitchy());
        for frame in 0..60 {
            let (b, g) = (blink.at(frame), glitchy.at(frame));
            assert_eq!(b.index, g.index, "image {frame}");
            let expected = if b.strip == Strip::PerchBlink { Strip::PerchBlinkGlitch } else { b.strip };
            assert_eq!(g.strip, expected, "image {frame}");
        }
        let glitch = glitching();
        assert_eq!(glitch.len(), 20);
        assert_eq!(glitch.at(19), Cell { strip: Strip::PerchGlitch, index: 9 });
    }

    #[test]
    fn talking_keeps_the_same_drawing_number() {
        let (sit, talk) = (sitting(false), talking());
        for frame in 0..120 {
            assert_eq!(sit.at(frame).index, talk.at(frame).index);
            assert_eq!(talk.at(frame).strip, Strip::PerchTalk);
        }
    }

    #[test]
    fn arriving_and_leaving_play_every_drawing_once() {
        let (arrive, leave) = (arriving(), leaving());
        assert_eq!((arrive.len(), leave.len()), (28, 24));
        assert_eq!(arrive.at(0), Cell { strip: Strip::PerchArrive, index: 0 });
        assert_eq!(arrive.at(27), Cell { strip: Strip::PerchArrive, index: 13 });
        assert_eq!(leave.at(23), Cell { strip: Strip::PerchLeave, index: 11 });
    }

    #[test]
    fn every_drawing_is_given_to_the_graphics_card_and_every_one_shown_is_there() {
        // chaque dessin que ses feuilles d'exposition montrent est dans la grille confiée
        for sheet in [
            sitting(true),
            sitting(false),
            sitting_glitchy(),
            talking(),
            music(),
            arriving(),
            leaving(),
            glitching(),
        ] {
            for frame in 0..sheet.len() {
                let cell = sheet.at(frame);
                assert!(shown(cell.strip).origin(cell.index).is_some(), "{cell:?}");
            }
        }
        for strip in Strip::ALL {
            let grid = shown(strip);
            let (gw, gh) = grid.grid_size();
            assert!(gw <= 2304 && gh <= 2304, "{strip:?} : {gw} × {gh}");
            let (cw, ch) = strip.cell();
            let mut seen = std::collections::HashSet::new();
            for index in (0..strip.count()).filter_map(|index| grid.origin(index)) {
                assert!(index.0 + cw <= gw && index.1 + ch <= gh && seen.insert(index), "{strip:?}");
            }
            // tous ses dessins, à leur place dans la grille de `repack` : la grille entière
            assert_eq!((seen.len() as u32, grid.count()), (strip.count(), strip.count()), "{strip:?}");
            assert_eq!(grid.grid_size(), strip.grid_size(), "{strip:?}");
            for index in 0..strip.count() {
                assert_eq!(grid.origin(index), Some(strip.cell_origin(index)), "{strip:?} {index}");
            }
            assert_eq!(grid.origin(strip.count()), None, "{strip:?} : une case de trop");
            assert!(grid.is_whole(), "{strip:?} : confiée telle quelle");
        }
        assert_eq!(shown(Strip::Perch).grid_size(), (1960, 2304));
        assert_eq!(shown(Strip::PerchBlink).grid_size(), (1568, 384));
        // ce que sa pose assise pèse sur la carte graphique (RGBA 8 bits), toutes ses planches :
        // 74,9 Mo (45,4 quand ses boucles et ses clignements ne montraient qu'un dessin sur deux) ;
        // une hausse se voit ici
        let bytes: u64 = Strip::ALL
            .iter()
            .map(|&strip| shown(strip).grid_size())
            .map(|(w, h)| u64::from(w) * u64::from(h) * 4)
            .sum();
        assert_eq!(bytes, 74_932_224);

        // chaque dessin est à sa place, ses pixels intacts
        let strip = Strip::PerchBlink;
        let (w, h) = strip.strip_size();
        let (cw, _) = strip.cell();
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [((i % w) / cw) as u8, 7, 0, 255]).collect();
        let grid = repack(strip, w, h, &rgba).unwrap();
        let shown = shown(strip);
        let packed = shown.pack(&grid).expect("la bonne taille");
        let (gw, _) = shown.grid_size();
        for index in 0..strip.count() {
            let (x, y) = shown.origin(index).unwrap();
            let at = (((y + 100) * gw + x + 5) * 4) as usize;
            assert_eq!(packed[at..at + 4], [index as u8, 7, 0, 255], "dessin {index}");
        }
        assert!(shown.pack(&grid[4..]).is_none(), "une grille de la mauvaise taille");
    }

    #[test]
    fn packing_straight_from_the_strip_gives_the_same_grid() {
        for strip in Strip::ALL {
            let (w, h) = strip.strip_size();
            let (cw, _) = strip.cell();
            // chaque pixel porte sa case et sa colonne dans la case
            let rgba: Vec<u8> = (0..w * h)
                .flat_map(|i| [((i % w) / cw) as u8, (i % w % cw) as u8, (i / w % 256) as u8, 255])
                .collect();
            let grid = repack(strip, w, h, &rgba).unwrap();
            let shown = shown(strip);
            assert_eq!(shown.pack_strip(w, h, &rgba), Ok(shown.pack(&grid).unwrap()), "{strip:?}");
            assert_eq!(
                (shown.cell(), shown.drawings(), shown.strip_size()),
                (strip.cell(), strip.count(), (w, h))
            );
        }
        let shown = shown(Strip::Perch);
        assert_eq!(
            shown.pack_strip(220, 420, &vec![0; 220 * 420 * 4]),
            Err(WrongSize { expected: (11760, 384), found: (220, 420) })
        );
        assert!(shown.pack_strip(11760, 384, &[0; 16]).is_err(), "trop peu d'octets");
    }

    /// Rangée dans la bande même : la même grille que `pack_strip`, sans seconde allocation quand
    /// elle garde tous les dessins sans case vide ; faite à part sinon.
    #[test]
    fn packing_inside_the_strip_gives_the_same_grid_without_a_second_allocation() {
        // (cases, dessins, colonnes, un sur combien) : comme sa boucle allongée (60 en 6 colonnes),
        // son clignement (8 en 4), une dernière ligne incomplète (13 en 7), son sommeil (un sur 3)
        for (count, columns, step, in_place) in
            [(60, 6, 1, true), (8, 4, 1, true), (10, 5, 1, true), (13, 7, 1, false), (60, 5, 3, false)]
        {
            let full = Layout { cell: (5, 3), count, columns: count };
            let shown = Shown::new(full, step, columns);
            let (w, h) = full.strip_size();
            let rgba: Vec<u8> = (0..w * h)
                .flat_map(|i| [((i % w) / 5) as u8, (i % w % 5) as u8, (i / w) as u8, 255])
                .collect();
            let expected = shown.pack_strip(w, h, &rgba).unwrap();
            let address = rgba.as_ptr();
            let packed = shown.pack_strip_owned(w, h, rgba).unwrap();
            assert_eq!(packed, expected, "{count} en {columns}, un sur {step}");
            assert_eq!(packed.as_ptr() == address, in_place, "{count} en {columns}, un sur {step}");
        }
        // les vraies tailles de sa boucle allongée
        let full = Layout { cell: (372, 250), count: 60, columns: 60 };
        let shown = Shown::new(full, 1, 6);
        let (w, h) = full.strip_size();
        let rgba: Vec<u8> =
            (0..w * h).flat_map(|i| [((i % w) / 372) as u8, (i % w % 372) as u8, 0, 255]).collect();
        let expected = shown.pack_strip(w, h, &rgba).unwrap();
        assert_eq!(shown.pack_strip_owned(w, h, rgba), Ok(expected));
        // une bande de la mauvaise taille : refusée
        assert_eq!(
            shown.pack_strip_owned(220, 420, vec![0; 220 * 420 * 4]),
            Err(WrongSize { expected: (22320, 250), found: (220, 420) })
        );
        assert!(shown.pack_strip_owned(22320, 250, vec![0; 16]).is_err(), "trop peu d'octets");
    }

    /// Ses planches ne montrent plus toutes leurs dessins : son sommeil allongée, un sur trois
    /// (`lie::SLEEP_STEP`). Une petite planche d'essai, de même : seuls les dessins montrés sont
    /// gardés, chacun à sa place, ses pixels intacts, depuis la bande comme depuis la grille.
    #[test]
    fn a_grid_of_one_drawing_in_three_keeps_each_drawing_shown_whole() {
        let full = Layout { cell: (4, 3), count: 10, columns: 5 };
        let shown = Shown::new(full, 3, 2);
        // les dessins 0, 3, 6 et 9 : deux lignes de deux
        assert_eq!((shown.count(), shown.grid_size()), (4, (8, 6)));
        assert!(!shown.is_whole() && Shown::new(full, 1, full.columns).is_whole());
        assert!(!Shown::new(full, 1, 2).is_whole(), "tous, mais pas à leur place");
        let (w, h) = full.strip_size();
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [((i % w) / 4) as u8, (i / w) as u8, 9, 255]).collect();
        let grid = full.repack(w, h, &rgba).unwrap();
        let packed = shown.pack_strip(w, h, &rgba).expect("la bonne taille");
        assert_eq!(shown.pack(&grid), Some(packed.clone()));
        for index in 0..10 {
            let Some((x, y)) = shown.origin(index) else {
                assert!(!index.is_multiple_of(3), "le dessin {index} est montré");
                continue;
            };
            assert!(index.is_multiple_of(3), "le dessin {index} n'est pas montré");
            for (dx, dy) in [(0, 0), (3, 2), (1, 1)] {
                let at = (((y + dy) * 8 + x + dx) * 4) as usize;
                assert_eq!(packed[at..at + 4], [index as u8, dy as u8, 9, 255], "dessin {index}");
            }
        }
    }

    #[test]
    fn every_cell_exists() {
        for sheet in [
            sitting(true),
            sitting_glitchy(),
            talking(),
            music(),
            arriving(),
            leaving(),
            glitching(),
            shutting(24),
        ] {
            for frame in 0..sheet.len() {
                let cell = sheet.at(frame);
                assert!(cell.index < cell.strip.count(), "{cell:?}");
            }
        }
    }

    /// Caressée, elle ferme les yeux : chacun des dessins de son clignement, dans l'ordre, une image
    /// chacun, sauf le plus fermé, tenu ; jamais un autre dessin.
    #[test]
    fn caressed_she_closes_her_eyes_with_her_blink_and_holds_the_most_closed_drawing() {
        let sheet = shutting(24);
        assert_eq!(sheet.len(), u64::from(Strip::PerchBlink.count() - 1) + 24);
        let played: Vec<Cell> = (0..sheet.len()).map(|frame| sheet.at(frame)).collect();
        assert!(played.iter().all(|cell| cell.strip == Strip::PerchBlink));
        let mut expected = Vec::new();
        for index in 0..Strip::PerchBlink.count() {
            let hold = if index == CLOSEST { 24 } else { LOOP_HOLD };
            expected.extend(std::iter::repeat_n(Cell { strip: Strip::PerchBlink, index }, hold as usize));
        }
        assert_eq!(played, expected);
        // ses yeux fermés : de ses dessins fermés, et sa boucle reprend après son clignement
        assert!((1..=6).contains(&CLOSEST));
        assert_eq!(AFTER_BLINK, BLINK_FROM + Strip::PerchBlink.count());
        assert_eq!(AFTER_BLINK, lie::BLINK_FROM + lie::Strip::LieBlink.count());
        // un seul dessin tenu : 0 ou 1 image compte pour une
        assert_eq!(shutting(1).len(), u64::from(Strip::PerchBlink.count()));
    }

    /// Le lot 7 : son côté tourné, les noms de ses planches, et le miroir de ce qui est mesuré.
    #[test]
    fn her_turned_side_reads_the_flipped_sheets_and_mirrors_what_is_measured() {
        assert_eq!(Aspect::Ordinary.file("perch.png"), "perch.png");
        assert_eq!(Aspect::Turned.file("perch.png"), "perch_flipped.png");
        assert_eq!(Aspect::Turned.file("capri/stand/idle_blink.png"), "capri/stand/idle_blink_flipped.png");
        assert_eq!(Aspect::default(), Aspect::Ordinary);
        assert_eq!(Aspect::ALL.map(Aspect::index), [0, 1]);
        assert_eq!(Aspect::Turned.other(), Aspect::Ordinary);
        // un point continu, et des colonnes
        assert_eq!(Aspect::Turned.x(76.0, NARROW), 120.0);
        assert_eq!(Aspect::Ordinary.x(76.0, NARROW), 76.0);
        assert_eq!(Aspect::Turned.columns(REST, NARROW), (53, 185));
        assert_eq!(Aspect::Turned.columns((HAIR.0.0, HAIR.1.0), NARROW), (14, 158));
        // son point posé tourné : le même point d'elle, dans ses cases étroites et larges
        for strip in Strip::ALL {
            let ((x, y), (tx, ty)) = (strip.seat(), strip.seat_on(Aspect::Turned));
            assert_eq!((tx, ty), (strip.cell().0 - x, y), "{strip:?}");
            assert_eq!(strip.seat_on(Aspect::Ordinary), strip.seat());
        }
        // sa largeur tournée, mesurée : deux colonnes de plus que le miroir, à droite
        assert_eq!(span(Aspect::Ordinary), SPAN);
        assert_eq!((NARROW - SPAN.1, NARROW - SPAN.0), (3, 189));
        assert_eq!(span(Aspect::Turned), (3, 191));
    }

    /// Retourner une planche retourne chacune de ses cases, et rien d'autre ; deux fois, elle est
    /// telle qu'avant ; une bande qui n'a pas la taille dite reste telle quelle.
    #[test]
    fn mirroring_turns_each_cell_over_in_place() {
        let (cell, count, height) = (5u32, 3u32, 2u32);
        let width = cell * count;
        // chaque pixel porte sa case, sa colonne dans la case et sa ligne
        let strip: Vec<u8> = (0..width * height)
            .flat_map(|i| [((i % width) / cell) as u8, (i % width % cell) as u8, (i / width) as u8, 255])
            .collect();
        let mut turned = strip.clone();
        assert!(mirror_cells(&mut turned, width, height, cell));
        for y in 0..height {
            for x in 0..width {
                let at = ((y * width + x) * 4) as usize;
                assert_eq!(
                    turned[at..at + 4],
                    [(x / cell) as u8, (cell - 1 - x % cell) as u8, y as u8, 255],
                    "({x}, {y})"
                );
            }
        }
        assert!(mirror_cells(&mut turned, width, height, cell));
        assert_eq!(turned, strip, "deux fois : telle qu'avant");
        // de mauvaises tailles : rien ne change
        let mut same = strip.clone();
        assert!(!mirror_cells(&mut same, width + 1, height, cell));
        assert!(!mirror_cells(&mut same, width, height, 4));
        assert!(!mirror_cells(&mut same, width, height, 0));
        assert_eq!(same, strip);
        // une case de largeur impaire : sa colonne du milieu reste à sa place
        let mut odd = vec![0u8, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3];
        assert!(mirror_cells(&mut odd, 3, 1, 3));
        assert_eq!(odd, [0, 0, 0, 3, 0, 0, 0, 2, 0, 0, 0, 1]);
    }
}
