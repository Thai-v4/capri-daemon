//! Ce que la fenêtre de réglages montre d'elle : son portrait, en tête de la barre latérale, et
//! sa couleur, pour la rubrique choisie et les boutons principaux. La fenêtre
//! (`capri_platform::SettingsWindow`) ne sait pas de qui ils sont : elle reçoit des pixels et une
//! couleur (`capri_core::form`).
//!
//! **Son portrait** est un recadrage d'une image que l'app lit déjà, rien d'autre : jamais
//! retourné, jamais généré, jamais modifié autrement, jamais écrit sur le disque, et aucun fichier
//! de plus (la liste des images ne change pas). D'abord le premier dessin de son clignement debout
//! (`stand/idle_blink.png`, les yeux ouverts : le dessin 24 de sa boucle), autour de sa tête ; à
//! défaut, son dessin d'avant (`capri-cutout.png`), autour de sa tête aussi ; sans l'un ni l'autre,
//! pas de portrait, et rien d'autre ne change. Il est lu à l'ouverture de la fenêtre (une petite
//! planche), pas au lancement.
//!
//! **Sa couleur** est le violet de ses doubles, mesuré sur ses dessins
//! (`capri_core::intro::glitch::VIOLET`).

use std::path::Path;
use std::sync::Arc;

use capri_core::form::{Form, Pixels, Rgb};
use capri_core::intro::glitch::VIOLET;
use capri_core::sheets::stand;

/// Sa couleur d'accent.
pub const ACCENT: Rgb = Rgb { r: VIOLET[0], g: VIOLET[1], b: VIOLET[2] };

/// Le carré de son portrait dans la première case de son clignement debout, en pixels de la
/// planche : centré sur ses yeux (`stand::EYES`) de côté, ses yeux un peu au-dessus du milieu
/// (`EYES_AT` du haut), de `STAND_SIDE` de côté (son visage et le bas de ses cheveux).
pub const STAND_SQUARE: Square = {
    let ((left, top), (right, bottom)) = stand::EYES;
    let (x, y) = ((left + right).div_ceil(2), (top + bottom).div_ceil(2));
    Square { x: x - STAND_SIDE / 2, y: y - STAND_SIDE * EYES_AT / 100, side: STAND_SIDE }
};
/// Le côté de son portrait dans sa pose debout, et la hauteur de ses yeux, en centièmes du côté
/// depuis le haut : choisis à l'œil sur la planche, le 9 décembre 2026.
const STAND_SIDE: u32 = 84;
const EYES_AT: u32 = 45;

/// Le carré de son portrait dans son dessin d'avant (220 × 420 px), autour de son visage (vers
/// (127, 130)), choisi à l'œil sur l'image de même.
pub const CUTOUT_SQUARE: Square = Square { x: 77, y: 84, side: 100 };

/// Un carré dans une image, en pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    pub x: u32,
    pub y: u32,
    pub side: u32,
}

/// Le formulaire, avec son portrait (s'il y en a un) et sa couleur.
pub fn dress(mut form: Form, portrait: Option<&Arc<Pixels>>) -> Form {
    form.portrait = portrait.cloned();
    form.accent = Some(ACCENT);
    form
}

/// Son portrait, lu dans son dossier d'images ; `None` sans image lisible.
pub fn portrait() -> Option<Arc<Pixels>> {
    portrait_in(&crate::assets::assets_dir()?).map(Arc::new)
}

fn portrait_in(dir: &Path) -> Option<Pixels> {
    let blink = dir.join(stand::DIR).join(stand::Strip::StandBlink.file());
    read_square(&blink, STAND_SQUARE)
        .or_else(|| read_square(&dir.join("capri/capri-cutout.png"), CUTOUT_SQUARE))
}

fn read_square(path: &Path, square: Square) -> Option<Pixels> {
    let image = image::open(path).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    crop(width, height, image.as_raw(), square)
}

