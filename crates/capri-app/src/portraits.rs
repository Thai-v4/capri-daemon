//! Pour regarder ce qu'elle dessine, sans écran ni fenêtre : de vraies images de chaque pose,
//! rendues par la vraie carte graphique avec les vraies planches, par le même code que l'app
//! (`figure::Figure`, `capri_core::look`, `capri_render::Offscreen`), sur un faux bureau où une
//! fenêtre est un rectangle clair.
//!
//! À lancer à la main, en version optimisée (lire les planches est lent sinon) :
//! `CAPRI_PORTRAITS_DIR=/tmp/portraits cargo test --release -p capri-app portraits -- --ignored`
//!
//! Ce que ces images ne montrent pas : le mouvement (sauf image par image), le suivi d'une vraie
//! fenêtre, la musique réelle.
//!
//! Le film de ses intros, « de tout près », avec et sans son glitch, et toute la suite (le film puis
//! chaque entrée, et leur raccord), sur un faux écran de MacBook Pro (`intro_portraits`) ;
//! `intro_played_for_real` le joue à 24 i/s par le code de l'app et dit ce qu'il a montré et ce
//! qu'il a pesé. Ses entrées, et « se matérialise » (`act_intro_portraits`), sur un faux écran de
//! MacBook Pro, image par image. Ses gestes (`gesture_portraits`) : tenue en l'air, sa
//! mèche et le curseur marqués ; lancée ; elle se relève ; elle sourit ; elle marche ; son éclat
//! assise ; ses clignements glitchés. Son repos (`rest_portraits`) : elle s'allonge, allongée
//! (clignement, parole), endormie, elle se rassoit, son départ allongée, la superposition de sa
//! pose assise et de sa pose allongée sur le même bord ; debout, elle s'endort et se réveille.
//! `rest_weighed_for_real` charge ses planches de repos comme l'app (son thread, la carte
//! graphique) et dit ce qu'elles pèsent, avant, pendant, après. Elle guette (`lurk_portraits`) :
//! derrière le côté gauche et le côté droit d'une fenêtre, sa bouche ouverte, ses clignements
//! (glitché compris), sa glissade image par image, et, en croix, ce que voit son bandeau (le haut
//! du milieu de ce qu'elle occupe) et ce qui l'attrape ; depuis les bords de l'écran
//! (`edge_portraits`) : au bord gauche et au bord droit d'un écran entouré de clair (rien d'elle ne
//! doit s'y dessiner), sa barre des menus en haut, de même, à ses quatre tailles, avec ce qui se voit
//! d'elle (en bleu) et là où le curseur la rend timide (en jaune). Sa téléportation
//! (`teleport_portraits`) : debout, assise, et avec son dessin d'avant, chaque dessin du glitch qui
//! la défait là où elle est, puis qui la refait là où elle va. Ses boucles, chacun de leurs dessins
//! (`loop_portraits`) : assise, qui parle, en musique, debout, guettant, allongée, qui parle, un
//! tour image par image, vérifié sans décalage d'une image à la suivante, et douze images de suite
//! de chacune. `her_largest_grids_are_accepted_here_and_refused_she_does_without` : ses plus
//! grandes grilles devant la carte graphique de cette machine, puis devant une limite plus petite.
//! Son élan (`momentum_portraits`, le lot 12) : penchée en vol, vers la gauche et vers la droite, à
//! plusieurs vitesses, avec sa planche en l'air et avec son dessin d'avant ; lancée contre le bord
//! gauche de l'écran, avant le lot puis avec son élan ; et les dix inclinaisons de son balancement.
//!
//! On la caresse (`caress_portraits`, le lot 15) : la zone de ses cheveux en jaune, debout, penchée
//! en vol, assise, allongée ; sa réaction, debout (son sourire), assise et allongée (chacun des dessins
//! joués de son clignement, le plus fermé tenu une seconde), et leurs visages agrandis.
//!
//! Ces images la montrent arrêtée image par image : son élan y est toujours rejoint
//! (`Capri::settle_tilt`), comme elle le serait un instant plus tard ; en vol, penchée de tout ce que
//! sa vitesse demande, et en flottant, de son balancement.

use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::sync::RwLockWriteGuard;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use std::time::Instant;

use capri_core::look::{Drawing, Picture};
use capri_core::perch::{Perch, Spot};
use capri_core::sheets::{self, stand};
use capri_core::{Capri, Rect, Vec2};
use capri_render::{Crop, ImageId, Keep, Offscreen, SpriteDraw, SpriteImage, Tint, Turn};

use crate::assets;
use crate::figure::Figure;

/// Les essais qui pèsent le processus entier ([`footprint`] : `launch_weighed_for_real`,
/// `rest_weighed_for_real`) ne tournent jamais en même temps qu'un autre portrait, qui grossirait
/// leur mesure (des centaines de Mo, le 30 novembre 2026) : chaque portrait prend ce verrou en
/// lecture, eux en écriture. Un portrait qui échoue ne le laisse pas inutilisable (`into_inner`).
static WEIGHING: RwLock<()> = RwLock::new(());

/// Un portrait : en même temps que les autres, jamais pendant une pesée.
fn together() -> RwLockReadGuard<'static, ()> {
    WEIGHING.read().unwrap_or_else(PoisonError::into_inner)
}

/// Une pesée : seule.
#[cfg(target_os = "macos")]
fn alone() -> RwLockWriteGuard<'static, ()> {
    WEIGHING.write().unwrap_or_else(PoisonError::into_inner)
}

/// Sa hauteur debout à la taille d'origine sur un écran Retina : 300 points, 600 pixels.
const HEIGHT: f32 = 600.0;
/// Le faux bureau, une fenêtre, et sa barre de titre.
const DESK: [u8; 4] = [38, 44, 62, 255];
const WINDOW: [u8; 4] = [236, 238, 242, 255];
const TITLE: [u8; 4] = [214, 216, 222, 255];
/// Les repères tracés sur les superpositions : la ligne de ses pieds, le haut de ses cheveux ; et,
/// tenue en l'air, le curseur (en jaune) et sa mèche (le point bleu).
const FEET_MARK: [u8; 4] = [255, 64, 64, 255];
const TOP_MARK: [u8; 4] = [64, 200, 255, 255];
const CURSOR_MARK: [u8; 4] = [255, 220, 0, 255];

/// Un pinceau : de quoi peindre des rectangles pleins avec le même rendu qu'elle.
struct Scene {
    offscreen: Offscreen,
    figure: Figure,
    desk: ImageId,
    window: ImageId,
    title: ImageId,
    feet_mark: ImageId,
    top_mark: ImageId,
    cursor_mark: ImageId,
    size: (u32, u32),
}

impl Scene {
    fn new(size: (u32, u32), height: f32) -> Scene {
        Self::dressed(size, height, true)
    }

    /// Avec ses planches (`sheets`), ou son dessin d'avant seulement.
    fn dressed(size: (u32, u32), height: f32, sheets: bool) -> Scene {
        let started = Instant::now();
        let sprite = assets::load_sprite().expect("son dessin d'avant");
        let stand = assets::stand::load().filter(|_| sheets);
        let perch = assets::perch::load().filter(|_| sheets);
        let life = assets::life::load().filter(|_| sheets);
        println!(
            "planches lues en {} ms : debout {}, assise {}, vie {}",
            started.elapsed().as_millis(),
            stand.is_some(),
            perch.is_some(),
            life.is_some()
        );
        let mut offscreen = Offscreen::new(size.0, size.1).expect("une carte graphique");
        let figure = Figure::new(sprite, stand, perch, life, height, |image| offscreen.add_image(image))
            .expect("confiées");
        println!("mémoire graphique : {:.1} Mo", offscreen.image_bytes() as f64 / 1_000_000.0);
        let mut plain = |color: [u8; 4]| {
            offscreen.add_image(SpriteImage { width: 1, height: 1, rgba: &color }).expect("une couleur")
        };
        let (desk, window, title) = (plain(DESK), plain(WINDOW), plain(TITLE));
        let (feet_mark, top_mark, cursor_mark) = (plain(FEET_MARK), plain(TOP_MARK), plain(CURSOR_MARK));
        Scene { offscreen, figure, desk, window, title, feet_mark, top_mark, cursor_mark, size }
    }

    fn rect(id: ImageId, rect: Rect) -> (ImageId, SpriteDraw) {
        (
            id,
            SpriteDraw {
                min: [rect.min.x, rect.min.y],
                size: [rect.size.x, rect.size.y],
                ghost: [0.0, 0.0],
                ghost_strength: 0.0,
                boil_seed: 0,
                boil: 0.0,
                opacity: 1.0,
                crop: Crop::WHOLE,
                tint: Tint::NONE,
                turn: Turn::NONE,
                keep: Keep::ALL,
            },
        )
    }

    /// Rend le bureau, la fenêtre `window` (si elle est là) et ce qu'elle montre ; rend des pixels
    /// opaques.
    fn render(&mut self, window: Option<Rect>, pictures: &[Picture]) -> Vec<u8> {
        let (w, h) = self.size;
        let mut layers = vec![Self::rect(self.desk, Rect::new(Vec2::ZERO, Vec2::new(w as f32, h as f32)))];
        if let Some(window) = window {
            layers.push(Self::rect(self.window, window));
            layers.push(Self::rect(self.title, Rect::new(window.min, Vec2::new(window.size.x, 56.0))));
        }
        let screen = Rect::new(Vec2::ZERO, Vec2::new(w as f32, h as f32));
        for picture in pictures {
            layers.extend(self.figure.layers(picture, screen));
        }
        self.offscreen.render(&layers, None).expect("rendue")
    }
}

/// Elle va jusqu'à l'image `frame`, et ce qu'elle dessine alors : arrêtée là, son inclinaison telle
/// qu'elle serait un instant plus tard (son élan rejoint, `Capri::settle_tilt`).
fn step(scene: &mut Scene, c: &mut Capri, frame: u64) -> Picture {
    c.step(0.0, frame);
    scene.figure.look.update(c, frame, false, false);
    c.settle_tilt();
    scene.figure.look.picture(c)
}

/// Capri telle que l'app la crée, à `feet` (ses pieds debout).
fn capri(figure: &Figure, screen: (u32, u32), feet: Vec2) -> Capri {
    let look = &figure.look;
    let bounds = Rect::new(Vec2::ZERO, Vec2::new(screen.0 as f32, screen.1 as f32));
    let size = look.standing_size();
    let feet_uv = look.standing_feet();
    let mut capri = Capri::new(size, bounds, feet - Vec2::new(size.x * feet_uv.x, size.y * feet_uv.y));
    capri.set_feet(feet_uv);
    capri.set_build(look.build());
    capri.set_leave_frames(look.leave_frames());
    capri
}

fn save(dir: &Path, name: &str, rgba: &[u8], size: (u32, u32)) {
    let path = dir.join(name);
    image::save_buffer(&path, rgba, size.0, size.1, image::ExtendedColorType::Rgba8).expect("écrite");
    println!("{}", path.display());
}

/// Un morceau d'une image : le rectangle de `size` pixels au coin haut gauche `at`.
fn crop(rgba: &[u8], width: u32, at: (u32, u32), size: (u32, u32)) -> Vec<u8> {
    let mut out = Vec::with_capacity((size.0 * size.1 * 4) as usize);
    for y in at.1..at.1 + size.1 {
        let from = ((y * width + at.0) * 4) as usize;
        out.extend_from_slice(&rgba[from..from + (size.0 * 4) as usize]);
    }
    out
}

/// Des images de même taille, côte à côte, en lignes de `columns`.
fn contact(images: &[Vec<u8>], size: (u32, u32), columns: usize) -> (Vec<u8>, (u32, u32)) {
    let rows = images.len().div_ceil(columns);
    let (w, h) = (size.0 as usize * columns, size.1 as usize * rows);
    let mut out = vec![0u8; w * h * 4];
    for (index, image) in images.iter().enumerate() {
        let (cx, cy) = (index % columns * size.0 as usize, index / columns * size.1 as usize);
        for y in 0..size.1 as usize {
            let from = y * size.0 as usize * 4;
            let to = ((cy + y) * w + cx) * 4;
            out[to..to + size.0 as usize * 4].copy_from_slice(&image[from..from + size.0 as usize * 4]);
        }
    }
    (out, (w as u32, h as u32))
}

fn directory() -> PathBuf {
    let dir = PathBuf::from(std::env::var("CAPRI_PORTRAITS_DIR").expect("CAPRI_PORTRAITS_DIR"));
    std::fs::create_dir_all(&dir).expect("dossier");
    dir
}

#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn portraits() {
    let _shared = together();
    let dir = directory();
    // une scène de 900 × 900 pixels : un morceau d'écran Retina
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_stand() && scene.figure.look.has_perch(), "il faut les planches");

    // debout : la boucle, un clignement, sa bouche
    let feet = Vec2::new(450.0, 820.0);
    let mut c = capri(&scene.figure, size, feet);
    let mut stood = Vec::new();
    for (frame, talking) in [(0, false), (28, false), (6, true), (10, true), (12, true), (40, false)] {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, talking, false);
        c.settle_tilt();
        stood.push(scene.render(None, &[scene.figure.look.picture(&c)]));
    }
    save(&dir, "debout.png", &stood[0], size);
    save(&dir, "debout-clignant.png", &stood[1], size);
    save(&dir, "debout-parlant.png", &stood[2], size);
    let (sheet, sheet_size) = contact(&stood, size, 3);
    save(&dir, "debout-planche.png", &sheet, sheet_size);

    // son visage de près : les yeux ouverts, fermés, puis ses cinq bouches (à 1 pixel d'écran
    // pour 1 pixel d'image : c'est la netteté réelle sur un écran Retina)
    let face = (200, 200);
    let mut faces = Vec::new();
    for (frame, talking) in [(0, false), (28, false), (0, true), (2, true), (4, true), (6, true), (10, true)]
    {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, talking, false);
        c.settle_tilt();
        let picture = scene.figure.look.picture(&c);
        let s = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
        let center = picture.rect.min + Vec2::new(66.0 * s, 124.0 * s);
        let at = ((center.x - 100.0) as u32, (center.y - 100.0) as u32);
        let image = scene.render(None, &[picture]);
        faces.push(crop(&image, size.0, at, face));
    }
    let (sheet, sheet_size) = contact(&faces, face, 7);
    save(&dir, "visage.png", &sheet, sheet_size);

    // le même, quatre fois plus grande : la bouche posée couvre-t-elle bien celle de la boucle ?
    let big = (420, 300);
    let mut zoomed = Scene::new((1200, 2800), HEIGHT * 4.0);
    let mut c = capri(&zoomed.figure, zoomed.size, Vec2::new(600.0, 2700.0));
    let mut mouths = Vec::new();
    for (frame, talking) in [(0, false), (0, true), (2, true), (4, true), (6, true), (10, true)] {
        c.step(0.0, frame);
        zoomed.figure.look.update(&mut c, frame, talking, false);
        c.settle_tilt();
        let picture = zoomed.figure.look.picture(&c);
        let s = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
        let center = picture.rect.min + Vec2::new(66.0 * s, 124.0 * s);
        let at = ((center.x - big.0 as f32 / 2.0) as u32, (center.y - big.1 as f32 / 2.0) as u32);
        let image = zoomed.render(None, &[picture]);
        mouths.push(crop(&image, zoomed.size.0, at, big));
    }
    let (sheet, sheet_size) = contact(&mouths, big, 3);
    save(&dir, "bouche-agrandie.png", &sheet, sheet_size);

    // tenue, puis lancée : la même boucle, étirée dans le sens de sa course
    let mut c = capri(&scene.figure, size, feet);
    c.step(0.0, 50);
    let grip = c.position() + Vec2::new(100.0, 300.0);
    c.grab(grip, 0.0);
    scene.figure.look.update(&mut c, 50, false, false);
    c.settle_tilt();
    let held = scene.render(None, &[scene.figure.look.picture(&c)]);
    c.drag_to(grip + Vec2::new(-200.0, -10.0), 0.04);
    c.release(0.05);
    c.step(1.0 / 120.0, 51);
    scene.figure.look.update(&mut c, 51, false, false);
    c.settle_tilt();
    let thrown = scene.render(None, &[scene.figure.look.picture(&c)]);
    let (sheet, sheet_size) = contact(&[held, thrown], size, 2);
    save(&dir, "tenue-et-lancee.png", &sheet, sheet_size);
}

/// Pour les essais de la pose assise : posée sur le bord de `window`, son point posé en `seat`.
fn perched(scene: &mut Scene, window: Rect, seat: Vec2, from: u64) -> Capri {
    let mut c = capri(&scene.figure, scene.size, seat - Vec2::new(0.0, 4.0));
    c.step(0.0, from);
    // comme dans l'app : elle n'était pas posée juste avant (lâchée près du bord)
    scene.figure.look.update(&mut c, from, false, false);
    c.settle_tilt();
    let spot = Spot { window: 1, along: seat.x - window.min.x, left: window.min.x, width: window.size.x };
    c.land(Perch { spot, feet: seat });
    scene.figure.look.update(&mut c, from, false, false);
    c.settle_tilt();
    c
}

#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn seated_portraits() {
    let _shared = together();
    let dir = directory();
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_perch(), "il faut les planches assises");
    // une fenêtre dont le haut est à 480 pixels du haut de la scène
    let window = Rect::new(Vec2::new(140.0, 480.0), Vec2::new(640.0, 420.0));
    let seat = Vec2::new(430.0, window.min.y);

    // assise : sa boucle (une fois l'arrivée finie), un clignement, sa parole, en musique
    let mut c = perched(&mut scene, window, seat, 0);
    let since = sheets::arriving().len();
    let mut seated = Vec::new();
    for (frame, talking, music) in [
        (since, false, false),
        (since + 30, false, false),
        (since + 10, true, false),
        (since + 60, false, true),
        (since + 80, false, true),
        (since + 100, false, true),
    ] {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, talking, music);
        c.settle_tilt();
        seated.push(scene.render(Some(window), &[scene.figure.look.picture(&c)]));
    }
    save(&dir, "assise.png", &seated[0], size);
    save(&dir, "assise-musique.png", &seated[3], size);
    let (sheet, sheet_size) = contact(&seated, size, 3);
    save(&dir, "assise-planche.png", &sheet, sheet_size);

    // l'arrivée et le départ, image par image (un dessin sur deux images)
    let mut c = perched(&mut scene, window, seat, 1000);
    let mut frames = Vec::new();
    for frame in (1000..1000 + since).step_by(2) {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, false, false);
        c.settle_tilt();
        frames.push(scene.render(Some(window), &[scene.figure.look.picture(&c)]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 7);
    save(&dir, "arrivee.png", &sheet, sheet_size);
    let left = 2000;
    c.step(0.0, left);
    scene.figure.look.update(&mut c, left, false, false);
    c.settle_tilt();
    c.take_off();
    scene.figure.look.update(&mut c, left, false, false);
    c.settle_tilt();
    let mut frames = Vec::new();
    for frame in (left..left + sheets::leaving().len() + 4).step_by(2) {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, false, false);
        c.settle_tilt();
        frames.push(scene.render(Some(window), &[scene.figure.look.picture(&c)]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 7);
    save(&dir, "depart.png", &sheet, sheet_size);

    // les deux poses côte à côte, à la même échelle : debout (à gauche, les pieds sur le même bord)
    // et assise (à droite)
    let wide = (1400, 900);
    let mut scene = Scene::new(wide, HEIGHT);
    let window = Rect::new(Vec2::new(60.0, 760.0), Vec2::new(1280.0, 140.0));
    let standing = {
        let mut c = capri(&scene.figure, wide, Vec2::new(330.0, window.min.y));
        c.step(0.0, 24); // au plus bas de son flottement : ses pieds sur le bord
        scene.figure.look.update(&mut c, 24, false, false);
        c.settle_tilt();
        scene.figure.look.picture(&c)
    };
    let mut c = perched(&mut scene, window, Vec2::new(1000.0, window.min.y), 0);
    c.step(0.0, since + 24);
    scene.figure.look.update(&mut c, since + 24, false, false);
    c.settle_tilt();
    let sitting = scene.figure.look.picture(&c);
    let both = scene.render(Some(window), &[standing, sitting]);
    save(&dir, "cote-a-cote.png", &both, wide);
    // leurs visages, à la même échelle, de près : le masque vert de ses yeux, son visage noir
    let head = (240, 200);
    let face_of = |picture: &Picture, (x, y): (f32, f32)| {
        let s = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
        let center = picture.rect.min + Vec2::new(x * s, y * s);
        ((center.x - head.0 as f32 / 2.0) as u32, (center.y - head.1 as f32 / 2.0) as u32)
    };
    // les yeux : vers (66, 112) debout, vers (134, 160) assise (regardés sur les planches)
    let heads = [crop(&both, wide.0, face_of(&standing, (66.0, 112.0)), head), {
        crop(&both, wide.0, face_of(&sitting, (134.0, 160.0)), head)
    }];
    let (sheet, sheet_size) = contact(&heads, head, 2);
    save(&dir, "visages-cote-a-cote.png", &sheet, sheet_size);
    // pour comparer : assise à 1,11 (le rapport du projet d'origine) au lieu de STAND_OVER_PERCH (sa
    // ligne d'assise au même endroit)
    let other = stand::STAND_OVER_PERCH / 1.11;
    let seat = Vec2::new(1000.0, window.min.y);
    let larger = Picture {
        rect: Rect::new(
            seat + (sitting.rect.min - seat) * other,
            Vec2::new((sitting.rect.size.x * other).round(), (sitting.rect.size.y * other).round()),
        ),
        ..sitting
    };
    let both = scene.render(Some(window), &[standing, larger]);
    save(&dir, "cote-a-cote-a-1-11.png", &both, wide);
    let k = stand::perch_scale(HEIGHT);
    println!(
        "échelle : {:.3} px d'écran par px de planche debout, {:.3} assise ; debout {:.0} px de haut, \
         assise {:.0} px au-dessus du bord et {:.0} en dessous",
        stand::scale(HEIGHT),
        k,
        HEIGHT,
        sheets::HEADROOM as f32 * k,
        sheets::HANG as f32 * k
    );
}

/// Sa téléportation, par le vrai code (`look`, `figure::with_glitch`) et la vraie carte graphique :
/// debout (`teleport-debout.png`), assise sur une fenêtre (`teleport-assise.png`, par le glitch qu'un
/// trajet d'un bord à un autre tire une fois sur deux) et avec son dessin d'avant
/// (`teleport-dessin-d-avant.png`, sans aucune planche) ; sur chaque ligne : elle telle quelle,
/// les six dessins du glitch qui la défont là où elle est (un toutes les deux images, le dernier vide),
/// puis les six qui la refont un peu plus loin, et elle de nouveau. Et, en grand, chacun des dessins
/// qui la défont debout (`teleport-debout-<n>.png`). Vérifie aussi, sur les images rendues : son
/// dernier dessin ne laisse rien d'elle (le bureau seul, ou la fenêtre), chaque dessin du glitch
/// n'est pas l'image telle quelle, et, revenue, elle n'a plus de glitch.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn teleport_portraits() {
    let _shared = together();
    use capri_core::intro::glitch::{AWAY, TELEPORT_BANDS};
    use capri_core::look::Way;

    let dir = directory();
    let size = (520, 820);
    let frames = AWAY.frames();
    // une ligne : elle telle quelle, son départ, son arrivée un peu plus loin, et elle de nouveau
    let trip = |scene: &mut Scene, c: &mut Capri, window: Option<Rect>, arrive: &dyn Fn(&mut Capri)| {
        let empty = scene.render(window, &[]);
        let before = step(scene, c, 40);
        let plain = scene.render(window, &[before]);
        let mut row = vec![plain.clone()];
        let mut most = 0;
        assert!(scene.figure.look.travel(c, 40, Way::Glitch));
        for frame in (40..40 + frames).step_by(2) {
            let picture = step(scene, c, frame);
            assert!(picture.glitch.is_some(), "image {frame}");
            most =
                most.max(scene.figure.layers(&picture, Rect::new(Vec2::ZERO, Vec2::new(520.0, 820.0))).len());
            let image = scene.render(window, &[picture]);
            assert_ne!(image, plain, "image {frame} : pas l'image telle quelle");
            row.push(image);
        }
        assert_eq!(row.last(), Some(&empty), "son dernier dessin : rien d'elle");
        step(scene, c, 40 + frames);
        assert!(scene.figure.look.is_between());
        arrive(c);
        scene.figure.look.arrive(c, 40 + frames);
        for frame in (40 + frames..40 + 2 * frames).step_by(2) {
            let picture = step(scene, c, frame);
            assert!(picture.glitch.is_some(), "image {frame}");
            row.push(scene.render(window, &[picture]));
        }
        let back = step(scene, c, 40 + 2 * frames);
        assert!(scene.figure.look.is_here() && back.glitch.is_none());
        row.push(scene.render(window, &[back]));
        assert!(most <= 3 * TELEPORT_BANDS, "{most} dessins");
        println!("au plus {most} dessins pour une image de son glitch");
        row
    };

    // debout
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_stand(), "il faut ses planches debout");
    scene.figure.look.set_seed(0x5eed_0011);
    let mut c = capri(&scene.figure, size, Vec2::new(300.0, 760.0));
    let row = trip(&mut scene, &mut c, None, &|c: &mut Capri| c.set_at(Vec2::new(220.0, 760.0)));
    for (index, image) in row[1..=AWAY.len() as usize].iter().enumerate() {
        save(&dir, &format!("teleport-debout-{}.png", index + 1), image, size);
    }
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "teleport-debout.png", &sheet, sheet_size);

    // assise, d'un bord à un autre de la même fenêtre
    let window = Rect::new(Vec2::new(20.0, 520.0), Vec2::new(480.0, 300.0));
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_perch(), "il faut ses planches assises");
    scene.figure.look.set_seed(0x5eed_0012);
    let spot = Spot { window: 1, along: 280.0, left: window.min.x, width: window.size.x };
    let mut c = perched(&mut scene, window, Vec2::new(300.0, window.min.y), 0);
    let there = Perch { spot: Spot { along: 200.0, ..spot }, feet: Vec2::new(220.0, window.min.y) };
    let row = trip(&mut scene, &mut c, Some(window), &|c: &mut Capri| c.set_on(there));
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "teleport-assise.png", &sheet, sheet_size);

    // son dessin d'avant, sans aucune planche
    let mut scene = Scene::dressed(size, HEIGHT, false);
    assert!(!scene.figure.look.has_stand() && !scene.figure.look.has_life());
    scene.figure.look.set_seed(0x5eed_0013);
    let mut c = capri(&scene.figure, size, Vec2::new(300.0, 760.0));
    let row = trip(&mut scene, &mut c, None, &|c: &mut Capri| c.set_at(Vec2::new(220.0, 760.0)));
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "teleport-dessin-d-avant.png", &sheet, sheet_size);
}

