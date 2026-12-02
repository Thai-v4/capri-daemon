//! Ses dessins, côté application : son dessin d'avant et ses planches, confiés une fois pour
//! toutes à la carte graphique puis lâchés, les masques de clic de chaque pose, et ce que
//! `capri_core::look` décide de montrer, traduit en dessins pour `capri-render`.
//!
//! **Le repli** : une planche qui manque, illisible ou que la carte graphique refuse, et la pose
//! qu'elle porte est remplacée par son dessin d'avant (`capri-cutout.png`), comme avant ; seul
//! son dessin d'avant est indispensable. Ses planches facultatives (ses gestes, sa marche, tenue en
//! l'air, les variantes de ses clignements, `capri_core::look::Moves`) sont confiées une à une :
//! une refusée, et seul ce qu'elle porte ne se joue pas. Celles de sa vie ne servent qu'avec sa
//! pose debout, sur laquelle elles s'alignent, et ses variantes assises qu'avec sa pose assise.
//!
//! **Ce que ça pèse** : les planches lues et remises en grilles font 81 Mo en mémoire, plus 10 Mo
//! pour son arrivée et son départ, 23 Mo pour ses quatre gestes de 240 px et 8 Mo pour ses trois
//! planches facultatives assises et debout ; elles ne sont gardées que le temps de faire les
//! masques de clic et de les confier à la carte graphique. Les dessins montrés y vont
//! (`sheets::shown`) : tous, depuis que ses boucles montrent chacun de leurs dessins
//! (`sheets::LOOP_HOLD`, le 29 novembre 2026), chaque grille confiée telle quelle, sans copie
//! (`Shown::is_whole` ; une copie de chacune gardait 38 Mo de plus dans l'empreinte du processus,
//! mesuré le 30 novembre 2026), soit 81,1 Mo de textures (RGBA 8 bits, sans
//! mipmaps ; 46,7 quand elles n'en montraient qu'un sur deux), plus 9,6 Mo pour son arrivée et son
//! départ, et 31,1 Mo pour les sept planches de ses gestes (sa marche 4,4 Mo, tenue en l'air 8,8,
//! se relever 3,7, sourire 5,9, son éclat assise 4,4, ses clignements glitchés 2,4 et 1,4), qui
//! comptent dans la mémoire de l'app sur un Mac à puce Apple (mémoire unifiée) : 122,2 Mo en tout
//! au repos avec son dessin d'avant (85,9 avant). Les masques de clic, eux, restent : un booléen
//! par pixel d'une case de chaque pose et de chaque planche de vie, 690 Ko en tout.
//!
//! **Elle se rassemble** (une intro, `capri_core::intro::act`) : rien de plus sur la carte
//! graphique, des parts de la planche de son arrivée déjà confiée, une bande de lignes chacune,
//! étirées vers les bords de l'écran (huit dessins de plus pendant 0,75 s).
//!
//! **Elle se téléporte dans un glitch** (`capri_core::look::Teleport`, quand elle change de place) :
//! rien de plus sur la carte graphique, des parts de la case de son dessin du moment (ou de son
//! dessin d'avant), une bande de lignes chacune, décalées, avec leurs doubles teintés, par le code
//! qui dessine le glitch du film (`intro_view::glitch_layers`) : au plus trois dessins par bande,
//! `glitch::TELEPORT_BANDS` bandes, une demi-seconde à chaque bout de son trajet ; sa bouche n'y
//! est jamais. Ensuite, la boucle de l'app lâche les réglages de ces dessins sans attendre la carte
//! graphique (`Renderer::trim`, [`glitch_over`]).
//!
//! **Elle encaisse une erreur** (`capri_core::look::Jolt`, quand une commande de Claude Code
//! échoue) : de même, sans rien de plus sur la carte graphique, le glitch d'une erreur sur la part de
//! sa texture qu'elle montre à cet instant (sa boucle continue dessous), par le même code ; guettant,
//! ses bandes et leurs doubles tournés et coupés au bord de sa fenêtre comme elle ; une demi-seconde,
//! puis ses réglages lâchés de même.
//!
//! **Ses planches de repos** (sa pose allongée, son sommeil debout) ne sont jamais confiées au
//! lancement : chargées à la demande (`on_demand`), quand son dessin en veut
//! (`capri_core::look::Look::wants`), et lâchées une minute après qu'il n'en veut plus
//! ([`Figure::sync_rests`]). Allongée : 64,7 Mo de textures de plus (sa boucle et sa parole de
//! 372 × 250 px, chacun de leurs dessins, son sommeil un sur trois, son clignement, son éclat, son
//! départ ; 40,9 Mo quand ses boucles éveillées n'en montraient qu'un sur deux) ; endormie debout :
//! 11,1 Mo (son sommeil et son réveil, de 240 px).
//!
//! **Ses deux côtés** (le lot 7, `capri_core::sheets::Aspect`) : ses planches tournées sont les planches
//! `_flipped` de son artiste, chacune de leurs cases retournée en les chargeant (`on_demand`) : la
//! carte graphique reçoit son vrai dessin tourné, sur les mêmes cases que l'ordinaire, et rien ne change
//! au rendu (le rendu de son côté ordinaire est exactement celui d'avant). Chaque dessin dit son côté
//! (`Picture::aspect`), et se lit dans la texture de ce côté. **Jamais ses deux côtés d'une pose lourde
//! à demeure sur la carte graphique** : assise et allongée, seul le côté qu'elle veut
//! (`Look::side_wants`) est gardé ; l'autre est lâché `on_demand::KEEP` après qu'elle n'en veut plus
//! (ses planches assises ordinaires aussi, confiées au lancement : elles se rechargent à la demande).
//! Debout, ses deux côtés restent : son côté tourné (sa boucle et ses deux clignements, sans bouche),
//! 13,5 Mo, se charge hors du thread principal juste après le lancement, et elle ne se tourne debout
//! qu'une fois chargé. Mesuré le 2 décembre 2026 (`portraits::sides_weighed_for_real`) : 122,2 Mo au
//! lancement, 135,7 une fois sa pose debout tournée là (au repos, debout ou assise, de l'un ou l'autre
//! côté), 210,6 pendant au plus `on_demand::KEEP` quand ses deux côtés assis sont là, 200,5 allongée
//! tournée.

use std::path::PathBuf;
use std::time::Instant;

use capri_core::Rect;
use capri_core::intro::act;
use capri_core::look::{Drawing, Lean, Look, Moves, Picture, Turns, Wants, Wardrobe};
use capri_core::perch::Side;
use capri_core::sheets::{self, Aspect, Shown, lie, life, stand};
use capri_render::{Crop, GHOST, ImageId, Keep, RenderError, SpriteDraw, SpriteImage, Tint, Turn};

use crate::assets::Sprite;
use crate::assets::life::LifeSheets;
use crate::assets::perch::PerchSheets;
use crate::assets::rest::{Lying, Napping};
use crate::assets::sides::{Perching, Standing, Turned};
use crate::assets::stand::StandSheets;
use crate::intro_view::{Canvas, Part, glitch_layers};
use crate::on_demand::{Change, OnDemand};

/// Amplitude du « boil » de son dessin d'avant, en pixels de cette image (420 px de haut).
const BOIL: f32 = 1.0;

/// Ses images, confiées à la carte graphique : chaque planche confiée, et son image.
struct Images {
    cutout: ImageId,
    /// La taille de son dessin d'avant, en pixels.
    cutout_size: (u32, u32),
    /// Sa pose debout, de son côté ordinaire.
    stand: Vec<(stand::Strip, ImageId)>,
    life: Vec<(life::Strip, ImageId)>,
}

pub struct Figure {
    pub look: Look,
    images: Images,
    /// Ses planches chargées à la demande.
    sheets: Demands,
}

/// Ses planches chargées à la demande, et ce qui les relie à son dessin ([`Demands::sync`]) : à part
/// de [`Figure`] (générique sur ce qui désigne une image) pour l'essayer sans carte graphique.
pub struct Demands<Id: Copy = ImageId> {
    /// Sa pose debout, de son côté tourné, chargée juste après le lancement et gardée (si elle se
    /// tourne debout : `look::STANDS_TURNED`).
    stand_turned: OnDemand<Standing, Id>,
    /// Sa pose assise, de chaque côté (rangées par `Aspect::index`) : l'ordinaire confiée au lancement,
    /// lâchées et rechargées à la demande.
    perch: [OnDemand<Perching, Id>; 2],
    /// Sa pose allongée, de chaque côté, chargée à la demande.
    lying: [OnDemand<Lying, Id>; 2],
    /// Son sommeil et son réveil debout, chargés à la demande.
    napping: OnDemand<Napping, Id>,
}

/// Où sont ses planches de repos (le dossier des images, d'après leurs en-têtes lus au lancement :
/// `assets::rest`), si elles y sont.
#[derive(Clone, Debug, Default)]
pub struct Rests {
    pub lying: Option<PathBuf>,
    pub sleeping: Option<PathBuf>,
}

