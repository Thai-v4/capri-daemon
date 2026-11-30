//! Son rythme ne change pas avec sa téléportation (le lot 11, le 30 novembre 2026) : pour une même
//! graine, **ses places, et la durée de chacune de ses haltes**, de son arrivée à son départ suivant,
//! sont exactement celles d'avant ce lot. Les empreintes plus bas ont été relevées en faisant tourner
//! ce même fichier sur le code d'avant (`b9b0c9c`, une copie du dépôt à cette révision), en version
//! optimisée et de débogage.
//!
//! **Ce qui ne peut pas tenir, et pourquoi** : les instants. Son prochain départ se compte depuis son
//! arrivée, et un trajet ne dure plus le même temps : debout, son glitch (12 images à chaque bout) a
//! remplacé ses planches de vie (24 images pour s'effacer, 28 pour apparaître), et sans ses planches
//! de vie, là où elle changeait de place d'un coup (aucune image), il lui faut maintenant 12 images à
//! chaque bout. Chaque trajet décale donc tout ce qui suit de quelques images : les mêmes haltes,
//! mises bout à bout à d'autres instants.
//!
//! **Les vies d'ici** : sur trois bureaux (des bords où s'asseoir ; seulement des côtés de fenêtres ;
//! rien que l'écran), avec ou sans ses planches de vie, pour quelques graines, image après image,
//! sans que personne ne s'occupe d'elle, jusqu'à leurs trente premières haltes (en cinq heures au
//! plus : une durée fixe n'irait pas, ses trajets plus courts y font tenir un événement de plus à la
//! fin). Ni gestes ni repos (aucune de leurs planches) : ses haltes ne dépendent alors que d'elle.
//!
//! **Ce qui peut changer, et le cas vu** : son repos. L'heure où elle s'allonge se compte depuis que
//! personne ne s'occupe d'elle, pas depuis son arrivée (ses trajets ne la remettent pas à zéro).
//! Graine 55, sur un bureau à bords, avec ses planches de vie, de repos et de gestes (la sonde du
//! relecteur, `sonde_departs.rs`, le 30 novembre 2026) : avant ce lot, elle
//! arrivait à l'image 711 et s'allongeait à l'image 11 686, quatre images avant l'heure de son départ
//! (11 690) ; son trajet plus court de 12 images la fait arriver à l'image 699 et partir à l'image
//! 11 678, huit images avant l'heure où elle se serait allongée : elle s'allonge ensuite, ailleurs, et
//! sa vie suit un autre cours. Tout ce qui décale son départ de quelques images en fait autant ; ses
//! durées, elles, ne changent pas.

use capri_core::look::{Look, Moves, PerchMasks, Wardrobe};
use capri_core::perch::{self, LurkStature, Seen, Stature};
use capri_core::roam::{Busy, Choice, Event, Roamer, World};
use capri_core::sheets::{self, life, stand};
use capri_core::{AlphaMask, Capri, Rect, Vec2};

const SCREEN: Rect = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
/// La part de l'écran que laissent la barre des menus et le Dock.
const WORK: Rect = Rect::new(Vec2::new(0.0, 66.0), Vec2::new(3024.0, 1758.0));
/// Ses premières haltes, de chaque vie, comparées une à une ; et jamais plus de cinq heures, image
/// après image, pour les vivre.
const HALTS: usize = 30;
const FRAMES: u64 = 5 * 3600 * 24;

fn full(width: u32, height: u32) -> AlphaMask {
    AlphaMask::from_rgba(width, height, &vec![255; (width * height * 4) as usize], 96, 0)
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(Vec2::new(x, y), Vec2::new(w, h))
}

/// Ses bureaux : des bords où s'asseoir ; des fenêtres qui touchent presque le haut de l'écran
/// (aucun bord, des côtés) ; aucune fenêtre (les bords de l'écran, ou debout).
fn desk(kind: usize) -> Vec<Seen> {
    match kind {
        0 => vec![
            Seen { id: 2, rect: rect(800.0, 900.0, 400.0, 400.0) },
            Seen { id: 1, rect: rect(200.0, 1000.0, 1600.0, 800.0) },
            Seen { id: 3, rect: rect(2000.0, 700.0, 900.0, 600.0) },
        ],
        1 => vec![
            Seen { id: 1, rect: rect(400.0, 30.0, 1000.0, 1800.0) },
            Seen { id: 2, rect: rect(1700.0, 60.0, 900.0, 1700.0) },
        ],
        _ => Vec::new(),
    }
}

struct Desk {
    windows: Vec<Seen>,
}

impl World for Desk {
    fn screen(&self) -> Rect {
        SCREEN
    }
    fn cursor(&self) -> Option<Vec2> {
        None
    }
    fn work_area(&self) -> Option<Rect> {
        Some(WORK)
    }
    fn perch_allowed(&self) -> bool {
        true
    }
    fn seen(&mut self, _stature: Stature) -> Option<Vec<Seen>> {
        Some(self.windows.clone())
    }
    fn recheck(&mut self, capri: &mut Capri, stature: Stature, lurking: Option<LurkStature>) {
        ride(capri, &self.windows, stature, lurking);
    }
}