/// Lancée à `vel` pixels par seconde, la souris l'ayant prise en `at` : son élan déjà rejoint
/// (`Capri::settle_tilt`), son corps là où on l'a lâchée.
fn flung(scene: &mut Scene, c: &mut Capri, at: Vec2, vel: Vec2, frame: u64) -> Picture {
    let grab = capri_core::input::Grab { at, since: 0.0, trail: Vec::new() };
    assert!(scene.figure.look.hold(c, &grab));
    c.drag_to(at + vel * 0.01, 0.01);
    c.release(0.01);
    assert!(matches!(c.stance(), capri_core::Stance::Thrown { .. }), "{:?}", c.stance());
    step(scene, c, frame)
}

/// Penchée près d'un bord, de combien de pixels, au plus, ce qui se voit d'elle peut aller plus loin
/// hors de l'écran que droite au même instant : ses silhouettes sont décrites par bandes de 24 lignes
/// de ses planches, et celles de ses planches de vie viennent de leur masque de clic, dilaté.
const EDGE_SLACK: f32 = 2.0;

/// Un pas d'une passe près d'un bord : sa place, la première et la dernière colonne où elle est
/// dessinée, ce qu'elle penche.
type Pass = (Vec2, (u32, u32), f32);

/// La dernière colonne où quelque chose d'autre que le bureau est dessiné (`None` : rien).
fn rightmost(image: &[u8], width: u32) -> Option<u32> {
    image
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != DESK)
        .map(|(i, _)| i as u32 % width)
        .max()
}

/// La première colonne où quelque chose d'autre que le bureau est dessiné, dans une image de `width`
/// pixels de large (`None` : rien).
fn leftmost(image: &[u8], width: u32) -> Option<u32> {
    image
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != DESK)
        .map(|(i, _)| i as u32 % width)
        .min()
}

/// Une ligne verticale d'une couleur, en `x`, là où l'image montre le bureau (derrière elle).
fn mark_column(image: &mut [u8], width: u32, x: u32, color: [u8; 4]) {
    for pixel in image.as_chunks_mut::<4>().0.iter_mut().skip(x as usize).step_by(width as usize) {
        if *pixel == DESK {
            *pixel = color;
        }
    }
}

/// Elle penche avec son élan (le lot 12), par le vrai code (`body`, `look`, `figure`) et la vraie
/// carte graphique. En vol (`elan-vol.png`) : tenue en l'air par sa planche, lancée vers la gauche
/// puis vers la droite, de plus en plus vite (2, 4 et 6 hauteurs par seconde ; son élan rejoint),
/// et son dessin d'avant (`elan-dessin-d-avant.png`). Près des bords de l'écran (des lignes rouges, le
/// bureau continuant au-delà ; `elan-bord.png`) : lancée vite vers le bord gauche (les deux premières
/// lignes), puis vers le bord droit (les deux dernières), les quatre images à 120 Hz avant son premier
/// rebond et les huit d'après, droite comme avant le lot (ses trois constantes à zéro) puis avec son
/// élan : sa course est la même, elle se redresse en approchant d'un bord où sa planche en l'air
/// dépasse, rebondit, puis penche de l'autre côté. Son balancement en flottant
/// (`elan-balancement.png`) : ses dix inclinaisons côte à côte, tenues chacune six images, une ligne
/// bleue par sa hanche droite pour les comparer. Vérifie aussi : penchée, l'image n'est pas celle
/// d'elle droite ; près des deux bords, image par image, ce qui est dessiné d'elle ne va jamais plus
/// loin hors de l'écran avec son élan que droite au même instant (à [`EDGE_SLACK`] près).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn momentum_portraits() {
    let _shared = together();
    use capri_core::body::{SWAY_DEGREES, TILT_MOST, Tilting};

    let dir = directory();
    // en vol : six lancers, et le même droite pour comparer ; l'écran de son corps bien plus large que
    // l'image (aucun bord en vue : près d'un bord où sa planche en l'air dépasserait, elle s'y
    // redresserait d'avance)
    let size = (900, 900);
    let far = |c: &mut Capri| {
        c.set_bounds(Rect::new(Vec2::new(-4000.0, -4000.0), Vec2::new(8900.0, 8900.0)));
    };
    let mut scene = Scene::new(size, HEIGHT);
    assert!(
        scene.figure.look.has_move(capri_core::sheets::life::Strip::Dangle),
        "il faut sa planche en l'air"
    );
    let mut row = Vec::new();
    for speed in [-6.0f32, -4.0, -2.0, 2.0, 4.0, 6.0] {
        let mut c = capri(&scene.figure, size, Vec2::new(450.0, 820.0));
        far(&mut c);
        step(&mut scene, &mut c, 30);
        let at = c.position() + Vec2::new(90.0, 300.0);
        let picture = flung(&mut scene, &mut c, at, Vec2::new(speed * HEIGHT, -0.1 * HEIGHT), 31);
        let tilt = picture.tilt.expect("penchée en vol");
        println!("lancée à {speed} hauteurs par seconde : penchée de {:.2}°", tilt.angle.to_degrees());
        assert!(tilt.angle * speed > 0.0 && tilt.angle.abs() <= TILT_MOST.to_radians() + 1e-6);
        let image = scene.render(None, &[picture]);
        let upright = scene.render(None, &[Picture { tilt: None, ..picture }]);
        assert_ne!(image, upright, "{speed} : penchée, pas droite");
        row.push(image);
    }
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "elan-vol.png", &sheet, sheet_size);

    // son dessin d'avant, lancé vers la gauche puis vers la droite
    let mut old = Scene::dressed(size, HEIGHT, false);
    let mut row = Vec::new();
    for speed in [-6.0f32, 6.0] {
        let mut c = capri(&old.figure, size, Vec2::new(450.0, 820.0));
        far(&mut c);
        step(&mut old, &mut c, 30);
        let at = c.position() + Vec2::new(90.0, 300.0);
        let picture = flung(&mut old, &mut c, at, Vec2::new(speed * HEIGHT, 0.0), 31);
        assert_eq!(picture.drawing, capri_core::look::Drawing::Cutout);
        let tilt = picture.tilt.expect("penchée en vol");
        assert!(tilt.angle * speed > 0.0);
        // son dessin d'avant et sa copie violette : un seul calque, penché
        let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
        let layers = old.figure.layers(&picture, screen);
        let turn = Turn { angle: tilt.angle, pivot: [tilt.pivot.x, tilt.pivot.y] };
        assert!(layers.len() == 1 && layers[0].1.turn == turn && layers[0].1.ghost_strength > 0.0);
        row.push(old.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "elan-dessin-d-avant.png", &sheet, sheet_size);

    // près des bords de l'écran (des lignes rouges, le bureau continuant au-delà) : lancée vite vers
    // le bord gauche puis vers le bord droit, droite (ses trois constantes à zéro, comme avant le lot)
    // puis avec son élan. Sa course est la même, image par image ; penchée, aucune partie d'elle n'est
    // plus loin hors de l'écran que droite au même endroit (la même image, sans son élan), ni que la
    // passe droite au même instant (à `EDGE_SLACK` près) ; et elle penche bien
    let wide = (2600, 900);
    let mut edge = Scene::new(wide, HEIGHT);
    let walls = (300.0f32, 2300.0f32);
    let screen = Rect::new(Vec2::new(walls.0, 0.0), Vec2::new(walls.1 - walls.0, wide.1 as f32));
    let mut rows = Vec::new();
    for (feet_x, speed, crop_x) in [(2050.0f32, -8.0f32, 0u32), (550.0, 8.0, 1700)] {
        // les deux passes, droite puis penchée : (position, colonnes dessinées) à chaque pas
        let mut passes: Vec<Vec<Pass>> = Vec::new();
        // penchée, de combien elle va plus loin dehors que la même image droite, au même endroit
        let mut same_place = 0.0f32;
        let (wall_left, wall_right) = (walls.0 as u32, walls.1 as u32);
        for tilting in [Tilting::NONE, Tilting::standard()] {
            let size = edge.figure.look.standing_size();
            let feet_uv = edge.figure.look.standing_feet();
            let feet = Vec2::new(feet_x, 840.0);
            let mut c = Capri::new(size, screen, feet - Vec2::new(size.x * feet_uv.x, size.y * feet_uv.y));
            c.set_feet(feet_uv);
            c.set_build(edge.figure.look.build());
            c.set_leave_frames(edge.figure.look.leave_frames());
            c.set_tilting(tilting);
            // prise à un dessin où son balancement la tient droite : la même prise, droite ou non
            let picture = step(&mut edge, &mut c, 24);
            assert_eq!(picture.tilt, None);
            let at = c.position() + Vec2::new(90.0, 300.0);
            let grab = capri_core::input::Grab { at, since: 0.0, trail: Vec::new() };
            assert!(edge.figure.look.hold(&mut c, &grab));
            c.drag_to(at + Vec2::new(speed * HEIGHT, -0.2 * HEIGHT) * 0.01, 0.01);
            c.release(0.01);
            let (mut row, mut pass, mut bounced) = (Vec::new(), Vec::new(), None);
            for tick in 0..240u64 {
                c.step(1.0 / 120.0, 25 + tick / 5);
                edge.figure.look.update(&mut c, 25 + tick / 5, false, false);
                let picture = edge.figure.look.picture(&c);
                let mut image = edge.render(None, &[picture]);
                let columns =
                    (leftmost(&image, wide.0).unwrap_or(u32::MAX), rightmost(&image, wide.0).unwrap_or(0));
                if picture.tilt.is_some() {
                    let upright = edge.render(None, &[Picture { tilt: None, ..picture }]);
                    let (left, right) = (
                        leftmost(&upright, wide.0).unwrap_or(u32::MAX),
                        rightmost(&upright, wide.0).unwrap_or(0),
                    );
                    let beyond_left = left.min(wall_left) as f32 - columns.0 as f32;
                    let beyond_right = columns.1 as f32 - right.max(wall_right) as f32;
                    same_place = same_place.max(beyond_left).max(beyond_right);
                }
                pass.push((c.position(), columns, picture.tilt.map_or(0.0, |tilt| tilt.angle)));
                // les quatre images avant son premier rebond, puis les huit d'après, à 120 Hz
                let back = matches!(c.stance(), capri_core::Stance::Thrown { vel } if vel.x * speed < 0.0);
                if bounced.is_none() && back {
                    bounced = Some(tick);
                }
                mark_column(&mut image, wide.0, walls.0 as u32, FEET_MARK);
                mark_column(&mut image, wide.0, walls.1 as u32, FEET_MARK);
                let image = crop(&image, wide.0, (crop_x, 0), (900, wide.1));
                match bounced {
                    None => {
                        row.push(image);
                        if row.len() > 4 {
                            row.remove(0);
                        }
                    }
                    Some(_) if row.len() < 12 => row.push(image),
                    Some(_) => {}
                }
            }
            row.resize(12, vec![0; 900 * wide.1 as usize * 4]);
            rows.extend(row);
            passes.push(pass);
        }
        let (upright, leaning) = (&passes[0], &passes[1]);
        let (mut most, mut lean) = (0.0f32, 0.0f32);
        for (tick, (&(at, (left, right), _), &(tilted_at, (tilted_left, tilted_right), angle))) in
            upright.iter().zip(leaning).enumerate()
        {
            assert_eq!(at, tilted_at, "{speed}, pas {tick} : la même course");
            // de combien, penchée, elle va plus loin hors de l'écran que droite
            let beyond_left = left.min(wall_left) as f32 - tilted_left as f32;
            let beyond_right = tilted_right as f32 - right.max(wall_right) as f32;
            most = most.max(beyond_left).max(beyond_right);
            lean = lean.max(angle.abs());
        }
        let (far, tilted_far) = if speed < 0.0 {
            let far = |pass: &[Pass]| pass.iter().map(|p| p.1.0).min().unwrap_or(0);
            (far(upright), far(leaning))
        } else {
            let far = |pass: &[Pass]| pass.iter().map(|p| p.1.1).max().unwrap_or(0);
            (far(upright), far(leaning))
        };
        println!(
            "vers le bord {} : dessinée jusqu'à la colonne {far} droite, {tilted_far} penchée (bord en {}) ; au plus {most} px plus loin dehors que la passe droite, {same_place} px que la même image droite ; penchée de {:.1}° au plus",
            if speed < 0.0 { "gauche" } else { "droit" },
            if speed < 0.0 { wall_left } else { wall_right },
            lean.to_degrees()
        );
        assert!(
            same_place <= EDGE_SLACK,
            "{speed} : penchée, {same_place} px plus loin hors de l'écran que droite"
        );
        assert!(
            most <= EDGE_SLACK,
            "{speed} : penchée, {most} px plus loin hors de l'écran que la passe droite"
        );
        assert!(
            lean > (TILT_MOST / 2.0).to_radians(),
            "{speed} : elle penche en vol ({}°)",
            lean.to_degrees()
        );
    }
    let (sheet, sheet_size) = contact(&rows, (900, wide.1), 12);
    save(&dir, "elan-bord.png", &sheet, sheet_size);

    // son balancement : ses dix inclinaisons
    let size = (520, 900);
    let mut scene = Scene::new(size, HEIGHT);
    let mut c = capri(&scene.figure, size, Vec2::new(260.0, 840.0));
    step(&mut scene, &mut c, 0);
    let hip = c.position().x + c.size().x * c.build().hip.x;
    let mut row = Vec::new();
    let mut angles = Vec::new();
    for key in 0..10u64 {
        let picture = step(&mut scene, &mut c, key * 6);
        let angle = picture.tilt.map_or(0.0, |tilt| tilt.angle.to_degrees());
        assert!(angle.abs() <= SWAY_DEGREES + 1e-4);
        angles.push(format!("{angle:.2}°"));
        let mut image = scene.render(None, &[picture]);
        mark_column(&mut image, size.0, hip.round() as u32, TOP_MARK);
        row.push(image);
    }
    println!("son balancement : {}", angles.join(", "));
    // tous ses calques penchent ensemble : sa boucle et sa bouche posée par-dessus
    c.step(0.0, 7);
    scene.figure.look.update(&mut c, 7, true, false);
    c.settle_tilt();
    let talking = scene.figure.look.picture(&c);
    let tilt = talking.tilt.expect("penchée par son balancement");
    assert!(talking.mouth.is_some(), "elle parle");
    let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    let layers = scene.figure.layers(&talking, screen);
    let turn = Turn { angle: tilt.angle, pivot: [tilt.pivot.x, tilt.pivot.y] };
    assert!(layers.len() == 2 && layers.iter().all(|(_, draw)| draw.turn == turn && draw.keep == Keep::ALL));
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "elan-balancement.png", &sheet, sheet_size);
}

/// Combien de pixels de `image` diffèrent de `background` (ce qui se voit d'elle).
fn drawn_pixels(image: &[u8], background: &[u8]) -> usize {
    image.as_chunks::<4>().0.iter().zip(background.as_chunks::<4>().0).filter(|(a, b)| a != b).count()
}