/// Confie à `upload` les dessins montrés d'une planche remise en grille (`grid`), dans la grille de
/// `shown`. Tous montrés (aujourd'hui, toutes ces planches) : la grille elle-même, sans copie.
fn upload_shown(
    upload: &mut impl FnMut(SpriteImage<'_>) -> Result<ImageId, RenderError>,
    shown: Shown,
    grid: &[u8],
) -> Result<ImageId, RenderError> {
    let (width, height) = shown.grid_size();
    if shown.is_whole() {
        return upload(SpriteImage { width, height, rgba: grid });
    }
    let packed = shown.pack(grid).unwrap_or_default();
    upload(SpriteImage { width, height, rgba: &packed })
}

impl Figure {
    /// Confie ses images à `upload` (la carte graphique), fait les masques de clic, puis lâche les
    /// planches. `height` : sa hauteur debout, en pixels de l'overlay. Seul son dessin d'avant est
    /// indispensable : s'il ne peut être confié, c'est une erreur. Ses planches de vie ne servent
    /// qu'avec sa pose debout, sur laquelle elles s'alignent : sans elle, elles ne sont pas confiées.
    pub fn new(
        sprite: Sprite,
        stand: Option<StandSheets>,
        perch: Option<PerchSheets>,
        life: Option<LifeSheets>,
        height: f32,
        mut upload: impl FnMut(SpriteImage<'_>) -> Result<ImageId, RenderError>,
    ) -> Result<Self, RenderError> {
        let cutout = upload(SpriteImage { width: sprite.width, height: sprite.height, rgba: &sprite.rgba })?;
        let mut moves = Moves::default();
        let cutout_size = (sprite.width, sprite.height);
        let mut images = Images { cutout, cutout_size, stand: Vec::new(), life: Vec::new() };
        let mut perch_ids: Vec<(sheets::Strip, ImageId)> = Vec::new();
        let perch_dir = perch.as_ref().map(|sheets| sheets.dir().to_owned());

        // sa pose debout : les trois ensemble, puis sa variante, à part
        let stand_mask = stand.and_then(|sheets| {
            let ids = stand::Strip::SET.iter().map(|&strip| {
                upload_shown(&mut upload, stand::shown(strip), &sheets.get(strip).rgba).map(|id| (strip, id))
            });
            match ids.collect::<Result<Vec<_>, _>>() {
                Ok(ids) => images.stand = ids,
                Err(err) => {
                    log::warn!(
                        "pose debout : la carte graphique la refuse ({err}), elle garde son dessin d'avant"
                    );
                    return None;
                }
            }
            for strip in stand::Strip::EXTRA {
                let Some(grid) = sheets.extra(strip) else { continue };
                match upload_shown(&mut upload, stand::shown(strip), &grid.rgba) {
                    Ok(id) => {
                        images.stand.push((strip, id));
                        moves.stand_blink_glitch = true;
                    }
                    Err(err) => log::warn!(
                        "pose debout : la carte graphique refuse {} ({err}), ses clignements d'avant",
                        strip.file()
                    ),
                }
            }
            Some(sheets.mask())
            // les planches sont lâchées ici
        });

        // sa pose assise : les six ensemble, puis ses planches facultatives, chacune à part
        let perch_masks = perch.and_then(|sheets| {
            let ids = sheets::Strip::SET.iter().map(|&strip| {
                upload_shown(&mut upload, sheets::shown(strip), &sheets.get(strip).rgba).map(|id| (strip, id))
            });
            match ids.collect::<Result<Vec<_>, _>>() {
                Ok(ids) => perch_ids = ids,
                Err(err) => {
                    log::warn!("pose assise : la carte graphique la refuse ({err}), elle reste debout");
                    return None;
                }
            }
            for strip in sheets::Strip::EXTRA {
                let Some(grid) = sheets.extra(strip) else { continue };
                match upload_shown(&mut upload, sheets::shown(strip), &grid.rgba) {
                    Ok(id) => {
                        perch_ids.push((strip, id));
                        match strip {
                            sheets::Strip::PerchGlitch => moves.perch_glitch = true,
                            _ => moves.perch_blink_glitch = true,
                        }
                    }
                    Err(err) => log::warn!(
                        "pose assise : la carte graphique refuse {} ({err}), elle s'en passe",
                        strip.file()
                    ),
                }
            }
            Some(sheets.masks())
        });

        // ses planches de vie, alignées sur sa pose debout : son arrivée et son départ ensemble,
        // puis chacun de ses gestes à part
        let mut life_mask = None;
        if let Some(sheets) = life.filter(|_| stand_mask.is_some()) {
            if sheets.appears() {
                let ids = life::Strip::APPEAR.iter().map(|&strip| {
                    let grid = sheets.get(strip).map(|grid| grid.rgba.as_slice()).unwrap_or_default();
                    upload_shown(&mut upload, life::shown(strip), grid).map(|id| (strip, id))
                });
                match ids.collect::<Result<Vec<_>, _>>() {
                    Ok(ids) => {
                        images.life.extend(ids);
                        life_mask = sheets.mask(life::Strip::Arrive);
                    }
                    Err(err) => log::warn!(
                        "planches de vie : la carte graphique les refuse ({err}), elle apparaîtra d'un coup"
                    ),
                }
            }
            for strip in life::Strip::MOVES {
                let Some(grid) = sheets.get(strip) else { continue };
                match upload_shown(&mut upload, life::shown(strip), &grid.rgba) {
                    Ok(id) => {
                        images.life.push((strip, id));
                        let mask = sheets.mask(strip);
                        match strip {
                            life::Strip::Walk => moves.walk = mask,
                            life::Strip::Dangle => moves.dangle = mask,
                            life::Strip::Glitch => moves.glitch = mask,
                            life::Strip::Grin => moves.grin = mask,
                            life::Strip::Arrive
                            | life::Strip::Leave
                            | life::Strip::Sleep
                            | life::Strip::Wake => {}
                        }
                    }
                    Err(err) => log::warn!(
                        "planches de vie : la carte graphique refuse {} ({err}), elle s'en passe",
                        strip.file()
                    ),
                }
            }
        }
        // sa pose assise ordinaire, confiée : lâchée quand elle n'en veut plus, et rechargée de là
        let ordinary_perch = match (perch_masks.is_some(), perch_dir) {
            (true, Some(dir)) => {
                let strips = perch_ids.iter().map(|&(strip, _)| strip).collect();
                OnDemand::ready(dir, Aspect::Ordinary, strips, perch_ids)
            }
            _ => OnDemand::new(None),
        };
        let wardrobe =
            Wardrobe { cutout: sprite.mask, stand: stand_mask, perch: perch_masks, life: life_mask, moves };
        Ok(Self {
            look: Look::new(wardrobe, height),
            images,
            sheets: Demands {
                stand_turned: OnDemand::new(None),
                perch: [ordinary_perch, OnDemand::new(None)],
                lying: [OnDemand::new(None), OnDemand::new(None)],
                napping: OnDemand::new(None),
            },
        })
    }

    /// Ses planches tournées, là où elles sont (rien n'est lu ici) : elle pourra se tourner dans ces
    /// poses, une fois leurs planches chargées. Sans elles, elle ne s'y tourne jamais.
    pub fn offer_turned(&mut self, turned: Turned) {
        self.look.offer_turned(Turns {
            stand: turned.stand.is_some(),
            perch: turned.perch.is_some(),
            lie: turned.lying.is_some(),
        });
        let turns = self.look.turns();
        let sided = |found: Option<(std::path::PathBuf, Vec<_>)>| match found {
            Some((dir, strips)) => OnDemand::sided(Some(dir), Aspect::Turned, strips),
            None => OnDemand::new(None),
        };
        self.sheets.stand_turned = match turned.stand.filter(|_| turns.stand) {
            Some((dir, strips)) => OnDemand::sided(Some(dir), Aspect::Turned, strips),
            None => OnDemand::new(None),
        };
        self.sheets.perch[1] = sided(turned.perch.filter(|_| turns.perch));
        let lying = turned.lying.filter(|_| turns.lie);
        self.sheets.lying[1] =
            OnDemand::sided(lying, Aspect::Turned, <Lying as crate::on_demand::Kind>::strips().to_vec());
    }

    /// Ses planches de repos, là où elles sont (rien n'est lu ici) : elle pourra s'allonger
    /// (avec sa pose assise), s'endormir debout (avec sa pose debout, sur laquelle elles
    /// s'alignent). Sans elles, elle ne le fait jamais.
    pub fn offer_rests(&mut self, rests: Rests) {
        self.look.offer(Wants { lying: rests.lying.is_some(), sleeping: rests.sleeping.is_some() });
        let offered = self.look.offered();
        self.sheets.lying[0] = OnDemand::new(rests.lying.filter(|_| offered.lying));
        self.sheets.napping = OnDemand::new(rests.sleeping.filter(|_| offered.sleeping));
    }

    /// Un pas de ses planches de repos, à l'instant `now` : celles que son dessin veut sont
    /// chargées (hors du thread principal) et confiées à `gpu` à mesure qu'elles arrivent, puis
    /// données à son dessin ; celles qu'il ne veut plus depuis une minute, lâchées et reprises. Un
    /// chargement qui échoue : elle s'en passe jusqu'à son prochain lancement. Ne bloque jamais.
    ///
    /// De même ses planches de chaque côté (le lot 7) : sa pose debout tournée, voulue toujours ; sa
    /// pose assise et sa pose allongée, du côté qu'elle veut ([`Look::side_wants`]), l'autre lâchée un
    /// moment après. Un jeu tourné qui ne se charge pas : elle ne se tourne plus dans cette pose. Le
    /// journal dit aussi le côté qu'elle vient de prendre, en mots.
    pub fn sync_rests(&mut self, gpu: &mut impl Canvas<Id = ImageId>, now: Instant) {
        self.sheets.sync(&mut self.look, gpu, now);
    }

    /// Ce qu'il faut dessiner pour `picture`, dans l'ordre : elle, puis sa bouche par-dessus ;
    /// quand elle se rassemble (une intro), ses bandes, étirées vers les bords de l'écran `screen`.
    /// Guettant, elle et sa bouche penchées autour de sa hanche, et coupées net au bord de sa
    /// fenêtre (ses images telles quelles : la carte graphique les tourne et les découpe) ; penchée
    /// avec son élan, tous ses calques tournés ensemble autour de sa hanche, sans coupe. Dans le
    /// glitch de sa téléportation, ou celui d'une erreur : son dessin en bandes, avec leurs doubles
    /// ([`with_glitch`]).
    pub fn layers(&self, picture: &Picture, screen: Rect) -> Vec<(ImageId, SpriteDraw)> {
        with_glitch(self.plain_layers(picture, screen), picture, self.images.cutout_size)
    }

    /// Ce qu'il faut dessiner pour `picture`, sans son glitch.
    fn plain_layers(&self, picture: &Picture, screen: Rect) -> Vec<(ImageId, SpriteDraw)> {
        draw_layers(picture, screen, self.images.cutout, |source| match source {
            Source::Stand(strip, Aspect::Ordinary) => image_of(&self.images.stand, strip),
            Source::Stand(strip, Aspect::Turned) => self.sheets.stand_turned.image(strip),
            Source::Perch(strip, aspect) => self.sheets.perch[aspect.index()].image(strip),
            // son sommeil et son réveil debout : chargés à la demande
            Source::Life(strip) => {
                image_of(&self.images.life, strip).or_else(|| self.sheets.napping.image(strip))
            }
            Source::Lie(strip, aspect) => self.sheets.lying[aspect.index()].image(strip),
        })
    }
}

impl<Id: Copy> Demands<Id> {
    /// Un pas de ses planches chargées à la demande, à l'instant `now`, confiées à `gpu` : celles que son
    /// dessin `look` veut (`Look::wants`, `Look::side_wants`) sont chargées et lui sont données, celles
    /// qu'il ne veut plus depuis `on_demand::KEEP`, lâchées et reprises. Voir [`Figure::sync_rests`].
    pub fn sync(&mut self, look: &mut Look, gpu: &mut impl Canvas<Id = Id>, now: Instant) {
        let wants = look.wants();
        let sides = look.side_wants();
        for aspect in Aspect::ALL {
            match self.lying[aspect.index()].step(sides.lie[aspect.index()], now, gpu) {
                Change::Nothing => {}
                Change::Dressed(masks) => look.dress_lying_on(aspect, Some(masks)),
                Change::Undressed => look.dress_lying_on(aspect, None),
                Change::Failed => {
                    look.dress_lying_on(aspect, None);
                    match aspect {
                        Aspect::Ordinary => look.offer(Wants { lying: false, ..look.offered() }),
                        Aspect::Turned => look.offer_turned(Turns { lie: false, ..look.turns() }),
                    }
                }
            }
        }
        match self.stand_turned.step(sides.stand[1], now, gpu) {
            Change::Nothing => {}
            Change::Dressed(mask) => look.dress_stand_turned(Some(mask)),
            Change::Undressed => look.dress_stand_turned(None),
            Change::Failed => look.offer_turned(Turns { stand: false, ..look.turns() }),
        }
        for aspect in Aspect::ALL {
            match self.perch[aspect.index()].step(sides.perch[aspect.index()], now, gpu) {
                Change::Nothing => {}
                Change::Dressed(masks) => look.dress_perch(aspect, Some(masks)),
                Change::Undressed => look.dress_perch(aspect, None),
                // un échec : ce jeu n'existe plus pour elle ; elle s'assoit de l'autre côté
                Change::Failed => look.lose_perch(aspect),
            }
        }
        if let Some(change) = look.take_side_change() {
            log::info!("côté : {}", change.describe());
        }
        match self.napping.step(wants.sleeping, now, gpu) {
            Change::Nothing => {}
            Change::Dressed(masks) => look.dress_sleeping(Some(masks)),
            Change::Undressed => look.dress_sleeping(None),
            Change::Failed => {
                look.dress_sleeping(None);
                look.offer(Wants { sleeping: false, ..look.offered() });
            }
        }
    }
}

/// Une planche dont une image a pu être confiée à la carte graphique : de son côté ordinaire, ou de son
/// côté tourné (sa planche `_flipped`, retournée en la chargeant). Ses planches de vie n'ont qu'un côté.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    Stand(stand::Strip, Aspect),
    Perch(sheets::Strip, Aspect),
    Life(life::Strip),
    Lie(lie::Strip, Aspect),
}

/// Ce qu'il faut dessiner pour `picture`, sans son glitch, dans l'ordre : son dessin, puis sa bouche
/// par-dessus ; quand elle se rassemble (une intro), ses bandes, étirées vers les bords de l'écran
/// `screen`. `cutout`, l'image de son dessin d'avant ; `image`, celle d'une planche si elle a été
/// confiée. Tous ses calques sont tournés et coupés de même ([`turning`]). À part de [`Figure`]
/// (générique sur ce qui désigne une image) pour l'essayer sans carte graphique.
fn draw_layers<Id: Copy>(
    picture: &Picture,
    screen: Rect,
    cutout: Id,
    image: impl Fn(Source) -> Option<Id>,
) -> Vec<(Id, SpriteDraw)> {
    let rect = picture.rect;
    let (turn, keep) = turning(picture);
    let plain = SpriteDraw {
        min: [rect.min.x, rect.min.y],
        size: [rect.size.x, rect.size.y],
        ghost: [0.0, 0.0],
        ghost_strength: 0.0,
        boil_seed: 0,
        boil: 0.0,
        opacity: 1.0,
        crop: Crop::WHOLE,
        tint: Tint::NONE,
        turn,
        keep,
    };
    let old = || {
        let unit = rect.size.y / 420.0; // son dessin d'avant fait 420 px de haut
        vec![(
            cutout,
            SpriteDraw {
                ghost: [picture.ghost.x, picture.ghost.y],
                ghost_strength: GHOST,
                boil_seed: picture.boil_seed,
                boil: BOIL * unit,
                ..plain
            },
        )]
    };
    // de son côté ; sa bouche, toujours de l'ordinaire (il n'y en a pas d'autre, et `look` ne la pose
    // que sur sa boucle ordinaire)
    let aspect = picture.aspect;
    let stand_cell = |cell: stand::Cell, aspect: Aspect| {
        let id = image(Source::Stand(cell.strip, aspect))?;
        Some((id, SpriteDraw { crop: stand_crop(cell)?, ..plain }))
    };
    let perch_cell = |cell: sheets::Cell| {
        let id = image(Source::Perch(cell.strip, aspect))?;
        Some(vec![(id, SpriteDraw { crop: perch_crop(cell)?, ..plain })])
    };
    let life_cell = |cell: life::Cell| {
        let id = image(Source::Life(cell.strip))?;
        Some(vec![(id, SpriteDraw { crop: life_crop(cell)?, ..plain })])
    };
    match picture.drawing {
        Drawing::Cutout => old(),
        Drawing::Stand(cell) => match stand_cell(cell, aspect) {
            Some(body) => std::iter::once(body)
                .chain(picture.mouth.and_then(|mouth| stand_cell(mouth, Aspect::Ordinary)))
                .collect(),
            None => old(),
        },
        Drawing::Perch(cell) => perch_cell(cell).unwrap_or_else(old),
        // sa pose allongée, chargée à la demande : `look` ne la dessine que confiée ; par prudence,
        // rien plutôt que son dessin d'avant déformé à sa taille
        Drawing::Lie(cell) => {
            let drawn = image(Source::Lie(cell.strip, aspect)).zip(lie_crop(cell));
            drawn.map(|(id, crop)| (id, SpriteDraw { crop, ..plain })).into_iter().collect()
        }
        // sans ces images, `look` ne dessine jamais ses planches de vie ; par prudence, rien plutôt
        // que son dessin d'avant déformé à leur taille
        Drawing::Life(cell) => life_cell(cell).unwrap_or_default(),
        // des parts de son arrivée : une bande de lignes de sa case, chacune étirée
        Drawing::Gather(key) => {
            let strip = life::Strip::Arrive;
            let Some(id) = image(Source::Life(strip)) else { return Vec::new() };
            let (index, _) = act::GATHER[usize::from(key).min(act::GATHER.len() - 1)];
            let shown = life::shown(strip);
            let Some((x, y)) = shown.origin(index) else { return Vec::new() };
            act::bands(rect, key, screen)
                .iter()
                .map(|band| {
                    let crop = Crop::pixels(
                        (x, y + band.rows.0),
                        (life::CELL_WIDTH, band.rows.1),
                        shown.grid_size(),
                    );
                    let min = [band.rect.min.x, band.rect.min.y];
                    let size = [band.rect.size.x, band.rect.size.y];
                    (id, SpriteDraw { min, size, crop, ..plain })
                })
                .collect()
        }
    }
}

/// La part de la grille confiée (`shown`) qui montre son dessin n° `index`, de `cell` pixels :
/// `None` s'il n'y est pas.
fn crop_of(shown: Shown, index: u32) -> Option<Crop> {
    Some(Crop::pixels(shown.origin(index)?, shown.cell(), shown.grid_size()))
}

/// Dans le glitch de sa téléportation (`picture.glitch`), ou celui d'une erreur (`picture.jolt`), ce
/// qui se dessine à la place de `plain` (ce qu'il faut dessiner sans lui, son dessin d'abord) : son
/// dessin seul, sans sa bouche ni son « boil », en bandes décalées avec leurs doubles
/// ([`glitch_layers`]), calculées sur la part de sa texture qu'il lit ([`part_of`] ; `cutout`, la
/// taille de son dessin d'avant), penchées et coupées comme lui (guettant). Sans glitch, `plain` tel
/// quel ; un dessin dont on ne sait pas la part (ce que `look` ne glitche pas), ou dont le premier
/// calque ne lit pas cette part (une autre image dessinée à sa place), aussi.
pub fn with_glitch<Id: Copy>(
    plain: Vec<(Id, SpriteDraw)>,
    picture: &Picture,
    cutout: (u32, u32),
) -> Vec<(Id, SpriteDraw)> {
    if !picture.glitched() {
        return plain;
    }
    let (Some(&(id, body)), Some(part)) = (plain.first(), part_of(picture.drawing, cutout)) else {
        return plain;
    };
    // le premier calque doit lire exactement cette part : sinon c'est une autre image dessinée à sa
    // place (son dessin d'avant, quand sa case manque à la carte graphique), que les coordonnées de
    // cette part couperaient de travers ; elle est alors dessinée telle quelle
    if body.crop != Crop::pixels(part.origin, part.size, part.texture) {
        return plain;
    }
    let Some(glitch) = glitched(picture, part) else { return plain };
    // son dessin d'avant ne bout pas le temps du glitch : le « boil » du shader se calcule sur chaque
    // dessin, et sur une bande fine il hacherait ses bords (regardé sur ses portraits) ; sa copie
    // violette reste
    glitch_layers(id, SpriteDraw { boil: 0.0, ..body }, part, &glitch)
}

/// Le glitch qui passe sur `picture` (sa téléportation d'abord, sinon une erreur ; les deux ne vont
/// jamais ensemble), sur la part `part` de sa texture : calculé sur sa taille.
fn glitched(picture: &Picture, part: Part) -> Option<capri_core::intro::glitch::Glitch> {
    match (picture.glitch, picture.jolt) {
        (Some(teleport), _) => Some(teleport.glitch(part.size)),
        (None, Some(jolt)) => Some(jolt.glitch(part.size)),
        (None, None) => None,
    }
}

/// La part de sa texture que lit son dessin `drawing`, en pixels : sa case dans la grille confiée
/// de sa planche, ou son dessin d'avant entier (`cutout`, sa taille) ; `None` pour ses bandes
/// rassemblées (une intro), ou une case qui n'est pas dans sa grille.
fn part_of(drawing: Drawing, cutout: (u32, u32)) -> Option<Part> {
    let in_grid = |shown: Shown, index: u32| {
        Some(Part { origin: shown.origin(index)?, size: shown.cell(), texture: shown.grid_size() })
    };
    match drawing {
        Drawing::Cutout => Some(Part { origin: (0, 0), size: cutout, texture: cutout }),
        Drawing::Stand(cell) => in_grid(stand::shown(cell.strip), cell.index),
        Drawing::Perch(cell) => in_grid(sheets::shown(cell.strip), cell.index),
        Drawing::Life(cell) => in_grid(life::shown(cell.strip), cell.index),
        Drawing::Lie(cell) => in_grid(lie::shown(cell.strip), cell.index),
        Drawing::Gather(_) => None,
    }
}

/// Le glitch de sa téléportation, ou celui d'une erreur, vient-il de finir : le dessin d'avant
/// l'était (`was_glitched`), et plus celui-ci (`now` ; `None` : plus rien d'elle à dessiner, partie
/// ou le film) ? Alors les réglages de ses bandes sont lâchés, une fois : sans attendre la carte
/// graphique tant qu'elle est à l'écran (`Renderer::trim`), en l'attendant quand plus rien ne se
/// dessine (`Renderer::settle`) ; ensuite, plus rien ne coûte.
pub fn glitch_over(was_glitched: bool, now: Option<&Picture>) -> bool {
    was_glitched && now.is_none_or(|picture| !picture.glitched())
}

/// La part de sa grille qui montre cette case de sa pose debout.
fn stand_crop(cell: stand::Cell) -> Option<Crop> {
    crop_of(stand::shown(cell.strip), cell.index)
}

/// La part de sa grille qui montre cette case de sa pose assise.
fn perch_crop(cell: sheets::Cell) -> Option<Crop> {
    crop_of(sheets::shown(cell.strip), cell.index)
}

/// La part de sa grille qui montre cette case de ses planches de vie.
fn life_crop(cell: life::Cell) -> Option<Crop> {
    crop_of(life::shown(cell.strip), cell.index)
}

/// La part de sa grille qui montre cette case de sa pose allongée.
fn lie_crop(cell: lie::Cell) -> Option<Crop> {
    crop_of(lie::shown(cell.strip), cell.index)
}

/// L'image confiée pour cette planche, si elle l'a été.
fn image_of<T: PartialEq>(images: &[(T, ImageId)], strip: T) -> Option<ImageId> {
    images.iter().find(|(confided, _)| *confided == strip).map(|&(_, id)| id)
}

/// Comment la carte graphique la dessine : guettant, comme [`leaning`] ; penchée avec son élan
/// (`Picture::tilt`), tournée comme son masque de clic la voit (`Tilt::turned`), entière (sa
/// boucle, sa bouche, son dessin d'avant et sa copie violette, ses planches de vie : tous du même
/// angle autour du même point) ; sinon, droite et entière, exactement comme avant.
fn turning(picture: &Picture) -> (Turn, Keep) {
    match (picture.lean, picture.tilt) {
        (Some(lean), _) => leaning(Some(lean)),
        (None, Some(tilt)) => (Turn { angle: tilt.angle, pivot: [tilt.pivot.x, tilt.pivot.y] }, Keep::ALL),
        (None, None) => (Turn::NONE, Keep::ALL),
    }
}

/// Guettant (`lean`), comment la carte graphique la dessine : tournée comme son masque de clic la
/// voit (`Lean::turned`), et gardée là où elle se voit (`Lean::shows`) : à gauche du bord sur le
/// côté gauche d'une fenêtre, à droite sur le droit. Sinon, droite et entière.
fn leaning(lean: Option<Lean>) -> (Turn, Keep) {
    let Some(lean) = lean else { return (Turn::NONE, Keep::ALL) };
    let turn = Turn { angle: lean.angle, pivot: [lean.pivot.x, lean.pivot.y] };
    let keep = match lean.side {
        Side::Left => Keep { min: [f32::MIN, f32::MIN], max: [lean.wall, f32::MAX] },
        Side::Right => Keep { min: [lean.wall, f32::MIN], max: [f32::MAX, f32::MAX] },
    };
    (turn, keep)
}

#[cfg(test)]
mod tests {
    use capri_core::Vec2;
    use capri_core::look::Lean;
    use capri_core::perch::Side;
    use capri_core::sheets::stand;
    use capri_render::{Keep, Turn};

    use super::{leaning, lie_crop, life_crop, perch_crop, stand_crop, upload_shown};
    use capri_render::SpriteDraw;

    /// La case rendue de chacun des dessins de ses boucles : soixante dessins, soixante parts
    /// distinctes de leur grille, chacune là où `repack` (ou, allongée, `Shown::pack_strip`) l'a
    /// rangée. Un dessin rendu à la place d'un autre (un sur deux, ou décalé d'une case) se voit ici.
    #[test]
    fn each_drawing_of_her_loops_is_drawn_from_its_own_place_in_its_grid() {
        use capri_core::sheets::{self, lie, life};
        use capri_render::Crop;

        // à leur place : la case `index` d'une grille de `columns` colonnes, de cases `cell`
        let expected = |index: u32, columns: u32, cell: (u32, u32), grid: (u32, u32)| {
            Crop::pixels((index % columns * cell.0, index / columns * cell.1), cell, grid)
        };
        let check = |what: &str, crops: Vec<Option<Crop>>, places: Vec<Crop>| {
            assert_eq!(crops.len(), places.len(), "{what}");
            for (index, (crop, place)) in crops.iter().zip(&places).enumerate() {
                assert_eq!(*crop, Some(*place), "{what} : dessin {index}");
            }
            // toutes distinctes
            for (a, crop) in places.iter().enumerate() {
                assert!(places[a + 1..].iter().all(|other| other != crop), "{what} : dessin {a} en double");
            }
        };
        for strip in [
            sheets::Strip::Perch,
            sheets::Strip::PerchTalk,
            sheets::Strip::PerchMusic,
            sheets::Strip::PerchBlink,
        ] {
            let crops = (0..strip.count()).map(|index| perch_crop(sheets::Cell { strip, index })).collect();
            let places = (0..strip.count())
                .map(|index| expected(index, strip.columns(), strip.cell(), strip.grid_size()))
                .collect();
            check(&format!("{strip:?}"), crops, places);
        }
        for strip in [stand::Strip::Stand, stand::Strip::StandBlink] {
            let crops = (0..strip.count()).map(|index| stand_crop(stand::Cell { strip, index })).collect();
            let places = (0..strip.count())
                .map(|index| expected(index, strip.columns(), strip.cell(), strip.grid_size()))
                .collect();
            check(&format!("{strip:?}"), crops, places);
        }
        // allongée : 6 colonnes de 372 × 250 px, 2 232 × 2 500 ; son clignement, 4 colonnes
        for (strip, columns, grid) in [
            (lie::Strip::Lie, 6, (2232, 2500)),
            (lie::Strip::LieTalk, 6, (2232, 2500)),
            (lie::Strip::LieBlink, 4, (1488, 500)),
        ] {
            let crops = (0..strip.count()).map(|index| lie_crop(lie::Cell { strip, index })).collect();
            let places =
                (0..strip.count()).map(|index| expected(index, columns, strip.cell(), grid)).collect();
            check(&format!("{strip:?}"), crops, places);
        }
        // son sommeil allongée : un dessin sur trois, les autres jamais dans sa grille
        let strip = lie::Strip::LieSleep;
        for index in 0..strip.count() {
            let crop = lie_crop(lie::Cell { strip, index });
            let place = index.is_multiple_of(3).then(|| expected(index / 3, 5, strip.cell(), (1860, 1000)));
            assert_eq!(crop, place, "{strip:?} : dessin {index}");
        }
        // ses planches de vie, tous leurs dessins
        for strip in life::Strip::ALL {
            let crops = (0..strip.count()).map(|index| life_crop(life::Cell { strip, index })).collect();
            let places = (0..strip.count())
                .map(|index| expected(index, strip.columns(), strip.cell(), strip.grid_size()))
                .collect();
            check(&format!("{strip:?}"), crops, places);
        }
    }

    /// Quand tous ses dessins sont montrés, la grille est confiée telle quelle : aucune copie (une
    /// copie de ses boucles assises et debout pesait 65 Mo de plus au lancement, gardés par
    /// l'allocateur). Sinon, seuls les dessins montrés, serrés.
    #[test]
    fn a_whole_grid_is_given_as_it_is_without_a_copy() {
        use capri_core::sheets::{self, life};

        for (shown, grid_size) in [
            (sheets::shown(sheets::Strip::Perch), sheets::Strip::Perch.grid_size()),
            (sheets::shown(sheets::Strip::PerchBlink), sheets::Strip::PerchBlink.grid_size()),
            (stand::shown(stand::Strip::Stand), stand::Strip::Stand.grid_size()),
            (life::shown(life::Strip::Dangle), life::Strip::Dangle.grid_size()),
        ] {
            let grid = vec![7u8; (grid_size.0 * grid_size.1 * 4) as usize];
            let mut given = None;
            let mut upload = |image: capri_render::SpriteImage<'_>| {
                given = Some((image.rgba.as_ptr(), image.rgba.len(), (image.width, image.height)));
                // aucune carte graphique ici : seul compte ce qui lui est donné
                Err(capri_render::RenderError::TooLarge { width: image.width, height: image.height, max: 0 })
            };
            let _ = upload_shown(&mut upload, shown, &grid);
            assert_eq!(given, Some((grid.as_ptr(), grid.len(), grid_size)), "la grille elle-même");
        }
    }

    /// Un dessin d'elle comme `figure` le fait sans glitch : `rect`, la part `crop` de son image,
    /// et ses réglages d'avant.
    fn plain_draw(rect: capri_core::Rect, crop: capri_render::Crop) -> capri_render::SpriteDraw {
        capri_render::SpriteDraw {
            min: [rect.min.x, rect.min.y],
            size: [rect.size.x, rect.size.y],
            ghost: [4.0, 3.0],
            ghost_strength: 0.55,
            boil_seed: 3,
            boil: 1.0,
            opacity: 1.0,
            crop,
            tint: capri_render::Tint::NONE,
            turn: Turn::NONE,
            keep: Keep::ALL,
        }
    }

    #[test]
    fn the_part_of_each_drawing_is_its_cell_in_its_grid_or_her_whole_old_drawing() {
        use capri_core::look::Drawing;
        use capri_core::sheets::{self, life};

        use super::part_of;
        use crate::intro_view::Part;

        let cutout = (220, 420);
        assert_eq!(
            part_of(Drawing::Cutout, cutout),
            Some(Part { origin: (0, 0), size: cutout, texture: cutout })
        );
        assert_eq!(part_of(Drawing::Gather(2), cutout), None);
        let cell = stand::Cell { strip: stand::Strip::StandBlink, index: 7 };
        let part = part_of(Drawing::Stand(cell), cutout).expect("dans sa grille");
        let strip = cell.strip;
        assert_eq!(part.size, (stand::CELL_WIDTH, sheets::CELL_HEIGHT));
        assert_eq!(part.texture, strip.grid_size());
        // la même part que celle que lit son dessin sans glitch
        let crop = stand_crop(cell).expect("dans sa grille");
        assert_eq!(capri_render::Crop::pixels(part.origin, part.size, part.texture), crop);
        for (cell, crop) in [
            (sheets::Cell { strip: sheets::Strip::Perch, index: 33 }, perch_crop),
            (sheets::Cell { strip: sheets::Strip::PerchGlitch, index: 4 }, perch_crop),
        ] {
            let part = part_of(Drawing::Perch(cell), cutout).expect("dans sa grille");
            assert_eq!(part.size, cell.strip.cell(), "{cell:?}");
            assert_eq!(Some(capri_render::Crop::pixels(part.origin, part.size, part.texture)), crop(cell));
        }
        let cell = life::Cell { strip: life::Strip::Grin, index: 9 };
        let part = part_of(Drawing::Life(cell), cutout).expect("dans sa grille");
        assert_eq!(Some(capri_render::Crop::pixels(part.origin, part.size, part.texture)), life_crop(cell));
    }

    #[test]
    fn in_her_teleport_glitch_her_drawing_alone_is_drawn_in_bands_of_its_own_cell_with_their_doubles() {
        use capri_core::intro::glitch::{self, AWAY, GREEN, TELEPORT_BANDS, VIOLET};
        use capri_core::look::{Drawing, Picture, Teleport};
        use capri_core::sheets;
        use capri_core::{Rect, Vec2};
        use capri_render::{Crop, Tint};

        use super::{part_of, with_glitch};

        let cutout = (220, 420);
        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        let wide = Rect::new(Vec2::new(900.0, 300.0), Vec2::new(374.0, 499.0));
        let cases = [
            (Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 }), rect),
            (Drawing::Perch(sheets::Cell { strip: sheets::Strip::Perch, index: 40 }), wide),
            (Drawing::Perch(sheets::Cell { strip: sheets::Strip::PerchGlitch, index: 2 }), wide),
            (Drawing::Cutout, rect),
        ];
        let mut most = 0;
        for (drawing, rect) in cases {
            let part = part_of(drawing, cutout).expect("une part");
            let cell = Crop::pixels(part.origin, part.size, part.texture);
            let body = plain_draw(rect, cell);
            let mouth = plain_draw(rect, Crop::pixels((0, 0), (16, 16), part.texture));
            // sans glitch : exactement ce qui se dessine d'habitude, sa bouche comprise
            let picture = Picture {
                drawing,
                aspect: capri_core::sheets::Aspect::Ordinary,
                rect,
                mouth: None,
                boil_seed: 3,
                ghost: Vec2::new(4.0, 3.0),
                lean: None,
                tilt: None,
                glitch: None,
                jolt: None,
            };
            let plain = vec![(1u32, body), (2u32, mouth)];
            assert_eq!(with_glitch(plain.clone(), &picture, cutout), plain);
            let k = Vec2::new(rect.size.x / part.size.0 as f32, rect.size.y / part.size.1 as f32);
            let (reach_x, reach_y) = glitch::teleport_reach(part.size);
            for seed in 0..60u64 {
                for step in 0..AWAY.len() {
                    let teleport = Teleport { drawing: step, seed, strength: glitch::TELEPORT_STRENGTH };
                    let glitched = Picture { glitch: Some(teleport), ..picture };
                    let layers = with_glitch(plain.clone(), &glitched, cutout);
                    let shape = teleport.glitch(part.size);
                    let at = format!("{drawing:?}, graine {seed}, dessin {step}");
                    most = most.max(layers.len());
                    assert!(layers.len() <= 3 * TELEPORT_BANDS, "{at}");
                    // jamais sa bouche : son dessin seul
                    assert!(layers.iter().all(|&(id, _)| id == 1), "{at}");
                    // ses doubles d'abord, de ses couleurs ; elle par-dessus
                    let first_body =
                        layers.iter().position(|(_, draw)| draw.tint == Tint::NONE).unwrap_or(layers.len());
                    assert!(layers[first_body..].iter().all(|(_, draw)| draw.tint == Tint::NONE), "{at}");
                    for (_, draw) in &layers[..first_body] {
                        assert!([GREEN, VIOLET].map(|rgb| Tint::of(rgb, 1.0)).contains(&draw.tint), "{at}");
                    }
                    let bodies: Vec<_> = layers[first_body..].iter().map(|(_, draw)| *draw).collect();
                    let shown: Vec<_> = shape.bands.iter().filter(|band| !band.missing).collect();
                    assert_eq!(bodies.len(), shown.len(), "{at} : une bande manquante n'est pas dessinée");
                    // son dernier dessin : rien d'elle
                    if step + 1 == AWAY.len() {
                        assert!(layers.is_empty(), "{at}");
                    }
                    for (draw, band) in bodies.iter().zip(&shown) {
                        // sa propre case : de toute sa largeur, les lignes de sa bande
                        let expected = Crop::pixels(
                            (part.origin.0, part.origin.1 + band.rows.0),
                            (part.size.0, band.rows.1),
                            part.texture,
                        );
                        assert_eq!(draw.crop, expected, "{at}");
                        assert!(draw.crop.min[1] >= cell.min[1] - 1e-6, "{at}");
                        assert!(
                            draw.crop.min[1] + draw.crop.size[1] <= cell.min[1] + cell.size[1] + 1e-6,
                            "{at}"
                        );
                        // ses réglages d'avant (sa copie violette), à sa largeur ; son trait ne bout pas
                        assert_eq!(
                            (draw.ghost, draw.ghost_strength, draw.size[0]),
                            (body.ghost, body.ghost_strength, rect.size.x),
                            "{at}"
                        );
                        assert_eq!((draw.boil, draw.boil_seed), (0.0, body.boil_seed), "{at}");
                        let top =
                            rect.min.y + band.rows.0 as f32 * k.y + (shape.shake.1 as f32 * k.y).round();
                        assert!((draw.min[1] - top).abs() < 1e-3, "{at}");
                    }
                    // jamais plus loin que ses bornes
                    let (slack_x, slack_y) = (reach_x as f32 * k.x + 2.0, reach_y as f32 * k.y + 2.0);
                    for (_, draw) in &layers {
                        assert!(
                            draw.min[0] >= rect.min.x - slack_x
                                && draw.min[0] + draw.size[0] <= rect.max().x + slack_x,
                            "{at}"
                        );
                        assert!(
                            draw.min[1] >= rect.min.y - slack_y
                                && draw.min[1] + draw.size[1] <= rect.max().y + slack_y,
                            "{at}"
                        );
                        assert_eq!(
                            (draw.min[0] - rect.min.x).fract(),
                            0.0,
                            "{at} : décalée en pixels entiers"
                        );
                    }
                }
            }
        }
        assert!(most > 3 * 6, "des bandes et leurs doubles : {most}");
    }

    #[test]
    fn in_the_glitch_of_an_error_her_drawing_of_the_moment_alone_is_drawn_in_bands_turned_and_kept_like_her()
    {
        use capri_core::intro::glitch::{self, GREEN, HIT, JOLT_BANDS, VIOLET};
        use capri_core::look::{Drawing, Jolt, Lean, Picture};
        use capri_core::perch::Side;
        use capri_core::sheets::{self, lie};
        use capri_core::{Rect, Vec2};
        use capri_render::{Crop, SpriteDraw, Tint};

        use super::{leaning, part_of, with_glitch};

        let cutout = (220, 420);
        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        let wide = Rect::new(Vec2::new(900.0, 300.0), Vec2::new(374.0, 499.0));
        let lain = Rect::new(Vec2::new(800.0, 700.0), Vec2::new(500.0, 336.0));
        let stood = Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 });
        let lurking = |side: Side| Lean {
            angle: stand::lean(side),
            pivot: Vec2::new(1060.0, 760.0),
            wall: 1040.0,
            side,
        };
        let cases = [
            (stood, rect, None),
            (Drawing::Perch(sheets::Cell { strip: sheets::Strip::PerchMusic, index: 33 }), wide, None),
            (Drawing::Lie(lie::Cell { strip: lie::Strip::Lie, index: 7 }), lain, None),
            (Drawing::Cutout, rect, None),
            (stood, rect, Some(lurking(Side::Left))),
            (stood, rect, Some(lurking(Side::Right))),
        ];
        for (drawing, rect, lean) in cases {
            let part = part_of(drawing, cutout).expect("une part");
            let (turn, keep) = leaning(lean);
            let body = SpriteDraw {
                turn,
                keep,
                ..plain_draw(rect, Crop::pixels(part.origin, part.size, part.texture))
            };
            let mouth =
                SpriteDraw { turn, keep, ..plain_draw(rect, Crop::pixels((0, 0), (16, 16), part.texture)) };
            let picture = Picture {
                drawing,
                aspect: capri_core::sheets::Aspect::Ordinary,
                rect,
                mouth: None,
                boil_seed: 3,
                ghost: Vec2::new(4.0, 3.0),
                lean,
                tilt: None,
                glitch: None,
                jolt: None,
            };
            let plain = vec![(1u32, body), (2u32, mouth)];
            assert_eq!(with_glitch(plain.clone(), &picture, cutout), plain, "sans glitch, tel quel");
            let k = Vec2::new(rect.size.x / part.size.0 as f32, rect.size.y / part.size.1 as f32);
            let (reach_x, reach_y) = glitch::jolt_reach(part.size);
            for seed in 0..40u64 {
                for step in 0..HIT.len() {
                    let jolt = Jolt { drawing: step, seed, strength: glitch::JOLT_STRENGTH };
                    let layers = with_glitch(plain.clone(), &Picture { jolt: Some(jolt), ..picture }, cutout);
                    let shape = jolt.glitch(part.size);
                    let at = format!("{drawing:?}, {lean:?}, graine {seed}, dessin {step}");
                    assert!(!layers.is_empty() && layers.len() <= 3 * JOLT_BANDS, "{at}");
                    // jamais sa bouche : son dessin seul, tourné et coupé comme lui
                    assert!(
                        layers.iter().all(|&(id, draw)| id == 1 && draw.turn == turn && draw.keep == keep),
                        "{at}"
                    );
                    let first_body =
                        layers.iter().position(|(_, draw)| draw.tint == Tint::NONE).unwrap_or(layers.len());
                    for (_, draw) in &layers[..first_body] {
                        assert!([GREEN, VIOLET].map(|rgb| Tint::of(rgb, 1.0)).contains(&draw.tint), "{at}");
                    }
                    let bodies: Vec<_> = layers[first_body..].iter().map(|(_, draw)| *draw).collect();
                    let shown: Vec<_> = shape.bands.iter().filter(|band| !band.missing).collect();
                    assert_eq!(bodies.len(), shown.len(), "{at}");
                    for (draw, band) in bodies.iter().zip(&shown) {
                        let expected = Crop::pixels(
                            (part.origin.0, part.origin.1 + band.rows.0),
                            (part.size.0, band.rows.1),
                            part.texture,
                        );
                        assert_eq!(draw.crop, expected, "{at} : sa propre case");
                        assert_eq!((draw.boil, draw.ghost), (0.0, body.ghost), "{at}");
                    }
                    let (slack_x, slack_y) = (reach_x as f32 * k.x + 2.0, reach_y as f32 * k.y + 2.0);
                    for (_, draw) in &layers {
                        assert!(
                            draw.min[0] >= rect.min.x - slack_x
                                && draw.min[0] + draw.size[0] <= rect.max().x + slack_x
                        );
                        assert!(
                            draw.min[1] >= rect.min.y - slack_y
                                && draw.min[1] + draw.size[1] <= rect.max().y + slack_y
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn when_another_image_is_drawn_in_place_of_her_cell_it_is_drawn_whole_without_glitch() {
        use capri_core::look::{Drawing, Jolt, Picture, Teleport};
        use capri_core::sheets;
        use capri_core::{Rect, Vec2};
        use capri_render::Crop;

        use super::{part_of, with_glitch};

        // sa case debout ou assise manque à la carte graphique : son dessin d'avant est dessiné à sa
        // place, entier (`Crop::WHOLE`) ; découpé avec les coordonnées de l'autre grille, il serait
        // en morceaux de travers : dessiné tel quel, sans glitch
        let cutout = (220, 420);
        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        for drawing in [
            Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 }),
            Drawing::Perch(sheets::Cell { strip: sheets::Strip::Perch, index: 40 }),
        ] {
            let fallback = vec![(9u32, plain_draw(rect, Crop::WHOLE))];
            for (step, jolted) in (0..5).flat_map(|step| [(step, false), (step, true)]) {
                // sa téléportation, ou une erreur
                let (teleport, jolt) = match jolted {
                    false => (Some(Teleport { drawing: step, seed: 7, strength: 1.0 }), None),
                    true => (None, Some(Jolt { drawing: step, seed: 7, strength: 1.0 })),
                };
                let picture = Picture {
                    drawing,
                    aspect: capri_core::sheets::Aspect::Ordinary,
                    rect,
                    mouth: None,
                    boil_seed: 3,
                    ghost: Vec2::new(4.0, 3.0),
                    lean: None,
                    tilt: None,
                    glitch: teleport,
                    jolt,
                };
                assert_eq!(with_glitch(fallback.clone(), &picture, cutout), fallback, "{drawing:?}, {step}");
                // une autre case de la même grille non plus
                let part = part_of(drawing, cutout).expect("une part");
                let other =
                    Crop::pixels((part.origin.0 + part.size.0, part.origin.1), part.size, part.texture);
                let elsewhere = vec![(9u32, plain_draw(rect, other))];
                assert_eq!(
                    with_glitch(elsewhere.clone(), &picture, cutout),
                    elsewhere,
                    "{drawing:?}, {step}"
                );
            }
        }
    }

    #[test]
    fn once_her_glitch_is_over_its_settings_are_given_back_once() {
        use capri_core::look::{Drawing, Jolt, Picture, Teleport};
        use capri_core::{Rect, Vec2};

        use super::glitch_over;

        let plain = Picture {
            drawing: Drawing::Cutout,
            aspect: capri_core::sheets::Aspect::Ordinary,
            rect: Rect::new(Vec2::ZERO, Vec2::new(10.0, 10.0)),
            mouth: None,
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        };
        let glitched = Picture { glitch: Some(Teleport { drawing: 2, seed: 1, strength: 1.0 }), ..plain };
        assert!(glitch_over(true, Some(&plain)), "fini : elle est là");
        assert!(glitch_over(true, None), "fini : partie, ou le film");
        assert!(!glitch_over(true, Some(&glitched)), "pas encore");
        assert!(!glitch_over(false, Some(&plain)) && !glitch_over(false, None), "une fois seulement");
        // de même pour le glitch d'une erreur
        let jolted = Picture { jolt: Some(Jolt { drawing: 3, seed: 1, strength: 1.0 }), ..plain };
        assert!(jolted.glitched() && !glitch_over(true, Some(&jolted)), "pas encore");
        assert!(glitch_over(true, Some(&plain)) && !glitch_over(false, Some(&jolted)));
    }

    #[test]
    fn leaning_with_her_momentum_all_her_layers_turn_together_whole_and_upright_nothing_changes() {
        use capri_core::body::Tilt;
        use capri_core::look::{Drawing, Jolt, Picture};
        use capri_core::{Rect, Vec2};
        use capri_render::Crop;

        use super::{turning, with_glitch};

        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        let upright = Picture {
            drawing: Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 }),
            aspect: capri_core::sheets::Aspect::Ordinary,
            rect,
            mouth: Some(stand::Cell { strip: stand::Strip::StandMouth, index: 2 }),
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        };
        // droite : exactement comme avant
        assert_eq!(turning(&upright), (Turn::NONE, Keep::ALL));
        // penchée : tournée de son angle autour de sa hanche, sans coupe
        let tilt = Tilt { angle: -0.15, pivot: Vec2::new(1106.0, 775.0) };
        let tilted = Picture { tilt: Some(tilt), ..upright };
        assert_eq!(turning(&tilted), (Turn { angle: -0.15, pivot: [1106.0, 775.0] }, Keep::ALL));
        // et sa tête vers la gauche, comme son masque de clic la voit
        let head = tilt.turned(Vec2::new(1106.0, 450.0));
        assert!(head.x < 1106.0);
        // son dessin d'avant aussi, sa copie violette avec lui (le même calque)
        let cutout = Picture { drawing: Drawing::Cutout, ghost: Vec2::new(4.0, 3.0), mouth: None, ..tilted };
        assert_eq!(turning(&cutout), turning(&tilted));
        // le glitch d'une erreur sur elle penchée : ses bandes tournées comme elle
        let (turn, keep) = turning(&tilted);
        let body = SpriteDraw {
            turn,
            keep,
            ..plain_draw(
                rect,
                stand_crop(stand::Cell { strip: stand::Strip::Stand, index: 12 }).expect("sa case"),
            )
        };
        let jolted =
            Picture { mouth: None, jolt: Some(Jolt { drawing: 1, seed: 3, strength: 1.0 }), ..tilted };
        let layers = with_glitch(vec![(1u32, body)], &jolted, (220, 420));
        assert!(layers.len() > 1 && layers.iter().all(|(_, draw)| draw.turn == turn && draw.keep == keep));
        assert_ne!(body.crop, Crop::WHOLE);
    }

    #[test]
    fn all_the_layers_of_a_leaning_picture_turn_alike_and_upright_none_does() {
        use capri_core::body::Tilt;
        use capri_core::look::{Drawing, Jolt, Picture};
        use capri_core::{Rect, Vec2};

        use capri_core::sheets::life;

        use super::{Source, draw_layers, with_glitch};

        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        let upright = Picture {
            drawing: Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 }),
            aspect: capri_core::sheets::Aspect::Ordinary,
            rect,
            mouth: Some(stand::Cell { strip: stand::Strip::StandMouth, index: 2 }),
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        };
        let tilt = Tilt { angle: 0.12, pivot: Vec2::new(1106.0, 775.0) };
        let turn = Turn { angle: 0.12, pivot: [1106.0, 775.0] };
        // chaque planche a son image (numérotée), son dessin d'avant la sienne
        let image = |source: Source| {
            Some(match source {
                Source::Stand(..) => 1u32,
                Source::Perch(..) => 2,
                Source::Life(_) => 3,
                Source::Lie(..) => 4,
            })
        };
        let cell = |strip| Drawing::Life(life::Cell { strip, index: 3 });
        let pictures = [
            upright,
            Picture { drawing: Drawing::Cutout, mouth: None, ghost: Vec2::new(4.0, 3.0), ..upright },
            Picture { drawing: cell(life::Strip::Dangle), mouth: None, ..upright },
            Picture { drawing: cell(life::Strip::Glitch), mouth: None, ..upright },
            Picture { drawing: cell(life::Strip::Grin), mouth: None, ..upright },
        ];
        for picture in pictures {
            let tilted = Picture { tilt: Some(tilt), ..picture };
            let layers = draw_layers(&tilted, screen, 0u32, image);
            // sa boucle et sa bouche, son dessin d'avant et sa copie violette, ses planches de vie
            let expected = if picture.mouth.is_some() { 2 } else { 1 };
            assert_eq!(layers.len(), expected, "{:?}", picture.drawing);
            assert!(
                layers.iter().all(|(_, draw)| draw.turn == turn && draw.keep == Keep::ALL),
                "{:?}",
                picture.drawing
            );
            // le glitch d'une erreur sur elle penchée : toutes ses bandes de même
            let jolted =
                Picture { mouth: None, jolt: Some(Jolt { drawing: 1, seed: 3, strength: 1.0 }), ..tilted };
            let glitched = with_glitch(draw_layers(&jolted, screen, 0u32, image), &jolted, (220, 420));
            assert!(glitched.len() > 1, "{:?}", picture.drawing);
            assert!(glitched.iter().all(|(_, draw)| draw.turn == turn && draw.keep == Keep::ALL));
            // droite : aucun calque tourné, exactement comme avant
            let layers = draw_layers(&picture, screen, 0u32, image);
            assert!(layers.iter().all(|(_, draw)| draw.turn == Turn::NONE && draw.keep == Keep::ALL));
        }
    }

    #[test]
    fn leaning_she_is_turned_and_kept_exactly_as_her_click_mask_sees_her() {
        for side in Side::ALL {
            let lean = Lean { angle: stand::lean(side), pivot: Vec2::new(500.0, 600.0), wall: 450.0, side };
            let (turn, keep) = leaning(Some(lean));
            // tournée du même angle autour du même point : sa tête vers l'extérieur de la fenêtre
            assert_eq!(turn, Turn { angle: lean.angle, pivot: [500.0, 600.0] });
            let head = lean.turned(Vec2::new(500.0, 300.0));
            assert!((head.x - 500.0) * side.outward() > 0.0, "{side:?}");
            // gardée exactement là où elle se voit (`min` compris, `max` exclu)
            for x in [0.0, 440.0, 449.0, 449.9, 450.0, 450.1, 451.0, 460.0, 3000.0] {
                let kept = keep.min[0] <= x && x < keep.max[0];
                assert_eq!(kept, lean.shows(Vec2::new(x, 600.0)), "{side:?} en x = {x}");
            }
            assert!(keep.min[1] <= -1e9 && keep.max[1] >= 1e9, "toute la hauteur");
        }
        assert_eq!(leaning(None), (Turn::NONE, Keep::ALL), "droite et entière");
    }

    /// Le lot 7 : chaque dessin se lit dans la texture de son côté, à la même place de sa grille ; sa
    /// bouche toujours dans celle de son côté ordinaire ; son dessin d'avant et ses planches de vie,
    /// d'un seul côté. Rien ne change au dessin de son côté ordinaire.
    #[test]
    fn each_drawing_is_read_from_the_texture_of_its_side() {
        use capri_core::look::{Drawing, Picture};
        use capri_core::sheets::{self, Aspect, lie, life};
        use capri_core::{Rect, Vec2};

        use super::{Source, draw_layers};

        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let rect = Rect::new(Vec2::new(1000.0, 400.0), Vec2::new(181.0, 600.0));
        // une image par planche et par côté : 1 et 11 debout, 2 et 12 assise, 4 et 14 allongée
        let image = |source: Source| {
            Some(match source {
                Source::Stand(_, aspect) => 1u32 + 10 * aspect.index() as u32,
                Source::Perch(_, aspect) => 2 + 10 * aspect.index() as u32,
                Source::Life(_) => 3,
                Source::Lie(_, aspect) => 4 + 10 * aspect.index() as u32,
            })
        };
        let picture = |drawing: Drawing, aspect: Aspect| Picture {
            drawing,
            aspect,
            rect,
            mouth: None,
            boil_seed: 0,
            ghost: Vec2::ZERO,
            lean: None,
            tilt: None,
            glitch: None,
            jolt: None,
        };
        let stood = Drawing::Stand(stand::Cell { strip: stand::Strip::Stand, index: 12 });
        let sat = Drawing::Perch(sheets::Cell { strip: sheets::Strip::PerchTalk, index: 40 });
        let lain = Drawing::Lie(lie::Cell { strip: lie::Strip::LieSleep, index: 9 });
        for (drawing, base) in [(stood, 1u32), (sat, 2), (lain, 4)] {
            let ordinary = draw_layers(&picture(drawing, Aspect::Ordinary), screen, 0u32, image);
            let turned = draw_layers(&picture(drawing, Aspect::Turned), screen, 0u32, image);
            assert_eq!(ordinary.iter().map(|&(id, _)| id).collect::<Vec<_>>(), [base], "{drawing:?}");
            assert_eq!(turned.iter().map(|&(id, _)| id).collect::<Vec<_>>(), [base + 10], "{drawing:?}");
            // la même part de la grille, au même endroit : seule la texture change
            assert_eq!(ordinary[0].1, turned[0].1, "{drawing:?}");
        }
        // sa bouche, jamais tournée (`look` ne la pose que de son côté ordinaire ; par prudence)
        let talking = Picture {
            mouth: Some(stand::Cell { strip: stand::Strip::StandMouth, index: 2 }),
            ..picture(stood, Aspect::Turned)
        };
        let layers = draw_layers(&talking, screen, 0u32, image);
        assert_eq!(layers.iter().map(|&(id, _)| id).collect::<Vec<_>>(), [11, 1]);
        // ses planches de vie, son dessin d'avant : d'un seul côté
        let life = Drawing::Life(life::Cell { strip: life::Strip::Grin, index: 3 });
        assert_eq!(draw_layers(&picture(life, Aspect::Ordinary), screen, 0u32, image)[0].0, 3);
        assert_eq!(draw_layers(&picture(Drawing::Cutout, Aspect::Ordinary), screen, 0u32, image)[0].0, 0);
    }

    /// Une fausse carte graphique : des numéros, ce qui est lâché.
    #[derive(Default)]
    struct Gpu {
        made: u32,
        removed: Vec<u32>,
    }

    impl crate::intro_view::Canvas for Gpu {
        type Id = u32;
        fn create(&mut self, _size: (u32, u32)) -> Result<u32, capri_render::RenderError> {
            self.made += 1;
            Ok(1000 + self.made)
        }
        fn paint(&mut self, _id: u32, _pixels: &[u8]) -> Result<(), capri_render::RenderError> {
            Ok(())
        }
        fn remove(&mut self, id: u32) {
            self.removed.push(id);
        }
    }

    /// Ce que l'app garde et lâche de ses deux côtés assis (le lot 7, sans carte graphique, le vrai
    /// chargement à la demande sur des planches d'essai) : tournée au repos, sa pose assise ordinaire,
    /// confiée au lancement, est lâchée `on_demand::KEEP` après, et son dessin le sait ; rechargée en
    /// vain (ses fichiers partis), ce jeu n'existe plus pour elle, et elle s'assoit de l'autre côté.
    #[test]
    fn the_app_lets_go_of_the_side_she_no_longer_wants_and_a_failed_side_leaves_her_the_other() {
        use std::time::{Duration, Instant};

        use capri_core::look::{Look, Turns, Wardrobe};
        use capri_core::perch::{Perch, Spot};
        use capri_core::sheets::{self, Aspect};
        use capri_core::{AlphaMask, Capri, Rect, Vec2};

        use super::{Demands, OnDemand};

        // ses planches assises tournées seulement, transparentes, à leur taille
        let dir = std::env::temp_dir().join(format!("capri-test-cotes-{}", std::process::id()));
        let folder = dir.join(sheets::DIR);
        std::fs::create_dir_all(&folder).unwrap();
        for strip in sheets::Strip::SET {
            let (w, h) = strip.strip_size();
            let image = image::RgbaImage::new(w, h);
            image.save(folder.join(Aspect::Turned.file(strip.file()))).unwrap();
        }
        let full = |w: u32, h: u32| AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let masks = || capri_core::look::PerchMasks {
            narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
            wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
        };
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: Some(masks()),
            life: None,
            moves: capri_core::look::Moves::default(),
        };
        let mut look = Look::new(wardrobe, 600.0);
        look.offer_turned(Turns { stand: false, perch: true, lie: false });
        let set = sheets::Strip::SET.to_vec();
        let given: Vec<(sheets::Strip, u32)> =
            set.iter().enumerate().map(|(i, &s)| (s, 101 + i as u32)).collect();
        let mut demands: Demands<u32> = Demands {
            stand_turned: OnDemand::new(None),
            perch: [
                OnDemand::ready(dir.clone(), Aspect::Ordinary, set.clone(), given),
                OnDemand::sided(Some(dir.clone()), Aspect::Turned, set),
            ],
            lying: [OnDemand::new(None), OnDemand::new(None)],
            napping: OnDemand::new(None),
        };
        let mut gpu = Gpu::default();
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut c = Capri::new(look.standing_size(), screen, Vec2::new(2500.0, 900.0));
        c.set_feet(look.standing_feet());
        let start = Instant::now();
        let sync_until =
            |look: &mut Look, demands: &mut Demands<u32>, gpu: &mut Gpu, done: &dyn Fn(&Look) -> bool| {
                let deadline = Instant::now() + Duration::from_secs(30);
                while !done(look) {
                    demands.sync(look, gpu, start);
                    assert!(Instant::now() < deadline, "rien n'arrive");
                    std::thread::sleep(Duration::from_millis(2));
                }
            };
        // vers la droite : sa pose assise tournée chargée, puis posée tournée
        look.head_for(2600.0, screen);
        sync_until(&mut look, &mut demands, &mut gpu, &|look| look.sides_dressed().perch[1]);
        c.step(0.0, 1);
        look.update(&mut c, 1, false, false);
        c.land(Perch {
            spot: Spot { window: 9, along: 400.0, left: 2000.0, width: 900.0 },
            feet: Vec2::new(2400.0, 1200.0),
        });
        c.step(0.0, 2);
        look.update(&mut c, 2, false, false);
        assert_eq!(look.aspect(), Aspect::Turned);
        // au repos : son côté ordinaire lâché `KEEP` après, et son dessin le sait
        demands.sync(&mut look, &mut gpu, start);
        assert!(gpu.removed.is_empty());
        demands.sync(&mut look, &mut gpu, start + crate::on_demand::KEEP + Duration::from_secs(1));
        let mut removed = gpu.removed.clone();
        removed.sort_unstable();
        assert_eq!(removed, (101..107).collect::<Vec<_>>(), "ses textures ordinaires lâchées");
        assert_eq!(look.sides_dressed().perch, [false, true], "son dessin le sait");
        // vers la gauche : son côté ordinaire voulu, rechargé en vain (ses fichiers ne sont pas là)
        look.head_for(300.0, screen);
        sync_until(&mut look, &mut demands, &mut gpu, &|look| {
            !look.side_wants().perch[0] || !look.has_perch()
        });
        assert!(look.has_perch(), "son côté tourné lui reste");
        assert_eq!(look.side_wants().perch, [false, true]);
        assert_eq!(look.sides_dressed().perch, [false, true]);
        // posée à gauche : assise, de son côté tourné
        c.take_off();
        c.step(0.0, 50);
        look.update(&mut c, 50, false, false);
        c.land(Perch {
            spot: Spot { window: 3, along: 300.0, left: 100.0, width: 900.0 },
            feet: Vec2::new(400.0, 1200.0),
        });
        c.step(0.0, 51);
        look.update(&mut c, 51, false, false);
        let sat = look.picture(&c);
        assert!(
            matches!(sat.drawing, capri_core::look::Drawing::Perch(_)) && sat.aspect == Aspect::Turned,
            "{sat:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