/// Les pixels de ce carré d'une image RGBA 8 bits de `width × height`, tels quels ; `None` s'il en
/// dépasse, ou si `rgba` n'a pas la taille de l'image.
pub fn crop(width: u32, height: u32, rgba: &[u8], square: Square) -> Option<Pixels> {
    let (w, h) = (width as usize, height as usize);
    if rgba.len() != w.checked_mul(h)?.checked_mul(4)? || square.side == 0 {
        return None;
    }
    if square.x.checked_add(square.side)? > width || square.y.checked_add(square.side)? > height {
        return None;
    }
    let side = square.side as usize;
    let mut out = Vec::with_capacity(side * side * 4);
    for row in square.y as usize..square.y as usize + side {
        let start = (row * w + square.x as usize) * 4;
        out.extend_from_slice(&rgba[start..start + side * 4]);
    }
    Pixels::new(square.side, square.side, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crop_keeps_the_pixels_as_they_are() {
        // une image de 3 × 2 dont chaque pixel dit sa place
        let rgba: Vec<u8> = (0..6u8).flat_map(|n| [n, n, n, 255]).collect();
        let square = crop(3, 2, &rgba, Square { x: 1, y: 0, side: 2 }).expect("dans l'image");
        assert_eq!(square.rgba(), [1, 1, 1, 255, 2, 2, 2, 255, 4, 4, 4, 255, 5, 5, 5, 255]);
        assert!(crop(3, 2, &rgba, Square { x: 2, y: 0, side: 2 }).is_none(), "il dépasse à droite");
        assert!(crop(3, 2, &rgba, Square { x: 0, y: 1, side: 2 }).is_none(), "il dépasse en bas");
        assert!(
            crop(3, 2, &rgba[..20], Square { x: 0, y: 0, side: 1 }).is_none(),
            "pas la taille de l'image"
        );
        assert!(crop(3, 2, &rgba, Square { x: 0, y: 0, side: 0 }).is_none());
    }

    #[test]
    fn her_portrait_squares_lie_inside_her_drawings_around_her_head() {
        // dans une case de sa pose debout, ses yeux dedans
        let (cell_width, cell_height) = stand::Strip::StandBlink.cell();
        let square = STAND_SQUARE;
        assert!(square.x + square.side <= cell_width && square.y + square.side <= cell_height, "{square:?}");
        let ((left, top), (right, bottom)) = stand::EYES;
        assert!(square.x <= left && right < square.x + square.side, "{square:?}");
        assert!(square.y <= top && bottom < square.y + square.side, "{square:?}");
        // dans son dessin d'avant
        const {
            assert!(
                CUTOUT_SQUARE.x + CUTOUT_SQUARE.side <= 220 && CUTOUT_SQUARE.y + CUTOUT_SQUARE.side <= 420
            )
        };
    }

    #[test]
    fn the_form_gets_her_portrait_and_her_colour() {
        let pixels = Arc::new(Pixels::new(1, 1, vec![1, 2, 3, 4]).expect("un pixel"));
        let form = dress(Form::default(), Some(&pixels));
        assert_eq!(form.portrait.as_deref(), Some(&*pixels));
        assert_eq!(form.accent, Some(Rgb { r: 122, g: 57, b: 252 }));
        assert!(dress(Form::default(), None).portrait.is_none());
    }

    /// Avec ses vraies images (`CAPRI_ASSETS`), son portrait vient de sa pose debout, au carré ;
    /// sautée sans elles.
    #[test]
    fn her_real_portrait_comes_from_her_standing_drawing() {
        let Some(dir) = std::env::var_os("CAPRI_ASSETS").map(std::path::PathBuf::from) else { return };
        if !dir.join(stand::DIR).join(stand::Strip::StandBlink.file()).is_file() {
            return;
        }
        let portrait = portrait_in(&dir).expect("son portrait");
        assert_eq!((portrait.width(), portrait.height()), (STAND_SQUARE.side, STAND_SQUARE.side));
        assert!(portrait.rgba().chunks(4).any(|pixel| pixel[3] > 0), "pas un carré vide");
    }
}