/// Elle encaisse une erreur de Claude Code (le lot 14), par le vrai code (`look::Look::jolt`,
/// `figure::with_glitch`) et la vraie carte graphique : debout (`erreur-debout.png`), assise sur une
/// fenêtre (`erreur-assise.png`), allongée sur son bord (`erreur-allongee.png`), et guettant de
/// derrière le côté gauche et le côté droit d'une fenêtre (`erreur-guette-gauche.png`,
/// `erreur-guette-droite.png`) ; sur chaque ligne : elle juste avant, les six dessins du glitch (un
/// toutes les deux images), puis elle juste après. Et, en grand, chacun de ses dessins debout
/// (`erreur-debout-<n>.png`), à côté du premier dessin de sa téléportation, pour comparer
/// (`erreur-et-teleportation.png`). Vérifie aussi, sur les images rendues : chaque dessin du glitch
/// n'est pas son dessin sans glitch au même instant ; elle ne disparaît pas (au moins les trois quarts
/// de ce qui se voit d'elle sans lui) ; fini, elle est exactement comme sans lui ; guettant, rien d'elle
/// derrière la fenêtre.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn jolt_portraits() {
    let _shared = together();
    use capri_core::intro::glitch::{HIT, JOLT_BANDS};
    use capri_core::look::{Gesture, Rest, Way};
    use capri_core::perch::{self, Seen, Side};

    let dir = directory();
    let frames = HIT.frames();
    // une ligne : elle juste avant, les dessins du glitch, elle juste après ; `from` : l'image où il
    // commence
    let row = |scene: &mut Scene, c: &mut Capri, window: Option<Rect>, from: u64, what: &str| {
        let empty = scene.render(window, &[]);
        let before = step(scene, c, from - 1);
        let mut row = vec![scene.render(window, &[before])];
        assert!(scene.figure.look.jolt(c, from), "{what} : elle encaisse");
        let mut most = 0;
        for frame in (from..from + frames).step_by(2) {
            let picture = step(scene, c, frame);
            let jolt = picture.jolt.unwrap_or_else(|| panic!("{what}, image {frame} : pas de glitch"));
            assert_eq!(jolt.drawing as u64, (frame - from) / 2);
            let screen = Rect::new(Vec2::ZERO, Vec2::new(scene.size.0 as f32, scene.size.1 as f32));
            most = most.max(scene.figure.layers(&picture, screen).len());
            let image = scene.render(window, &[picture]);
            let plain = scene.render(window, &[Picture { jolt: None, ..picture }]);
            assert_ne!(image, plain, "{what}, image {frame} : pas son dessin tel quel");
            let (seen, whole) = (drawn_pixels(&image, &empty), drawn_pixels(&plain, &empty));
            assert!(seen * 4 >= whole * 3, "{what}, image {frame} : {seen} pixels d'elle sur {whole}");
            if let Some(lean) = picture.lean {
                // rien d'elle derrière la fenêtre : ces pixels-là sont ceux de la scène sans elle
                let (w, h) = scene.size;
                for y in 0..h {
                    for x in 0..w {
                        if !lean.shows(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) {
                            let at = ((y * w + x) * 4) as usize;
                            assert_eq!(
                                image[at..at + 4],
                                empty[at..at + 4],
                                "{what}, image {frame} : en ({x}, {y})"
                            );
                        }
                    }
                }
            }
            row.push(image);
        }
        assert!(most <= 3 * JOLT_BANDS, "{most} dessins");
        let after = step(scene, c, from + frames);
        assert!(after.jolt.is_none() && scene.figure.look.gesture().is_none(), "{what} : fini");
        row.push(scene.render(window, &[after]));
        println!("{what} : au plus {most} dessins pour une image de son glitch");
        row
    };

    // debout, et, pour comparer, le premier dessin de sa téléportation au même instant de sa boucle
    let size = (520, 820);
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_stand(), "il faut ses planches debout");
    scene.figure.look.set_seed(0x5eed_0014);
    let mut c = capri(&scene.figure, size, Vec2::new(300.0, 760.0));
    let standing = row(&mut scene, &mut c, None, 40, "debout");
    for (index, image) in standing[1..=HIT.len() as usize].iter().enumerate() {
        save(&dir, &format!("erreur-debout-{}.png", index + 1), image, size);
    }
    let (sheet, sheet_size) = contact(&standing, size, standing.len());
    save(&dir, "erreur-debout.png", &sheet, sheet_size);
    let mut twin = Scene::new(size, HEIGHT);
    twin.figure.look.set_seed(0x5eed_0014);
    let mut t = capri(&twin.figure, size, Vec2::new(300.0, 760.0));
    step(&mut twin, &mut t, 39);
    assert!(twin.figure.look.travel(&mut t, 40, Way::Glitch));
    let teleport = step(&mut twin, &mut t, 40);
    let compared = [standing[1].clone(), twin.render(None, &[teleport])];
    let (sheet, sheet_size) = contact(&compared, size, 2);
    save(&dir, "erreur-et-teleportation.png", &sheet, sheet_size);

    // assise, sur une fenêtre
    let window = Rect::new(Vec2::new(20.0, 520.0), Vec2::new(480.0, 300.0));
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_perch(), "il faut ses planches assises");
    scene.figure.look.set_seed(0x5eed_0015);
    let mut c = perched(&mut scene, window, Vec2::new(300.0, window.min.y), 0);
    let since = sheets::arriving().len() + 30;
    let seated = row(&mut scene, &mut c, Some(window), since, "assise");
    let (sheet, sheet_size) = contact(&seated, size, seated.len());
    save(&dir, "erreur-assise.png", &sheet, sheet_size);

    // allongée, sur son bord
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    scene.figure.offer_rests(crate::figure::Rests {
        lying: assets::rest::lying(),
        sleeping: assets::rest::sleeping(),
    });
    assert!(scene.figure.look.offered().lying, "il faut sa pose allongée");
    scene.figure.look.set_room_to_lie(true);
    scene.figure.look.set_seed(0x5eed_0016);
    let window = Rect::new(Vec2::new(60.0, 480.0), Vec2::new(800.0, 420.0));
    let mut c = perched(&mut scene, window, Vec2::new(640.0, window.min.y), 0);
    let since = sheets::arriving().len() + 30;
    step(&mut scene, &mut c, since);
    assert!(!scene.figure.look.lie_down(&mut c, since), "pas encore chargée");
    load_rests(&mut scene);
    assert!(scene.figure.look.lie_down(&mut c, since));
    let lain = since + Gesture::LieGlitch.frames() + 20;
    step(&mut scene, &mut c, lain - 2);
    assert_eq!(scene.figure.look.rest(), Rest::Lying);
    let lying = row(&mut scene, &mut c, Some(window), lain, "allongée");
    let (sheet, sheet_size) = contact(&lying, size, lying.len());
    save(&dir, "erreur-allongee.png", &sheet, sheet_size);

    // guettant, de chaque côté : coupée au bord comme elle (une scène chacun : pas plus d'une erreur
    // encaissée en dix secondes)
    let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    for side in Side::ALL {
        let mut scene = Scene::new(size, HEIGHT);
        scene.figure.look.set_seed(0x5eed_0017);
        let look = &scene.figure.look;
        let (Some(lurking), Some(fit)) = (look.lurk_stature(), look.lurk_fit()) else {
            panic!("il faut ses planches debout")
        };
        let window = match side {
            Side::Left => Rect::new(Vec2::new(450.0, 24.0), Vec2::new(430.0, 860.0)),
            Side::Right => Rect::new(Vec2::new(20.0, 24.0), Vec2::new(430.0, 860.0)),
        };
        let seen = [Seen { id: 1, rect: window }];
        let flank = perch::flanks(&seen, screen, lurking)
            .into_iter()
            .find(|flank| flank.side == side)
            .expect("un côté où elle tient");
        let mut c = capri(&scene.figure, size, Vec2::new(450.0, 820.0));
        c.lurk_on(flank.at((flank.lo + flank.hi) / 2.0), fit);
        c.emerge();
        let mut frame = 0;
        while c.is_gliding() {
            c.step(1.0 / 24.0, frame);
            scene.figure.look.update(&mut c, frame, false, false);
            c.settle_tilt();
            frame += 1;
        }
        let name = match side {
            Side::Left => "gauche",
            Side::Right => "droite",
        };
        let leaning = row(&mut scene, &mut c, Some(window), 960, &format!("guettant, {name}"));
        let (sheet, sheet_size) = contact(&leaning, size, leaning.len());
        save(&dir, &format!("erreur-guette-{name}.png"), &sheet, sheet_size);
    }
}

/// La zone de ses cheveux (`Look::on_hair`, au pixel près, par le vrai code), en jaune à moitié par-dessus
/// l'image rendue `image`, et la marge autour d'eux où une caresse continue (`Look::hair_spot`), en bleu,
/// plus pâle ; rend combien de pixels couvrent ses cheveux.
fn paint_hair(scene: &Scene, c: &Capri, image: &mut [u8]) -> usize {
    use capri_core::caress::Spot;
    let (w, h) = scene.size;
    let mut painted = 0;
    for y in 0..h {
        for x in 0..w {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let look = &scene.figure.look;
            let (mark, weight) = if look.on_hair(c, p) {
                painted += 1;
                (CURSOR_MARK, 2)
            } else if matches!(look.hair_spot(c, p), Spot::Near { .. }) {
                (TOP_MARK, 1)
            } else {
                continue;
            };
            let at = ((y * w + x) * 4) as usize;
            for (channel, mark) in image[at..at + 3].iter_mut().zip(mark) {
                *channel = ((u16::from(*channel) * (4 - weight) + u16::from(mark) * weight) / 4) as u8;
            }
        }
    }
    painted
}

/// Ses yeux fermés, caressée (assise ou allongée) à l'image `from` : sa boucle continue jusqu'à son
/// dessin 27 (ses deux derniers dessins avant montrés), puis chacun des dessins joués de son clignement,
/// une fois (le plus fermé est tenu une seconde), puis sa boucle reprise ; avant tout, elle quand on la
/// caresse (`before`). Vérifie que chaque dessin joué est de son clignement, sur son bord. Rend les
/// images, et celle de chaque dessin.
fn eyes_shut_row(
    scene: &mut Scene,
    c: &mut Capri,
    window: Rect,
    from: u64,
    before: Vec<u8>,
) -> (Vec<Vec<u8>>, Vec<Picture>) {
    let (gesture, start) = scene.figure.look.eyes_shut_due().expect("ses yeux fermés à venir");
    assert!(gesture.shuts_her_eyes() && start >= from + 2, "{gesture:?} à {start}");
    let (mut row, mut pictures) = (vec![before], Vec::new());
    for frame in from..start {
        let picture = step(scene, c, frame);
        if frame + 2 >= start {
            row.push(scene.render(Some(window), &[picture]));
            pictures.push(picture);
        }
    }
    let mut last = None;
    for frame in start..start + gesture.frames() {
        let picture = step(scene, c, frame);
        let blink = match picture.drawing {
            Drawing::Perch(cell) => cell.strip == sheets::Strip::PerchBlink,
            Drawing::Lie(cell) => cell.strip == sheets::lie::Strip::LieBlink,
            _ => false,
        };
        assert!(blink, "image {frame} : {picture:?}");
        if last != Some(picture.drawing) {
            last = Some(picture.drawing);
            row.push(scene.render(Some(window), &[picture]));
            pictures.push(picture);
        }
    }
    for frame in [start + gesture.frames(), start + gesture.frames() + 1] {
        let picture = step(scene, c, frame);
        assert!(scene.figure.look.gesture().is_none(), "fini");
        row.push(scene.render(Some(window), &[picture]));
        pictures.push(picture);
    }
    (row, pictures)
}

/// On la caresse (le lot 15), par le vrai code (`Look::on_hair`, `Look::caress`) et la vraie carte
/// graphique. La zone de ses cheveux, en jaune par-dessus elle : debout (`caresse-zone-debout.png`),
/// penchée en vol, sans sa planche en l'air pour qu'on voie sa boucle debout penchée
/// (`caresse-zone-penchee.png`), assise (`caresse-zone-assise.png`), allongée
/// (`caresse-zone-allongee.png`), et en bleu pâle la marge autour d'eux où le geste continue. Sa
/// réaction : debout, elle juste avant, son sourire (un dessin sur trois de ses deux tours), puis elle
/// juste après (`caresse-debout.png`) ; assise et allongée, elle quand on la caresse, ses deux derniers
/// dessins avant que ses yeux ne se ferment (26 et 27 de sa boucle), chacun des dessins joués de son
/// clignement (le plus fermé, tenu une seconde, une seule fois), puis les deux premiers dessins de sa
/// boucle reprise (`caresse-assise.png`,
/// `caresse-allongee.png`), et leurs visages trois fois plus grands (`caresse-assise-visage.png`,
/// `caresse-allongee-visage.png`).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn caress_portraits() {
    let _shared = together();
    use capri_core::look::{EYES_SHUT, Gesture, Rest};

    let dir = directory();
    // debout : la zone de ses cheveux, puis son sourire
    let size = (520, 820);
    let mut scene = Scene::new(size, HEIGHT);
    assert!(
        scene.figure.look.has_stand() && scene.figure.look.moves().grin.is_some(),
        "il faut ses planches"
    );
    let mut c = capri(&scene.figure, size, Vec2::new(300.0, 760.0));
    let before = step(&mut scene, &mut c, 39);
    let mut zone = scene.render(None, &[before]);
    let painted = paint_hair(&scene, &c, &mut zone);
    println!("debout : {painted} pixels de cheveux");
    assert!(painted > 1000, "debout, ses cheveux : {painted}");
    save(&dir, "caresse-zone-debout.png", &zone, size);
    let mut row = vec![scene.render(None, &[before])];
    assert_eq!(scene.figure.look.caress(&mut c, 40), Some(Gesture::Grin));
    for frame in (40..40 + Gesture::Grin.frames()).step_by(3 * 4) {
        let picture = step(&mut scene, &mut c, frame);
        row.push(scene.render(None, &[picture]));
    }
    let after = step(&mut scene, &mut c, 40 + Gesture::Grin.frames());
    row.push(scene.render(None, &[after]));
    let (sheet, sheet_size) = contact(&row, size, row.len());
    save(&dir, "caresse-debout.png", &sheet, sheet_size);

    // penchée en vol : sa boucle debout (sans ses planches de vie), lancée vers la gauche
    let sprite = assets::load_sprite().expect("son dessin d'avant");
    let mut offscreen = Offscreen::new(size.0, size.1).expect("une carte graphique");
    let figure = Figure::new(sprite, assets::stand::load(), assets::perch::load(), None, HEIGHT, |image| {
        offscreen.add_image(image)
    })
    .expect("confiées");
    let mut plain = |color: [u8; 4]| {
        offscreen.add_image(SpriteImage { width: 1, height: 1, rgba: &color }).expect("une couleur")
    };
    let (desk, window, title) = (plain(DESK), plain(WINDOW), plain(TITLE));
    let (feet_mark, top_mark, cursor_mark) = (plain(FEET_MARK), plain(TOP_MARK), plain(CURSOR_MARK));
    let mut bare = Scene { offscreen, figure, desk, window, title, feet_mark, top_mark, cursor_mark, size };
    let mut c = capri(&bare.figure, size, Vec2::new(300.0, 760.0));
    // loin des bords, qui borneraient son inclinaison (comme `momentum_portraits`)
    c.set_bounds(Rect::new(Vec2::new(-4000.0, -4000.0), Vec2::new(8900.0, 8900.0)));
    step(&mut bare, &mut c, 10);
    let held = c.position() + Vec2::new(90.0, 300.0);
    let flying = flung(&mut bare, &mut c, held, Vec2::new(-6.0 * HEIGHT, -0.1 * HEIGHT), 11);
    let tilt = flying.tilt.expect("penchée en vol");
    assert!(matches!(flying.drawing, Drawing::Stand(_)), "{flying:?}");
    println!("en vol : penchée de {:.1}°", tilt.angle.to_degrees());
    let mut zone = bare.render(None, &[flying]);
    let painted = paint_hair(&bare, &c, &mut zone);
    assert!(painted > 1000, "penchée, ses cheveux : {painted}");
    save(&dir, "caresse-zone-penchee.png", &zone, size);

    // assise, sur une fenêtre : la zone, puis ses yeux fermés
    let window = Rect::new(Vec2::new(20.0, 520.0), Vec2::new(480.0, 300.0));
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_perch(), "il faut ses planches assises");
    let mut c = perched(&mut scene, window, Vec2::new(300.0, window.min.y), 0);
    // au deuxième tour de sa boucle, où elle ne cligne pas : juste avant, ses yeux ouverts
    let since = sheets::arriving().len() + 70;
    let before = step(&mut scene, &mut c, since - 1);
    let mut zone = scene.render(Some(window), &[before]);
    let painted = paint_hair(&scene, &c, &mut zone);
    println!("assise : {painted} pixels de cheveux");
    assert!(painted > 1000, "assise, ses cheveux : {painted}");
    save(&dir, "caresse-zone-assise.png", &zone, size);
    let plain_before = scene.render(Some(window), &[before]);
    assert_eq!(scene.figure.look.caress(&mut c, since), Some(Gesture::PerchEyesShut));
    let (seated, _) = eyes_shut_row(&mut scene, &mut c, window, since, plain_before);
    // caressée, ses deux derniers dessins avant, ses huit dessins, sa boucle reprise (deux dessins)
    assert_eq!(seated.len(), 1 + 2 + sheets::Strip::PerchBlink.count() as usize + 2);
    let (sheet, sheet_size) = contact(&seated, size, seated.len());
    save(&dir, "caresse-assise.png", &sheet, sheet_size);
    // son visage, trois fois plus grand
    let big = (1300, 2200);
    let mut zoomed = Scene::new(big, HEIGHT * 3.0);
    let window = Rect::new(Vec2::new(40.0, 1400.0), Vec2::new(1220.0, 780.0));
    let mut c = perched(&mut zoomed, window, Vec2::new(760.0, window.min.y), 0);
    let before = step(&mut zoomed, &mut c, since - 1);
    let plain_before = zoomed.render(Some(window), &[before]);
    assert_eq!(zoomed.figure.look.caress(&mut c, since), Some(Gesture::PerchEyesShut));
    let (images, pictures) = eyes_shut_row(&mut zoomed, &mut c, window, since, plain_before);
    let face = (480, 360);
    let center = |picture: &Picture| {
        let ((x0, y0), (x1, y1)) = sheets::EYES;
        let k = picture.rect.size.x / picture_cell_width(picture);
        picture.rect.min
            + Vec2::new((x0 + x1) as f32 / 2.0 + picture_shift(picture), (y0 + y1) as f32 / 2.0) * k
    };
    let at = |picture: &Picture| {
        let center = center(picture);
        ((center.x - face.0 as f32 / 2.0) as u32, (center.y - face.1 as f32 / 2.0) as u32)
    };
    let mut faces = vec![crop(&images[0], big.0, at(&before), face)];
    for (image, picture) in images[1..].iter().zip(&pictures) {
        faces.push(crop(image, big.0, at(picture), face));
    }
    let (sheet, sheet_size) = contact(&faces, face, faces.len());
    save(&dir, "caresse-assise-visage.png", &sheet, sheet_size);

    // allongée, sur son bord : la zone, puis ses yeux fermés
    for (scale, name) in [(1.0, "caresse-allongee"), (3.0, "caresse-allongee-visage")] {
        let size = if scale > 1.0 { (2400, 1400) } else { (900, 900) };
        let mut scene = Scene::new(size, HEIGHT * scale);
        scene.figure.offer_rests(crate::figure::Rests {
            lying: assets::rest::lying(),
            sleeping: assets::rest::sleeping(),
        });
        assert!(scene.figure.look.offered().lying, "il faut sa pose allongée");
        scene.figure.look.set_room_to_lie(true);
        let window = if scale > 1.0 {
            Rect::new(Vec2::new(40.0, 700.0), Vec2::new(2320.0, 680.0))
        } else {
            Rect::new(Vec2::new(60.0, 480.0), Vec2::new(800.0, 420.0))
        };
        let seat = Vec2::new(if scale > 1.0 { 1800.0 } else { 640.0 }, window.min.y);
        let mut c = perched(&mut scene, window, seat, 0);
        let since = sheets::arriving().len() + 30;
        step(&mut scene, &mut c, since);
        assert!(!scene.figure.look.lie_down(&mut c, since), "pas encore chargée");
        load_rests(&mut scene);
        assert!(scene.figure.look.lie_down(&mut c, since));
        let lain = since + Gesture::LieGlitch.frames() + 20;
        let before = step(&mut scene, &mut c, lain - 1);
        assert_eq!(scene.figure.look.rest(), Rest::Lying);
        if scale == 1.0 {
            let mut zone = scene.render(Some(window), &[before]);
            let painted = paint_hair(&scene, &c, &mut zone);
            println!("allongée : {painted} pixels de cheveux");
            assert!(painted > 1000, "allongée, ses cheveux : {painted}");
            save(&dir, "caresse-zone-allongee.png", &zone, size);
        }
        let plain_before = scene.render(Some(window), &[before]);
        assert_eq!(scene.figure.look.caress(&mut c, lain), Some(Gesture::LieEyesShut));
        let (images, pictures) = eyes_shut_row(&mut scene, &mut c, window, lain, plain_before);
        assert_eq!(images.len(), 1 + 2 + sheets::lie::Strip::LieBlink.count() as usize + 2);
        if scale == 1.0 {
            let (sheet, sheet_size) = contact(&images, size, images.len());
            save(&dir, &format!("{name}.png"), &sheet, sheet_size);
        } else {
            let face = (480, 360);
            let at = |picture: &Picture| {
                let ((x0, y0), (x1, y1)) = sheets::lie::EYES;
                let k = picture.rect.size.x / picture_cell_width(picture);
                let center = picture.rect.min
                    + Vec2::new((x0 + x1) as f32 / 2.0 + picture_shift(picture), (y0 + y1) as f32 / 2.0) * k;
                ((center.x - face.0 as f32 / 2.0) as u32, (center.y - face.1 as f32 / 2.0) as u32)
            };
            let mut faces = vec![crop(&images[0], size.0, at(&before), face)];
            for (image, picture) in images[1..].iter().zip(&pictures) {
                faces.push(crop(image, size.0, at(picture), face));
            }
            let (sheet, sheet_size) = contact(&faces, face, faces.len());
            save(&dir, &format!("{name}.png"), &sheet, sheet_size);
        }
    }
    println!("ses yeux fermés tenus {EYES_SHUT} images ({:.2} s)", f64::from(EYES_SHUT) / 24.0);
}

/// Une pose pour les va-et-vient sur ses vraies planches : debout, assise, allongée, à une taille
/// (sa hauteur debout, en pixels d'un écran Retina), sur un écran de MacBook Pro.
fn stroked(pose: usize, height: f32) -> (Scene, Capri) {
    use capri_core::look::{Gesture, Rest};
    let size = (3024, 1964);
    let mut scene = Scene::new(size, height);
    let window = Rect::new(Vec2::new(200.0, 1300.0), Vec2::new(2600.0, 600.0));
    let seat = Vec2::new(1500.0, window.min.y);
    let c = match pose {
        0 => {
            let mut c = capri(&scene.figure, size, Vec2::new(1500.0, 1500.0));
            step(&mut scene, &mut c, 10);
            c
        }
        1 => {
            let mut c = perched(&mut scene, window, seat, 0);
            step(&mut scene, &mut c, sheets::arriving().len() + 10);
            c
        }
        _ => {
            scene.figure.offer_rests(crate::figure::Rests { lying: assets::rest::lying(), sleeping: None });
            scene.figure.look.set_room_to_lie(true);
            let mut c = perched(&mut scene, window, seat, 0);
            let since = sheets::arriving().len() + 10;
            step(&mut scene, &mut c, since);
            assert!(!scene.figure.look.lie_down(&mut c, since));
            load_rests(&mut scene);
            assert!(scene.figure.look.lie_down(&mut c, since));
            step(&mut scene, &mut c, since + Gesture::LieGlitch.frames() + 2);
            assert_eq!(scene.figure.look.rest(), Rest::Lying);
            c
        }
    };
    (scene, c)
}

/// Ses cheveux, mesurés par le vrai code (`Look::on_hair`) : leur milieu, leur demi-largeur à mi-hauteur
/// de leur bande, et la hauteur de leur bande.
fn hair_band(scene: &Scene, c: &Capri) -> (Vec2, f32, f32) {
    let look = &scene.figure.look;
    let rect = look.picture(c).rect;
    let on = |x: f32, y: f32| look.on_hair(c, Vec2::new(x, y));
    // sa bande, de haut en bas, là où ses cheveux sont les plus larges
    let rows: Vec<f32> = (0..rect.size.y as i32).map(|dy| rect.min.y + dy as f32).collect();
    let width_at = |y: f32| (0..rect.size.x as i32).filter(|&dx| on(rect.min.x + dx as f32, y)).count();
    let hair_rows: Vec<f32> = rows.iter().copied().filter(|&y| width_at(y) > 0).collect();
    let (top, bottom) = (hair_rows[0], hair_rows[hair_rows.len() - 1]);
    let y = (top + bottom) / 2.0;
    let xs: Vec<f32> =
        (0..rect.size.x as i32).map(|dx| rect.min.x + dx as f32).filter(|&x| on(x, y)).collect();
    let (left, right) = (xs[0], xs[xs.len() - 1]);
    (Vec2::new((left + right) / 2.0, y), (right - left) / 2.0, bottom - top)
}

/// Un geste du curseur, échantillonné `hz` fois par seconde pendant `seconds`, à partir de l'image
/// `from` : sa place à chaque instant (`path`). Elle vit pendant ce temps (son flottement, sa boucle).
/// Rend l'instant où une caresse est reconnue, s'il y en a une (le vrai code de l'app).
fn feel_path(
    scene: &mut Scene,
    c: &mut Capri,
    from: u64,
    hz: f64,
    seconds: f64,
    path: impl Fn(f64) -> Vec2,
) -> Option<f64> {
    let mut strokes = capri_core::caress::Strokes::new();
    let start = from as f64 / 24.0;
    let samples = (seconds * hz) as u32;
    for i in 0..=samples {
        let t = f64::from(i) / hz;
        let now = start + t;
        let frame = (now * 24.0) as u64;
        c.step(1.0 / hz as f32, frame);
        scene.figure.look.update(c, frame, false, false);
        let look = &scene.figure.look;
        let spot = look.hair_spot(c, path(t));
        if strokes.step(now, spot, false, look.stature().height) {
            return Some(t);
        }
    }
    None
}