/// Posée, elle suit sa fenêtre ; guettant, son côté (comme `perch_view` dans l'app).
fn ride(capri: &mut Capri, windows: &[Seen], stature: Stature, lurking: Option<LurkStature>) {
    if let Some(lurk) = capri.lurking() {
        let Some(lurking) = lurking else { return capri.take_off() };
        let area = || perch::edge_area(SCREEN, Some(WORK), stature.height);
        let seen = || Some(windows.to_vec());
        match perch::Watch::new().flank(lurk.spot, 0.0, false, 1.0, SCREEN, area, lurking, true, seen) {
            perch::Kept::Follows(lurk) => capri.ride_flank(lurk),
            perch::Kept::Waiting => {}
            perch::Kept::Lost(_) | perch::Kept::Off => capri.take_off(),
        }
        return;
    }
    let Some(spot) = capri.perched() else { return };
    match perch::follow(windows, SCREEN, stature, spot) {
        Ok(perch) => capri.ride(perch),
        Err(_) => capri.take_off(),
    }
}

/// Ce qu'une vie a fait : ses places (où elle part, comment elle arrive), la durée tirée de chacune
/// de ses haltes (à son arrivée, ou quand elle reste faute d'autre place), et la durée réelle de
/// chacune, en images, de son arrivée à son départ suivant.
struct Lived {
    places: Vec<String>,
    halts: Vec<String>,
    gaps: Vec<u64>,
}

fn live(seed: u64, kind: usize, life_sheets: bool) -> Lived {
    let wardrobe = Wardrobe {
        cutout: full(220, 420),
        stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
        perch: Some(PerchMasks {
            narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
            wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
        }),
        life: life_sheets.then(|| full(life::CELL_WIDTH, sheets::CELL_HEIGHT)),
        moves: Moves::default(),
    };
    let mut look = Look::new(wardrobe, 600.0);
    let mut capri = Capri::new(look.standing_size(), SCREEN, Vec2::new(2400.0, 1200.0));
    capri.set_feet(look.standing_feet());
    capri.set_leave_frames(look.leave_frames());
    capri.step(0.0, 0);
    look.enter(&mut capri, 0);
    let mut roamer = Roamer::new(seed, 0.0, true);
    let mut desk = Desk { windows: desk(kind) };
    let mut lived = Lived { places: Vec::new(), halts: Vec::new(), gaps: Vec::new() };
    let mut arrived: Option<u64> = None;
    for frame in 1..FRAMES {
        // ses premières haltes : pas une durée, que ses trajets plus courts ou plus longs
        // rempliraient d'un nombre différent d'événements
        if lived.halts.len() >= HALTS {
            return lived;
        }
        capri.step(1.0 / 24.0, frame);
        ride(&mut capri, &desk.windows, look.stature(), look.lurk_stature());
        look.update(&mut capri, frame, false, false);
        let now = frame as f64 / 24.0;
        let busy = Busy { talking: false, hovered: false, showing: false };
        for event in roamer.step(&mut look, &mut capri, &mut desk, busy, now, frame) {
            match event {
                Event::Leaves { to, walking, asked, .. } => {
                    lived.places.push(format!("part {} en marchant {walking} demandé {asked}", place(to)));
                    if let Some(at) = arrived.take() {
                        lived.gaps.push(frame - at);
                    }
                }
                Event::Stays { benches, flanks, edges, asked } => {
                    lived.places.push(format!("reste {benches} {flanks} {edges} {asked}"));
                    lived.halts.push(format!("{:.3}", roamer.next() - now));
                }
                Event::Arrived { seated, lurking, lost } => {
                    lived.places.push(format!("arrive assise {seated} guettant {lurking} perdue {lost}"));
                    lived.halts.push(format!("{:.3}", roamer.next() - now));
                    arrived = Some(frame);
                }
                other => lived.places.push(format!("{other:?}")),
            }
        }
    }
    panic!("graine {seed}, bureau {kind} : {} haltes en cinq heures", lived.halts.len())
}

/// Où elle va, au centième de pixel (ses coordonnées se calculent en flottants : les écrire en
/// entier dirait des différences d'arrondi d'une compilation à l'autre, pas d'elle).
fn place(to: Choice) -> String {
    let at = |p: Vec2| format!("({:.2}, {:.2})", p.x, p.y);
    match to {
        Choice::Ledge(perch) => {
            format!("sur le bord de la fenêtre {} en {}", perch.spot.window, at(perch.feet))
        }
        Choice::Flank(lurk) => {
            format!("guetter {:?} {:?} en {}", lurk.spot.support, lurk.spot.side, at(lurk.at))
        }
        Choice::Floor(feet) => format!("debout en {}", at(feet)),
        Choice::Stay => "nulle part".to_owned(),
    }
}

/// L'empreinte (FNV-1a sur 64 bits) d'un texte.
fn fingerprint(text: &str) -> u64 {
    text.bytes()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3))
}

const SEEDS: [u64; 4] = [1, 2, 55, 0x5eed];