/// Des va-et-vient sur ses vraies planches, par le vrai code de l'app (`Look::hair_spot`,
/// `capri_core::caress`), sans rien dessiner : dans ses trois poses, à 40 %, 100 % et 140 % de sa
/// taille, la boucle lue 24, 60 et 120 fois par seconde. Une caresse au milieu de ses cheveux, de 0,15 à
/// 1 s par passage, d'une demi à deux fois la demi-largeur de ses cheveux de chaque côté, avec une
/// ondulation verticale (un quart de leur bande) : toujours reconnue. Lire des lignes de texte derrière
/// elle (300 pt/s, toute la largeur de l'écran, lignes espacées de 20 pt), secouer la souris (±250 pt,
/// 0,1 s par passage), la traverser deux ou trois fois de suite, un tremblement de ±3 px posé sur ses
/// cheveux, un glissé lent, la contourner : jamais.
#[test]
#[ignore = "lit les vraies planches (CAPRI_ASSETS) et les confie à la vraie carte graphique"]
fn caress_sweeps_on_her_real_sheets() {
    let _shared = together();
    use std::f64::consts::PI;
    let poses = ["debout", "assise", "allongée"];
    let (mut missed, mut false_positives, mut tried) = (Vec::new(), Vec::new(), 0);
    for (pose, name) in poses.iter().enumerate() {
        for scale in [0.4f32, 1.0, 1.4] {
            let height = HEIGHT * scale;
            let (mut scene, mut c) = stroked(pose, height);
            let (center, half, band) = hair_band(&scene, &c);
            let pt = height / 300.0; // pixels par point
            println!(
                "{name} à {scale} : ses cheveux, milieu {center:?}, demi-largeur {half} px, bande {band} px"
            );
            let mut frame = 400;
            for hz in [24.0, 60.0, 120.0] {
                for each in [0.15, 0.25, 0.5, 0.75, 1.0] {
                    for times in [0.5f32, 1.0, 1.5, 2.0] {
                        tried += 1;
                        let amplitude = half * times;
                        let found = feel_path(&mut scene, &mut c, frame, hz, each * 7.0, |t| {
                            let x = (PI * t / each - PI / 2.0).sin() as f32;
                            let y = (2.0 * PI * t / (each * 2.6)).sin() as f32;
                            center + Vec2::new(amplitude * x, band / 4.0 * y)
                        });
                        frame += (each * 7.0 * 24.0) as u64 + 24 * 25;
                        if found.is_none() {
                            missed.push(format!("{name} {scale} {hz} Hz {each} s ×{times}"));
                        }
                    }
                }
                // ce qui ne doit jamais compter
                let rect = scene.figure.look.picture(&c).rect;
                let mut never = |what: &str, seconds: f64, path: &dyn Fn(f64) -> Vec2| {
                    if feel_path(&mut scene, &mut c, frame, hz, seconds, path).is_some() {
                        false_positives.push(format!("{name} {scale} {hz} Hz : {what}"));
                    }
                    frame += (seconds * 24.0) as u64 + 24 * 25;
                };
                // lire : des lignes sur toute la largeur de l'écran, l'une après l'autre en sens inverse
                let (screen, speed, gap) = (3024.0f32, 300.0 * pt, 20.0 * pt);
                let line_time = f64::from(screen / speed);
                let lines = (band * 3.0 / gap).ceil() as i32 + 2;
                let top = center.y - band * 1.5;
                never("lire", line_time * f64::from(lines), &|t| {
                    let line = (t / line_time).floor();
                    let along = ((t - line * line_time) / line_time) as f32 * screen;
                    let x = if (line as i64) % 2 == 0 { along } else { screen - along };
                    Vec2::new(x, top + gap * line as f32)
                });
                // secouer la souris, à plusieurs phases
                for phase in [0.0, 0.3, 0.7] {
                    never("secouer", 3.0, &|t| {
                        let x = (PI * (t + phase * 0.1) / 0.1).sin() as f32;
                        center + Vec2::new(250.0 * pt * x, 0.0)
                    });
                }
                // la traverser deux ou trois fois de suite, bien au-delà de ses cheveux
                for (crossings, each) in [(2.0, 0.4), (3.0, 0.6), (3.0, 1.0)] {
                    let reach = half + 0.6 * height;
                    never("traverser", crossings * each, &|t| {
                        let x = (PI * t / each - PI / 2.0).sin() as f32;
                        center + Vec2::new(reach * x, 0.0)
                    });
                }
                // trembler de ±3 px, posé sur ses cheveux
                never("trembler", 5.0, &|t| {
                    let x = if ((t * hz) as i64) % 2 == 0 { 3.0 } else { -3.0 };
                    center + Vec2::new(x, 0.0)
                });
                // un glissé lent, d'un bout à l'autre
                never("un glissé lent", 6.0, &|t| center + Vec2::new(-half * 3.0 + half * t as f32, 0.0));
                // la contourner : un grand ovale autour d'elle
                let middle = rect.min + rect.size * 0.5;
                never("la contourner", 6.0, &|t| {
                    let a = 2.0 * PI * t / 3.0;
                    middle
                        + Vec2::new(
                            (rect.size.x * 0.5 + 40.0 * pt) * a.cos() as f32,
                            (rect.size.y * 0.5 + 40.0 * pt) * a.sin() as f32,
                        )
                });
            }
        }
    }
    println!("{tried} caresses essayées, {} manquées : {missed:?}", missed.len());
    println!("faux positifs : {false_positives:?}");
    assert!(missed.is_empty() && false_positives.is_empty());
}

/// La largeur de la case de son dessin assis ou allongé, en pixels de ses planches.
fn picture_cell_width(picture: &Picture) -> f32 {
    match picture.drawing {
        Drawing::Perch(cell) => cell.strip.cell().0 as f32,
        Drawing::Lie(cell) => cell.strip.cell().0 as f32,
        _ => picture.rect.size.x,
    }
}

/// Dans une case large, son dessin est décalé de côté : de combien, en pixels de ses planches.
fn picture_shift(picture: &Picture) -> f32 {
    match picture.drawing {
        Drawing::Perch(cell) if cell.strip.cell().0 == sheets::WIDE => sheets::WIDE_SHIFT as f32,
        Drawing::Lie(cell) if cell.strip.cell().0 == sheets::lie::WIDE => sheets::lie::WIDE_SHIFT as f32,
        _ => 0.0,
    }
}

/// Sur la vraie carte graphique : sans planches, ou si la carte graphique les refuse, c'est son
/// dessin d'avant qui est dessiné, debout comme posée, sans planter.
#[test]
#[ignore = "confie des images à la vraie carte graphique de cette machine"]
fn without_her_sheets_or_refused_she_falls_back_to_her_old_drawing() {
    let _shared = together();
    let mut offscreen = Offscreen::new(64, 64).expect("une carte graphique");
    let sprite = assets::load_sprite().expect("son dessin d'avant");
    let cutout = (sprite.width, sprite.height);
    // planches présentes, mais la carte graphique refuse tout ce qui dépasse son dessin d'avant
    let (stand, perch, life) = (assets::stand::load(), assets::perch::load(), assets::life::load());
    let mut figure = Figure::new(sprite, stand, perch, life, HEIGHT, |image| {
        if image.width > cutout.0 || image.height > cutout.1 {
            Err(capri_render::RenderError::TooLarge {
                width: image.width,
                height: image.height,
                max: cutout.1,
            })
        } else {
            offscreen.add_image(image)
        }
    })
    .expect("son dessin d'avant suffit");
    assert!(!figure.look.has_stand() && !figure.look.has_perch() && !figure.look.has_life());
    let mut c = capri(&figure, (900, 900), Vec2::new(450.0, 800.0));
    c.step(0.0, 10);
    figure.look.update(&mut c, 10, true, true);
    c.settle_tilt();
    assert_eq!(figure.look.picture(&c).drawing, Drawing::Cutout);
    // posée : debout sur le bord, toujours son dessin d'avant
    let spot = Spot { window: 1, along: 100.0, left: 350.0, width: 400.0 };
    c.land(Perch { spot, feet: Vec2::new(450.0, 800.0) });
    figure.look.update(&mut c, 11, false, true);
    c.settle_tilt();
    assert_eq!(figure.look.picture(&c).drawing, Drawing::Cutout);
    assert!(!figure.look.wants_music(&c));
    // sans planches du tout : pareil
    let sprite = assets::load_sprite().expect("son dessin d'avant");
    let mut offscreen = Offscreen::new(64, 64).expect("une carte graphique");
    let figure =
        Figure::new(sprite, None, None, None, HEIGHT, |image| offscreen.add_image(image)).expect("confiée");
    let screen = Rect::new(Vec2::ZERO, Vec2::new(900.0, 900.0));
    let layers =
        figure.layers(&figure.look.picture(&capri(&figure, (900, 900), Vec2::new(450.0, 800.0))), screen);
    assert_eq!(layers.len(), 1);
    assert!(layers[0].1.ghost_strength > 0.0, "son dessin d'avant garde sa copie violette");
    assert_eq!(offscreen.image_bytes(), u64::from(cutout.0) * u64::from(cutout.1) * 4);
}

/// Ses planches de vie : son arrivée et son départ, image par image, leur début, leur milieu et
/// leur fin ; et la coupe entre la dernière image de son arrivée et la première de sa boucle (puis
/// entre sa boucle et la première image de son départ), côte à côte et superposées, avec la
/// ligne de ses pieds (en rouge) et le haut de ses cheveux dans sa boucle (en bleu).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn life_portraits() {
    let _shared = together();
    use capri_core::sheets::life;

    let dir = directory();
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_life(), "il faut les planches de vie et la pose debout");
    let feet = Vec2::new(450.0, 820.0);
    let mut c = capri(&scene.figure, size, feet);
    c.step(0.0, 0);
    scene.figure.look.enter(&mut c, 0);

    // son arrivée, chaque dessin (un toutes les deux images)
    let arrive = life::arriving().len();
    let mut drawings = Vec::new();
    for frame in (0..arrive).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        drawings.push((picture, scene.render(None, &[picture])));
    }
    let images: Vec<Vec<u8>> = drawings.iter().map(|(_, image)| image.clone()).collect();
    let (sheet, sheet_size) = contact(&images, size, 7);
    save(&dir, "vie-arrivee.png", &sheet, sheet_size);
    let (sheet, sheet_size) = contact(&[images[0].clone(), images[7].clone(), images[13].clone()], size, 3);
    save(&dir, "vie-arrivee-debut-milieu-fin.png", &sheet, sheet_size);
    let last_arrive = drawings[13].0;

    // la première image de sa boucle, juste après
    let first_loop = step(&mut scene, &mut c, arrive);
    assert!(matches!(first_loop.drawing, Drawing::Stand(_)), "{first_loop:?}");
    let cut = superposition(&mut scene, last_arrive, first_loop);
    save(&dir, "vie-superposition-arrivee.png", &cut.0, cut.1);

    // son départ, bien plus tard, au même endroit
    let before = step(&mut scene, &mut c, 300);
    scene.figure.look.vanish(&mut c, 300);
    let leave = life::leaving().len();
    let mut drawings = Vec::new();
    for frame in (300..300 + leave).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        drawings.push((picture, scene.render(None, &[picture])));
    }
    let images: Vec<Vec<u8>> = drawings.iter().map(|(_, image)| image.clone()).collect();
    let (sheet, sheet_size) = contact(&images, size, 6);
    save(&dir, "vie-depart.png", &sheet, sheet_size);
    // la fin : le dernier dessin qui montre quelque chose (le dernier de tous est vide)
    let (sheet, sheet_size) = contact(&[images[0].clone(), images[5].clone(), images[10].clone()], size, 3);
    save(&dir, "vie-depart-debut-milieu-fin.png", &sheet, sheet_size);
    let cut = superposition(&mut scene, drawings[0].0, before);
    save(&dir, "vie-superposition-depart.png", &cut.0, cut.1);
    step(&mut scene, &mut c, 300 + leave);
    assert!(scene.figure.look.is_gone());
    let k = stand::scale(HEIGHT);
    println!(
        "vie : {:.3} px d'écran par px de planche ; ses pieds sur la ligne {:.0}, la toile décalée de {:.1} px",
        k,
        before.rect.min.y + (life::STAND_LOWEST.1 + 1) as f32 * k,
        life::STAND_LEFT as f32 * k
    );
}

/// `life` (un dessin de ses planches de vie) et `standing` (un dessin de sa boucle debout), au
/// même endroit : trois cases côte à côte, `life` seul, `standing` seul, puis `standing` à moitié
/// transparent par-dessus `life` ; sur chacune, la ligne de ses pieds et le haut de ses cheveux
/// dans sa boucle. Recadrée autour d'elle.
fn superposition(scene: &mut Scene, life: Picture, standing: Picture) -> (Vec<u8>, (u32, u32)) {
    use capri_core::sheets::life as sheet;

    let rect = standing.rect;
    let k = rect.size.y / sheets::CELL_HEIGHT as f32;
    let feet_y = (rect.min.y + (sheet::STAND_LOWEST.1 + 1) as f32 * k).round();
    let feet_x = (rect.min.x + sheet::STAND_LOWEST.0 * rect.size.x / stand::CELL_WIDTH as f32).round();
    let top_y = (rect.min.y + stand::TOP as f32 * k).round();
    let width = scene.size.0 as f32;
    let marks = |scene: &Scene| {
        vec![
            Scene::rect(scene.feet_mark, Rect::new(Vec2::new(0.0, feet_y), Vec2::new(width, 2.0))),
            Scene::rect(scene.feet_mark, Rect::new(Vec2::new(feet_x, feet_y - 40.0), Vec2::new(2.0, 80.0))),
            Scene::rect(scene.top_mark, Rect::new(Vec2::new(0.0, top_y), Vec2::new(width, 2.0))),
        ]
    };
    let mut panels = Vec::new();
    for pictures in [vec![(life, 1.0)], vec![(standing, 1.0)], vec![(life, 1.0), (standing, 0.5)]] {
        let (w, h) = scene.size;
        let screen = Rect::new(Vec2::ZERO, Vec2::new(w as f32, h as f32));
        let mut layers = vec![Scene::rect(scene.desk, screen)];
        for (picture, opacity) in pictures {
            layers.extend(
                scene
                    .figure
                    .layers(&picture, screen)
                    .into_iter()
                    .map(|(id, draw)| (id, SpriteDraw { opacity, ..draw })),
            );
        }
        layers.extend(marks(scene));
        panels.push(scene.offscreen.render(&layers, None).expect("rendue"));
    }
    // recadrée : sa case de vie entière, et un peu de marge
    let frame = sheet::over_stand(rect);
    let at = ((frame.min.x - 20.0).max(0.0) as u32, (frame.min.y - 20.0).max(0.0) as u32);
    let crop_size = (
        ((frame.size.x + 40.0) as u32).min(scene.size.0 - at.0),
        ((frame.size.y + 40.0) as u32).min(scene.size.1 - at.1),
    );
    let cropped: Vec<Vec<u8>> = panels.iter().map(|panel| crop(panel, scene.size.0, at, crop_size)).collect();
    contact(&cropped, crop_size, 3)
}

/// Elle guette (le lot 9) : derrière le côté gauche, puis le côté droit d'une fenêtre dont le haut
/// touche presque le haut de la scène, comme dans l'app (`capri_core::perch::flanks`, son point
/// d'accroche au milieu du côté). Sortie : sa boucle, sa bouche ouverte, son clignement, son
/// clignement glitché ; le haut du milieu de ce qu'elle occupe (là où se pose son bandeau) en croix
/// bleue. Sa glissade, de rien de visible à penchée dehors. Et une grille de ce qui l'attrape (des
/// points jaunes là où le curseur la prendrait), pour voir que ce qui est caché laisse passer.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn lurk_portraits() {
    let _shared = together();
    use capri_core::perch::{self, Seen, Side};

    let dir = directory();
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    let look = &scene.figure.look;
    let (Some(lurking), Some(fit)) = (look.lurk_stature(), look.lurk_fit()) else {
        panic!("il faut ses planches debout")
    };
    let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    for side in Side::ALL {
        // la fenêtre de l'autre côté du milieu de la scène
        let window = match side {
            Side::Left => Rect::new(Vec2::new(450.0, 24.0), Vec2::new(430.0, 860.0)),
            Side::Right => Rect::new(Vec2::new(20.0, 24.0), Vec2::new(430.0, 860.0)),
        };
        let seen = [Seen { id: 1, rect: window }];
        let flank = perch::flanks(&seen, screen, lurking)
            .into_iter()
            .find(|flank| flank.side == side)
            .expect("un côté où elle tient");
        let lurk = flank.at((flank.lo + flank.hi) / 2.0);
        let name = match side {
            Side::Left => "gauche",
            Side::Right => "droite",
        };
        let mut c = capri(&scene.figure, size, Vec2::new(450.0, 820.0));
        c.lurk_on(lurk, fit);
        c.emerge();
        // sa glissade, au pas de l'écran (60 Hz), une image sur trois
        let mut glide = Vec::new();
        let mut frame = 0;
        while c.is_gliding() || glide.is_empty() {
            let picture = step(&mut scene, &mut c, frame / 2);
            if frame % 3 == 0 {
                glide.push(scene.render(Some(window), &[picture]));
            }
            c.step(1.0 / 60.0, frame / 2);
            frame += 1;
        }
        let (sheet, sheet_size) = contact(&glide, size, 6);
        save(&dir, &format!("guette-{name}-glissade.png"), &sheet, sheet_size);
        // sortie : sa boucle (dessin 0), sa bouche, son clignement, son clignement glitché
        let mut shots = Vec::new();
        // son tour suit l'image d'animation : 960, le début d'un tour où elle cligne (le 16e)
        for (tour_frame, talking) in [(0u64, false), (6, true), (28, false), (5 * 60 + 28, false)] {
            let frame = 960 + tour_frame;
            c.step(0.0, frame);
            scene.figure.look.update(&mut c, frame, talking, false);
            c.settle_tilt();
            let picture = scene.figure.look.picture(&c);
            let shown = scene.figure.look.shown(&c);
            let mut layers = vec![Scene::rect(scene.desk, screen)];
            layers.push(Scene::rect(scene.window, window));
            layers.push(Scene::rect(scene.title, Rect::new(window.min, Vec2::new(window.size.x, 56.0))));
            layers.extend(scene.figure.layers(&picture, screen));
            layers.extend(cross(
                scene.top_mark,
                Vec2::new(shown.min.x + shown.size.x / 2.0, shown.min.y),
                8.0,
            ));
            shots.push(scene.offscreen.render(&layers, None).expect("rendue"));
            if tour_frame == 0 {
                let lean = picture.lean.expect("penchée");
                println!(
                    "guette à {name} : le bord en x = {:.0}, sa hanche en ({:.0}, {:.0}), penchée de {:.1}°, \
                     ce qu'elle occupe de ({:.0}, {:.0}) à ({:.0}, {:.0})",
                    lean.wall,
                    lean.pivot.x,
                    lean.pivot.y,
                    lean.angle.to_degrees(),
                    shown.min.x,
                    shown.min.y,
                    shown.max().x,
                    shown.max().y
                );
            }
        }
        save(&dir, &format!("guette-{name}.png"), &shots[0], size);
        let (sheet, sheet_size) = contact(&shots, size, 4);
        save(&dir, &format!("guette-{name}-planche.png"), &sheet, sheet_size);
        // ce qui l'attrape : un point jaune tous les 6 pixels là où le curseur la prendrait
        let frame = 960;
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, false, false);
        c.settle_tilt();
        let picture = scene.figure.look.picture(&c);
        let mut layers = vec![Scene::rect(scene.desk, screen), Scene::rect(scene.window, window)];
        layers.extend(scene.figure.layers(&picture, screen));
        let mut caught = 0;
        for y in (0..size.1).step_by(6) {
            for x in (0..size.0).step_by(6) {
                let at = Vec2::new(x as f32, y as f32);
                if scene.figure.look.is_over(&c, at) {
                    caught += 1;
                    layers.push(Scene::rect(scene.cursor_mark, Rect::new(at, Vec2::new(2.0, 2.0))));
                    assert!(
                        picture.lean.is_some_and(|lean| lean.shows(at)),
                        "attrapée derrière la fenêtre en {at:?}"
                    );
                }
            }
        }
        assert!(caught > 50, "{caught}");
        let pixels = scene.offscreen.render(&layers, None).expect("rendue");
        save(&dir, &format!("guette-{name}-attrape.png"), &pixels, size);
    }
}

/// Elle guette depuis les bords de l'écran (le lot 13). La scène : un écran de 800 × 900 pixels, sa
/// barre des menus de 48 pixels en haut, entouré de 100 pixels clairs à gauche et à droite, hors de
/// l'écran (rien d'elle ne doit s'y dessiner). Au bord gauche (la pose de droite d'une fenêtre) et
/// au bord droit (celle de gauche), son point d'accroche au milieu de la part de l'écran où elle
/// guette (`capri_core::perch::edges`, sous la barre des menus) : sa glissade image par image ;
/// sortie, sa boucle, sa bouche, son clignement, son clignement glitché, le haut de son bandeau en
/// croix ; ce qui se voit d'elle (`Look::visible`, en bleu) et le cadre au-delà duquel le curseur ne
/// la rend pas timide (`roam::SHY`, en jaune) ; ce qui l'attrape ; et ses quatre tailles.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn edge_portraits() {
    let _shared = together();
    use capri_core::perch::{self, Side};
    use capri_core::roam::SHY;

    let dir = directory();
    let size = (1000, 900);
    let mut scene = Scene::new(size, HEIGHT);
    let whole = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    let screen = Rect::new(Vec2::new(100.0, 0.0), Vec2::new(800.0, 900.0));
    let menu = Rect::new(screen.min, Vec2::new(screen.size.x, 48.0));
    let area = Rect::new(Vec2::new(100.0, 48.0), Vec2::new(800.0, 852.0));
    // le cadre d'un rectangle, en traits de 2 pixels
    let frame_of = |id: ImageId, r: Rect| {
        [
            Scene::rect(id, Rect::new(r.min, Vec2::new(r.size.x, 2.0))),
            Scene::rect(id, Rect::new(Vec2::new(r.min.x, r.max().y - 2.0), Vec2::new(r.size.x, 2.0))),
            Scene::rect(id, Rect::new(r.min, Vec2::new(2.0, r.size.y))),
            Scene::rect(id, Rect::new(Vec2::new(r.max().x - 2.0, r.min.y), Vec2::new(2.0, r.size.y))),
        ]
    };
    // le dehors clair, l'écran sombre, sa barre des menus
    let backdrop = |scene: &Scene| {
        vec![
            Scene::rect(scene.window, whole),
            Scene::rect(scene.desk, screen),
            Scene::rect(scene.title, menu),
        ]
    };
    let mut sizes = Vec::new();
    for height in [240.0, 480.0, 600.0, 840.0] {
        scene.figure.look.set_height(height);
        let look = &scene.figure.look;
        let (Some(lurking), Some(fit)) = (look.lurk_stature(), look.lurk_fit()) else {
            panic!("il faut ses planches debout")
        };
        for side in Side::ALL {
            let edge = perch::edges(area, lurking)
                .into_iter()
                .find(|edge| edge.side == side)
                .expect("un bord de l'écran où elle tient");
            let lurk = edge.at((edge.lo + edge.hi) / 2.0);
            let name = match side {
                Side::Right => "gauche",
                Side::Left => "droit",
            };
            let mut c = capri(&scene.figure, size, Vec2::new(500.0, 820.0));
            c.lurk_on(lurk, fit);
            c.emerge();
            let mut glide = Vec::new();
            let mut frame = 0;
            while c.is_gliding() || frame == 0 {
                let picture = step(&mut scene, &mut c, frame / 2);
                if frame % 3 == 0 && height == HEIGHT {
                    let mut layers = backdrop(&scene);
                    layers.extend(scene.figure.layers(&picture, whole));
                    glide.push(scene.offscreen.render(&layers, None).expect("rendue"));
                }
                c.step(1.0 / 60.0, frame / 2);
                frame += 1;
            }
            // sortie : sa boucle (dessin 0), sa bouche, son clignement, son clignement glitché
            let mut shots = Vec::new();
            for (tour_frame, talking) in [(0u64, false), (6, true), (28, false), (5 * 60 + 28, false)] {
                let frame = 960 + tour_frame;
                c.step(0.0, frame);
                scene.figure.look.update(&mut c, frame, talking, false);
                c.settle_tilt();
                let look = &scene.figure.look;
                let picture = look.picture(&c);
                let (shown, seen) = (look.shown(&c), look.visible(&c));
                let shy = SHY * height;
                let ring =
                    Rect::new(seen.min - Vec2::new(shy, shy), seen.size + Vec2::new(2.0 * shy, 2.0 * shy));
                let mut layers = backdrop(&scene);
                layers.extend(scene.figure.layers(&picture, whole));
                layers.extend(frame_of(scene.top_mark, seen));
                layers.extend(frame_of(scene.cursor_mark, ring));
                layers.extend(cross(
                    scene.feet_mark,
                    Vec2::new(shown.min.x + shown.size.x / 2.0, shown.min.y),
                    8.0,
                ));
                let pixels = scene.offscreen.render(&layers, None).expect("rendue");
                if tour_frame == 0 {
                    let lean = picture.lean.expect("penchée");
                    println!(
                        "{:.0} % au bord {name} : le bord en x = {:.0}, sa hanche en ({:.0}, {:.0}), son image de x = \
                         {:.0} à {:.0}, ce qui se voit d'elle de ({:.0}, {:.0}) à ({:.0}, {:.0}) dans l'écran de x = {:.0} \
                         à {:.0} sous y = {:.0}",
                        height / 6.0,
                        lean.wall,
                        lean.pivot.x,
                        lean.pivot.y,
                        picture.rect.min.x,
                        picture.rect.max().x,
                        seen.min.x,
                        seen.min.y,
                        seen.max().x,
                        seen.max().y,
                        screen.min.x,
                        screen.max().x,
                        area.min.y
                    );
                    assert!(
                        seen.min.x >= area.min.x - 0.01
                            && seen.max().x <= area.max().x + 0.01
                            && seen.min.y >= area.min.y
                            && seen.max().y <= area.max().y,
                        "{height} : {seen:?}"
                    );
                    // dehors, rien d'elle : la marge claire est restée claire (rendue sans les repères)
                    let mut bare = backdrop(&scene);
                    bare.extend(scene.figure.layers(&picture, whole));
                    let plain = scene.offscreen.render(&bare, None).expect("rendue");
                    let outside = |x: u32| {
                        (0..size.1).all(|y| {
                            let at = ((y * size.0 + x) * 4) as usize;
                            plain[at..at + 3] == [WINDOW[0], WINDOW[1], WINDOW[2]]
                        })
                    };
                    let beyond: Vec<u32> = match side {
                        Side::Right => (0..100).collect(),
                        Side::Left => (900..1000).collect(),
                    };
                    assert!(
                        beyond.into_iter().all(outside),
                        "{height}, bord {name} : dessinée hors de l'écran"
                    );
                    sizes.push(pixels.clone());
                }
                shots.push(pixels);
            }
            if height == HEIGHT {
                let (sheet, sheet_size) = contact(&glide, size, 6);
                save(&dir, &format!("bord-{name}-glissade.png"), &sheet, sheet_size);
                save(&dir, &format!("bord-{name}.png"), &shots[0], size);
                let (sheet, sheet_size) = contact(&shots, size, 4);
                save(&dir, &format!("bord-{name}-planche.png"), &sheet, sheet_size);
                // ce qui l'attrape : un point jaune tous les 6 pixels là où le curseur la prendrait
                let picture = scene.figure.look.picture(&c);
                let mut layers = backdrop(&scene);
                layers.extend(scene.figure.layers(&picture, whole));
                let mut caught = 0;
                for y in (0..size.1).step_by(6) {
                    for x in (0..size.0).step_by(6) {
                        let at = Vec2::new(x as f32, y as f32);
                        if scene.figure.look.is_over(&c, at) {
                            caught += 1;
                            layers.push(Scene::rect(scene.cursor_mark, Rect::new(at, Vec2::new(2.0, 2.0))));
                            assert!(
                                at.x >= screen.min.x && at.x < screen.max().x,
                                "attrapée hors de l'écran en {at:?}"
                            );
                        }
                    }
                }
                assert!(caught > 50, "{caught}");
                let pixels = scene.offscreen.render(&layers, None).expect("rendue");
                save(&dir, &format!("bord-{name}-attrape.png"), &pixels, size);
            }
        }
    }
    // ses quatre tailles, au bord gauche puis au bord droit
    let (sheet, sheet_size) = contact(&sizes, size, 2);
    save(&dir, "bord-tailles.png", &sheet, sheet_size);
}

/// Une croix de `color` (une image de `Scene`) centrée en `at`, de `arm` pixels de chaque côté.
fn cross(id: ImageId, at: Vec2, arm: f32) -> [(ImageId, SpriteDraw); 2] {
    [
        Scene::rect(id, Rect::new(Vec2::new(at.x - arm, at.y - 1.0), Vec2::new(2.0 * arm, 2.0))),
        Scene::rect(id, Rect::new(Vec2::new(at.x - 1.0, at.y - arm), Vec2::new(2.0, 2.0 * arm))),
    ]
}

/// Ses gestes, image par image (un dessin sur deux images, trois pour son sourire) : tenue en
/// l'air (le curseur en croix jaune, sa mèche en croix bleue, qui se rejoignent à mesure que le
/// curseur bouge, et se recouvrent à la fin), lancée,
/// elle se relève (puis sa boucle : la coupe, superposée), elle sourit, elle marche (sur place
/// dans la planche, et sa position qui avance), son éclat assise, ses clignements glitchés.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn gesture_portraits() {
    let _shared = together();
    use capri_core::look::Gesture;
    use capri_core::sheets::life;

    let dir = directory();
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    let look = &scene.figure.look;
    assert!(
        life::Strip::MOVES.iter().all(|&strip| look.has_move(strip)) && look.can(Gesture::PerchGlitch),
        "il faut les planches de ses gestes"
    );

    // tenue en l'air, prise par la taille : son corps ne bouge pas à la prise ; puis le curseur
    // monte, puis va à droite, et elle glisse jusqu'à avoir sa mèche sous lui (une image sur quatre)
    let feet = Vec2::new(450.0, 820.0);
    let mut c = capri(&scene.figure, size, feet);
    c.step(0.0, 0);
    scene.figure.look.update(&mut c, 0, false, false);
    c.settle_tilt();
    let mut cursor = c.position() + Vec2::new(c.size().x * 0.5, c.size().y * 0.5);
    let grab = capri_core::input::Grab { at: cursor, since: 0.0, trail: Vec::new() };
    assert!(scene.figure.look.hold(&mut c, &grab));
    let mut held = Vec::new();
    for frame in 1..97u64 {
        cursor += if frame <= 48 { Vec2::new(0.0, -6.0) } else { Vec2::new(6.0, 0.0) };
        c.drag_to(cursor, frame as f64 / 24.0);
        let picture = step(&mut scene, &mut c, frame);
        let grip = scene.figure.look.grip(&c).expect("elle pend");
        if frame % 4 == 1 || frame == 96 {
            let screen = Rect::new(Vec2::ZERO, Vec2::new(900.0, 900.0));
            let mut layers = vec![Scene::rect(scene.desk, screen)];
            layers.extend(scene.figure.layers(&picture, screen));
            layers.extend(cross(scene.cursor_mark, cursor, 14.0));
            layers.extend(cross(scene.top_mark, grip, 6.0));
            held.push(scene.offscreen.render(&layers, None).expect("rendue"));
        }
        if frame == 1 || frame == 96 {
            println!(
                "tenue, image {frame} : sa mèche en ({:.1}, {:.1}), le curseur en ({:.1}, {:.1})",
                grip.x, grip.y, cursor.x, cursor.y
            );
        }
    }
    save(&dir, "geste-tenue.png", held.last().expect("rendue"), size);
    let (sheet, sheet_size) = contact(&held, size, 6);
    save(&dir, "geste-tenue-planche.png", &sheet, sheet_size);
    // lancée vers la gauche : étirée dans le sens de sa course, toujours en l'air
    c.drag_to(cursor + Vec2::new(-200.0, 0.0), 96.0 / 24.0 + 0.04);
    c.release(96.0 / 24.0 + 0.05);
    let thrown = step(&mut scene, &mut c, 97);
    let flying = scene.render(None, &[thrown]);
    let (sheet, sheet_size) = contact(&[held.last().expect("rendue").clone(), flying], size, 2);
    save(&dir, "geste-tenue-et-lancee.png", &sheet, sheet_size);

    // lâchée doucement : elle se relève, puis sa boucle
    let mut c = capri(&scene.figure, size, feet);
    c.step(0.0, 100);
    scene.figure.look.update(&mut c, 100, false, false);
    c.settle_tilt();
    let grip_at = c.position() + Vec2::new(100.0, 100.0);
    let grab = capri_core::input::Grab { at: grip_at, since: 0.0, trail: Vec::new() };
    assert!(scene.figure.look.hold(&mut c, &grab));
    step(&mut scene, &mut c, 101);
    c.release(100.0);
    let mut rise = Vec::new();
    let mut last = None;
    for frame in (102..102 + Gesture::Rise.frames()).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        last = Some(picture);
        rise.push(scene.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&rise, size, 5);
    save(&dir, "geste-se-releve.png", &sheet, sheet_size);
    let after = step(&mut scene, &mut c, 102 + Gesture::Rise.frames());
    let cut = superposition(&mut scene, last.expect("ses dessins"), after);
    save(&dir, "geste-se-releve-superposition.png", &cut.0, cut.1);

    // un clic : elle sourit, deux tours, un dessin sur trois images
    let mut c = capri(&scene.figure, size, feet);
    c.step(0.0, 300);
    scene.figure.look.update(&mut c, 300, false, false);
    c.settle_tilt();
    assert_eq!(scene.figure.look.poke(&mut c, 300), Some(Gesture::Grin));
    let mut grin = Vec::new();
    for frame in (300..348).step_by(3) {
        let picture = step(&mut scene, &mut c, frame);
        grin.push(scene.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&grin, size, 8);
    save(&dir, "geste-sourit.png", &sheet, sheet_size);
    let last = step(&mut scene, &mut c, 300 + Gesture::Grin.frames() - 1);
    let after = step(&mut scene, &mut c, 300 + Gesture::Grin.frames());
    let cut = superposition(&mut scene, last, after);
    save(&dir, "geste-sourit-superposition.png", &cut.0, cut.1);

    // elle marche vers la gauche : ses douze dessins, puis là où elle est toutes les 6 images
    let wide = (1800, 900);
    let mut street = Scene::new(wide, HEIGHT);
    let mut c = capri(&street.figure, wide, Vec2::new(1500.0, 820.0));
    c.step(0.0, 500);
    street.figure.look.update(&mut c, 500, false, false);
    c.settle_tilt();
    let to = c.feet().x - 1000.0;
    assert!(street.figure.look.walk(&mut c, 500, to));
    let speed = street.figure.look.walk_speed().expect("sa planche de marche");
    let mut drawings = Vec::new();
    let mut steps = Vec::new();
    let mut frame = 500;
    while c.is_walking() && frame < 524 {
        c.step(1.0 / 24.0, frame);
        street.figure.look.update(&mut c, frame, false, false);
        c.settle_tilt();
        let picture = street.figure.look.picture(&c);
        if (frame - 500) % 2 == 0 {
            drawings.push(street.render(None, &[picture]));
        }
        if (frame - 500) % 6 == 0 {
            steps.push(picture);
        }
        frame += 1;
    }
    let small = drawings.iter().map(|image| crop(image, wide.0, (1100, 100), (500, 800))).collect::<Vec<_>>();
    let (sheet, sheet_size) = contact(&small, (500, 800), 6);
    save(&dir, "geste-marche.png", &sheet, sheet_size);
    let trail = street.render(None, &steps);
    save(&dir, "geste-marche-trajet.png", &trail, wide);
    println!("marche : {speed:.1} px par seconde, {:.1} px par pas", life::WALK_STEP * stand::scale(HEIGHT));

    // assise : son éclat, puis sa boucle
    let window = Rect::new(Vec2::new(140.0, 480.0), Vec2::new(640.0, 420.0));
    let seat = Vec2::new(430.0, window.min.y);
    let mut c = perched(&mut scene, window, seat, 2000);
    let since = 2000 + sheets::arriving().len();
    step(&mut scene, &mut c, since + 10);
    assert_eq!(scene.figure.look.poke(&mut c, since + 10), Some(Gesture::PerchGlitch));
    let mut glitch = Vec::new();
    for frame in (since + 10..since + 10 + Gesture::PerchGlitch.frames() + 2).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        glitch.push(scene.render(Some(window), &[picture]));
    }
    let (sheet, sheet_size) = contact(&glitch, size, 6);
    save(&dir, "geste-eclat-assise.png", &sheet, sheet_size);

    // ses clignements glitchés : debout puis assise, au tour 5 (les dessins 24 à 31 debout, 28 à 35
    // assise), et le clignement ordinaire du tour 0 à côté ; une scène neuve, son dessin repartant
    // de zéro
    let mut scene = Scene::new(size, HEIGHT);
    let mut c = capri(&scene.figure, size, feet);
    let mut faces = Vec::new();
    for tour in [0u64, 5] {
        for drawing in [24u64, 26, 28, 30] {
            let picture = step(&mut scene, &mut c, tour * 60 + drawing);
            let s = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
            let center = picture.rect.min + Vec2::new(66.0 * s, 124.0 * s);
            let image = scene.render(None, &[picture]);
            faces.push(crop(
                &image,
                size.0,
                ((center.x - 150.0) as u32, (center.y - 150.0) as u32),
                (300, 300),
            ));
        }
    }
    let mut c = perched(&mut scene, window, seat, 3000);
    let since = 3000 + sheets::arriving().len();
    for tour in [0u64, 5] {
        for drawing in [28u64, 30, 32, 34] {
            let picture = step(&mut scene, &mut c, since + tour * 60 + drawing);
            let s = picture.rect.size.y / sheets::CELL_HEIGHT as f32;
            let center = picture.rect.min + Vec2::new(134.0 * s, 160.0 * s);
            let image = scene.render(Some(window), &[picture]);
            faces.push(crop(
                &image,
                size.0,
                ((center.x - 150.0) as u32, (center.y - 150.0) as u32),
                (300, 300),
            ));
        }
    }
    let (sheet, sheet_size) = contact(&faces, (300, 300), 8);
    save(&dir, "geste-clignements.png", &sheet, sheet_size);
}

impl crate::intro_view::Canvas for Offscreen {
    type Id = ImageId;

    fn create(&mut self, (width, height): (u32, u32)) -> Result<ImageId, capri_render::RenderError> {
        self.add_canvas(width, height)
    }

    fn paint(&mut self, id: ImageId, premultiplied: &[u8]) -> Result<(), capri_render::RenderError> {
        self.paint_canvas(id, premultiplied)
    }

    fn remove(&mut self, id: ImageId) {
        self.remove_image(id);
    }

    fn settle(&mut self) {
        Offscreen::settle(self);
    }
}

/// La graine des portraits du film : son glitch, tel qu'un lancement de cette graine le tirerait.
const FILM_SEED: u64 = 0x5eed_0008;

/// Les dessins du film que l'utilisateur veut voir en entier, par leur numéro (depuis 1).
const FILM_DRAWINGS: [u32; 9] = [1, 2, 4, 8, 11, 14, 18, 21, 22];

/// Le film « de tout près » et toute la suite, sur un faux écran de MacBook Pro 14" (3024 × 1964),
/// peints sur une seule toile et dessinés par le même code que l'app (`intro_view::film_layers`) :
/// - ses dessins 1, 2, 4, 8, 11, 14, 18, 21 et 22 entiers, avec leur glitch
///   (`film-glitch-<dessin>.png`) et sans (`film-<dessin>.png`) ; les deux extrêmes aussi sur un
///   écran 1080p (`film-glitch-1920x1080-<dessin>.png`), où l'image ne dépasse pas sur les côtés ;
/// - ses 22 dessins avec leur glitch, au huitième (`film-planche.png`) ;
/// - pour chaque entrée, toute la suite au huitième : le film puis l'entrée, une image sur deux,
///   jusqu'à ce qu'elle soit là (`suite-<entrée>-planche.png`) ; et le raccord, au quart : les
///   deux derniers dessins du film, puis les premières images de l'entrée
///   (`raccord-<entrée>.png`).
///
/// Dit aussi ce que fait le glitch à chaque dessin, et le temps de décoder chacun.
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies images et la vraie carte graphique"]
fn intro_portraits() {
    let _shared = together();
    use capri_core::intro::glitch::{self, Glitch};
    use capri_core::intro::{self, Play};

    use crate::intro_view::{film_layers, layer};

    let dir = directory();
    let film = intro::FILM;
    let sequence = assets::intro::sequence(film).expect("un dossier d'images");
    sequence.check().expect("toutes les images du film, à la bonne taille");
    let decoded = |position: u32| {
        let started = Instant::now();
        let mut pixels = sequence.decode(position).expect("lisible");
        capri_render::premultiply_in_place(&mut pixels);
        (pixels, started.elapsed())
    };
    let size = (3024u32, 1964u32);
    let mut scene = Scene::new(size, HEIGHT);
    let canvas = scene.offscreen.add_canvas(film.size.0, film.size.1).expect("la toile");
    let whole = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    let rect = intro::place(whole.size, film.size);
    println!("{} sur un écran {} × {} : en {rect:?}", film.name, size.0, size.1);
    println!(
        "graine {FILM_SEED:#x} : rafales aux dessins {:?} (depuis 0)",
        glitch::UP_CLOSE.bursts(FILM_SEED)
    );
    let mut wide = Offscreen::new(1920, 1080).expect("une carte graphique");
    let wide_desk = wide.add_image(SpriteImage { width: 1, height: 1, rgba: &DESK }).expect("le bureau");
    let wide_canvas = wide.add_canvas(film.size.0, film.size.1).expect("la toile");
    let wide_whole = Rect::new(Vec2::ZERO, Vec2::new(1920.0, 1080.0));
    let wide_rect = intro::place(wide_whole.size, film.size);

    let mut film_thumbs = Vec::new();
    let mut ending = Vec::new();
    let mut times = Vec::new();
    let mut most = 0;
    for position in 0..film.len() {
        let number = position + 1;
        let (pixels, took) = decoded(position);
        times.push(took.as_secs_f64() * 1000.0);
        scene.offscreen.paint_canvas(canvas, &pixels).expect("peinte");
        let glitch = Glitch::of(film, position, FILM_SEED, glitch::STRENGTH);
        let drawn = film_layers(canvas, rect, film.size, &glitch);
        most = most.max(drawn.len());
        println!(
            "dessin {number:2} : force {:.2}, {} bandes dont {} décalées et {} manquantes, doubles {:?} / {:?}, \
             tremblement {:?} : {} dessins",
            glitch.force,
            glitch.bands.len(),
            glitch.bands.iter().filter(|band| band.shift != 0 && !band.missing).count(),
            glitch.bands.iter().filter(|band| band.missing).count(),
            (glitch.doubles[0].offset, (glitch.doubles[0].opacity * 100.0).round()),
            (glitch.doubles[1].offset, (glitch.doubles[1].opacity * 100.0).round()),
            glitch.shake,
            drawn.len()
        );
        let mut layers = vec![Scene::rect(scene.desk, whole)];
        layers.extend(drawn);
        let image = scene.offscreen.render(&layers, None).expect("rendue");
        if FILM_DRAWINGS.contains(&number) {
            save(&dir, &format!("film-glitch-{number:02}.png"), &image, size);
            let plain = [Scene::rect(scene.desk, whole), layer(canvas, rect)];
            let image = scene.offscreen.render(&plain, None).expect("rendue");
            save(&dir, &format!("film-{number:02}.png"), &image, size);
        }
        if number == 1 || number == film.len() {
            wide.paint_canvas(wide_canvas, &pixels).expect("peinte");
            let mut layers = vec![Scene::rect(wide_desk, wide_whole)];
            layers.extend(film_layers(wide_canvas, wide_rect, film.size, &glitch));
            let image = wide.render(&layers, None).expect("rendue");
            save(&dir, &format!("film-glitch-1920x1080-{number:02}.png"), &image, (1920, 1080));
        }
        drop(pixels);
        film_thumbs.push(eighth(&image, size));
        if number + 2 > film.len() {
            ending.push(quarter(&image, size));
        }
    }
    let (sheet, sheet_size) = contact(&film_thumbs, (size.0 / 8, size.1 / 8), 6);
    save(&dir, "film-planche.png", &sheet, sheet_size);
    let slowest = times.iter().cloned().fold(0.0, f64::max);
    println!(
        "décoder et prémultiplier une image : {:.1} ms en moyenne, {slowest:.1} ms au plus (chacune est tenue {:.0} \
         ms) ; au plus {most} dessins pour une image du film",
        times.iter().sum::<f64>() / times.len() as f64,
        1000.0 * 2.0 / capri_core::FRAME_RATE
    );
    // la toile lâchée, comme l'app à la fin du film
    scene.offscreen.remove_image(canvas);
    scene.offscreen.settle();

    // pour chaque entrée : toute la suite, et le raccord
    let look = &scene.figure.look;
    let body = look.standing_size();
    let feet_uv = look.standing_feet();
    let start = Vec2::new(size.0 as f32 - body.x * 1.8, size.1 as f32 - body.y * 1.3);
    let home = start + Vec2::new(body.x * feet_uv.x, body.y * feet_uv.y);
    for entry in intro::LIST {
        let mut scene = Scene::new(size, HEIGHT);
        let mut c = capri(&scene.figure, size, home);
        c.step(0.0, 0);
        match entry.play {
            Play::Act(act) => assert!(scene.figure.look.perform(&mut c, act, 0), "{}", entry.key),
            Play::Plain => scene.figure.look.enter(&mut c, 0),
        }
        let mut thumbs = film_thumbs.clone();
        let mut joined = ending.clone();
        let mut frame = 0u64;
        let mut over = None;
        loop {
            let picture = scene.figure.look.picture(&c);
            if frame.is_multiple_of(2) || frame < 2 {
                let image = scene.render(None, &[picture]);
                if [0, 1, 2, 4, 6, 8].contains(&frame) {
                    joined.push(quarter(&image, size));
                }
                if frame.is_multiple_of(2) {
                    thumbs.push(eighth(&image, size));
                }
            }
            let done = !scene.figure.look.is_performing() && scene.figure.look.is_here();
            if done && over.is_none() {
                over = Some(frame);
            }
            if over.is_some_and(|at| frame >= at + 12) || frame > 400 {
                break;
            }
            frame += 1;
            c.step(1.0 / 24.0, frame);
            scene.figure.look.update(&mut c, frame, false, false);
            c.settle_tilt();
            let _ = scene.figure.look.take_performed();
        }
        let (sheet, sheet_size) = contact(&thumbs, (size.0 / 8, size.1 / 8), 8);
        save(&dir, &format!("suite-{}-planche.png", entry.key), &sheet, sheet_size);
        let (strip, strip_size) = contact(&joined, (size.0 / 4, size.1 / 4), 4);
        save(&dir, &format!("raccord-{}.png", entry.key), &strip, strip_size);
        println!("{} : là à l'image {over:?} après le film", entry.name);
    }
}