/// Pour chaque graine, chaque bureau, avec puis sans ses planches de vie : combien de places,
/// l'empreinte de ses places, celle de ses haltes tirées, et celle de leurs durées réelles en images,
/// relevées sur le code d'avant ce lot (`b9b0c9c`).
const BEFORE: [(usize, u64, u64, u64); 24] = [
    (60, 0x9da6_6303_573f_37cc, 0x27f0_fa2e_a1ed_e3c3, 0xcdb5_82c0_d903_4ad3),
    (60, 0x9da6_6303_573f_37cc, 0x27f0_fa2e_a1ed_e3c3, 0xcdb5_82c0_d903_4ad3),
    (36, 0x9380_15ea_d2de_8858, 0xf708_72bb_ea91_cc4d, 0xbe21_68d3_bdcd_bcf3),
    (36, 0x9380_15ea_d2de_8858, 0xf708_72bb_ea91_cc4d, 0xbe21_68d3_bdcd_bcf3),
    (36, 0xc83b_dd39_ae50_8ab0, 0xf708_72bb_ea91_cc4d, 0xbe21_68d3_bdcd_bcf3),
    (36, 0xc83b_dd39_ae50_8ab0, 0xf708_72bb_ea91_cc4d, 0xbe21_68d3_bdcd_bcf3),
    (60, 0x4bcc_867f_14eb_a1bc, 0x021b_9a7e_2eaf_d917, 0xcb03_3ceb_5347_f8f9),
    (60, 0x4bcc_867f_14eb_a1bc, 0x021b_9a7e_2eaf_d917, 0xcb03_3ceb_5347_f8f9),
    (36, 0x75e5_8da9_750b_f015, 0x7ab0_e2d7_6c96_aa59, 0xcb50_c058_73ad_6794),
    (36, 0x75e5_8da9_750b_f015, 0x7ab0_e2d7_6c96_aa59, 0xcb50_c058_73ad_6794),
    (36, 0x5119_00ab_a089_66cb, 0x7ab0_e2d7_6c96_aa59, 0xcb50_c058_73ad_6794),
    (36, 0x5119_00ab_a089_66cb, 0x7ab0_e2d7_6c96_aa59, 0xcb50_c058_73ad_6794),
    (60, 0x7368_5d63_db70_7bd9, 0x4be3_241a_35a6_2786, 0x4453_8578_8ecd_feba),
    (60, 0x7368_5d63_db70_7bd9, 0x4be3_241a_35a6_2786, 0x4453_8578_8ecd_feba),
    (37, 0xfdc7_1784_0875_788e, 0xd6f7_08ca_ab1c_7afa, 0x98d6_58d8_ee0f_844a),
    (37, 0xfdc7_1784_0875_788e, 0xd6f7_08ca_ab1c_7afa, 0x98d6_58d8_ee0f_844a),
    (37, 0x476c_fef2_e083_e3d5, 0xd6f7_08ca_ab1c_7afa, 0x98d6_58d8_ee0f_844a),
    (37, 0x476c_fef2_e083_e3d5, 0xd6f7_08ca_ab1c_7afa, 0x98d6_58d8_ee0f_844a),
    (60, 0x08d4_08b2_edff_07e1, 0x7c3d_ddf6_4295_52cf, 0x4e10_5432_96a3_fec0),
    (60, 0x08d4_08b2_edff_07e1, 0x7c3d_ddf6_4295_52cf, 0x4e10_5432_96a3_fec0),
    (37, 0xe182_3977_8dcc_f283, 0xbcca_a18d_fc7c_21d0, 0x5277_8fba_0258_e1b3),
    (37, 0xe182_3977_8dcc_f283, 0xbcca_a18d_fc7c_21d0, 0x5277_8fba_0258_e1b3),
    (37, 0xfd50_c19d_363f_d42b, 0xbcca_a18d_fc7c_21d0, 0x5277_8fba_0258_e1b3),
    (37, 0xfd50_c19d_363f_d42b, 0xbcca_a18d_fc7c_21d0, 0x5277_8fba_0258_e1b3),
];

#[test]
fn for_the_same_seed_her_places_and_each_of_her_halts_are_those_before_her_teleport() {
    let mut index = 0;
    let mut found = Vec::new();
    for seed in SEEDS {
        for kind in 0..3 {
            for life_sheets in [true, false] {
                let lived = live(seed, kind, life_sheets);
                let gaps: Vec<String> = lived.gaps.iter().map(u64::to_string).collect();
                let print = (
                    lived.places.len(),
                    fingerprint(&lived.places.join("\n")),
                    fingerprint(&lived.halts.join("\n")),
                    fingerprint(&gaps.join("\n")),
                );
                println!(
                    "graine {seed}, bureau {kind}, vie {life_sheets} : {print:?} ({} haltes)",
                    lived.halts.len()
                );
                found.push(print);
                index += 1;
            }
        }
    }
    assert_eq!(index, BEFORE.len());
    for (index, (found, before)) in found.iter().zip(BEFORE).enumerate() {
        let (seed, kind, life_sheets) = (SEEDS[index / 6], index / 2 % 3, index % 2 == 0);
        assert_eq!(*found, before, "graine {seed}, bureau {kind}, ses planches de vie {life_sheets}");
    }
}