/// Le film joué pour de vrai, deux fois de suite, à 24 images par seconde, par `intro_view` (son
/// thread, sa toile) et dessiné avec son glitch (`IntroView::layers`), sur la vraie carte graphique
/// : combien de dessins montrés, à l'heure ou non, combien de dessins par image au plus, et
/// l'empreinte mémoire du processus (`phys_footprint`, lue par `/usr/bin/footprint`, mémoire
/// graphique comprise sur un Mac à puce Apple) avant, au plus haut pendant (aussi souvent que
/// l'outil répond), et après ; puis ce qui a changé, par catégorie. Ensuite, la carte graphique ne
/// garde rien du film : ni sa toile, ni les réglages de ses bandes (`SLOTS_KEPT` au plus).
#[test]
#[ignore = "joue les intros sur la vraie carte graphique, avec les vraies images"]
fn intro_played_for_real() {
    let _shared = together();
    use capri_core::intro::{self, End};

    use crate::intro_view::IntroView;

    // le rapport de `footprint` : son total, et ses lignes (« sale  propre  récupérable  régions
    // catégorie »)
    let report = || -> String {
        let output = std::process::Command::new("/usr/bin/footprint")
            .args(["-p", &std::process::id().to_string(), "-f", "bytes"])
            .output()
            .expect("footprint");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let total = |report: &str| -> u64 {
        report
            .split("Footprint: ")
            .nth(1)
            .and_then(|rest| rest.split(' ').next())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };
    let dirty = |report: &str| -> std::collections::BTreeMap<String, i64> {
        report
            .lines()
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                let bytes = fields.first()?.parse::<i64>().ok()?;
                (fields.get(1) == Some(&"B") && fields.len() > 7).then(|| (fields[7..].join(" "), bytes))
            })
            .collect()
    };
    let rss = move || total(&report());
    let mut offscreen = Offscreen::new(64, 64).expect("une carte graphique");
    // la carte graphique prête à dessiner (son pipeline, la relecture) avant de mesurer quoi que ce soit
    let _ = offscreen.render(&[], None).expect("rendue");
    // l'allocateur de macOS garde en réserve le dernier grand bloc lâché (« Malloc Large ») : sans
    // un premier bloc lâché avant de mesurer, cette réserve compterait dans « après ». L'app en a
    // déjà lâché de bien plus grands avant l'intro (ses planches, une fois confiées)
    let block = std::hint::black_box(vec![7u8; 1920 * 1080 * 4]);
    drop(block);
    std::thread::sleep(std::time::Duration::from_millis(300));
    // deux fois : la seconde dit si quelque chose reste d'une fois à l'autre, ou si ce qui reste
    // après la première est la réserve de l'allocateur
    let film = intro::FILM;
    for round in 0..2u64 {
        let sequence = assets::intro::sequence(film).expect("un dossier d'images");
        // la mémoire se lit sur un autre thread pendant qu'elle se joue
        let (stop, stopped) = std::sync::mpsc::channel::<()>();
        let first = report();
        let before = total(&first);
        let sampler = std::thread::spawn(move || {
            let (mut highest, mut samples) = (0, 0);
            while stopped.try_recv().is_err() {
                highest = highest.max(rss());
                samples += 1;
            }
            (highest, samples)
        });
        let started = Instant::now();
        let mut view: IntroView = IntroView::start(sequence, 0, FILM_SEED + round).expect("lancé");
        let mut painted = 0;
        let mut most = 0;
        let mut last = None;
        let end = loop {
            let frame = capri_core::frame_at(started.elapsed());
            if let Some(end) = view.step(frame, &mut offscreen) {
                break end;
            }
            if let Some((_, shown, _)) = view.picture(Vec2::new(64.0, 64.0))
                && last != Some(shown)
            {
                last = Some(shown);
                painted += 1;
                let layers = view.layers(Vec2::new(64.0, 64.0));
                most = most.max(layers.len());
                let _ = offscreen.render(&layers, None).expect("rendue");
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
        };
        let elapsed = started.elapsed();
        let first_after = view.close(&mut offscreen);
        // la toile lâchée : la carte graphique ne garde rien ; comme l'app à la fin du film
        // (`Running::film_over`), elle la rend tout de suite, avec les réglages de ses bandes, puis
        // un dessin de plus
        assert_eq!(offscreen.image_bytes(), 0);
        offscreen.settle();
        assert!(offscreen.slots() <= capri_render::SLOTS_KEPT, "{}", offscreen.slots());
        let _ = offscreen.render(&[], None).expect("rendue");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let _ = stop.send(());
        let (highest, samples) = sampler.join().expect("les mesures");
        let last = report();
        let after = total(&last);
        println!("{} : {end:?}, la première image prête en {first_after:?}", film.name);
        println!(
            "joué en {:.2} s, {painted} dessins à l'écran, au plus {most} dessins par image",
            elapsed.as_secs_f64()
        );
        println!(
            "empreinte mémoire : {:.1} Mo avant, {:.1} Mo au plus haut (+{:.1}, {samples} mesures), {:.1} Mo après ({:+.1})",
            before as f64 / 1e6,
            highest as f64 / 1e6,
            highest.saturating_sub(before) as f64 / 1e6,
            after as f64 / 1e6,
            (after as f64 - before as f64) / 1e6
        );
        let (was, is) = (dirty(&first), dirty(&last));
        for (category, bytes) in &is {
            let change = bytes - was.get(category).copied().unwrap_or(0);
            if change.abs() >= 256 * 1024 {
                println!("  {category} : {:+.1} Mo", change as f64 / 1e6);
            }
        }
        assert!(matches!(end, End::Played { .. }), "{end:?}");
        assert!(elapsed.as_secs_f64() < 1.0 + film.frames() as f64 / 24.0);
        assert!(most <= 3 * capri_core::intro::glitch::MAX_BANDS, "{most}");
    }
}

/// Une image de `rgba` (`size`) réduite au quart de chaque côté, pour une planche.
fn quarter(rgba: &[u8], size: (u32, u32)) -> Vec<u8> {
    let image = image::RgbaImage::from_raw(size.0, size.1, rgba.to_vec()).expect("une image");
    image::imageops::thumbnail(&image, size.0 / 4, size.1 / 4).into_raw()
}

/// De même, au huitième.
fn eighth(rgba: &[u8], size: (u32, u32)) -> Vec<u8> {
    let image = image::RgbaImage::from_raw(size.0, size.1, rgba.to_vec()).expect("une image");
    image::imageops::thumbnail(&image, size.0 / 8, size.1 / 8).into_raw()
}

/// Ses entrées, qu'elle joue elle-même, et « se matérialise », sur un faux écran de MacBook Pro 14" (3024 ×
/// 1964), à sa place du lancement (en bas à droite), à sa taille d'origine, son corps avancé d'un
/// vingt-quatrième de seconde par image comme dans l'app : une planche de chacune, un dessin sur
/// deux, au quart (`intro-<nom>-planche.png`), et quelques images entières
/// (`intro-<nom>-<image>.png`). « Arrive en marchant » deux fois : de hors de l'écran (sa place
/// près du bord), et de plus près après s'être matérialisée (`intro-marche-loin-…`).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn act_intro_portraits() {
    let _shared = together();
    use capri_core::intro::{self, Play};

    let dir = directory();
    let size = (3024u32, 1964u32);
    let mut scene = Scene::new(size, HEIGHT);
    let look = &scene.figure.look;
    // là où l'app la met au lancement : en bas à droite, au-dessus du Dock
    let body = look.standing_size();
    let feet_uv = look.standing_feet();
    let start = Vec2::new(size.0 as f32 - body.x * 1.8, size.1 as f32 - body.y * 1.3);
    let home = start + Vec2::new(body.x * feet_uv.x, body.y * feet_uv.y);
    let at_home = capri(&scene.figure, size, home);
    assert!(
        intro::Act::ALL.iter().all(|&act| look.can_perform(act, &at_home)),
        "il faut ses planches de vie et de gestes"
    );
    let far = Vec2::new(700.0, home.y);
    let mut cases: Vec<(String, Option<intro::Act>, Vec2)> = Vec::new();
    for entry in intro::LIST {
        match entry.play {
            Play::Act(act) => cases.push((entry.key.to_owned(), Some(act), home)),
            Play::Plain => cases.push((entry.key.to_owned(), None, home)),
        }
    }
    cases.push(("marche-loin".to_owned(), Some(intro::Act::Walk), far));
    for (name, act, feet) in cases {
        let mut c = capri(&scene.figure, size, feet);
        c.step(0.0, 0);
        match act {
            Some(act) => assert!(scene.figure.look.perform(&mut c, act, 0)),
            None => scene.figure.look.enter(&mut c, 0),
        }
        let mut thumbs = Vec::new();
        let mut kept = 0;
        let mut frame = 0u64;
        let mut over = None;
        loop {
            let picture = scene.figure.look.picture(&c);
            if frame.is_multiple_of(2) {
                let image = scene.render(None, &[picture]);
                if frame.is_multiple_of(12) || over == Some(frame) {
                    save(&dir, &format!("intro-{name}-{frame:03}.png"), &image, size);
                    kept += 1;
                }
                thumbs.push(quarter(&image, size));
            }
            let done = !scene.figure.look.is_performing() && scene.figure.look.is_here();
            if done && over.is_none() {
                over = Some(frame);
            }
            // un peu de sa boucle (ou la fin de son geste) après
            if over.is_some_and(|at| frame >= at + 24) || frame > 400 {
                break;
            }
            frame += 1;
            c.step(1.0 / 24.0, frame);
            scene.figure.look.update(&mut c, frame, false, false);
            c.settle_tilt();
            if let Some(end) = scene.figure.look.take_performed() {
                println!("{name} : {end:?}, ses pieds en ({:.0}, {:.0})", c.feet().x, c.feet().y);
            }
        }
        let (sheet, sheet_size) = contact(&thumbs, (size.0 / 4, size.1 / 4), 6);
        save(&dir, &format!("intro-{name}-planche.png"), &sheet, sheet_size);
        println!(
            "{name} : là à l'image {over:?}, {kept} images entières, sa place en ({:.0}, {:.0})",
            feet.x, feet.y
        );
        // une scène neuve pour la suivante : son dessin et son corps repartent de zéro
        scene = Scene::new(size, HEIGHT);
    }
}

/// Charge pour de vrai (le thread de `on_demand`, la carte graphique de `scene`) les planches de
/// repos que son dessin veut maintenant, au plus 60 s ; rend le temps mis.
fn load_rests(scene: &mut Scene) -> std::time::Duration {
    let started = Instant::now();
    loop {
        let wants = scene.figure.look.wants();
        let dressed = scene.figure.look.dressed();
        if (!wants.lying || dressed.lying) && (!wants.sleeping || dressed.sleeping) {
            return started.elapsed();
        }
        scene.figure.sync_rests(&mut scene.offscreen, Instant::now());
        assert!(started.elapsed().as_secs() < 60, "ses planches de repos n'arrivent pas");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Son repos : sur un bord, elle s'allonge (son éclat, image par image), allongée (sa boucle, un
/// clignement, sa parole), endormie, elle se rassoit, son départ allongée ; la superposition de
/// sa pose assise et de sa pose allongée sur le même bord (la ligne du bord en rouge, sa hanche
/// assise en bleu) ; debout, elle s'endort, puis se réveille (et la coupe vers sa boucle,
/// superposée).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn rest_portraits() {
    let _shared = together();
    use capri_core::look::{Gesture, Rest};
    use capri_core::sheets::{lie, life};

    let dir = directory();
    let size = (900, 900);
    let mut scene = Scene::new(size, HEIGHT);
    scene.figure.offer_rests(crate::figure::Rests {
        lying: assets::rest::lying(),
        sleeping: assets::rest::sleeping(),
    });
    let offered = scene.figure.look.offered();
    assert!(offered.lying && offered.sleeping, "il faut ses planches de repos");
    scene.figure.look.set_room_to_lie(true);
    // une fenêtre dont le haut est à 480 pixels ; assise vers la droite (elle s'allonge vers la gauche)
    let window = Rect::new(Vec2::new(60.0, 480.0), Vec2::new(800.0, 420.0));
    let seat = Vec2::new(640.0, window.min.y);
    let mut c = perched(&mut scene, window, seat, 0);
    let since = sheets::arriving().len() + 30;
    let seated = step(&mut scene, &mut c, since);
    // elle s'allonge : d'abord l'envie, ses planches chargées, puis son éclat
    assert!(!scene.figure.look.lie_down(&mut c, since), "pas encore chargées");
    let took = load_rests(&mut scene);
    println!(
        "pose allongée chargée en {} ms ; mémoire graphique : {:.1} Mo",
        took.as_millis(),
        scene.offscreen.image_bytes() as f64 / 1e6
    );
    assert!(scene.figure.look.lie_down(&mut c, since));
    let mut frames = Vec::new();
    for frame in (since..since + Gesture::LieGlitch.frames() + 4).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        frames.push(scene.render(Some(window), &[picture]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 6);
    save(&dir, "repos-s-allonge.png", &sheet, sheet_size);
    let lain = since + Gesture::LieGlitch.frames();
    let lying = step(&mut scene, &mut c, lain + 1);
    save(&dir, "repos-allongee.png", &scene.render(Some(window), &[lying]), size);
    // allongée : sa boucle, un clignement (tour 0, dessins 28 à 35), sa parole
    let mut poses = Vec::new();
    for (frame, talking) in
        [(lain + 1, false), (lain + 30, false), (lain + 32, false), (lain + 64, true), (lain + 70, true)]
    {
        c.step(0.0, frame);
        scene.figure.look.update(&mut c, frame, talking, false);
        c.settle_tilt();
        poses.push(scene.render(Some(window), &[scene.figure.look.picture(&c)]));
    }
    let (sheet, sheet_size) = contact(&poses, size, 5);
    save(&dir, "repos-allongee-planche.png", &sheet, sheet_size);
    // la superposition : assise et allongée, sur le même bord
    let cut = lying_over_seated(&mut scene, window, seated, lying);
    save(&dir, "repos-superposition-assise-allongee.png", &cut.0, cut.1);
    // endormie
    let asleep_at = lain + 120;
    step(&mut scene, &mut c, asleep_at);
    assert!(scene.figure.look.doze(&mut c, asleep_at));
    let mut sleeping = Vec::new();
    for frame in (asleep_at..asleep_at + 60).step_by(6) {
        let picture = step(&mut scene, &mut c, frame);
        sleeping.push(scene.render(Some(window), &[picture]));
    }
    let (sheet, sheet_size) = contact(&sleeping, size, 5);
    save(&dir, "repos-endormie.png", &sheet, sheet_size);
    // elle se rassoit : réveillée, l'éclat de sa pose assise, puis sa boucle
    let up = asleep_at + 100;
    step(&mut scene, &mut c, up);
    assert!(scene.figure.look.rouse(&mut c, up) && scene.figure.look.sit_up(&mut c, up));
    let mut frames = Vec::new();
    for frame in (up..up + Gesture::PerchGlitch.frames() + 4).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        frames.push(scene.render(Some(window), &[picture]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 6);
    save(&dir, "repos-se-rassoit.png", &sheet, sheet_size);
    assert_eq!(scene.figure.look.rest(), Rest::Awake);
    // allongée de nouveau, sa fenêtre se ferme : elle s'efface allongée
    let again = up + 200;
    step(&mut scene, &mut c, again);
    assert!(scene.figure.look.lie_down(&mut c, again));
    let gone = again + Gesture::LieGlitch.frames() + 10;
    step(&mut scene, &mut c, gone);
    c.take_off();
    let mut frames = Vec::new();
    for frame in (gone..gone + lie::leaving().len() + 2).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        frames.push(scene.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 7);
    save(&dir, "repos-depart-allongee.png", &sheet, sheet_size);

    // debout : elle s'endort, puis se réveille
    let mut scene = Scene::new(size, HEIGHT);
    scene.figure.offer_rests(crate::figure::Rests { lying: None, sleeping: assets::rest::sleeping() });
    let feet = Vec2::new(450.0, 820.0);
    let mut c = capri(&scene.figure, size, feet);
    let awake = step(&mut scene, &mut c, 10);
    assert!(!scene.figure.look.doze(&mut c, 10), "pas encore chargées");
    let took = load_rests(&mut scene);
    println!("sommeil debout chargé en {} ms", took.as_millis());
    assert!(scene.figure.look.doze(&mut c, 10));
    let mut frames = Vec::new();
    for frame in (10..10 + life::sleeping().len()).step_by(4) {
        let picture = step(&mut scene, &mut c, frame);
        frames.push(scene.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 8);
    save(&dir, "repos-endormie-debout.png", &sheet, sheet_size);
    let dozing = step(&mut scene, &mut c, 80);
    let cut = superposition(&mut scene, dozing, awake);
    save(&dir, "repos-endormie-debout-superposition.png", &cut.0, cut.1);
    assert!(scene.figure.look.rouse(&mut c, 100));
    let mut frames = Vec::new();
    let mut last = None;
    for frame in (100..100 + life::waking().len()).step_by(2) {
        let picture = step(&mut scene, &mut c, frame);
        last = Some(picture);
        frames.push(scene.render(None, &[picture]));
    }
    let (sheet, sheet_size) = contact(&frames, size, 7);
    save(&dir, "repos-reveil-debout.png", &sheet, sheet_size);
    let after = step(&mut scene, &mut c, 100 + life::waking().len());
    assert!(matches!(after.drawing, Drawing::Stand(_)), "{after:?}");
    let cut = superposition(&mut scene, last.expect("ses dessins"), after);
    save(&dir, "repos-reveil-debout-superposition.png", &cut.0, cut.1);
}

/// `lying` (allongée) et `seated` (assise) sur le même bord de `window` : trois cases côte à côte,
/// assise seule, allongée seule, puis assise à moitié transparente par-dessus allongée ; sur
/// chacune, la ligne du bord (en rouge) et sa hanche assise (en bleu, `lie::PERCH_HIP`). Recadrée
/// autour d'elles.
fn lying_over_seated(
    scene: &mut Scene,
    window: Rect,
    seated: Picture,
    lying: Picture,
) -> (Vec<u8>, (u32, u32)) {
    use capri_core::sheets::lie;

    let k = seated.rect.size.y / sheets::CELL_HEIGHT as f32;
    let hip_x = (seated.rect.min.x + lie::PERCH_HIP * k).round();
    let width = scene.size.0 as f32;
    let mut panels = Vec::new();
    for pictures in [vec![(seated, 1.0)], vec![(lying, 1.0)], vec![(lying, 1.0), (seated, 0.5)]] {
        let (w, h) = scene.size;
        let screen = Rect::new(Vec2::ZERO, Vec2::new(w as f32, h as f32));
        let mut layers = vec![
            Scene::rect(scene.desk, screen),
            Scene::rect(scene.window, window),
            Scene::rect(scene.title, Rect::new(window.min, Vec2::new(window.size.x, 56.0))),
        ];
        for (picture, opacity) in pictures {
            layers.extend(
                scene
                    .figure
                    .layers(&picture, screen)
                    .into_iter()
                    .map(|(id, draw)| (id, SpriteDraw { opacity, ..draw })),
            );
        }
        layers.push(Scene::rect(
            scene.feet_mark,
            Rect::new(Vec2::new(0.0, window.min.y - 1.0), Vec2::new(width, 2.0)),
        ));
        layers.push(Scene::rect(
            scene.top_mark,
            Rect::new(Vec2::new(hip_x - 1.0, window.min.y - 80.0), Vec2::new(2.0, 160.0)),
        ));
        panels.push(scene.offscreen.render(&layers, None).expect("rendue"));
    }
    // recadrée : ses deux cases entières, et un peu de marge
    let (a, b) = (lying.rect, seated.rect);
    let min = Vec2::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y));
    let max = Vec2::new(a.max().x.max(b.max().x), a.max().y.max(b.max().y));
    let at = ((min.x - 20.0).max(0.0) as u32, (min.y - 20.0).max(0.0) as u32);
    let crop_size = (
        ((max.x - min.x + 40.0) as u32).min(scene.size.0 - at.0),
        ((max.y - min.y + 40.0) as u32).min(scene.size.1 - at.1),
    );
    let cropped: Vec<Vec<u8>> = panels.iter().map(|panel| crop(panel, scene.size.0, at, crop_size)).collect();
    contact(&cropped, crop_size, 3)
}

/// L'empreinte mémoire de ce processus (`phys_footprint`, lue par `/usr/bin/footprint`, mémoire
/// graphique comprise sur un Mac à puce Apple), en octets.
#[cfg(target_os = "macos")]
fn footprint() -> u64 {
    let output = std::process::Command::new("/usr/bin/footprint")
        .args(["-p", &std::process::id().to_string(), "-f", "bytes"])
        .output()
        .expect("footprint");
    String::from_utf8_lossy(&output.stdout)
        .split("Footprint: ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Ses planches lues et confiées pour de vrai, comme au lancement de l'app (`Figure::new`, la vraie
/// carte graphique) : l'empreinte du processus avant, puis au repos une fois les planches lâchées,
/// et la mémoire graphique comptée.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "confie ses planches à la vraie carte graphique, et lit son empreinte mémoire"]
fn launch_weighed_for_real() {
    // seul : l'empreinte du processus entier ne doit rien compter des autres portraits
    let _alone = alone();
    let before = footprint();
    let mut scene = Scene::new((64, 64), HEIGHT);
    std::thread::sleep(std::time::Duration::from_millis(500));
    let confided = footprint();
    // une image rendue, et ce que la carte graphique tenait encore, rendu
    let _ = scene.offscreen.render(&[], None).expect("rendue");
    scene.offscreen.settle();
    std::thread::sleep(std::time::Duration::from_millis(500));
    let at_rest = footprint();
    println!(
        "au lancement : empreinte {:.1} Mo avant, {:.1} ses planches confiées, {:.1} après une image rendue ; \
         mémoire graphique comptée {:.1} Mo",
        before as f64 / 1e6,
        confided as f64 / 1e6,
        at_rest as f64 / 1e6,
        scene.offscreen.image_bytes() as f64 / 1e6
    );
}

/// Ses planches de repos chargées pour de vrai, comme dans l'app (le thread de `on_demand`, la vraie
/// carte graphique), puis lâchées une fois `on_demand::KEEP` passé : la mémoire graphique comptée
/// (`image_bytes`) et l'empreinte du processus ([`footprint`]), au repos (avant), au plus haut
/// pendant le chargement, une fois chargées, et après les avoir lâchées.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "charge ses planches de repos sur la vraie carte graphique, et lit son empreinte mémoire"]
fn rest_weighed_for_real() {
    // seul : l'empreinte du processus entier ne doit rien compter des autres portraits
    let _alone = alone();
    let total = footprint;
    for (name, lying) in [("pose allongée", true), ("sommeil debout", false)] {
        // une scène neuve pour chacune : son dessin repart de zéro
        let mut scene = Scene::new((64, 64), HEIGHT);
        scene.figure.offer_rests(crate::figure::Rests {
            lying: assets::rest::lying(),
            sleeping: assets::rest::sleeping(),
        });
        let _ = scene.offscreen.render(&[], None).expect("rendue");
        // sans amorce de l'allocateur : les grands blocs qu'il garde en réserve après les avoir vus
        // lâchés comptent dans ce qui reste, et c'est ce qu'on veut voir
        scene.offscreen.settle();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let at_rest = scene.offscreen.image_bytes();
        println!("au repos : {:.1} Mo de mémoire graphique comptée", at_rest as f64 / 1e6);
        // elle en a envie
        let mut c = capri(&scene.figure, scene.size, Vec2::new(32.0, 60.0));
        if lying {
            let window = Rect::new(Vec2::new(0.0, 40.0), Vec2::new(64.0, 24.0));
            c = perched(&mut scene, window, Vec2::new(40.0, 40.0), 0);
            scene.figure.look.set_room_to_lie(true);
            step(&mut scene, &mut c, 100);
            scene.figure.look.lie_down(&mut c, 100);
        } else {
            step(&mut scene, &mut c, 10);
            scene.figure.look.doze(&mut c, 10);
        }
        let before = total();
        let (stop, stopped) = std::sync::mpsc::channel::<()>();
        let sampler = std::thread::spawn(move || {
            let mut highest = 0;
            while stopped.try_recv().is_err() {
                highest = highest.max(total());
            }
            highest
        });
        let took = load_rests(&mut scene);
        // chargées : elle s'allonge, ou s'endort, pour de bon
        let rested =
            if lying { scene.figure.look.lie_down(&mut c, 100) } else { scene.figure.look.doze(&mut c, 10) };
        assert!(rested, "{name}");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let loaded = total();
        let bytes = scene.offscreen.image_bytes();
        // relevée (ou réveillée) : plus voulues, lâchées une fois KEEP passé, et rendues
        if lying {
            scene.figure.look.sit_up(&mut c, 101);
            step(&mut scene, &mut c, 101 + capri_core::look::LONGEST_GESTURE);
        } else {
            scene.figure.look.rouse(&mut c, 20);
            step(&mut scene, &mut c, 200);
        }
        assert_eq!(scene.figure.look.wants(), capri_core::look::Wants::default());
        let now = Instant::now();
        scene.figure.sync_rests(&mut scene.offscreen, now);
        scene.figure.sync_rests(
            &mut scene.offscreen,
            now + crate::on_demand::KEEP + std::time::Duration::from_secs(1),
        );
        assert_eq!(scene.offscreen.image_bytes(), at_rest, "{name} : tout est lâché");
        let _ = scene.offscreen.render(&[], None).expect("rendue");
        std::thread::sleep(std::time::Duration::from_millis(500));
        let _ = stop.send(());
        let highest = sampler.join().expect("les mesures");
        let after = total();
        println!(
            "{name} : chargée en {} ms ; mémoire graphique comptée {:.1} Mo (+{:.1}) ; empreinte {:.1} Mo avant, \
             {:.1} au plus haut (+{:.1}), {:.1} chargée (+{:.1}), {:.1} après l'avoir lâchée ({:+.1})",
            took.as_millis(),
            bytes as f64 / 1e6,
            (bytes - at_rest) as f64 / 1e6,
            before as f64 / 1e6,
            highest as f64 / 1e6,
            highest.saturating_sub(before) as f64 / 1e6,
            loaded as f64 / 1e6,
            loaded as f64 / 1e6 - before as f64 / 1e6,
            after as f64 / 1e6,
            (after as f64 - before as f64) / 1e6
        );
        // au-delà de ses textures, au plus haut : une grande planche à la fois et ce que
        // l'allocateur en garde (30 Mo mesurés le 30 novembre 2026, 54 quand son thread tenait la
        // bande et la grille de sa boucle allongée à la fois) ; lâchée, il ne reste au plus qu'une
        // bande en réserve dans l'allocateur (22,3 Mo, comme avant que ses boucles montrent tous
        // leurs dessins ; 45 Mo quand il en gardait deux)
        let textures = bytes - at_rest;
        let beyond = highest.saturating_sub(before).saturating_sub(textures);
        assert!(beyond < 40_000_000, "{name} : {:.1} Mo au-delà de ses textures", beyond as f64 / 1e6);
        let kept = after.saturating_sub(before);
        assert!(kept < 30_000_000, "{name} : {:.1} Mo gardés", kept as f64 / 1e6);
    }
}

/// Où elle est dessinée dans `image` : ce qui diffère nettement de `background`, la même scène
/// rendue sans elle (un booléen par pixel).
fn drawn(image: &[u8], background: &[u8]) -> Vec<bool> {
    image
        .as_chunks::<4>()
        .0
        .iter()
        .zip(background.as_chunks::<4>().0)
        .map(|(a, b)| (0..3).map(|i| u32::from(a[i].abs_diff(b[i]))).sum::<u32>() > 96)
        .collect()
}

/// Le décalage d'au plus 3 pixels qui rapproche le plus `b` de `a` (deux images rendues de `width`
/// pixels de large, passées par `drawn`) dans `zone` ; à égalité, aucun.
fn best_shift(a: &[bool], b: &[bool], width: u32, zone: Rect) -> (i32, i32) {
    let (w, h) = (width as i32, (a.len() / width as usize) as i32);
    let at = |image: &[bool], x: i32, y: i32| {
        (0..w).contains(&x) && (0..h).contains(&y) && image[(y * w + x) as usize]
    };
    let (x0, y0) = (zone.min.x.max(0.0) as i32, zone.min.y.max(0.0) as i32);
    let (x1, y1) = ((zone.max().x as i32).min(w), (zone.max().y as i32).min(h));
    let apart = |(dx, dy): (i32, i32)| {
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| at(a, x, y) != at(b, x + dx, y + dy))
            .count()
    };
    let shifts = (-3..=3).flat_map(|dx| (-3..=3).map(move |dy| (dx, dy)));
    shifts.min_by_key(|&shift| (apart(shift), shift != (0, 0))).unwrap_or((0, 0))
}

/// Ce qu'un tour rendu image par image a montré ([`one_tour`]).
struct Tour {
    /// Les images dont la suivante est décalée dans la zone regardée, et de combien.
    shifted: Vec<(usize, (i32, i32))>,
    /// Les images rendues pareilles à la suivante alors que leurs dessins diffèrent, ou l'inverse.
    mismatched: Vec<usize>,
    /// Combien d'images ont un dessin différent de la suivante.
    changes: usize,
}

/// Un tour de ses images (`pictures`, une par image d'animation), rendu sur `window`, et les pixels
/// de la case que montre chacune (`source`, lus dans ses planches) : les images dont l'image
/// suivante (la première, pour la dernière) est décalée dans `zone` ; celles qui sont rendues
/// pareilles à la suivante alors que leurs cases diffèrent (un dessin rendu à la place d'un autre),
/// ou l'inverse ; et les douze premières, recadrées autour de `zone`, sous `boucle-<name>.png`.
fn one_tour(
    scene: &mut Scene,
    dir: &Path,
    name: &str,
    window: Option<Rect>,
    pictures: &[Picture],
    zone: Rect,
    source: &dyn Fn(Drawing) -> Vec<u8>,
) -> Tour {
    let background = scene.render(window, &[]);
    let rendered: Vec<Vec<u8>> = pictures.iter().map(|picture| scene.render(window, &[*picture])).collect();
    let masks: Vec<Vec<bool>> = rendered.iter().map(|image| drawn(image, &background)).collect();
    let cells: Vec<Vec<u8>> = pictures.iter().map(|picture| source(picture.drawing)).collect();
    let next = |index: usize| (index + 1) % pictures.len();
    // ses clignements à glitch décalent de côté, exprès, des bandes de ses yeux : leurs images ne
    // comptent pas pour le décalage
    let glitchy = |picture: &Picture| match picture.drawing {
        Drawing::Stand(cell) => cell.strip == stand::Strip::StandBlinkGlitch,
        Drawing::Perch(cell) => cell.strip == sheets::Strip::PerchBlinkGlitch,
        _ => false,
    };
    let shifted: Vec<(usize, (i32, i32))> = (0..masks.len())
        .filter(|&index| !glitchy(&pictures[index]) && !glitchy(&pictures[next(index)]))
        .map(|index| (index, best_shift(&masks[index], &masks[next(index)], scene.size.0, zone)))
        .filter(|&(_, shift)| shift != (0, 0))
        .collect();
    let mismatched: Vec<usize> = (0..pictures.len())
        .filter(|&index| (cells[index] != cells[next(index)]) != (rendered[index] != rendered[next(index)]))
        .collect();
    let changes = (0..pictures.len()).filter(|&index| cells[index] != cells[next(index)]).count();
    let margin = 30.0;
    let at = ((zone.min.x - margin).max(0.0) as u32, (zone.min.y - margin).max(0.0) as u32);
    let crop_size = (
        ((zone.size.x + 2.0 * margin) as u32).min(scene.size.0 - at.0),
        ((zone.size.y + 2.0 * margin) as u32).min(scene.size.1 - at.1),
    );
    let crops: Vec<Vec<u8>> =
        rendered.iter().take(12).map(|image| crop(image, scene.size.0, at, crop_size)).collect();
    let (sheet, sheet_size) = contact(&crops, crop_size, 6);
    save(dir, &format!("boucle-{name}.png"), &sheet, sheet_size);
    println!(
        "boucle {name} : {} images, {changes} dessins différents du suivant, {} décalées de la suivante \
         {shifted:?}, {} rendues autrement que leurs dessins {mismatched:?}",
        pictures.len(),
        shifted.len(),
        mismatched.len()
    );
    Tour { shifted, mismatched, changes }
}

/// Ses boucles montrent chacun de leurs dessins, un par image (le lot 10). Pour chacune (assise :
/// un tour où elle cligne, un sans, un à glitch, sa parole, la musique ; debout : de même ;
/// guettant à gauche et à droite ; allongée : un tour où elle cligne, un sans, sa parole), un tour
/// entier rendu image par image par le code de l'app :
/// - deux images voisines diffèrent exactement quand leurs cases, lues dans ses planches, diffèrent
///   (un dessin rendu à la place d'un autre, « un sur deux » revenu, se voit ici) ;
/// - là où elle ne doit pas bouger (ses hanches sur le bord ; debout, son visage et ses pieds ;
///   allongée, son torse sur le bord ; guettant, ses yeux penchés), le décalage qui rapproche le
///   plus chaque image de la suivante est nul, sinon elle sauterait d'un pixel une image sur deux.
///
/// Et, pour les regarder, douze images de suite de chacune, recadrées (`boucle-<pose>.png`).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn loop_portraits() {
    let _shared = together();
    use capri_core::look::{BLINKS, GLITCHY_BLINK, Gesture, TOUR};
    use capri_core::perch::{self, Seen, Side};
    use capri_core::sheets::lie;

    // ses planches, telles qu'elles sont sur le disque : les cases que ses images doivent montrer
    let perch_sheets = assets::perch::load().expect("ses planches assises");
    let stand_sheets = assets::stand::load().expect("ses planches debout");
    let lie_dir = assets::rest::lying().expect("ses planches allongées");
    let lie_strips: Vec<(lie::Strip, image::RgbaImage)> =
        [lie::Strip::Lie, lie::Strip::LieTalk, lie::Strip::LieBlink]
            .into_iter()
            .map(|strip| {
                (strip, image::open(lie_dir.join(lie::DIR).join(strip.file())).expect("lue").into_rgba8())
            })
            .collect();
    let source = |drawing: Drawing| -> Vec<u8> {
        match drawing {
            Drawing::Perch(cell) => {
                let grid = perch_sheets.extra(cell.strip).unwrap_or_else(|| perch_sheets.get(cell.strip));
                sheets::cell_pixels(cell.strip, &grid.rgba, cell.index).expect("sa case")
            }
            Drawing::Stand(cell) => {
                let grid = stand_sheets.extra(cell.strip).unwrap_or_else(|| stand_sheets.get(cell.strip));
                stand::cell_pixels(cell.strip, &grid.rgba, cell.index).expect("sa case")
            }
            Drawing::Lie(cell) => {
                let (_, strip) =
                    lie_strips.iter().find(|(strip, _)| *strip == cell.strip).expect("sa planche");
                let (w, h) = cell.strip.cell();
                image::imageops::crop_imm(strip, cell.index * w, 0, w, h).to_image().into_raw()
            }
            other => panic!("pas une boucle : {other:?}"),
        }
    };
    let blink_tour = BLINKS.iter().position(|&blinks| blinks).expect("un tour où elle cligne") as u64;
    let plain_tour = BLINKS.iter().position(|&blinks| !blinks).expect("un tour sans") as u64;

    let dir = directory();
    let size = (900, 900);
    let window = Rect::new(Vec2::new(60.0, 480.0), Vec2::new(800.0, 420.0));
    let seat = Vec2::new(640.0, window.min.y);
    let mut tours = Vec::new();

    // assise : un tour où elle cligne, un sans, un à glitch, sa parole, la musique (prise au début
    // d'un tour)
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_perch(), "il faut ses planches assises");
    let mut c = perched(&mut scene, window, seat, 0);
    let since = sheets::arriving().len();
    let k = stand::perch_scale(HEIGHT);
    for (name, tour, talking, music) in [
        ("assise", blink_tour, false, false),
        ("assise-sans-clignement", plain_tour, false, false),
        ("assise-glitch", GLITCHY_BLINK, false, false),
        ("assise-parlant", 8, true, false),
        ("assise-musique", 9, false, true),
    ] {
        let from = since + tour * TOUR;
        let pictures: Vec<Picture> = (from..from + TOUR)
            .map(|frame| {
                c.step(0.0, frame);
                scene.figure.look.update(&mut c, frame, talking, music);
                c.settle_tilt();
                scene.figure.look.picture(&c)
            })
            .collect();
        assert!(pictures.iter().all(|picture| matches!(picture.drawing, Drawing::Perch(_))), "{name}");
        let rect = pictures[0].rect;
        let zone = Rect::new(Vec2::new(rect.min.x, seat.y - 30.0 * k), Vec2::new(rect.size.x, 36.0 * k));
        tours.push((name, one_tour(&mut scene, &dir, name, Some(window), &pictures, zone, &source)));
    }

    // debout : un tour où elle cligne, un sans, un à glitch, à la même place à chaque image, droite
    // (son flottement, qui la déplace toutes les six images, et son balancement, qui la penche de
    // même, ne sont pas ce qu'on regarde ici)
    let mut scene = Scene::new(size, HEIGHT);
    assert!(scene.figure.look.has_stand(), "il faut ses planches debout");
    let mut c = capri(&scene.figure, size, Vec2::new(450.0, 820.0));
    for (name, tour) in
        [("debout", blink_tour), ("debout-sans-clignement", plain_tour), ("debout-glitch", GLITCHY_BLINK)]
    {
        let pictures: Vec<Picture> =
            (tour * TOUR..(tour + 1) * TOUR).map(|frame| step(&mut scene, &mut c, frame)).collect();
        assert!(pictures.iter().all(|picture| matches!(picture.drawing, Drawing::Stand(_))));
        let rect = pictures[0].rect;
        let pictures: Vec<Picture> =
            pictures.into_iter().map(|picture| Picture { rect, tilt: None, ..picture }).collect();
        let s = rect.size.y / sheets::CELL_HEIGHT as f32;
        for (part, rows) in [("visage", (100.0, 140.0)), ("pieds", (300.0, stand::BOTTOM as f32))] {
            let zone = Rect::new(
                Vec2::new(rect.min.x, rect.min.y + rows.0 * s),
                Vec2::new(rect.size.x, (rows.1 - rows.0) * s),
            );
            let name = format!("{name}-{part}");
            let tour = one_tour(&mut scene, &dir, &name, None, &pictures, zone, &source);
            tours.push((if part == "visage" { "debout, son visage" } else { "debout, ses pieds" }, tour));
        }
    }

    // guettant, à gauche et à droite : sa boucle penchée, ses yeux, huit tours (ses clignements,
    // ordinaires et à glitch, et les tours sans)
    let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
    let (Some(lurking), Some(fit)) = (scene.figure.look.lurk_stature(), scene.figure.look.lurk_fit()) else {
        panic!("il faut ses planches debout")
    };
    for side in Side::ALL {
        let window = match side {
            Side::Left => Rect::new(Vec2::new(450.0, 24.0), Vec2::new(430.0, 860.0)),
            Side::Right => Rect::new(Vec2::new(20.0, 24.0), Vec2::new(430.0, 860.0)),
        };
        let seen = [Seen { id: 1, rect: window }];
        let flank = perch::flanks(&seen, screen, lurking)
            .into_iter()
            .find(|flank| flank.side == side)
            .expect("un côté où elle tient");
        let mut c = capri(&scene.figure, size, Vec2::new(450.0, 820.0));
        c.lurk_on(flank.at((flank.lo + flank.hi) / 2.0), fit);
        c.emerge();
        let mut frame = 0;
        while c.is_gliding() {
            step(&mut scene, &mut c, frame / 2);
            c.step(1.0 / 60.0, frame / 2);
            frame += 1;
        }
        let pictures: Vec<Picture> =
            (960..960 + 8 * TOUR).map(|frame| step(&mut scene, &mut c, frame)).collect();
        let (picture, lean) = (pictures[0], pictures[0].lean.expect("penchée"));
        let k = picture.rect.size.x / stand::CELL_WIDTH as f32;
        let ((x0, y0), (x1, y1)) = stand::EYES;
        let eyes = Vec2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0);
        let center = lean.turned(picture.rect.min + eyes * k);
        let zone = Rect::new(center - Vec2::new(20.0 * k, 12.0 * k), Vec2::new(40.0 * k, 24.0 * k));
        let name = match side {
            Side::Left => "guette-gauche",
            Side::Right => "guette-droite",
        };
        tours.push((name, one_tour(&mut scene, &dir, name, Some(window), &pictures, zone, &source)));
    }

    // allongée : un tour où elle cligne, un sans, sa parole
    let mut scene = Scene::new(size, HEIGHT);
    scene.figure.offer_rests(crate::figure::Rests { lying: assets::rest::lying(), sleeping: None });
    assert!(scene.figure.look.offered().lying, "il faut ses planches de repos");
    scene.figure.look.set_room_to_lie(true);
    let mut c = perched(&mut scene, window, seat, 0);
    let since = sheets::arriving().len() + 30;
    step(&mut scene, &mut c, since);
    assert!(!scene.figure.look.lie_down(&mut c, since), "pas encore chargées");
    load_rests(&mut scene);
    assert!(scene.figure.look.lie_down(&mut c, since));
    let lain = since + Gesture::LieGlitch.frames();
    let k = lie::scale(HEIGHT);
    for (name, tour, talking) in [
        ("allongee", blink_tour, false),
        ("allongee-sans-clignement", plain_tour, false),
        ("allongee-parlant", 8, true),
    ] {
        let from = lain + tour * TOUR;
        let pictures: Vec<Picture> = (from..from + TOUR)
            .map(|frame| {
                c.step(0.0, frame);
                scene.figure.look.update(&mut c, frame, talking, false);
                c.settle_tilt();
                scene.figure.look.picture(&c)
            })
            .collect();
        assert!(pictures.iter().all(|picture| matches!(picture.drawing, Drawing::Lie(_))), "{name}");
        let rect = pictures[0].rect;
        let zone = Rect::new(Vec2::new(rect.min.x, seat.y - 22.0 * k), Vec2::new(rect.size.x, 26.0 * k));
        tours.push((name, one_tour(&mut scene, &dir, name, Some(window), &pictures, zone, &source)));
    }

    for (name, tour) in &tours {
        assert!(tour.shifted.is_empty(), "{name} : des images décalées de la suivante {:?}", tour.shifted);
        assert!(
            tour.mismatched.is_empty(),
            "{name} : rendues autrement que leurs dessins {:?}",
            tour.mismatched
        );
        // la plupart de ses dessins diffèrent du suivant : la boucle a bien avancé
        assert!(tour.changes >= 40, "{name} : {} dessins différents du suivant", tour.changes);
    }
}

/// Une carte graphique qui refuserait toute image dont un côté dépasse `max` pixels, devant la
/// vraie (`Offscreen`) : de quoi voir ce que font ses grilles devant une plus petite limite.
struct Limited<'a> {
    offscreen: &'a mut Offscreen,
    max: u32,
}

impl crate::intro_view::Canvas for Limited<'_> {
    type Id = ImageId;

    fn create(&mut self, (width, height): (u32, u32)) -> Result<ImageId, capri_render::RenderError> {
        if width > self.max || height > self.max {
            return Err(capri_render::RenderError::TooLarge { width, height, max: self.max });
        }
        self.offscreen.add_canvas(width, height)
    }

    fn paint(&mut self, id: ImageId, premultiplied: &[u8]) -> Result<(), capri_render::RenderError> {
        self.offscreen.paint_canvas(id, premultiplied)
    }

    fn remove(&mut self, id: ImageId) {
        self.offscreen.remove_image(id);
    }

    fn settle(&mut self) {
        self.offscreen.settle();
    }
}

/// Ses grilles devant la vraie carte graphique de cette machine, puis devant une limite plus
/// petite : la plus grande, celle de ses boucles allongées (2 232 × 2 500 px depuis qu'elles montrent
/// leurs 60 dessins), est acceptée ici ; refusée (une carte qui s'arrêterait à 2 304 px, la borne que
/// ses grilles tenaient jusque-là), elle ne s'allonge jamais, tout ce qui a été confié est rendu, et
/// le reste ne change pas ; à 2 048 px (`wgpu::Limits::downlevel_defaults`), sa boucle assise
/// (1 960 × 2 304 px) est refusée aussi : elle reste debout sur les fenêtres, ses planches debout et
/// de vie gardées.
#[test]
#[ignore = "confie ses planches à la vraie carte graphique de cette machine"]
fn her_largest_grids_are_accepted_here_and_refused_she_does_without() {
    let _shared = together();
    use capri_core::look::Wants;
    use capri_core::sheets::lie;

    // la limite de cette carte graphique, sans rien lui confier
    let mut offscreen = Offscreen::new(64, 64).expect("une carte graphique");
    let Err(capri_render::RenderError::TooLarge { max, .. }) = offscreen.add_canvas(u32::MAX, 1) else {
        panic!("une image démesurée acceptée")
    };
    println!("cette carte graphique accepte des images jusqu'à {max} px de côté");
    let (gw, gh) = lie::shown(lie::Strip::Lie).grid_size();
    assert!(gw.max(gh) == 2500 && 2500 <= max, "{gw} × {gh}, {max}");

    // refusée au-delà de 2 304 px : elle ne s'allonge jamais, tout est rendu
    let mut scene = Scene::new((64, 64), HEIGHT);
    assert!(scene.figure.look.has_stand() && scene.figure.look.has_perch() && scene.figure.look.has_life());
    scene.figure.offer_rests(crate::figure::Rests { lying: assets::rest::lying(), sleeping: None });
    let at_rest = scene.offscreen.image_bytes();
    let window = Rect::new(Vec2::new(0.0, 40.0), Vec2::new(64.0, 24.0));
    let mut c = perched(&mut scene, window, Vec2::new(40.0, 40.0), 0);
    scene.figure.look.set_room_to_lie(true);
    step(&mut scene, &mut c, 100);
    assert!(!scene.figure.look.lie_down(&mut c, 100), "pas encore chargées");
    assert!(scene.figure.look.wants().lying);
    let started = Instant::now();
    while scene.figure.look.offered().lying {
        let mut limited = Limited { offscreen: &mut scene.offscreen, max: 2304 };
        scene.figure.sync_rests(&mut limited, Instant::now());
        assert!(started.elapsed().as_secs() < 60, "le chargement ne finit pas");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(scene.figure.look.offered(), Wants::default(), "elle s'en passe");
    assert_eq!(scene.offscreen.image_bytes(), at_rest, "tout ce qui a été confié est rendu");
    assert!(!scene.figure.look.lie_down(&mut c, 101), "elle ne s'allonge jamais");
    let picture = step(&mut scene, &mut c, 102);
    assert!(matches!(picture.drawing, Drawing::Perch(_)), "assise, comme avant : {picture:?}");

    // refusées au-delà de 2 048 px : sa boucle assise aussi
    let sprite = assets::load_sprite().expect("son dessin d'avant");
    let (stand, perch, life) = (assets::stand::load(), assets::perch::load(), assets::life::load());
    let mut offscreen = Offscreen::new(64, 64).expect("une carte graphique");
    let figure = Figure::new(sprite, stand, perch, life, HEIGHT, |image| {
        if image.width.max(image.height) > 2048 {
            Err(capri_render::RenderError::TooLarge { width: image.width, height: image.height, max: 2048 })
        } else {
            offscreen.add_image(image)
        }
    })
    .expect("son dessin d'avant suffit");
    assert!(figure.look.has_stand() && figure.look.has_life() && !figure.look.has_perch());
}

/// Le lot 7 : ses planches tournées offertes (`assets::sides::turned`), comme au lancement de l'app.
fn offer_sides(scene: &mut Scene) {
    let moves = scene.figure.look.moves();
    let mut extras = Vec::new();
    if moves.perch_glitch {
        extras.push(sheets::Strip::PerchGlitch);
    }
    if moves.perch_blink_glitch {
        extras.push(sheets::Strip::PerchBlinkGlitch);
    }
    let turned = assets::sides::turned(moves.stand_blink_glitch, &extras);
    scene.figure.offer_turned(turned);
    let turns = scene.figure.look.turns();
    assert!(turns.stand && turns.perch && turns.lie, "il faut ses planches tournées : {turns:?}");
}

/// Ses planches de chaque côté chargées comme dans l'app (`Figure::sync_rests`), jusqu'à ce que
/// `ready` le dise.
fn sync_until(scene: &mut Scene, ready: impl Fn(&capri_core::look::Look) -> bool) -> std::time::Duration {
    let started = Instant::now();
    while !ready(&scene.figure.look) {
        scene.figure.sync_rests(&mut scene.offscreen, Instant::now());
        assert!(started.elapsed().as_secs() < 60, "ses planches n'arrivent pas");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    started.elapsed()
}

/// Le lot 7 : chacune de ses poses de ses deux côtés, côte à côte (à gauche de l'écran son côté
/// ordinaire, à droite son côté tourné : `cotes-*.png`) : debout, assise, parlant, en musique,
/// allongée, endormie, son arrivée et son départ assise, un éclat ; une scène où elle est à gauche et
/// à droite de l'écran (`cotes-gauche-et-droite.png`). Vérifie, sur les images rendues, que son côté
/// tourné est bien un autre dessin que le miroir de l'ordinaire. Et mesure ce que change la coupe
/// quand, debout et tournée, elle se met à parler (elle revient à son côté ordinaire).
#[test]
#[ignore = "écrit des images PNG dans CAPRI_PORTRAITS_DIR, avec les vraies planches et la vraie carte graphique"]
fn sides_portraits() {
    use capri_core::look::Gesture;
    use capri_core::sheets::{Aspect, lie};

    let _shared = together();
    let dir = directory();
    // une scène assez large pour la voir entière allongée, de chaque côté (ordinaire, sa tête à
    // gauche de son point posé ; tournée, à droite)
    let size = (1400, 900);
    // à gauche (son côté ordinaire) et à droite (son côté tourné) de l'écran, hors de la bande morte
    let window_at = |x: f32| Rect::new(Vec2::new(x - 300.0, 480.0), Vec2::new(600.0, 420.0));
    let places = [(Aspect::Ordinary, 600.0), (Aspect::Turned, 800.0)];
    let mut sheets_of: Vec<(&str, Vec<Vec<u8>>)> = Vec::new();
    let mut push = |name: &'static str, image: Vec<u8>| match sheets_of.iter_mut().find(|(n, _)| *n == name) {
        Some((_, images)) => images.push(image),
        None => sheets_of.push((name, vec![image])),
    };
    let mut standing_pictures = Vec::new();
    for (aspect, x) in places {
        let mut scene = Scene::new(size, HEIGHT);
        scene.figure.offer_rests(crate::figure::Rests { lying: assets::rest::lying(), sleeping: None });
        offer_sides(&mut scene);
        // debout aussi, pour la voir (`look::STANDS_TURNED`, `false` dans l'app : debout, toujours
        // son côté ordinaire)
        scene.figure.look.set_stands_turned(true);
        scene.figure.look.set_room_to_lie(true);
        // ses planches debout tournées, puis assises du côté où elle ira
        let took = sync_until(&mut scene, |look| look.sides_dressed().stand[1]);
        println!("debout tournée chargée en {} ms", took.as_millis());
        scene.figure.look.head_for(x, Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32)));
        sync_until(&mut scene, |look| look.sides_dressed().perch[aspect.index()]);
        // debout, là : elle y apparaît
        let mut c = capri(&scene.figure, size, Vec2::new(x, 820.0));
        scene.figure.look.enter(&mut c, 0);
        let stood = step(&mut scene, &mut c, 60);
        assert_eq!((scene.figure.look.aspect(), stood.aspect), (aspect, aspect));
        push("cotes-debout.png", scene.render(None, &[stood]));
        standing_pictures.push(stood);
        // assise, sur le bord d'une fenêtre là
        let window = window_at(x);
        let seat = Vec2::new(x, window.min.y);
        let mut c = perched(&mut scene, window, seat, 100);
        assert_eq!(scene.figure.look.aspect(), aspect, "assise");
        let mut arrive = Vec::new();
        for frame in (100..100 + sheets::arriving().len()).step_by(6) {
            let picture = step(&mut scene, &mut c, frame);
            assert_eq!(picture.aspect, aspect);
            arrive.push(scene.render(Some(window), &[picture]));
        }
        push("cotes-arrivee-assise.png", contact(&arrive, size, arrive.len()).0);
        let since = 100 + sheets::arriving().len();
        let sitting = step(&mut scene, &mut c, since + 3);
        push("cotes-assise.png", scene.render(Some(window), &[sitting]));
        c.step(0.0, since + 13);
        scene.figure.look.update(&mut c, since + 13, true, false);
        push("cotes-assise-parlant.png", scene.render(Some(window), &[scene.figure.look.picture(&c)]));
        for frame in [since + 60, since + 90] {
            c.step(0.0, frame);
            scene.figure.look.update(&mut c, frame, false, true);
        }
        let grooving = scene.figure.look.picture(&c);
        assert!(matches!(grooving.drawing, Drawing::Perch(cell) if cell.strip == sheets::Strip::PerchMusic));
        push("cotes-assise-musique.png", scene.render(Some(window), &[grooving]));
        // un éclat
        let poked = since + 200;
        step(&mut scene, &mut c, poked);
        assert_eq!(scene.figure.look.poke(&mut c, poked), Some(Gesture::PerchGlitch));
        let mut glitch = Vec::new();
        for frame in (poked..poked + Gesture::PerchGlitch.frames()).step_by(4) {
            let picture = step(&mut scene, &mut c, frame);
            glitch.push(scene.render(Some(window), &[picture]));
        }
        push("cotes-eclat-assise.png", contact(&glitch, size, glitch.len()).0);
        // allongée, de son côté, puis endormie
        let lie_at = poked + 100;
        step(&mut scene, &mut c, lie_at);
        assert!(!scene.figure.look.lie_down(&mut c, lie_at), "pas encore chargée");
        sync_until(&mut scene, |look| look.dressed().lying);
        assert!(scene.figure.look.lie_down(&mut c, lie_at));
        let lain = step(&mut scene, &mut c, lie_at + Gesture::LieGlitch.frames() + 5);
        assert!(matches!(lain.drawing, Drawing::Lie(_)) && lain.aspect == aspect, "{lain:?}");
        push("cotes-allongee.png", scene.render(Some(window), &[lain]));
        let asleep = lie_at + 100;
        step(&mut scene, &mut c, asleep);
        assert!(scene.figure.look.doze(&mut c, asleep));
        let sleeping = step(&mut scene, &mut c, asleep + 9);
        push("cotes-endormie.png", scene.render(Some(window), &[sleeping]));
        assert!(
            scene.figure.look.rouse(&mut c, asleep + 20) && scene.figure.look.sit_up(&mut c, asleep + 20)
        );
        // son départ assise
        let gone = asleep + 100;
        step(&mut scene, &mut c, gone);
        c.take_off();
        let mut leave = Vec::new();
        for frame in (gone..gone + sheets::leaving().len()).step_by(4) {
            let picture = step(&mut scene, &mut c, frame);
            leave.push(scene.render(Some(window), &[picture]));
        }
        push("cotes-depart-assise.png", contact(&leave, size, leave.len()).0);
        let _ = lie::Strip::Lie;
    }
    for (name, images) in &sheets_of {
        assert_eq!(images.len(), 2, "{name}");
        // l'image de chaque côté est déjà une planche (une ligne d'images) : l'une sous l'autre
        let width = images[0].len() / 4 / size.1 as usize;
        let (sheet, sheet_size) = contact(images, (width as u32, size.1), 1);
        save(&dir, name, &sheet, sheet_size);
    }
    // son côté tourné n'est pas le miroir de l'ordinaire : debout, rendue à la même place, la moitié
    // de ses pixels au moins diffère de ce miroir (les couleurs de ses membres échangées)
    let mut scene = Scene::new(size, HEIGHT);
    offer_sides(&mut scene);
    scene.figure.look.set_stands_turned(true);
    sync_until(&mut scene, |look| look.sides_dressed().stand[1]);
    let at = Rect::new(Vec2::new(300.0, 200.0), standing_pictures[0].rect.size);
    let ordinary = scene.render(None, &[Picture { rect: at, ..standing_pictures[0] }]);
    let turned = scene
        .render(None, &[Picture { rect: at, drawing: standing_pictures[0].drawing, ..standing_pictures[1] }]);
    let background = scene.render(None, &[]);
    let mirrored_ordinary = {
        // le miroir du rendu ordinaire, autour du milieu de son rectangle
        let mut out = background.clone();
        let (x0, x1) = (at.min.x as usize, (at.min.x + at.size.x) as usize);
        for y in 0..size.1 as usize {
            for x in x0..x1 {
                let from = (y * size.0 as usize + x) * 4;
                let to = (y * size.0 as usize + (x0 + x1 - 1 - x)) * 4;
                out[to..to + 4].copy_from_slice(&ordinary[from..from + 4]);
            }
        }
        out
    };
    let covered = drawn(&turned, &background).iter().filter(|&&d| d).count();
    let differ = turned
        .as_chunks::<4>()
        .0
        .iter()
        .zip(mirrored_ordinary.as_chunks::<4>().0)
        .zip(background.as_chunks::<4>().0)
        .filter(|((t, m), b)| {
            t != b && (0..3).map(|k| (i32::from(t[k]) - i32::from(m[k])).abs()).sum::<i32>() > 60
        })
        .count();
    println!("debout tournée : {differ} pixels sur {covered} diffèrent nettement du miroir de l'ordinaire");
    assert!(differ * 10 > covered, "son côté tourné ressemble trop au miroir de l'ordinaire");
    save(
        &dir,
        "cotes-debout-miroir-de-l-ordinaire.png",
        &contact(&[ordinary, mirrored_ordinary, turned], size, 3).0,
        (size.0 * 3, size.1),
    );

    // à gauche et à droite de l'écran, en même temps : ordinaire à gauche, tournée à droite
    let wide = (1800, 900);
    let mut scene = Scene::new(wide, HEIGHT);
    offer_sides(&mut scene);
    let screen = Rect::new(Vec2::ZERO, Vec2::new(wide.0 as f32, wide.1 as f32));
    let mut pictures = Vec::new();
    for x in [400.0, 1400.0] {
        scene.figure.look.head_for(x, screen);
        let aspect = if x < 900.0 { Aspect::Ordinary } else { Aspect::Turned };
        sync_until(&mut scene, |look| look.sides_dressed().perch[aspect.index()]);
        let window = Rect::new(Vec2::new(x - 300.0, 480.0), Vec2::new(600.0, 420.0));
        let mut c = perched(&mut scene, window, Vec2::new(x, window.min.y), 0);
        pictures.push((window, step(&mut scene, &mut c, sheets::arriving().len() + 20)));
    }
    assert_eq!(
        pictures.iter().map(|(_, p)| p.aspect).collect::<Vec<_>>(),
        [Aspect::Ordinary, Aspect::Turned]
    );
    let mut layers = vec![Scene::rect(scene.desk, screen)];
    for (window, _) in &pictures {
        layers.push(Scene::rect(scene.window, *window));
        layers.push(Scene::rect(scene.title, Rect::new(window.min, Vec2::new(window.size.x, 56.0))));
    }
    for (_, picture) in &pictures {
        layers.extend(scene.figure.layers(picture, screen));
    }
    let both = scene.offscreen.render(&layers, None).expect("rendue");
    save(&dir, "cotes-gauche-et-droite.png", &both, wide);

    // la coupe quand, debout et tournée, elle se met à parler : comparée à l'écart le plus grand de deux
    // dessins voisins de sa boucle ordinaire, rendus au même endroit (sans son flottement : seuls ses
    // dessins changent)
    let mut scene = Scene::new(size, HEIGHT);
    offer_sides(&mut scene);
    scene.figure.look.set_stands_turned(true);
    sync_until(&mut scene, |look| look.sides_dressed().stand[1]);
    let mut c = capri(&scene.figure, size, Vec2::new(1000.0, 820.0));
    scene.figure.look.enter(&mut c, 0);
    let before = step(&mut scene, &mut c, 59);
    let fixed = before.rect;
    let mut last = scene.render(None, &[Picture { tilt: None, ..before }]);
    assert_eq!(scene.figure.look.aspect(), Aspect::Turned);
    // ce qui change nettement d'une image à l'autre (comme `drawn` le voit d'elle sur le bureau)
    let changed = |a: &[u8], b: &[u8]| drawn(a, b).iter().filter(|&&d| d).count();
    c.step(0.0, 60);
    scene.figure.look.update(&mut c, 60, true, false);
    c.settle_tilt();
    let talking = scene.render(None, &[Picture { rect: fixed, tilt: None, ..scene.figure.look.picture(&c) }]);
    assert_eq!(scene.figure.look.aspect(), Aspect::Ordinary);
    let cut = changed(&last, &talking);
    last = talking.clone();
    let mut ordinary_most = 0;
    for frame in 61..61 + 60 {
        let picture = Picture { rect: fixed, tilt: None, ..step(&mut scene, &mut c, frame) };
        let now = scene.render(None, &[picture]);
        ordinary_most = ordinary_most.max(changed(&last, &now));
        last = now;
    }
    let pixels = drawn(&talking, &scene.render(None, &[])).iter().filter(|&&d| d).count();
    println!(
        "debout, tournée puis parlant : la coupe change {cut} pixels ; deux dessins voisins de sa boucle, \
         {ordinary_most} au plus ; elle couvre {pixels} pixels"
    );
}

/// Ce que pèsent ses textures (`image_bytes`) au repos dans chacun de ses états, ses planches tournées
/// offertes (le lot 7) : au lancement, sa pose debout tournée chargée, assise tournée (son côté
/// ordinaire encore là, puis lâché `on_demand::KEEP` après), allongée tournée, de retour à gauche.
#[test]
#[ignore = "charge ses planches sur la vraie carte graphique"]
fn sides_weighed_for_real() {
    use capri_core::sheets::Aspect;

    let _shared = together();
    let size = (900, 900);
    let mb = |scene: &Scene| scene.offscreen.image_bytes() as f64 / 1e6;
    // debout, elle se tourne ou non (`look::STANDS_TURNED`) : ses deux valeurs
    for stands_turned in [false, true] {
        let mut scene = Scene::new(size, HEIGHT);
        scene.figure.offer_rests(crate::figure::Rests {
            lying: assets::rest::lying(),
            sleeping: assets::rest::sleeping(),
        });
        offer_sides(&mut scene);
        scene.figure.look.set_stands_turned(stands_turned);
        let screen = Rect::new(Vec2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
        let mut rows = vec![("au lancement".to_owned(), mb(&scene))];
        if stands_turned {
            sync_until(&mut scene, |look| look.sides_dressed().stand[1]);
        } else {
            // jamais voulue : rien ne se charge
            for _ in 0..50 {
                scene.figure.sync_rests(&mut scene.offscreen, Instant::now());
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(!scene.figure.look.sides_dressed().stand[1]);
        }
        rows.push(("debout, au repos".to_owned(), mb(&scene)));
        // vers la droite : sa pose assise tournée voulue d'avance, puis posée tournée
        scene.figure.look.head_for(640.0, screen);
        sync_until(&mut scene, |look| look.sides_dressed().perch[1]);
        let window = Rect::new(Vec2::new(340.0, 480.0), Vec2::new(600.0, 420.0));
        let mut c = perched(&mut scene, window, Vec2::new(640.0, 480.0), 0);
        step(&mut scene, &mut c, 100);
        assert_eq!(scene.figure.look.aspect(), Aspect::Turned);
        rows.push(("assise tournée, ses deux côtés assis là".to_owned(), mb(&scene)));
        let later = Instant::now() + crate::on_demand::KEEP + std::time::Duration::from_secs(1);
        scene.figure.sync_rests(&mut scene.offscreen, Instant::now());
        scene.figure.sync_rests(&mut scene.offscreen, later);
        assert_eq!(scene.figure.look.sides_dressed().perch, [false, true]);
        rows.push(("assise tournée, au repos (KEEP passé)".to_owned(), mb(&scene)));
        scene.figure.look.set_room_to_lie(true);
        assert!(!scene.figure.look.lie_down(&mut c, 100));
        sync_until(&mut scene, |look| look.dressed().lying);
        assert!(scene.figure.look.lie_down(&mut c, 100));
        rows.push(("allongée tournée".to_owned(), mb(&scene)));
        for (what, bytes) in &rows {
            println!("debout tournée {stands_turned} ; {what} : {bytes:.1} Mo de mémoire graphique comptée");
        }
    }
}
