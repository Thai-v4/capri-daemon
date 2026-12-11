//! Chargement des images de Capri.
//!
//! Les images ne sont pas compilées dans le binaire : elles se remplacent sans recompiler
//! (voir CREDITS.md). On les cherche, dans l'ordre ([`candidates`]) :
//! 1. dans le dossier indiqué par la variable d'environnement `CAPRI_ASSETS` ;
//! 2. à côté de l'exécutable (`assets/`), ou dans `Contents/Resources/assets` d'une app macOS
//!    (celle que fabrique `tools/bundle-macos.sh`, qui les y copie) ;
//! 3. dans le dossier `assets/` du dépôt, pour le développement.
//!
//! Le premier dossier qui contient son dessin indispensable (`capri/capri-cutout.png`) l'emporte :
//! une app installée lit ses propres images, même si le dépôt d'où elle vient existe encore.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use capri_core::AlphaMask;
use capri_core::sheets::WrongSize;

/// Le sprite principal : le détourage d'origine, 220 × 420 px.
const SPRITE: &str = "capri/capri-cutout.png";
/// Seuil d'alpha au-dessus duquel un pixel « compte » pour attraper Capri.
pub(crate) const ALPHA_THRESHOLD: u8 = 96;
/// Marge (en pixels du sprite) autour de sa silhouette pour attraper ses membres fins.
pub(crate) const GRAB_MARGIN: u32 = 3;

pub struct Sprite {
    pub width: u32,
    pub height: u32,
    /// RGBA 8 bits non prémultiplié.
    pub rgba: Vec<u8>,
    pub mask: AlphaMask,
}

pub fn load_sprite() -> Result<Sprite> {
    let dir = assets_dir().context(
        "images de Capri introuvables. Lance d'abord `tools/fetch-assets.sh` (macOS) ou \
         `tools\\fetch-assets.ps1` (Windows), ou indique leur dossier avec CAPRI_ASSETS.",
    )?;
    let path = dir.join(SPRITE);
    let image = image::open(&path).with_context(|| format!("lecture de {}", path.display()))?.to_rgba8();
    let (width, height) = image.dimensions();
    let rgba = image.into_raw();
    let mask = AlphaMask::from_rgba(width, height, &rgba, ALPHA_THRESHOLD, GRAB_MARGIN);
    if mask.coverage() > 0.95 {
        bail!("{} n'a pas de transparence : ce n'est pas le bon fichier", path.display());
    }
    log::info!("sprite : {} ({width}×{height})", path.display());
    Ok(Sprite { width, height, rgba, mask })
}

/// Une planche facultative, lue et remise en grille par `repack` ; `None` si elle est absente,
/// illisible ou n'a pas la taille attendue (une ligne au journal : `what`, le nom du fichier, des
/// nombres, et ce que son absence change, `without`). Jamais une panne.
fn optional(
    folder: &Path,
    file: &str,
    what: &str,
    without: &str,
    repack: impl FnOnce(u32, u32, &[u8]) -> Result<Vec<u8>, WrongSize>,
) -> Option<Vec<u8>> {
    let path = folder.join(file);
    if !path.is_file() {
        log::info!("{what} : {file} absente, {without}");
        return None;
    }
    let image = match image::open(&path) {
        Ok(image) => image.to_rgba8(),
        Err(err) => {
            log::warn!("{what} : {file} illisible ({err}), {without}");
            return None;
        }
    };
    let (width, height) = image.dimensions();
    match repack(width, height, image.as_raw()) {
        Ok(rgba) => Some(rgba),
        Err(wrong) => {
            log::warn!(
                "{what} : {file} mesure {} × {} au lieu de {} × {}, {without}",
                wrong.found.0,
                wrong.found.1,
                wrong.expected.0,
                wrong.expected.1
            );
            None
        }
    }
}

/// Le masque de clic d'une pose : l'union de ses dessins (un pixel compte s'il compte dans au
/// moins l'un d'eux), des cases de `cell` pixels prises dans leurs grilles (`grid`, de `width`
/// pixels de large, la case à `origin`). Dilaté comme celui de son dessin d'avant.
fn union_mask<'a>(cell: (u32, u32), cells: impl Iterator<Item = (&'a [u8], u32, (u32, u32))>) -> AlphaMask {
    let (cw, ch) = cell;
    let mut rgba = vec![0u8; (cw * ch * 4) as usize];
    for (grid, width, (gx, gy)) in cells {
        for y in 0..ch {
            for x in 0..cw {
                let alpha = grid[(((gy + y) * width + gx + x) * 4 + 3) as usize];
                let union = &mut rgba[((y * cw + x) * 4 + 3) as usize];
                *union = (*union).max(alpha);
            }
        }
    }
    AlphaMask::from_rgba(cw, ch, &rgba, ALPHA_THRESHOLD, GRAB_MARGIN)
}

/// Les planches de sa pose assise (`assets/capri/perch/`, voir CREDITS.md et
/// `capri_core::sheets`).
pub mod perch {
    use std::path::{Path, PathBuf};

    use capri_core::AlphaMask;
    use capri_core::look::PerchMasks;
    use capri_core::sheets::{self, Strip};

    /// Une planche remise en grille (`sheets::repack`) : RGBA 8 bits non prémultiplié, de taille
    /// `strip.grid_size()` (`width` de large) ; la case `i` a son coin haut gauche en
    /// `strip.cell_origin(i)`.
    pub struct PerchStrip {
        pub strip: Strip,
        pub width: u32,
        pub rgba: Vec<u8>,
    }

    /// Toutes les planches de sa pose assise, chacune à la bonne taille ; et celles des planches
    /// facultatives qui sont là.
    pub struct PerchSheets {
        /// Dans l'ordre de `Strip::SET`.
        strips: Vec<PerchStrip>,
        /// Parmi `Strip::EXTRA`, celles qui sont là.
        extras: Vec<PerchStrip>,
        /// Le dossier des images d'où elles viennent : lâchées, elles s'y rechargent (`on_demand`).
        dir: PathBuf,
    }

    impl PerchSheets {
        /// Le dossier des images d'où elles viennent.
        pub fn dir(&self) -> &Path {
            &self.dir
        }

        /// Une planche de `Strip::SET`.
        pub fn get(&self, strip: Strip) -> &PerchStrip {
            // `load_from` les range toutes, dans l'ordre : la recherche trouve toujours
            self.strips.iter().find(|grid| grid.strip == strip).unwrap_or(&self.strips[0])
        }

        /// Une planche facultative (`Strip::EXTRA`), si elle est là.
        pub fn extra(&self, strip: Strip) -> Option<&PerchStrip> {
            self.extras.iter().find(|grid| grid.strip == strip)
        }

        /// Les masques de clic de sa pose assise : l'union des quatre boucles (cases étroites),
        /// et celle de l'arrivée et du départ (cases larges).
        pub fn masks(&self) -> PerchMasks {
            let loops = [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk, Strip::PerchMusic];
            PerchMasks {
                narrow: self.union(&loops),
                wide: self.union(&[Strip::PerchArrive, Strip::PerchLeave]),
            }
        }

        /// L'union des dessins de ces planches, qui ont toutes des cases de la même taille.
        fn union(&self, strips: &[Strip]) -> AlphaMask {
            let cells = strips.iter().flat_map(|&strip| {
                let grid = self.get(strip);
                (0..strip.count())
                    .map(move |index| (grid.rgba.as_slice(), grid.width, strip.cell_origin(index)))
            });
            super::union_mask(strips[0].cell(), cells)
        }
    }

    /// **Tolérant** : s'il en manque une, si l'une est illisible ou n'a pas la taille attendue,
    /// rend `None` (une ligne dans le journal, sans rien d'autre que le nom du fichier et des
    /// nombres), et elle se pose debout, comme avant. Environ 68 Mo en mémoire une fois lues et
    /// remises en grilles : à lâcher dès qu'elles sont confiées au GPU.
    pub fn load() -> Option<PerchSheets> {
        load_from(&super::assets_dir()?)
    }

    /// Ses planches assises sont-elles toutes là (sans les lire) ?
    #[cfg(debug_assertions)]
    pub fn present() -> bool {
        super::assets_dir().is_some_and(|dir| {
            Strip::SET.iter().all(|strip| dir.join(sheets::DIR).join(strip.file()).is_file())
        })
    }

    /// Ce que l'absence d'une planche facultative change, pour le journal.
    fn without(strip: Strip) -> &'static str {
        match strip {
            Strip::PerchGlitch => "assise, pas d'éclat",
            _ => "assise, ses clignements d'avant",
        }
    }

    pub(super) fn load_from(dir: &Path) -> Option<PerchSheets> {
        let folder = dir.join(sheets::DIR);
        let mut strips = Vec::with_capacity(Strip::SET.len());
        for strip in Strip::SET {
            let path = folder.join(strip.file());
            if !path.is_file() {
                log::info!("pose assise : {} absente, elle reste debout sur les fenêtres", strip.file());
                return None;
            }
            let image = match image::open(&path) {
                Ok(image) => image.to_rgba8(),
                Err(err) => {
                    log::warn!("pose assise : {} illisible ({err}), elle reste debout", strip.file());
                    return None;
                }
            };
            let (width, height) = image.dimensions();
            match sheets::repack(strip, width, height, image.as_raw()) {
                Ok(rgba) => {
                    let width = strip.grid_size().0;
                    strips.push(PerchStrip { strip, width, rgba });
                }
                Err(wrong) => {
                    log::warn!(
                        "pose assise : {} mesure {} × {} au lieu de {} × {}, elle reste debout",
                        strip.file(),
                        wrong.found.0,
                        wrong.found.1,
                        wrong.expected.0,
                        wrong.expected.1
                    );
                    return None;
                }
            }
        }
        let extras: Vec<PerchStrip> = Strip::EXTRA
            .into_iter()
            .filter_map(|strip| {
                let repack = |width, height, rgba: &[u8]| sheets::repack(strip, width, height, rgba);
                let rgba = super::optional(&folder, strip.file(), "pose assise", without(strip), repack)?;
                Some(PerchStrip { strip, width: strip.grid_size().0, rgba })
            })
            .collect();
        log::info!("pose assise : {} planches, et {} facultatives", strips.len(), extras.len());
        Some(PerchSheets { strips, extras, dir: dir.to_owned() })
    }
}

/// Les planches de sa pose debout (`assets/capri/stand/`, voir CREDITS.md et
/// `capri_core::sheets::stand`), du même artiste que sa pose assise.
pub mod stand {
    use std::path::Path;

    use capri_core::AlphaMask;
    use capri_core::sheets::stand::{self, Strip};

    /// Une planche remise en grille (`stand::repack`) : RGBA 8 bits non prémultiplié, de taille
    /// `strip.grid_size()` (`width` de large) ; la case `i` a son coin haut gauche en
    /// `strip.cell_origin(i)`.
    pub struct StandStrip {
        pub strip: Strip,
        pub width: u32,
        pub rgba: Vec<u8>,
    }

    /// Les trois planches de sa pose debout, chacune à la bonne taille ; et la variante de son
    /// clignement, si elle est là.
    pub struct StandSheets {
        /// Dans l'ordre de `Strip::SET`.
        strips: Vec<StandStrip>,
        /// Parmi `Strip::EXTRA`, celles qui sont là.
        extras: Vec<StandStrip>,
    }

    impl StandSheets {
        /// Une planche de `Strip::SET`.
        pub fn get(&self, strip: Strip) -> &StandStrip {
            // `load_from` les range toutes, dans l'ordre : la recherche trouve toujours
            self.strips.iter().find(|grid| grid.strip == strip).unwrap_or(&self.strips[0])
        }

        /// Une planche facultative (`Strip::EXTRA`), si elle est là.
        pub fn extra(&self, strip: Strip) -> Option<&StandStrip> {
            self.extras.iter().find(|grid| grid.strip == strip)
        }

        /// Le masque de clic de sa pose debout : l'union de la boucle et du clignement (sa bouche
        /// reste dans son visage).
        pub fn mask(&self) -> AlphaMask {
            let cells = [Strip::Stand, Strip::StandBlink].into_iter().flat_map(|strip| {
                let grid = self.get(strip);
                (0..strip.count())
                    .map(move |index| (grid.rgba.as_slice(), grid.width, strip.cell_origin(index)))
            });
            super::union_mask(Strip::Stand.cell(), cells)
        }
    }

    /// **Tolérant** : s'il en manque une, si l'une est illisible ou n'a pas la taille attendue,
    /// rend `None` (une ligne dans le journal, sans rien d'autre que le nom du fichier et des
    /// nombres), et elle garde son dessin debout d'avant (`capri-cutout.png`). Environ 13 Mo en
    /// mémoire une fois lues (la boucle seule en fait 10,7) : à lâcher dès qu'elles sont confiées
    /// au GPU.
    pub fn load() -> Option<StandSheets> {
        load_from(&super::assets_dir()?)
    }

    /// Ses planches debout sont-elles toutes là (sans les lire) ?
    #[cfg(debug_assertions)]
    pub fn present() -> bool {
        super::assets_dir().is_some_and(|dir| {
            Strip::SET.iter().all(|strip| dir.join(stand::DIR).join(strip.file()).is_file())
        })
    }

    pub(super) fn load_from(dir: &Path) -> Option<StandSheets> {
        let folder = dir.join(stand::DIR);
        let mut strips = Vec::with_capacity(Strip::SET.len());
        for strip in Strip::SET {
            let path = folder.join(strip.file());
            if !path.is_file() {
                log::info!("pose debout : {} absente, elle garde son dessin d'avant", strip.file());
                return None;
            }
            let image = match image::open(&path) {
                Ok(image) => image.to_rgba8(),
                Err(err) => {
                    log::warn!(
                        "pose debout : {} illisible ({err}), elle garde son dessin d'avant",
                        strip.file()
                    );
                    return None;
                }
            };
            let (width, height) = image.dimensions();
            match stand::repack(strip, width, height, image.as_raw()) {
                Ok(rgba) => {
                    let width = strip.grid_size().0;
                    strips.push(StandStrip { strip, width, rgba });
                }
                Err(wrong) => {
                    log::warn!(
                        "pose debout : {} mesure {} × {} au lieu de {} × {}, elle garde son dessin d'avant",
                        strip.file(),
                        wrong.found.0,
                        wrong.found.1,
                        wrong.expected.0,
                        wrong.expected.1
                    );
                    return None;
                }
            }
        }
        let extras: Vec<StandStrip> = Strip::EXTRA
            .into_iter()
            .filter_map(|strip| {
                let repack = |width, height, rgba: &[u8]| stand::repack(strip, width, height, rgba);
                let without = "debout, ses clignements d'avant";
                let rgba = super::optional(&folder, strip.file(), "pose debout", without, repack)?;
                Some(StandStrip { strip, width: strip.grid_size().0, rgba })
            })
            .collect();
        log::info!("pose debout : {} planches, et {} facultatives", strips.len(), extras.len());
        Some(StandSheets { strips, extras })
    }
}

/// Les planches de sa vie (`assets/capri/life/`, voir CREDITS.md et `capri_core::sheets::life`) :
/// elle se matérialise, elle s'efface (les deux ensemble), et ses gestes, chacun à part : elle
/// marche, elle pend, elle se relève, elle sourit. Du même artiste que ses poses.
pub mod life {
    use std::path::Path;

    use capri_core::AlphaMask;
    use capri_core::sheets::life::{self, Strip};

    /// Une planche remise en grille (`life::repack`) : RGBA 8 bits non prémultiplié, de taille
    /// `strip.grid_size()` (`width` de large) ; la case `i` a son coin haut gauche en
    /// `strip.cell_origin(i)`.
    pub struct LifeStrip {
        pub strip: Strip,
        pub width: u32,
        pub rgba: Vec<u8>,
    }

    /// Celles des planches de sa vie qui sont là, chacune à la bonne taille.
    pub struct LifeSheets {
        /// Dans l'ordre de `Strip::AT_LAUNCH`, sans celles qui manquent.
        strips: Vec<LifeStrip>,
    }

    impl LifeSheets {
        /// Cette planche, si elle est là.
        pub fn get(&self, strip: Strip) -> Option<&LifeStrip> {
            self.strips.iter().find(|grid| grid.strip == strip)
        }

        /// Son arrivée et son départ sont-ils là tous les deux ? Sinon, elle apparaît et
        /// disparaît d'un coup.
        pub fn appears(&self) -> bool {
            Strip::APPEAR.iter().all(|&strip| self.get(strip).is_some())
        }

        /// Le masque de clic d'une planche : l'union de ses dessins (pour son arrivée et son départ,
        /// ceux de son arrivée seulement : quand elle s'efface, rien ne l'attrape). `None` si elle
        /// n'est pas là.
        pub fn mask(&self, strip: Strip) -> Option<AlphaMask> {
            let strip = if strip == Strip::Leave { Strip::Arrive } else { strip };
            let grid = self.get(strip)?;
            let cells =
                (0..strip.count()).map(|index| (grid.rgba.as_slice(), grid.width, strip.cell_origin(index)));
            Some(super::union_mask(strip.cell(), cells))
        }
    }

    /// Ce que l'absence d'une planche change, pour le journal.
    fn without(strip: Strip) -> &'static str {
        match strip {
            Strip::Arrive | Strip::Leave => "elle apparaîtra et disparaîtra d'un coup",
            Strip::Walk => "elle changera de place sans marcher",
            Strip::Dangle => "tenue, elle gardera sa boucle debout",
            Strip::Glitch => "lâchée, elle ne se relèvera pas",
            Strip::Grin => "elle ne sourira pas",
            Strip::Sleep | Strip::Wake => "elle ne s'endormira pas debout",
        }
    }

    /// **Tolérant**, planche par planche : une absente, illisible ou qui n'a pas la taille
    /// attendue est laissée de côté (une ligne dans le journal, sans rien d'autre que le nom du
    /// fichier, des nombres et ce que son absence change) ; `None` s'il n'y en a aucune. Environ
    /// 10 Mo en mémoire pour l'arrivée et le départ, 23 Mo pour les quatre autres, une fois lues :
    /// à lâcher dès qu'elles sont confiées au GPU.
    pub fn load() -> Option<LifeSheets> {
        load_from(&super::assets_dir()?)
    }

    pub(super) fn load_from(dir: &Path) -> Option<LifeSheets> {
        let folder = dir.join(life::DIR);
        // pas son sommeil ni son réveil debout : chargés à la demande (`rest`, `on_demand`)
        let strips: Vec<LifeStrip> = Strip::AT_LAUNCH
            .into_iter()
            .filter_map(|strip| {
                let repack = |width, height, rgba: &[u8]| life::repack(strip, width, height, rgba);
                let rgba = super::optional(&folder, strip.file(), "planches de vie", without(strip), repack)?;
                Some(LifeStrip { strip, width: strip.grid_size().0, rgba })
            })
            .collect();
        log::info!("planches de vie : {} sur {}", strips.len(), Strip::AT_LAUNCH.len());
        (!strips.is_empty()).then_some(LifeSheets { strips })
    }
}

/// Ses planches de repos, chargées à la demande (`on_demand`), jamais au lancement : sa pose
/// allongée (`assets/capri/laydown/`, voir CREDITS.md et `capri_core::sheets::lie`), du même
/// artiste que ses poses assise et debout ; son sommeil et son réveil debout
/// (`assets/capri/life/`, `capri_core::sheets::life::Strip::NAP`). Au lancement, seuls leurs
/// en-têtes sont lus ([`rest::lying`], [`rest::sleeping`]) : de quoi savoir si elle pourra s'en
/// servir, sans rien décoder.
pub mod rest {
    use std::path::{Path, PathBuf};

    use capri_core::AlphaMask;
    use capri_core::look::{LieMasks, NapMasks};
    use capri_core::sheets::{Aspect, Shown, lie, life};

    use crate::on_demand::Kind;

    /// Sa pose allongée : ses six planches, toutes nécessaires.
    pub struct Lying;

    impl Kind for Lying {
        type Strip = lie::Strip;
        type Masks = LieMasks;
        const NAME: &'static str = "pose allongée";
        /// L'union de ses boucles et de son clignement (cases étroites), et celle de son éclat et
        /// de son départ (cases larges).
        const MASKS: &'static [(u32, u32)] =
            &[(lie::NARROW, lie::CELL_HEIGHT), (lie::WIDE, lie::CELL_HEIGHT)];

        fn strips() -> &'static [lie::Strip] {
            &lie::Strip::ALL
        }

        fn file(strip: lie::Strip) -> String {
            format!("{}/{}", lie::DIR, strip.file())
        }

        fn shown(strip: lie::Strip) -> Shown {
            lie::shown(strip)
        }

        fn mask(strip: lie::Strip) -> Option<usize> {
            Some(usize::from(strip.cell().0 == lie::WIDE))
        }

        fn masks(masks: Vec<AlphaMask>) -> LieMasks {
            let mut masks = masks.into_iter();
            let narrow = masks.next().unwrap_or_else(empty);
            let wide = masks.next().unwrap_or_else(empty);
            LieMasks { narrow, wide }
        }
    }

    /// Son sommeil et son réveil debout : les deux.
    pub struct Napping;

    impl Kind for Napping {
        type Strip = life::Strip;
        type Masks = NapMasks;
        const NAME: &'static str = "sommeil debout";
        const MASKS: &'static [(u32, u32)] = &[
            (life::CELL_WIDTH, capri_core::sheets::CELL_HEIGHT),
            (life::CELL_WIDTH, capri_core::sheets::CELL_HEIGHT),
        ];

        fn strips() -> &'static [life::Strip] {
            &life::Strip::NAP
        }

        fn file(strip: life::Strip) -> String {
            format!("{}/{}", life::DIR, strip.file())
        }

        fn shown(strip: life::Strip) -> Shown {
            life::shown(strip)
        }

        fn mask(strip: life::Strip) -> Option<usize> {
            match strip {
                life::Strip::Sleep => Some(0),
                life::Strip::Wake => Some(1),
                _ => None,
            }
        }

        fn masks(masks: Vec<AlphaMask>) -> NapMasks {
            let mut masks = masks.into_iter();
            let sleep = masks.next().unwrap_or_else(empty);
            let wake = masks.next().unwrap_or_else(empty);
            NapMasks { sleep, wake }
        }
    }

    /// Un masque où rien n'attrape (ce qui n'arrive pas : le thread en fait toujours un par case).
    fn empty() -> AlphaMask {
        AlphaMask::from_rgba(1, 1, &[0, 0, 0, 0], super::ALPHA_THRESHOLD, 0)
    }

    /// Le dossier des images, si les planches `strips` de `K` de son côté `aspect` y sont toutes, à
    /// la bonne taille, d'après leur seul en-tête (rien n'est décodé) ; une ligne au journal sinon (le
    /// nom du fichier et des nombres).
    pub(crate) fn present<K: Kind>(dir: &Path, aspect: Aspect, strips: &[K::Strip]) -> bool {
        strips.iter().all(|&strip| {
            let file = aspect.file(&K::file(strip));
            let expected = K::shown(strip).strip_size();
            let found = image::ImageReader::open(dir.join(&file))
                .ok()
                .and_then(|reader| reader.into_dimensions().ok());
            match found {
                Some(size) if size == expected => true,
                Some((w, h)) => {
                    log::warn!(
                        "{} : {file} mesure {w} × {h} au lieu de {} × {}, elle s'en passera",
                        K::NAME,
                        expected.0,
                        expected.1
                    );
                    false
                }
                None => {
                    log::info!("{} : {file} absente ou illisible, elle s'en passera", K::NAME);
                    false
                }
            }
        })
    }

    /// Le dossier des images, si sa pose allongée y est.
    pub fn lying() -> Option<PathBuf> {
        super::assets_dir().filter(|dir| present::<Lying>(dir, Aspect::Ordinary, Lying::strips()))
    }

    /// Le dossier des images, si son sommeil et son réveil debout y sont.
    pub fn sleeping() -> Option<PathBuf> {
        super::assets_dir().filter(|dir| present::<Napping>(dir, Aspect::Ordinary, Napping::strips()))
    }

    #[cfg(test)]
    pub(crate) fn present_in<K: Kind>(dir: &Path) -> bool {
        present::<K>(dir, Aspect::Ordinary, K::strips())
    }
}

/// Ses planches de chaque côté, chargées à la demande (le lot 7, `capri_core::sheets::Aspect`) : sa pose
/// debout tournée, ses poses assises (l'ordinaire, confiée au lancement, s'y lâche et s'y recharge ; la
/// tournée), et sa pose allongée tournée ([`rest::Lying`], de son côté tourné). Au lancement, seuls les
/// en-têtes de ses planches tournées sont lus ([`sides::turned`]) : de quoi savoir dans quelles poses
/// elle pourra se tourner, sans rien décoder. Ses planches `_flipped` sont retournées par `on_demand`
/// en les chargeant.
pub mod sides {
    use std::path::PathBuf;

    use capri_core::AlphaMask;
    use capri_core::look::PerchMasks;
    use capri_core::sheets::{self, Aspect, Shown, stand};

    use super::rest::Lying;
    use crate::on_demand::Kind;

    /// Sa pose assise : ses six planches, et celles de ses planches facultatives que l'ordinaire a
    /// (`OnDemand::sided` en choisit la liste).
    pub struct Perching;

    impl Kind for Perching {
        type Strip = sheets::Strip;
        type Masks = PerchMasks;
        const NAME: &'static str = "pose assise";
        /// L'union de ses quatre boucles (cases étroites), et celle de son arrivée et de son départ
        /// (cases larges), comme au lancement (`perch::PerchSheets::masks`).
        const MASKS: &'static [(u32, u32)] =
            &[(sheets::NARROW, sheets::CELL_HEIGHT), (sheets::WIDE, sheets::CELL_HEIGHT)];

        fn strips() -> &'static [sheets::Strip] {
            &sheets::Strip::ALL
        }

        fn file(strip: sheets::Strip) -> String {
            format!("{}/{}", sheets::DIR, strip.file())
        }

        fn shown(strip: sheets::Strip) -> Shown {
            sheets::shown(strip)
        }

        fn mask(strip: sheets::Strip) -> Option<usize> {
            match strip {
                sheets::Strip::Perch
                | sheets::Strip::PerchBlink
                | sheets::Strip::PerchTalk
                | sheets::Strip::PerchMusic => Some(0),
                sheets::Strip::PerchArrive | sheets::Strip::PerchLeave => Some(1),
                sheets::Strip::PerchGlitch | sheets::Strip::PerchBlinkGlitch => None,
            }
        }

        fn masks(masks: Vec<AlphaMask>) -> PerchMasks {
            let mut masks = masks.into_iter();
            let narrow = masks.next().unwrap_or_else(empty);
            let wide = masks.next().unwrap_or_else(empty);
            PerchMasks { narrow, wide }
        }
    }

    /// Sa pose debout : sa boucle et son clignement, et sa variante glitchée si l'ordinaire l'a ; jamais
    /// sa bouche (il n'y en a pas de tournée).
    pub struct Standing;

    impl Kind for Standing {
        type Strip = stand::Strip;
        type Masks = AlphaMask;
        const NAME: &'static str = "pose debout";
        /// L'union de sa boucle et de son clignement, comme au lancement (`stand::StandSheets::mask`).
        const MASKS: &'static [(u32, u32)] = &[(stand::CELL_WIDTH, sheets::CELL_HEIGHT)];

        fn strips() -> &'static [stand::Strip] {
            &[stand::Strip::Stand, stand::Strip::StandBlink, stand::Strip::StandBlinkGlitch]
        }

        fn file(strip: stand::Strip) -> String {
            format!("{}/{}", stand::DIR, strip.file())
        }

        fn shown(strip: stand::Strip) -> Shown {
            stand::shown(strip)
        }

        fn mask(strip: stand::Strip) -> Option<usize> {
            matches!(strip, stand::Strip::Stand | stand::Strip::StandBlink).then_some(0)
        }

        fn masks(masks: Vec<AlphaMask>) -> AlphaMask {
            masks.into_iter().next().unwrap_or_else(empty)
        }
    }

    /// Un masque où rien n'attrape (ce qui n'arrive pas : le thread en fait toujours un par case).
    fn empty() -> AlphaMask {
        AlphaMask::from_rgba(1, 1, &[0, 0, 0, 0], super::ALPHA_THRESHOLD, 0)
    }

    /// Ses planches tournées, là où elles sont : pose par pose, le dossier des images si elles y sont
    /// toutes, à la bonne taille (leurs en-têtes seulement).
    #[derive(Clone, Debug, Default)]
    pub struct Turned {
        pub stand: Option<(PathBuf, Vec<stand::Strip>)>,
        pub perch: Option<(PathBuf, Vec<sheets::Strip>)>,
        pub lying: Option<PathBuf>,
    }

    /// Ses planches tournées de chaque pose, si elles sont toutes là : celles qui retournent ses
    /// planches ordinaires présentes (`stand_extra` : sa variante de clignement debout ;
    /// `perch_extras` : ses planches assises facultatives). Sans elles, elle ne se tourne pas dans
    /// cette pose.
    pub fn turned(stand_extra: bool, perch_extras: &[sheets::Strip]) -> Turned {
        let Some(dir) = super::assets_dir() else { return Turned::default() };
        let mut stands = vec![stand::Strip::Stand, stand::Strip::StandBlink];
        if stand_extra {
            stands.push(stand::Strip::StandBlinkGlitch);
        }
        let mut perches = sheets::Strip::SET.to_vec();
        perches.extend(perch_extras.iter().copied().filter(|strip| sheets::Strip::EXTRA.contains(strip)));
        // une planche tournée absente ou d'une autre taille : une ligne au journal (`rest::present`, le
        // nom du fichier `_flipped` et des nombres), et elle ne se tourne pas dans cette pose
        let turned = Aspect::Turned;
        Turned {
            stand: super::rest::present::<Standing>(&dir, turned, &stands).then(|| (dir.clone(), stands)),
            perch: super::rest::present::<Perching>(&dir, turned, &perches).then(|| (dir.clone(), perches)),
            lying: super::rest::present::<Lying>(&dir, turned, Lying::strips()).then_some(dir),
        }
    }
}

/// Le film de ses intros (« de tout près » dans `assets/capri/intro/`, voir CREDITS.md et
/// `capri_core::intro`) : de grandes images, **jamais lues toutes ensemble**. Elles sont vérifiées
/// d'abord (toutes là, et toutes à la bonne taille, d'après leur seul en-tête), puis décodées une à
/// une, à la demande, par le thread de `intro_view`. En PNG.
pub mod intro {
    use std::path::{Path, PathBuf};

    use capri_core::intro::{Film, Missing};

    /// Un film : où sont ses fichiers, et ce qu'il joue.
    pub struct Sequence {
        /// Le dossier de ses fichiers.
        pub dir: PathBuf,
        pub film: &'static Film,
    }

    impl Sequence {
        /// Le film `film`, dans le dossier d'images `assets` (celui qui contient `capri/`).
        pub fn of(film: &'static Film, assets: &Path) -> Self {
            Self { dir: assets.join(film.dir), film }
        }

        fn path(&self, image: usize) -> PathBuf {
            self.dir.join(self.film.files[image])
        }

        /// Ses fichiers sont-ils tous là (sans les lire) ? (« Voir une intro », que seuls macOS et
        /// Windows ont.)
        #[cfg(any(target_os = "macos", windows, test))]
        pub fn present(&self) -> bool {
            (0..self.film.files.len()).all(|image| self.path(image).is_file())
        }

        /// Combien de ses fichiers sont là (sans les lire) ?
        pub fn found(&self) -> u32 {
            (0..self.film.files.len()).filter(|&image| self.path(image).is_file()).count() as u32
        }

        /// Toutes là, et toutes de la taille attendue ? D'après leur en-tête seulement : rien
        /// n'est décodé ici. Le journal n'en dira que des nombres (`intro_view`).
        pub fn check(&self) -> Result<(), Missing> {
            let count = self.film.files.len();
            let found = self.found();
            if found < count as u32 {
                return Err(Missing::Absent { found });
            }
            for image in 0..count {
                let size = image::ImageReader::open(self.path(image))
                    .ok()
                    .and_then(|reader| reader.into_dimensions().ok());
                match size {
                    None => return Err(Missing::Unreadable { index: image as u32 }),
                    Some(found) if found != self.film.size => {
                        return Err(Missing::WrongSize { index: image as u32, found });
                    }
                    Some(_) => {}
                }
            }
            Ok(())
        }

        /// L'image du dessin n° `position` de sa feuille, décodée : RGBA 8 bits non prémultiplié,
        /// de la taille attendue ; `None` si elle est illisible (ou d'une autre taille que celle de
        /// son en-tête).
        pub fn decode(&self, position: u32) -> Option<Vec<u8>> {
            let image = usize::from(self.film.image(position)?);
            let image = image::ImageReader::open(self.path(image)).ok()?.decode().ok()?;
            // sans copie si elle est déjà en RGBA 8 bits (le cas de ces images à fond transparent)
            let image = image.into_rgba8();
            (image.dimensions() == self.film.size).then(|| image.into_raw())
        }
    }

    /// Le film `film`, dans le premier dossier d'images trouvé ; `None` s'il n'y en a aucun.
    pub fn sequence(film: &'static Film) -> Option<Sequence> {
        Some(Sequence::of(film, &super::assets_dir()?))
    }

    /// Ses fichiers sont-ils tous là (sans les lire) ? (« Voir une intro », que seuls macOS et
    /// Windows ont.)
    #[cfg(any(target_os = "macos", windows))]
    pub fn present(film: &'static Film) -> bool {
        sequence(film).is_some_and(|sequence| sequence.present())
    }
}

pub(crate) fn assets_dir() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    first_with_sprite(candidates(std::env::var_os("CAPRI_ASSETS"), executable.as_deref(), &repository))
}

/// Les dossiers où chercher les images, dans l'ordre : celui de `CAPRI_ASSETS` (`variable` ; vide,
/// elle ne compte pas), puis `assets/` à côté de l'exécutable (`executable`), puis
/// `Contents/Resources/assets` de l'app qui le contient (pour `…/Capri.app/Contents/MacOS/capri`),
/// puis celui du dépôt (`repository`). Ne regarde pas s'ils existent.
fn candidates(variable: Option<OsString>, executable: Option<&Path>, repository: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(4);
    if let Some(dir) = variable.filter(|dir| !dir.is_empty()) {
        candidates.push(PathBuf::from(dir));
    }
    if let Some(beside) = executable.and_then(Path::parent) {
        candidates.push(beside.join("assets"));
        candidates.push(beside.join("..").join("Resources").join("assets"));
    }
    candidates.push(repository.to_owned());
    candidates
}

/// Le premier de ces dossiers qui contient son dessin indispensable ([`SPRITE`]).
fn first_with_sprite(candidates: Vec<PathBuf>) -> Option<PathBuf> {
    candidates.into_iter().find(|dir| dir.join(SPRITE).is_file())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    /// Ce qui compte comme « se voit » pour ses silhouettes penchées : tout pixel dont l'alpha dépasse
    /// ce seuil, sur 255 (voir `every_drawing_that_can_lean_holds_in_its_silhouette`). En dessous
    /// (moins de 10 % d'opacité), le halo de deux planches de vie dépasse de leur silhouette, faite de
    /// leur masque de clic (alpha au-dessus de 96, dilaté de 3 px) : de 1 px (sa planche en l'air,
    /// alpha de 5 à 24) et de 4 px (celle où elle se relève, alpha de 1 à 4), mesuré le 1er décembre
    /// 2026 sur les vraies planches.
    const SEEN_ALPHA: u8 = 24;

    /// Le vert autour de ses yeux, dans ses poses assise et allongée (comme `life::EYES` le mesure :
    /// rouge sous 140, vert au-dessus de 150, bleu sous 190, opaque).
    fn eye_green(p: &[u8]) -> bool {
        p[3] > 200 && p[1] > 150 && p[0] < 140 && p[2] < 190
    }

    /// Une case (RGBA, `width` px de large) : la boîte du vert de ses yeux dans `region` (colonnes,
    /// lignes), ajoutée à `found`.
    fn eye_box(
        found: Option<((u32, u32), (u32, u32))>,
        pixels: &[u8],
        width: u32,
        region: (std::ops::Range<u32>, std::ops::Range<u32>),
    ) -> Option<((u32, u32), (u32, u32))> {
        let mut found = found;
        for y in region.1 {
            for x in region.0.clone() {
                let at = ((y * width + x) * 4) as usize;
                if eye_green(&pixels[at..at + 4]) {
                    found = Some(match found {
                        None => ((x, y), (x, y)),
                        Some(((x0, y0), (x1, y1))) => ((x0.min(x), y0.min(y)), (x1.max(x), y1.max(y))),
                    });
                }
            }
        }
        found
    }

    /// Son œil, dans la boîte `eyes` de ses yeux, ses yeux ouverts (`open`, les dessins 0 et 7 de son
    /// clignement) : ligne par ligne, ce qui n'est pas vert entre le premier et le dernier pixel vert
    /// (son iris, le blanc, le noir autour), dans l'un ou l'autre.
    fn eye_opening(
        open: [&[u8]; 2],
        width: u32,
        ((x0, y0), (x1, y1)): ((u32, u32), (u32, u32)),
    ) -> Vec<(u32, u32)> {
        let mut opening = Vec::new();
        for pixels in open {
            let green = |x: u32, y: u32| eye_green(&pixels[((y * width + x) * 4) as usize..][..4]);
            for y in y0..=y1 {
                let row: Vec<u32> = (x0..=x1).filter(|&x| green(x, y)).collect();
                if let (Some(&a), Some(&b)) = (row.first(), row.last()) {
                    opening.extend((a..=b).filter(|&x| !green(x, y)).map(|x| (x, y)));
                }
            }
        }
        opening.sort_unstable();
        opening.dedup();
        opening
    }

    /// Combien de son œil (`opening`) sa paupière couvre (le vert) dans ce dessin.
    fn lid_covers(pixels: &[u8], width: u32, opening: &[(u32, u32)]) -> usize {
        opening.iter().filter(|&&(x, y)| eye_green(&pixels[((y * width + x) * 4) as usize..][..4])).count()
    }

    /// Combien de pixels de la boîte `eyes` changent (de plus de 60 sur leurs quatre canaux) d'un dessin
    /// à l'autre.
    fn eye_changes(a: &[u8], b: &[u8], width: u32, ((x0, y0), (x1, y1)): ((u32, u32), (u32, u32))) -> usize {
        (y0..=y1)
            .flat_map(|y| (x0..=x1).map(move |x| ((y * width + x) * 4) as usize))
            .filter(|&at| {
                (0..4).map(|k| (i32::from(a[at + k]) - i32::from(b[at + k])).abs()).sum::<i32>() > 60
            })
            .count()
    }

    /// Le plus fermé des huit dessins d'un clignement (`cells`, ses pixels) : celui où sa paupière couvre
    /// le plus de son œil ([`eye_opening`], [`lid_covers`]) ; à égalité, le plus immobile (ce qui change
    /// le moins de lui à ses deux voisins : la paupière au repos, pas en train de se fermer ni de se
    /// rouvrir). Ses dessins 1 à 6 couvrent presque tout son œil, 0 et 7 presque rien. Rend la
    /// couverture et l'immobilité de chacun, ou ce qui ne va pas.
    fn closest_of(
        cells: &[Vec<u8>],
        width: u32,
        eyes: ((u32, u32), (u32, u32)),
        closest: u32,
    ) -> Result<(Vec<usize>, Vec<usize>), String> {
        let opening = eye_opening([&cells[0], &cells[7]], width, eyes);
        let covers: Vec<usize> = cells.iter().map(|cell| lid_covers(cell, width, &opening)).collect();
        let still: Vec<usize> = (0..8)
            .map(|i| match i {
                1..=6 => {
                    eye_changes(&cells[i], &cells[i - 1], width, eyes)
                        + eye_changes(&cells[i], &cells[i + 1], width, eyes)
                }
                _ => usize::MAX,
            })
            .collect();
        let most = covers.iter().copied().max().unwrap_or(0);
        let tied: Vec<usize> = (0..8).filter(|&i| covers[i] == most).collect();
        let steadiest = tied.iter().copied().map(|i| still[i]).min().unwrap_or(usize::MAX);
        let chosen: Vec<usize> = tied.into_iter().filter(|&i| still[i] == steadiest).collect();
        let shut = covers[1..=6].iter().all(|&c| c * 10 >= opening.len() * 8);
        let open = covers[0] * 4 < opening.len() && covers[7] * 4 < opening.len();
        if chosen != [closest as usize] || !shut || !open {
            return Err(format!(
                "son œil de {} pixels, couvert {covers:?}, immobile {still:?}",
                opening.len()
            ));
        }
        Ok((covers, still))
    }

    /// La boîte de ce qui est dessiné (alpha au-dessus de 96, comme son masque de clic) au-dessus de la
    /// ligne `line` et à gauche de la colonne `right`, ajoutée à `found` : ses cheveux au-dessus de ses
    /// yeux.
    fn hair_box(
        found: Option<((u32, u32), (u32, u32))>,
        pixels: &[u8],
        width: u32,
        line: u32,
        right: u32,
    ) -> Option<((u32, u32), (u32, u32))> {
        let mut found = found;
        for y in 0..line {
            for x in 0..width.min(right) {
                if pixels[((y * width + x) * 4 + 3) as usize] > 96 {
                    found = Some(match found {
                        None => ((x, y), (x, y)),
                        Some(((x0, y0), (x1, y1))) => ((x0.min(x), y0.min(y)), (x1.max(x), y1.max(y))),
                    });
                }
            }
        }
        found
    }

    /// Les pixels verts (le vert de ses yeux ou de sa tenue) au-dessus de la ligne `line` : aucun, là où
    /// il n'y a que ses cheveux.
    fn green_above(pixels: &[u8], width: u32, line: u32) -> usize {
        (0..line)
            .flat_map(|y| (0..width).map(move |x| ((y * width + x) * 4) as usize))
            .filter(|&at| eye_green(&pixels[at..at + 4]))
            .count()
    }

    /// Chacun de ses dessins qui peuvent pencher, sur les vraies images (`CAPRI_ASSETS`) : chaque case
    /// de sa boucle, de ses clignements (la variante glitchée comprise) et de sa bouche, de sa planche
    /// en l'air, de celle où elle se relève, de son sourire, et son dessin d'avant. Chaque pixel qui se
    /// voit (alpha au-dessus de [`SEEN_ALPHA`]) tient dans la silhouette de son dessin parmi celles qui
    /// bornent son inclinaison (`Look::shape_for`) : dans la bande de sa ligne, entre son haut et son
    /// bas. Dit aussi le plus grand dépassement à d'autres seuils, pour comparer.
    #[test]
    #[ignore = "lit les vraies planches (CAPRI_ASSETS) ; à lancer à la main après tout changement de ses silhouettes"]
    fn every_drawing_that_can_lean_holds_in_its_silhouette() {
        use capri_core::body::{BANDS, Shape};
        use capri_core::look::{Drawing, Look, Moves, Wardrobe};
        use capri_core::sheets::{CELL_HEIGHT, life, stand};

        let sprite = super::load_sprite().expect("son dessin d'avant");
        let standing = super::stand::load().expect("ses planches debout");
        let lives = super::life::load().expect("ses planches de vie");
        let wardrobe = |stand: bool| Wardrobe {
            cutout: sprite.mask.clone(),
            stand: stand.then(|| standing.mask()),
            perch: None,
            life: lives.mask(life::Strip::Arrive),
            moves: Moves {
                walk: lives.mask(life::Strip::Walk),
                dangle: lives.mask(life::Strip::Dangle),
                glitch: lives.mask(life::Strip::Glitch),
                grin: lives.mask(life::Strip::Grin),
                perch_glitch: false,
                perch_blink_glitch: false,
                stand_blink_glitch: standing.extra(stand::Strip::StandBlinkGlitch).is_some(),
            },
        };
        let (look, old) = (Look::new(wardrobe(true), 600.0), Look::new(wardrobe(false), 600.0));
        // de combien de pixels un dessin (`rgba`, `cell` pixels, sa case posée `shift` pixels à gauche
        // de son image debout, de `size` pixels) dépasse la silhouette `shape`, au seuil `seen`
        let beyond =
            |shape: &Shape, rgba: &[u8], cell: (u32, u32), shift: f32, size: (f32, f32), seen: u8| {
                let mut most = 0.0f32;
                for y in 0..cell.1 {
                    let band = ((y as usize * BANDS) / cell.1 as usize).min(BANDS - 1);
                    let (top, bottom) = (shape.top * cell.1 as f32, shape.bottom * cell.1 as f32);
                    for x in 0..cell.0 {
                        if rgba[((y * cell.0 + x) * 4 + 3) as usize] <= seen {
                            continue;
                        }
                        let (x0, x1) = (x as f32 - shift, x as f32 + 1.0 - shift);
                        let out = match shape.bands[band] {
                            Some((a, b)) => (a * size.0 - x0).max(x1 - b * size.0),
                            None => f32::INFINITY,
                        };
                        most = most.max(out).max(top - y as f32).max(y as f32 + 1.0 - bottom);
                    }
                }
                most
            };
        let (w, h) = (stand::CELL_WIDTH as f32, CELL_HEIGHT as f32);
        let mut worst_at = Vec::new();
        for seen in [SEEN_ALPHA, 0, 4, 96] {
            let mut worst = ("aucun".to_owned(), 0.0f32);
            let mut keep = |what: String, out: f32| {
                if out > worst.1 {
                    worst = (what, out);
                }
            };
            for strip in stand::Strip::ALL {
                let Some(grid) = standing
                    .extra(strip)
                    .or_else(|| stand::Strip::SET.contains(&strip).then(|| standing.get(strip)))
                else {
                    continue;
                };
                let shape =
                    look.shape_for(Drawing::Stand(stand::Cell { strip, index: 0 })).expect("sa silhouette");
                for index in 0..strip.count() {
                    let rgba = stand::cell_pixels(strip, &grid.rgba, index).expect("sa case");
                    keep(
                        format!("{strip:?} {index}"),
                        beyond(&shape, &rgba, strip.cell(), 0.0, (w, h), seen),
                    );
                }
            }
            // son côté tourné (le lot 7) : ses planches `_flipped` retournées, dans sa silhouette tournée
            let dir = super::assets_dir().expect("ses images");
            let turned = capri_core::sheets::Aspect::Turned;
            for strip in [stand::Strip::Stand, stand::Strip::StandBlink, stand::Strip::StandBlinkGlitch] {
                let shape = look
                    .shape_on(Drawing::Stand(stand::Cell { strip, index: 0 }), turned)
                    .expect("sa silhouette tournée");
                let cells = sided_cells(&dir, stand::DIR, strip.file(), stand::CELL_WIDTH, turned)
                    .expect("ses planches tournées");
                for (index, rgba) in cells.iter().enumerate() {
                    keep(
                        format!("{strip:?} tournée {index}"),
                        beyond(&shape, rgba, strip.cell(), 0.0, (w, h), seen),
                    );
                }
            }
            for strip in [life::Strip::Dangle, life::Strip::Glitch, life::Strip::Grin] {
                let grid = lives.get(strip).expect("sa planche");
                let shape =
                    look.shape_for(Drawing::Life(life::Cell { strip, index: 0 })).expect("sa silhouette");
                for index in 0..strip.count() {
                    let rgba = life::cell_pixels(strip, &grid.rgba, index).expect("sa case");
                    let shift = life::STAND_LEFT as f32;
                    keep(
                        format!("{strip:?} {index}"),
                        beyond(&shape, &rgba, strip.cell(), shift, (w, h), seen),
                    );
                }
            }
            let shape = old.shape_for(Drawing::Cutout).expect("sa silhouette");
            let size = (sprite.width as f32, sprite.height as f32);
            keep(
                "son dessin d'avant".to_owned(),
                beyond(&shape, &sprite.rgba, (sprite.width, sprite.height), 0.0, size, seen),
            );
            println!(
                "alpha au-dessus de {seen} : au plus {:.1} px hors de sa silhouette ({})",
                worst.1, worst.0
            );
            worst_at.push(worst);
        }
        let (what, most) = &worst_at[0];
        assert!(*most <= 0.0, "un dessin dépasse sa silhouette de {most} px : {what}");
    }

    use capri_core::sheets::{self, Strip};

    use super::perch;

    fn directory(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("capri-test-planches-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(sheets::DIR)).unwrap();
        dir
    }

    /// Une planche transparente de la taille donnée, son coin haut gauche marqué d'un pixel plein.
    fn write(dir: &Path, strip: Strip, (width, height): (u32, u32)) {
        let mut image = image::RgbaImage::new(width, height);
        image.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        image.save(dir.join(sheets::DIR).join(strip.file())).unwrap();
    }

    #[test]
    fn without_every_sheet_she_stays_standing() {
        let dir = directory("incompletes");
        assert!(perch::load_from(&dir).is_none(), "aucune planche");
        for strip in &Strip::ALL[..5] {
            write(&dir, *strip, strip.strip_size());
        }
        assert!(perch::load_from(&dir).is_none(), "il en manque une");
        write(&dir, Strip::PerchLeave, (220, 420));
        assert!(perch::load_from(&dir).is_none(), "une planche de la mauvaise taille");
        std::fs::write(dir.join(sheets::DIR).join(Strip::PerchLeave.file()), b"pas une image").unwrap();
        assert!(perch::load_from(&dir).is_none(), "une planche illisible");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn complete_sheets_are_put_in_grids() {
        let dir = directory("completes");
        for strip in Strip::SET {
            write(&dir, strip, strip.strip_size());
        }
        // ses planches facultatives : l'une de la mauvaise taille, l'autre absente ; sa pose
        // assise est là quand même
        write(&dir, Strip::PerchGlitch, (220, 420));
        let sheets = perch::load_from(&dir).expect("toutes les planches nécessaires");
        assert!(Strip::EXTRA.iter().all(|&strip| sheets.extra(strip).is_none()));
        for strip in Strip::EXTRA {
            write(&dir, strip, strip.strip_size());
        }
        let sheets = perch::load_from(&dir).expect("toutes les planches");
        for strip in Strip::EXTRA {
            let grid = sheets.extra(strip).expect("là");
            assert_eq!((grid.strip, grid.width), (strip, strip.grid_size().0));
            assert_eq!(grid.rgba[..4], [255, 0, 0, 255], "la première case reste en haut à gauche");
        }
        for strip in Strip::SET {
            let grid = sheets.get(strip);
            assert_eq!(grid.strip, strip);
            let (width, height) = strip.grid_size();
            assert_eq!(grid.width, width);
            assert_eq!(grid.rgba.len(), (width * height * 4) as usize);
            assert_eq!(grid.rgba[..4], [255, 0, 0, 255], "la première case reste en haut à gauche");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Les vraies planches, si `tools/fetch-assets.sh` les a téléchargées (rien n'est téléchargé
    /// ici) : la description de `capri_core::sheets` doit leur correspondre.
    #[test]
    fn the_real_sheets_match_their_description_when_present() {
        let Some(dir) = super::assets_dir() else { return };
        if !Strip::SET.iter().all(|strip| dir.join(sheets::DIR).join(strip.file()).is_file()) {
            return;
        }
        let sheets = perch::load_from(&dir).expect("les vraies planches ont la taille décrite");
        // sur la ligne du bord, l'image 0 de l'assise est pleine sous sa main et sous son genou,
        // et vide au-delà
        let perch = sheets.get(Strip::Perch);
        let alpha = |x: u32, y: u32| perch.rgba[((y * perch.width + x) * 4 + 3) as usize];
        let (rest, seat) = (sheets::REST, sheets::SEAT_Y);
        assert!(alpha(rest.0 + 3, seat) > 96 && alpha(rest.1 - 3, seat) > 96);
        assert!(alpha(rest.0 - 6, seat) == 0 && alpha(rest.1 + 6, seat) == 0);
        // rien sous ce qui pend
        assert!((0..sheets::NARROW).all(|x| alpha(x, seat + sheets::HANG) == 0));
        // rien hors de sa largeur mesurée, dans aucun dessin des quatre boucles
        let (from, to) = sheets::SPAN;
        for strip in [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk, Strip::PerchMusic] {
            for index in 0..strip.count() {
                let cell = sheets::cell_pixels(strip, &sheets.get(strip).rgba, index).unwrap();
                let outside = (0..sheets::CELL_HEIGHT)
                    .flat_map(|y| (0..from).chain(to..sheets::NARROW).map(move |x| (x, y)))
                    .any(|(x, y)| cell[((y * sheets::NARROW + x) * 4 + 3) as usize] != 0);
                assert!(!outside, "{strip:?} {index}");
            }
        }
        // chacun des 60 dessins de ses boucles est montré : aucun n'est décalé de ses voisins là où
        // elle repose sur le bord (de ses hanches au dessous de ses cuisses)
        for strip in [Strip::Perch, Strip::PerchTalk, Strip::PerchMusic] {
            let cells: Vec<Vec<u8>> = (0..strip.count())
                .map(|index| sheets::cell_pixels(strip, &sheets.get(strip).rgba, index).unwrap())
                .collect();
            let shifted = shifted_neighbours(&cells, strip.cell(), seat - 30..seat + 6);
            assert!(shifted.is_empty(), "{strip:?} : {shifted:?}");
        }
        // ses masques de clic : sur elle là où elle est assise, pas à côté
        let masks = sheets.masks();
        let uv = |x: u32, y: u32| capri_core::Vec2::new(x as f32 / 196.0, y as f32 / 384.0);
        assert!(masks.narrow.hit(uv(rest.0 + 10, seat - 2)), "sa main sur le bord");
        assert!(!masks.narrow.hit(uv(2, 10)), "le coin de la case");
        assert!((0.1..0.6).contains(&masks.narrow.coverage()), "{}", masks.narrow.coverage());

        // ses yeux (le lot 15) : le vert autour de son œil, autour de sa tête (le vert de sa tenue, plus
        // bas à gauche, n'en est pas) ; dans sa boucle, son clignement et sa parole, exactement la boîte
        // mesurée ; au-dessus de leur haut, rien de vert : ses cheveux seulement, là où on la caresse
        let cell =
            |strip: Strip, index: u32| sheets::cell_pixels(strip, &sheets.get(strip).rgba, index).unwrap();
        let (mut eyes, mut hair) = (None, None);
        for strip in [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk] {
            for index in 0..strip.count() {
                let pixels = cell(strip, index);
                eyes = eye_box(eyes, &pixels, sheets::NARROW, (115..143, 146..177));
                hair = hair_box(hair, &pixels, sheets::NARROW, sheets::EYES.0.1, sheets::NARROW);
                let above = green_above(&pixels, sheets::NARROW, sheets::EYES.0.1);
                assert_eq!(above, 0, "{strip:?} {index} : du vert au-dessus de ses yeux");
            }
        }
        assert_eq!(eyes, Some(sheets::EYES), "ses yeux");
        assert_eq!(hair, Some(sheets::HAIR), "ses cheveux au-dessus de ses yeux");
        // le plus fermé de son clignement : sa paupière couvre le plus de son œil, et elle est au repos
        let blink: Vec<Vec<u8>> = (0..8).map(|index| cell(Strip::PerchBlink, index)).collect();
        let (covers, still) = closest_of(&blink, sheets::NARROW, sheets::EYES, sheets::CLOSEST)
            .unwrap_or_else(|what| panic!("son clignement assise : {what}"));
        assert_eq!(covers, [17, 121, 121, 120, 121, 121, 119, 22], "mesuré le 1er décembre 2026");
        assert_eq!(&still[1..=6], [271, 140, 149, 70, 73, 304], "mesuré le 1er décembre 2026");
    }

    /// Les cases d'une planche de son côté `aspect` (`sub` : son dossier dans les images ; `file` : le
    /// nom de sa planche ordinaire), comme `on_demand` les lit : de son côté tourné, sa planche
    /// `_flipped`, chaque case retournée. `None` si elle n'est pas là.
    fn sided_cells(
        dir: &Path,
        sub: &str,
        file: &str,
        cell: u32,
        aspect: capri_core::sheets::Aspect,
    ) -> Option<Vec<Vec<u8>>> {
        let path = dir.join(sub).join(aspect.file(file));
        let mut image = image::open(path).ok()?.into_rgba8();
        let (w, h) = image.dimensions();
        if aspect == capri_core::sheets::Aspect::Turned {
            assert!(capri_core::sheets::mirror_cells(&mut image, w, h, cell));
        }
        Some(
            (0..w / cell)
                .map(|i| image::imageops::crop_imm(&image, i * cell, 0, cell, h).to_image().into_raw())
                .collect(),
        )
    }

    /// Le miroir d'une case de `width` pixels de large.
    fn mirrored(cell: &[u8], width: u32) -> Vec<u8> {
        let mut out = cell.to_vec();
        let height = cell.len() as u32 / 4 / width;
        assert!(capri_core::sheets::mirror_cells(&mut out, width, height, width));
        out
    }

    /// Le décalage (au plus 3 pixels de côté, 2 en hauteur) qui rapproche le plus les pixels pleins
    /// (alpha > 96) de `b` de ceux de `a` (`width` pixels de large), et ce qui en diffère encore,
    /// rapporté aux pixels pleins de `a`. Nul : `b` est à la place de `a` (un meilleur ailleurs serait
    /// plus loin que le moindre décalage, ce qui se verrait dans ses voisins immédiats).
    fn closest_shift(a: &[u8], b: &[u8], width: u32) -> ((i32, i32), f64) {
        let (w, h) = (width as i32, (a.len() / 4) as i32 / width as i32);
        let solid = |p: &[u8]| {
            p.as_chunks::<4>().0.iter().map(|q| q[3] > super::ALPHA_THRESHOLD).collect::<Vec<bool>>()
        };
        let (sa, sb) = (solid(a), solid(b));
        let full = sa.iter().filter(|&&on| on).count().max(1);
        let at = |s: &[bool], x: i32, y: i32| {
            (0..w).contains(&x) && (0..h).contains(&y) && s[(y * w + x) as usize]
        };
        let mut best = ((0, 0), usize::MAX);
        for dx in -3..=3 {
            for dy in -2..=2 {
                let mut apart = 0;
                for y in 0..h {
                    for x in 0..w {
                        apart += usize::from(sa[(y * w + x) as usize] != at(&sb, x - dx, y - dy));
                    }
                }
                if apart < best.1 || (apart == best.1 && (dx, dy) == (0, 0)) {
                    best = ((dx, dy), apart);
                }
            }
        }
        (best.0, best.1 as f64 / full as f64)
    }

    /// Le lot 7, sur les vraies planches (si `tools/fetch-assets.sh` a téléchargé ses planches
    /// tournées ; rien n'est téléchargé ici) : ses planches `_flipped`, chaque case retournée, sont son
    /// dessin exactement à la place du miroir de son dessin ordinaire (le meilleur décalage est nul, et
    /// leurs silhouettes ne diffèrent que de `SILHOUETTE_MARGIN` : 1 %, et 10 % allongée et dans ses
    /// dessins glitchés, mesuré au plus 6,5 % pour ses boucles allongées, 9,3 % pour son départ allongée, le 2 décembre 2026) ; ce qui est mesuré sur ses planches
    /// ordinaires vaut, retourné, pour elles, à `TURNED_MARGIN` près (ses yeux, son point posé), et ce
    /// qui ne le vaut pas a sa propre mesure, vérifiée ici (sa largeur assise, sa silhouette debout, le
    /// dessin le plus fermé de son clignement allongée).
    #[test]
    fn the_real_turned_sheets_match_their_description_when_present() {
        use capri_core::sheets::{Aspect, lie, stand};
        /// Ses yeux et son point posé tournés, mesurés, à tant de pixels de planche au plus du miroir
        /// de leur mesure ordinaire.
        const TURNED_MARGIN: u32 = 1;
        /// Ce qui diffère encore de leurs silhouettes (pixels pleins), rapporté à celle de son dessin
        /// ordinaire retourné : debout et assise ; et allongée, où son autre bras pend devant la fenêtre,
        /// et dans ses clignements glitchés, dont les bandes décalées ne sont pas les mêmes.
        const SILHOUETTE_MARGIN: [f64; 2] = [0.01, 0.10];
        let Some(dir) = super::assets_dir() else { return };
        let (o, t) = (Aspect::Ordinary, Aspect::Turned);
        let Some(perch_t) = sided_cells(&dir, sheets::DIR, Strip::Perch.file(), sheets::NARROW, t) else {
            return;
        };
        let cells = |sub: &str, file: &str, width: u32, aspect: Aspect| {
            sided_cells(&dir, sub, file, width, aspect).expect("sa planche")
        };
        // chaque case de ses planches tournées : à la place du miroir de l'ordinaire
        let pairs = [
            (sheets::DIR, Strip::Perch.file(), sheets::NARROW, 0),
            (sheets::DIR, Strip::PerchBlink.file(), sheets::NARROW, 0),
            (sheets::DIR, Strip::PerchTalk.file(), sheets::NARROW, 0),
            (sheets::DIR, Strip::PerchMusic.file(), sheets::NARROW, 0),
            (sheets::DIR, Strip::PerchArrive.file(), sheets::WIDE, 0),
            (sheets::DIR, Strip::PerchLeave.file(), sheets::WIDE, 0),
            (sheets::DIR, Strip::PerchGlitch.file(), sheets::WIDE, 0),
            (sheets::DIR, Strip::PerchBlinkGlitch.file(), sheets::NARROW, 1),
            (stand::DIR, stand::Strip::Stand.file(), stand::CELL_WIDTH, 0),
            (stand::DIR, stand::Strip::StandBlink.file(), stand::CELL_WIDTH, 0),
            (stand::DIR, stand::Strip::StandBlinkGlitch.file(), stand::CELL_WIDTH, 1),
            (lie::DIR, lie::Strip::Lie.file(), lie::NARROW, 1),
            (lie::DIR, lie::Strip::LieBlink.file(), lie::NARROW, 1),
            (lie::DIR, lie::Strip::LieTalk.file(), lie::NARROW, 1),
            (lie::DIR, lie::Strip::LieSleep.file(), lie::NARROW, 1),
            (lie::DIR, lie::Strip::LieGlitch.file(), lie::WIDE, 1),
            (lie::DIR, lie::Strip::LieLeave.file(), lie::WIDE, 1),
        ];
        for (sub, file, width, margin) in pairs {
            let (ordinary, turned) = (cells(sub, file, width, o), cells(sub, file, width, t));
            assert_eq!(ordinary.len(), turned.len(), "{file}");
            let mut worst = 0.0f64;
            for (index, (a, b)) in ordinary.iter().zip(&turned).enumerate() {
                // jamais la planche ordinaire elle-même : un autre dessin, case par case
                assert_ne!(mirrored(a, width), *b, "{file} {index} : le miroir de l'ordinaire");
                // un dessin sur cinq (leurs boucles changent peu d'un dessin au suivant), et pas les
                // cases presque vides de ses départs (la fin d'un trait)
                let full = a.as_chunks::<4>().0.iter().filter(|p| p[3] > super::ALPHA_THRESHOLD).count();
                if index % 5 != 0 || full < 400 {
                    continue;
                }
                let (shift, apart) = closest_shift(&mirrored(a, width), b, width);
                assert_eq!(shift, (0, 0), "{file} {index} : décalé de {shift:?}");
                worst = worst.max(apart);
            }
            println!("{file} : sa silhouette tournée diffère du miroir de {:.1} % au plus", worst * 100.0);
            assert!(worst <= SILHOUETTE_MARGIN[margin], "{file} : {:.1} %", worst * 100.0);
        }

        // assise : ce qui repose sur le bord, exactement le miroir de `REST` ; son point posé
        let (rest, seat) = (Aspect::Turned.columns(sheets::REST, sheets::NARROW), sheets::SEAT_Y);
        let alpha = |cell: &[u8], x: u32, y: u32| cell[((y * sheets::NARROW + x) * 4 + 3) as usize];
        let mut extent = (u32::MAX, 0);
        for cell in &perch_t {
            let solid: Vec<u32> = (0..sheets::NARROW).filter(|&x| alpha(cell, x, seat) > 96).collect();
            extent = (extent.0.min(solid[0]), extent.1.max(*solid.last().unwrap()));
        }
        assert_eq!(extent, rest, "ce qui repose sur le bord");
        let middle = (rest.0 + rest.1) / 2;
        assert!(Strip::Perch.seat_on(t).0.abs_diff(middle) <= TURNED_MARGIN, "son point posé");
        assert!(alpha(&perch_t[0], rest.0 + 3, seat) > 96 && alpha(&perch_t[0], rest.1 - 3, seat) > 96);
        assert!(alpha(&perch_t[0], rest.0 - 6, seat) == 0 && alpha(&perch_t[0], rest.1 + 6, seat) == 0);
        // chaque dessin de sa boucle, de son arrivée et de son départ tournés : ce qui repose sur le bord
        // (sa ligne d'assise) est le miroir de celui du même dessin ordinaire, à `TURNED_MARGIN` près, aux
        // deux bouts : posée de son côté tourné par le miroir de son point posé (`Strip::seat_on`), elle
        // est sur son bord dans chacun de ses dessins
        let mut worst = (0u32, String::new());
        for strip in [
            Strip::Perch,
            Strip::PerchBlink,
            Strip::PerchTalk,
            Strip::PerchMusic,
            Strip::PerchArrive,
            Strip::PerchLeave,
            Strip::PerchGlitch,
            Strip::PerchBlinkGlitch,
        ] {
            let width = strip.cell().0;
            let (ordinary, turned) =
                (cells(sheets::DIR, strip.file(), width, o), cells(sheets::DIR, strip.file(), width, t));
            let on_ledge = |cell: &[u8]| {
                let solid: Vec<u32> =
                    (0..width).filter(|&x| cell[((seat * width + x) * 4 + 3) as usize] > 96).collect();
                solid.first().map(|&first| (first, *solid.last().unwrap()))
            };
            let mut compared = 0;
            for (index, (a, b)) in ordinary.iter().zip(&turned).enumerate() {
                match (on_ledge(a), on_ledge(b)) {
                    (Some(ext), Some((t0, t1))) => {
                        let (m0, m1) = Aspect::Turned.columns(ext, width);
                        let off = m0.abs_diff(t0).max(m1.abs_diff(t1));
                        // le trait d'où elle naît et où elle s'efface (son arrivée 0 et 2, son départ 7
                        // et 8, mesuré) : un effet, d'une autre longueur de son côté tourné ; il passe
                        // par son point posé
                        let trait_line = matches!(
                            (strip, index),
                            (Strip::PerchArrive, 0 | 2) | (Strip::PerchLeave, 7 | 8)
                        );
                        if trait_line {
                            let at = strip.seat_on(t).0;
                            assert!(
                                t0 <= at && at <= t1,
                                "{strip:?} {index} : son trait loin de son point posé"
                            );
                            continue;
                        }
                        if off > worst.0 {
                            worst = (off, format!("{strip:?} {index}"));
                        }
                        compared += 1;
                    }
                    // rien sur sa ligne (la fin de son départ) : rien de part ni d'autre
                    (None, None) => {}
                    other => panic!("{strip:?} {index} : sur le bord d'un côté seulement : {other:?}"),
                }
            }
            assert!(compared > 0, "{strip:?}");
        }
        println!("sur sa ligne d'assise, au plus {} px du miroir ({})", worst.0, worst.1);
        assert!(worst.0 <= TURNED_MARGIN, "{} px : {}", worst.0, worst.1);
        // sa largeur tournée, mesurée ; et sa hauteur, du haut de ses cheveux au bas de ce qui pend,
        // exactement celle de ses quatre boucles ordinaires
        let extent = |aspect: Aspect| {
            let (mut span, mut rows) = ((u32::MAX, 0), (u32::MAX, 0));
            for strip in [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk, Strip::PerchMusic] {
                for cell in cells(sheets::DIR, strip.file(), sheets::NARROW, aspect) {
                    for y in 0..sheets::CELL_HEIGHT {
                        for x in 0..sheets::NARROW {
                            if alpha(&cell, x, y) != 0 {
                                span = (span.0.min(x), span.1.max(x + 1));
                                rows = (rows.0.min(y), rows.1.max(y + 1));
                            }
                        }
                    }
                }
            }
            (span, rows)
        };
        let ((span, rows), (span_o, rows_o)) = (extent(t), extent(o));
        assert_eq!((span, span_o), (sheets::TURNED_SPAN, sheets::SPAN));
        assert_eq!(rows, rows_o, "sa hauteur assise");
        // ses yeux, dans la boîte du miroir de `EYES` (à un pixel près) ; ses cheveux, le miroir exact ;
        // rien de vert au-dessus de ses yeux
        let eyes_o = sheets::EYES;
        let (ex0, ex1) = Aspect::Turned.columns((eyes_o.0.0, eyes_o.1.0), sheets::NARROW);
        let (mut eyes, mut hair) = (None, None);
        for strip in [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk] {
            for pixels in cells(sheets::DIR, strip.file(), sheets::NARROW, t) {
                eyes = eye_box(eyes, &pixels, sheets::NARROW, (ex0 - 9..ex1 + 10, 146..177));
                hair = hair_box(hair, &pixels, sheets::NARROW, eyes_o.0.1, sheets::NARROW);
                assert_eq!(green_above(&pixels, sheets::NARROW, eyes_o.0.1), 0, "{strip:?}");
            }
        }
        let ((x0, y0), (x1, y1)) = eyes.expect("ses yeux");
        assert_eq!((y0, y1), (eyes_o.0.1, eyes_o.1.1), "ses yeux à la même hauteur");
        assert!(x0.abs_diff(ex0) <= TURNED_MARGIN && x1.abs_diff(ex1) <= TURNED_MARGIN, "{eyes:?}");
        let ((h0, hy0), (h1, hy1)) = sheets::HAIR;
        let (hx0, hx1) = Aspect::Turned.columns((h0, h1), sheets::NARROW);
        assert_eq!(hair, Some(((hx0, hy0), (hx1, hy1))), "ses cheveux");
        // le plus fermé de son clignement tourné : le même que l'ordinaire
        let blink = cells(sheets::DIR, Strip::PerchBlink.file(), sheets::NARROW, t);
        closest_of(&blink, sheets::NARROW, ((x0, y0), (x1, y1)), sheets::CLOSEST)
            .unwrap_or_else(|what| panic!("son clignement assise tourné : {what}"));
        // ses cases larges : la même place, décalées de `WIDE_SHIFT` (le miroir de l'ordinaire)
        let arrive = cells(sheets::DIR, Strip::PerchArrive.file(), sheets::WIDE, t);
        let leave = cells(sheets::DIR, Strip::PerchLeave.file(), sheets::WIDE, t);
        for wide in [arrive.last().expect("son arrivée"), &leave[0]] {
            let best = (30..=60u32)
                .min_by_key(|&shift| {
                    let mut placed = vec![0u8; (sheets::WIDE * sheets::CELL_HEIGHT * 4) as usize];
                    for y in 0..sheets::CELL_HEIGHT {
                        let from = ((y * sheets::NARROW) * 4) as usize;
                        let to = ((y * sheets::WIDE + shift) * 4) as usize;
                        let row = (sheets::NARROW * 4) as usize;
                        placed[to..to + row].copy_from_slice(&perch_t[0][from..from + row]);
                    }
                    placed
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(wide.as_chunks::<4>().0)
                        .filter(|(p, q)| (p[3] > 96) != (q[3] > 96))
                        .count()
                })
                .expect("un décalage");
            assert_eq!(sheets::WIDE - sheets::NARROW - best, sheets::WIDE_SHIFT, "ses cases larges");
        }

        // debout : sa silhouette tournée, mesurée, bande par bande ; sa hanche et ses pieds, le miroir
        let mut stand_t = cells(stand::DIR, stand::Strip::Stand.file(), stand::CELL_WIDTH, t);
        let blink_t = cells(stand::DIR, stand::Strip::StandBlink.file(), stand::CELL_WIDTH, t);
        let glitchy_t = cells(stand::DIR, stand::Strip::StandBlinkGlitch.file(), stand::CELL_WIDTH, t);
        let w = stand::CELL_WIDTH;
        let alpha = |cell: &[u8], x: u32, y: u32| cell[((y * w + x) * 4 + 3) as usize];
        let mut outline = [None::<(u32, u32)>; 15];
        for cell in stand_t.iter().chain(&blink_t).chain(&glitchy_t) {
            for y in 0..sheets::CELL_HEIGHT {
                for x in 0..w {
                    if alpha(cell, x, y) == 0 {
                        continue;
                    }
                    assert!((stand::TOP..stand::BOTTOM).contains(&y), "hors de sa hauteur : ligne {y}");
                    let band = ((y - stand::TOP) / stand::BAND) as usize;
                    outline[band] = Some(outline[band].map_or((x, x), |(a, b)| (a.min(x), b.max(x))));
                }
            }
        }
        assert_eq!(outline.map(|band| band.expect("une bande")), stand::TURNED_OUTLINE);
        let hip = stand::hip(t).0;
        for cell in &stand_t {
            let solid: Vec<u32> = (0..w).filter(|&x| alpha(cell, x, stand::HIP.1 as u32) > 96).collect();
            let middle = (solid[0] + solid.last().unwrap()) as f32 / 2.0;
            assert!((middle - hip).abs() <= 0.5, "sa hanche : {middle} contre {hip}");
        }
        let feet = capri_core::AlphaMask::from_rgba(w, sheets::CELL_HEIGHT, &stand_t[0], 96, 0).feet();
        assert!((feet.x * w as f32 - Aspect::Turned.x(stand::FEET.0, w)).abs() <= 0.5, "ses pieds");
        // ses yeux et ses cheveux debout : le miroir exact
        let stand_green = |p: &[u8]| p[3] > 200 && p[1] > 150 && p[0] < 110 && p[2] < 160;
        let mut eyes: Option<((u32, u32), (u32, u32))> = None;
        let mut hair = None;
        stand_t.extend(blink_t.iter().cloned());
        for cell in &stand_t {
            for y in 95..130 {
                for x in 20..100 {
                    let at = ((y * w + x) * 4) as usize;
                    if stand_green(&cell[at..at + 4]) {
                        eyes = Some(eyes.map_or(((x, y), (x, y)), |((a, b), (c, d))| {
                            ((a.min(x), b.min(y)), (c.max(x), d.max(y)))
                        }));
                    }
                }
            }
            hair = hair_box(hair, cell, w, stand::EYES.0.1, w);
        }
        let ((s0, sy0), (s1, sy1)) = stand::EYES;
        let (m0, m1) = Aspect::Turned.columns((s0, s1), w);
        assert_eq!(eyes, Some(((m0, sy0), (m1, sy1))), "ses yeux debout");
        let ((h0, hy0), (h1, hy1)) = stand::HAIR;
        let (m0, m1) = Aspect::Turned.columns((h0, h1), w);
        assert_eq!(hair, Some(((m0, hy0), (m1, hy1))), "ses cheveux debout");

        // allongée : ses yeux et ses cheveux, le miroir exact ; le plus fermé de son clignement tourné
        let w = lie::NARROW;
        let mut loops = Vec::new();
        for strip in [lie::Strip::Lie, lie::Strip::LieBlink, lie::Strip::LieTalk] {
            loops.extend(cells(lie::DIR, strip.file(), w, t));
        }
        let ((l0, ly0), (l1, ly1)) = lie::EYES;
        let (m0, m1) = Aspect::Turned.columns((l0, l1), w);
        let (mut eyes, mut hair) = (None, None);
        let hip = Aspect::Turned.x(lie::HIP, w) as u32;
        for pixels in &loops {
            eyes = eye_box(eyes, pixels, w, (m0 - 10..m1 + 10, 70..110));
            // ses cheveux : au-dessus de ses yeux, à droite de sa hanche tournée
            let mut flipped = mirrored(pixels, w);
            hair = hair_box(hair, &flipped, w, ly0, w - hip);
            flipped.clear();
        }
        assert_eq!(eyes, Some(((m0, ly0), (m1, ly1))), "ses yeux allongée");
        assert_eq!(hair, Some(lie::HAIR), "ses cheveux allongée, retournés");
        let blink = cells(lie::DIR, lie::Strip::LieBlink.file(), w, t);
        closest_of(&blink, w, ((m0, ly0), (m1, ly1)), lie::TURNED_CLOSEST)
            .unwrap_or_else(|what| panic!("son clignement allongée tourné : {what}"));
        let _ = TURNED_MARGIN;
    }

    /// Combien de pixels changent d'un dessin à l'autre (une composante RGBA qui diffère).
    fn changed(a: &[u8], b: &[u8]) -> usize {
        a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0).filter(|(p, q)| p != q).count()
    }

    /// Ses dessins assis ou allongés, image par image, de l'image `from` à `to` : posée sur un bord,
    /// avec ses planches allongées (`lying` : elle s'y allonge d'abord), caressée à l'image `caress`
    /// (s'il y en a une). Le vrai code de son dessin (`Look`), des masques d'essai.
    fn seated_drawings(
        lying: bool,
        caress: Option<u64>,
        from: u64,
        to: u64,
        aspect: capri_core::sheets::Aspect,
    ) -> Vec<capri_core::look::Drawing> {
        use capri_core::look::{LieMasks, Look, Moves, PerchMasks, Wants, Wardrobe};
        use capri_core::perch::{Perch, Spot};
        use capri_core::sheets::{lie, stand};
        use capri_core::{AlphaMask, Capri, Rect, Vec2};
        let full = |w: u32, h: u32| AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: Some(PerchMasks {
                narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
            }),
            life: None,
            moves: Moves { perch_glitch: true, ..Moves::default() },
        };
        let mut look = Look::new(wardrobe, 600.0);
        look.offer(Wants { lying: true, sleeping: false });
        look.set_room_to_lie(true);
        look.dress_lying(Some(LieMasks {
            narrow: full(lie::NARROW, lie::CELL_HEIGHT),
            wide: full(lie::WIDE, lie::CELL_HEIGHT),
        }));
        // son côté tourné (le lot 7) : ses planches tournées là, et posée à droite de l'écran
        let turned = aspect == capri_core::sheets::Aspect::Turned;
        if turned {
            look.offer_turned(capri_core::look::Turns { stand: false, perch: true, lie: true });
            look.dress_perch(
                aspect,
                Some(PerchMasks {
                    narrow: full(sheets::NARROW, sheets::CELL_HEIGHT),
                    wide: full(sheets::WIDE, sheets::CELL_HEIGHT),
                }),
            );
            look.dress_lying_on(
                aspect,
                Some(LieMasks {
                    narrow: full(lie::NARROW, lie::CELL_HEIGHT),
                    wide: full(lie::WIDE, lie::CELL_HEIGHT),
                }),
            );
        }
        let x = if turned { 2000.0 } else { 1000.0 };
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut c = Capri::new(look.standing_size(), screen, Vec2::new(1000.0, 800.0));
        c.set_feet(look.standing_feet());
        c.step(0.0, 0);
        c.land(Perch {
            spot: Spot { window: 7, along: x - 600.0, left: 600.0, width: 1600.0 },
            feet: Vec2::new(x, 1200.0),
        });
        let at = |look: &mut Look, c: &mut Capri, frame: u64| {
            c.step(0.0, frame);
            look.update(c, frame, false, false);
            look.picture(c).drawing
        };
        at(&mut look, &mut c, 0);
        if lying {
            at(&mut look, &mut c, 40);
            assert!(look.lie_down(&mut c, 40));
            at(&mut look, &mut c, 70);
        }
        let mut drawings = Vec::new();
        for frame in from..to {
            if Some(frame) == caress {
                look.caress(&mut c, frame);
            }
            drawings.push(at(&mut look, &mut c, frame));
        }
        drawings
    }

    /// Le lot 15, sur les vraies planches : caressée assise ou allongée à n'importe quelle image de sa
    /// boucle, ses yeux se ferment sans saut de dessin. D'une image à la suivante, son dessin ne change
    /// jamais plus de pixels que le plus grand écart de deux dessins voisins de sa boucle telle qu'elle
    /// se montre sans caresse (huit tours, ses clignements ordinaires compris), à `JUMP_MARGIN` près.
    /// Et jamais ses yeux ne se rouvrent une image au milieu d'un clignement : fermés, ouverts, fermés.
    #[test]
    fn caressed_her_eyes_close_without_a_jump_on_the_real_sheets() {
        use capri_core::look::Drawing;
        use capri_core::sheets::lie;
        /// Combien de fois le plus grand écart ordinaire un pas de ses yeux fermés peut changer : aucune
        /// marge, ce sont les mêmes passages d'un dessin à l'autre que son clignement ordinaire.
        const JUMP_MARGIN: f64 = 1.0;
        let Some(dir) = super::assets_dir() else { return };
        if !Strip::SET.iter().all(|strip| dir.join(sheets::DIR).join(strip.file()).is_file())
            || !lie::Strip::ALL.iter().all(|strip| dir.join(lie::DIR).join(strip.file()).is_file())
        {
            return;
        }
        use capri_core::sheets::Aspect;
        for aspect in Aspect::ALL {
            // les cases de ses planches de ce côté, comme `on_demand` (ou le lancement) les lit
            let strips = [Strip::Perch, Strip::PerchBlink, Strip::PerchTalk, Strip::PerchGlitch];
            let Some(perches) = strips
                .iter()
                .map(|&strip| {
                    sided_cells(&dir, sheets::DIR, strip.file(), strip.cell().0, aspect).map(|c| (strip, c))
                })
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            let lie_strips =
                [lie::Strip::Lie, lie::Strip::LieBlink, lie::Strip::LieTalk, lie::Strip::LieGlitch];
            let Some(lies) = lie_strips
                .iter()
                .map(|&strip| {
                    sided_cells(&dir, lie::DIR, strip.file(), strip.cell().0, aspect).map(|c| (strip, c))
                })
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            let pixels = |drawing: Drawing| -> Vec<u8> {
                match drawing {
                    Drawing::Perch(cell) => {
                        let (_, cells) =
                            perches.iter().find(|(strip, _)| *strip == cell.strip).expect("sa planche");
                        cells[cell.index as usize].clone()
                    }
                    Drawing::Lie(cell) => {
                        let (_, cells) =
                            lies.iter().find(|(strip, _)| *strip == cell.strip).expect("sa planche");
                        cells[cell.index as usize].clone()
                    }
                    other => panic!("{other:?}"),
                }
            };
            let open = |drawing: Drawing| match drawing {
                Drawing::Perch(cell) if cell.strip == Strip::PerchBlink => cell.index == 0 || cell.index == 7,
                Drawing::Lie(cell) if cell.strip == lie::Strip::LieBlink => {
                    cell.index == 0 || cell.index == 7
                }
                _ => true,
            };
            let biggest = |drawings: &[Drawing]| {
                drawings
                    .windows(2)
                    .filter(|pair| pair[0] != pair[1])
                    .map(|pair| changed(&pixels(pair[0]), &pixels(pair[1])))
                    .max()
                    .unwrap_or(0)
            };
            for (lying, name) in [(false, "assise"), (true, "allongée")] {
                // (à partir d'une image qui suit déjà sa boucle, la caresse à l'image 0 comprise)
                let start = 200;
                let ordinary = biggest(&seated_drawings(lying, None, start, start + 8 * 60, aspect));
                let mut worst = (0, 0);
                for offset in 0..60 {
                    let drawings = seated_drawings(
                        lying,
                        Some(start + offset),
                        start - 1,
                        start + offset + 3 * 60,
                        aspect,
                    );
                    // de l'image d'avant la caresse : le passage de sa boucle à ses yeux fermés compris
                    let most = biggest(&drawings[offset as usize..]);
                    if most > worst.0 {
                        worst = (most, offset);
                    }
                    // jamais fermés, ouverts une ou deux images, puis fermés de nouveau
                    let shut = |d: Drawing| !open(d);
                    for (i, w) in drawings.windows(3).enumerate() {
                        let reopened = shut(w[0]) && !shut(w[1]) && shut(w[2]);
                        assert!(
                            !reopened,
                            "{name} ({aspect:?}), caressée à {offset} : ses yeux rouverts une image à {}",
                            i + 1
                        );
                    }
                }
                println!(
                    "{name} ({aspect:?}) : écart ordinaire le plus grand {ordinary} pixels, caressée {} (à l'image {} de sa boucle)",
                    worst.0, worst.1
                );
                assert!(
                    worst.0 as f64 <= ordinary as f64 * JUMP_MARGIN,
                    "{name} ({aspect:?}) : {} contre {ordinary}",
                    worst.0
                );
            }
        }
    }

    /// Les images de la liste `IMAGES` de `tools/bundle-macos.sh` (relatives à `assets/`), triées.
    fn bundle_script_images() -> Vec<String> {
        images_of_the_bundle_script(include_str!("../../../tools/bundle-macos.sh"))
    }

    /// Celles du texte `script` (tel qu'il est extrait : `\n` ou `\r\n`, `trim` retire le `\r`).
    fn images_of_the_bundle_script(script: &str) -> Vec<String> {
        let mut listed: Vec<String> = script
            .lines()
            .map(str::trim)
            .skip_while(|line| *line != "IMAGES=(")
            .skip(1)
            .take_while(|line| *line != ")")
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect();
        listed.sort_unstable();
        listed
    }

    /// Les images que lit le code (relatives à `assets/`), triées, sans doublon : son dessin
    /// d'avant, et les planches et le film que décrivent `capri_core` et les chargeurs d'ici.
    fn images_the_code_reads() -> Vec<String> {
        use capri_core::intro;
        use capri_core::sheets::{self, Aspect, lie, life, stand};

        let mut read = vec![super::SPRITE.to_owned()];
        read.extend(sheets::Strip::ALL.iter().map(|strip| format!("{}/{}", sheets::DIR, strip.file())));
        read.extend(stand::Strip::ALL.iter().map(|strip| format!("{}/{}", stand::DIR, strip.file())));
        read.extend(life::Strip::ALL.iter().map(|strip| format!("{}/{}", life::DIR, strip.file())));
        read.extend(lie::Strip::ALL.iter().map(|strip| format!("{}/{}", lie::DIR, strip.file())));
        read.extend(intro::FILM.files.iter().map(|file| format!("{}/{}", intro::FILM.dir, file)));
        // son côté tourné (le lot 7) : les planches `_flipped` de ses poses, chacune lue par
        // `on_demand` (debout, sans bouche : il n'y en a pas de tournée)
        use crate::on_demand::Kind;
        let turned = Aspect::Turned;
        for &strip in super::sides::Standing::strips() {
            read.push(turned.file(&super::sides::Standing::file(strip)));
        }
        for &strip in super::sides::Perching::strips() {
            read.push(turned.file(&super::sides::Perching::file(strip)));
        }
        for &strip in super::rest::Lying::strips() {
            read.push(turned.file(&super::rest::Lying::file(strip)));
        }
        read.sort_unstable();
        read.dedup();
        read
    }

    /// Où elle cherche ses images : l'ordre, puis de vrais dossiers.
    mod search {
        use std::ffi::OsString;
        use std::path::{Path, PathBuf};

        use super::super::{SPRITE, candidates, first_with_sprite};

        #[test]
        fn the_variable_then_beside_the_program_then_its_app_then_the_repository() {
            let program = Path::new("/Applications/Capri.app/Contents/MacOS/capri");
            let beside = Path::new("/Applications/Capri.app/Contents/MacOS");
            let repository = Path::new("/depot/capri-daemon/assets");
            assert_eq!(
                candidates(Some(OsString::from("/mes/images")), Some(program), repository),
                [
                    PathBuf::from("/mes/images"),
                    beside.join("assets"),
                    beside.join("..").join("Resources").join("assets"),
                    repository.to_owned()
                ]
            );
            // une variable vide ne compte pas : elle désignerait le dossier courant
            for variable in [None, Some(OsString::new())] {
                let found = candidates(variable, Some(program), repository);
                assert_eq!(found.len(), 3);
                assert_eq!(found[0], beside.join("assets"));
            }
            // sans exécutable connu, le dépôt seul
            assert_eq!(candidates(None, None, repository), [repository.to_owned()]);
        }

        /// Son dessin indispensable, dans le dossier d'images `dir`.
        fn sprite_in(dir: &Path) {
            let file = dir.join(SPRITE);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"une image").unwrap();
        }

        /// Le même fichier, quel que soit le chemin qui y mène (`MacOS/../Resources`).
        fn same_sprite(found: Option<PathBuf>, expected: &Path) -> bool {
            found.is_some_and(|dir| {
                dir.join(SPRITE).canonicalize().unwrap() == expected.join(SPRITE).canonicalize().unwrap()
            })
        }

        #[test]
        fn an_installed_app_reads_its_own_images_before_those_of_the_repository() {
            let base = std::env::temp_dir().join(format!("capri-test-recherche-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            let app = base.join("Applications").join("Capri.app");
            let macos = app.join("Contents").join("MacOS");
            // `MacOS/..` ne se suit que si `MacOS` existe
            std::fs::create_dir_all(&macos).unwrap();
            let program = macos.join("capri");
            let bundled = app.join("Contents").join("Resources").join("assets");
            let repository = base.join("capri-daemon").join("assets");
            sprite_in(&bundled);
            sprite_in(&repository);

            let search = |variable: Option<&Path>| {
                first_with_sprite(candidates(variable.map(Into::into), Some(&program), &repository))
            };
            assert!(same_sprite(search(None), &bundled), "les siennes d'abord");
            // la variable l'emporte toujours, si son dossier a le dessin
            let mine = base.join("mes-images");
            sprite_in(&mine);
            assert_eq!(search(Some(&mine)), Some(mine));
            let empty = base.join("vide");
            std::fs::create_dir_all(&empty).unwrap();
            assert!(same_sprite(search(Some(&empty)), &bundled), "un dossier sans le dessin ne compte pas");
            // une app sans images : celles du dépôt
            std::fs::remove_dir_all(&bundled).unwrap();
            assert_eq!(search(None), Some(repository.clone()));
            // nulle part
            std::fs::remove_dir_all(&repository).unwrap();
            assert_eq!(search(None), None);
            let _ = std::fs::remove_dir_all(&base);
        }

        /// `tools/bundle-macos.sh` copie dans `Capri.app` les images que lit le code, et
        /// seulement elles : sa liste `IMAGES` suit le code.
        #[test]
        fn the_app_bundle_carries_exactly_the_images_the_code_reads() {
            let listed = super::bundle_script_images();
            let read = super::images_the_code_reads();
            assert_eq!(listed, read);
        }

        #[test]
        fn the_app_icon_is_named_alike_by_the_plist_and_the_script_and_is_no_image_the_code_reads() {
            let plist = include_str!("../../../tools/macos/Info.plist");
            let script = include_str!("../../../tools/bundle-macos.sh");
            let after_key =
                plist.split("<key>CFBundleIconFile</key>").nth(1).expect("la clé CFBundleIconFile");
            let declared = after_key
                .split("<string>")
                .nth(1)
                .and_then(|rest| rest.split("</string>").next())
                .expect("son nom");
            assert!(declared.ends_with(".icns"), "{declared}");
            assert!(
                script.contains(&format!("\"$APP/Contents/Resources/{declared}\"")),
                "le script ne fabrique pas {declared} dans Contents/Resources"
            );
            // elle est tirée de capri-face.png, que le code ne lit pas : jamais dans IMAGES
            assert!(script.contains("FACE=\"$ASSETS/capri/capri-face.png\""));
            let images: Vec<&str> = script
                .lines()
                .map(str::trim)
                .skip_while(|line| *line != "IMAGES=(")
                .skip(1)
                .take_while(|line| *line != ")")
                .collect();
            assert!(images.iter().all(|line| !line.contains("capri-face")), "{images:?}");
        }

        /// Signer `Capri.app` ne sort jamais de la machine, avec ou sans identité de signature :
        /// chaque signature du script refuse l'horodatage par un serveur, et aucun des deux
        /// scripts ne connaît un outil qui téléverserait l'app chez Apple (la notariser serait la
        /// distribuer, avec ses images).
        #[test]
        fn signing_the_app_bundle_never_leaves_the_machine() {
            let bundle = include_str!("../../../tools/bundle-macos.sh");
            let install = include_str!("../../../tools/install-macos.sh");
            let code = |script: &'static str| {
                script.lines().map(str::trim).filter(|line| !line.starts_with('#')).collect::<Vec<_>>()
            };
            let signings: Vec<&str> =
                code(bundle).into_iter().filter(|line| line.contains("--sign ")).collect();
            assert!(!signings.is_empty(), "le script ne signe plus l'app ?");
            for line in signings {
                assert!(line.contains("--timestamp=none"), "une signature horodatée par un serveur : {line}");
            }
            assert!(
                code(install).iter().all(|line| !line.contains("--sign ")),
                "l'installation ne signe pas"
            );
            for line in code(bundle).into_iter().chain(code(install)) {
                for tool in ["notarytool", "altool", "stapler"] {
                    assert!(!line.contains(tool), "{tool} téléverserait l'app : {line}");
                }
            }
        }
    }

    /// Le défaut à chercher depuis que ses boucles montrent chacun de leurs dessins
    /// (`sheets::LOOP_HOLD`) : un dessin décalé de ses voisins, qui la ferait sauter d'un pixel une
    /// image sur deux. Pour chaque dessin d'une boucle (des cases RGBA de `cell` pixels), le
    /// décalage d'au plus deux pixels de côté et en hauteur qui rapproche le plus le dessin suivant
    /// (le premier, pour le dernier) de ses pixels pleins (alpha > 96) des lignes `rows` : rend les
    /// dessins pour lesquels il n'est pas nul, et ce décalage.
    fn shifted_neighbours(
        cells: &[Vec<u8>],
        (width, height): (u32, u32),
        rows: std::ops::Range<u32>,
    ) -> Vec<(usize, (i32, i32))> {
        let solid = |pixels: &[u8], x: i32, y: i32| {
            (0..width as i32).contains(&x)
                && (0..height as i32).contains(&y)
                && pixels[((y as u32 * width + x as u32) * 4 + 3) as usize] > super::ALPHA_THRESHOLD
        };
        let apart = |a: &[u8], b: &[u8], (dx, dy): (i32, i32)| {
            rows.clone()
                .flat_map(|y| (0..width).map(move |x| (x as i32, y as i32)))
                .filter(|&(x, y)| solid(a, x, y) != solid(b, x + dx, y + dy))
                .count()
        };
        let mut shifted = Vec::new();
        for (index, a) in cells.iter().enumerate() {
            let b = &cells[(index + 1) % cells.len()];
            let shifts = (-2..=2).flat_map(|dx| (-2..=2).map(move |dy| (dx, dy)));
            let best = shifts.min_by_key(|&shift| (apart(a, b, shift), shift != (0, 0))).unwrap_or((0, 0));
            if best != (0, 0) {
                shifted.push((index, best));
            }
        }
        shifted
    }

    /// `shifted_neighbours` voit un dessin décalé d'un pixel de ses voisins, et rien quand aucun ne
    /// l'est, même si son dessin change d'un dessin à l'autre.
    #[test]
    fn a_drawing_shifted_from_its_neighbours_is_seen() {
        // quatre cases de 12 × 10 : un carré plein, sa main qui monte et descend à côté
        let drawing = |dx: u32, hand: u32| {
            let mut rgba = vec![0u8; 12 * 10 * 4];
            for (x, y) in (3..7).flat_map(|x| (3..7).map(move |y| (x + dx, y))).chain([(9 + dx, hand)]) {
                rgba[((y * 12 + x) * 4 + 3) as usize] = 255;
            }
            rgba
        };
        let still = [drawing(0, 2), drawing(0, 3), drawing(0, 4), drawing(0, 3)];
        assert_eq!(shifted_neighbours(&still, (12, 10), 0..10), []);
        // le deuxième décalé d'un pixel vers la droite : vu de son voisin d'avant et de lui-même
        let jumpy = [drawing(0, 2), drawing(1, 3), drawing(0, 4), drawing(0, 3)];
        assert_eq!(shifted_neighbours(&jumpy, (12, 10), 0..10), [(0, (1, 0)), (1, (-1, 0))]);
    }

    /// Les lignes d'un script ou d'un workflow, sans les commentaires ni les blancs.
    fn code_lines(text: &str) -> Vec<&str> {
        text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).collect()
    }

    /// La CI et la publication ne fabriquent, ne signent ni ne joignent jamais `Capri.app`, ses
    /// images ou son icône : aucun de leurs gestes ne nomme ce qui les porterait.
    #[test]
    fn the_workflows_never_touch_the_app_its_images_or_a_signature() {
        let ci = include_str!("../../../.github/workflows/ci.yml");
        let release = include_str!("../../../.github/workflows/release.yml");
        for (name, text) in [("ci.yml", ci), ("release.yml", release)] {
            for line in code_lines(text) {
                for banned in [
                    "fetch-assets",
                    "bundle-macos",
                    "install-macos",
                    "codesign",
                    "assets/",
                    "Capri.app",
                    ".icns",
                    "secrets.",
                ] {
                    assert!(!line.contains(banned), "{name} nomme {banned} : {line}");
                }
            }
        }
        // seul le job de publication peut écrire dans le dépôt
        let writes: Vec<&str> =
            code_lines(release).into_iter().filter(|line| line.contains("contents: write")).collect();
        assert_eq!(writes.len(), 1, "{writes:?}");
        assert!(code_lines(ci).iter().all(|line| !line.contains("write")), "ci.yml n'écrit nulle part");
    }

    /// Le fichier de l'installeur de Windows dans la version : joint à elle, **hors de
    /// `latest.json`** (décidé le 9 décembre 2026), pour qu'aucune app installée n'en soit gênée.
    const SETUP_ASSET: &str = "capri-setup-windows-x86_64.exe";

    /// Le contrat de la publication : la version reçoit les six fichiers d'avant (cinq décrits par
    /// le manifeste, plus `latest.json`) et l'installeur de Windows, que le manifeste ne nomme pas.
    /// Les noms de fichiers sont ceux du workflow et ceux du script du manifeste, qui écrit aussi
    /// les champs que l'app lira.
    #[test]
    fn the_release_files_are_named_alike_by_the_workflow_and_the_manifest_script() {
        let release = include_str!("../../../.github/workflows/release.yml");
        let script = include_str!("../../../tools/release-manifest.sh");
        let workflow = code_lines(release).join("\n");
        let manifest = code_lines(script).join("\n");
        let assets = [
            "capri-macos-arm64",
            "capri-hook-macos-arm64",
            "capri-windows-x86_64.exe",
            "capri-hook-windows-x86_64.exe",
            "Info.plist",
            "latest.json",
        ];
        for asset in assets.into_iter().chain([SETUP_ASSET]) {
            assert!(workflow.contains(asset), "release.yml ne nomme pas {asset}");
        }
        // la version est créée avec exactement ces sept fichiers : le nom de l'installeur se
        // retrouve aussi à d'autres endroits du workflow (sa construction), donc c'est la
        // commande qui crée la version qui est lue, et elle seule
        let create = workflow
            .split("gh release create")
            .nth(1)
            .and_then(|rest| rest.split("gh release edit").next())
            .expect("le workflow crée la version avant de la publier");
        for asset in assets.into_iter().chain([SETUP_ASSET]) {
            assert!(create.contains(&format!("release/{asset}")), "la version ne reçoit pas {asset}");
        }
        assert_eq!(create.matches("release/").count(), 7, "{create}");
        // la répétition dépose tout le dossier, installeur compris
        assert!(workflow.contains("path: release/"));
        // l'installeur est construit avec le reste, et vérifié comme les deux autres programmes
        assert!(
            workflow.contains("cargo build --release --locked -p capri-app -p capri-hook -p capri-setup")
        );
        assert!(
            workflow.contains("no-vcruntime.ps1 target/release 'capri.exe,capri-hook.exe,capri-setup.exe'")
        );
        assert!(workflow.contains("requestedExecutionLevel") && workflow.contains("asInvoker"));
        assert!(workflow.contains("cp target/release/capri-setup.exe dist/capri-setup-windows-x86_64.exe"));
        // le manifeste ne le nomme pas : ni le script, ni ce qu'il imprime (le workflow le refuse)
        assert!(!manifest.contains("capri-setup"), "le script du manifeste nomme l'installeur");
        assert!(workflow.contains("if grep -q 'capri-setup' latest.json"));
        // le manifeste décrit les cinq fichiers, sous leur nom installé, et pas un de plus
        assert_eq!(manifest.matches("file_entry ").count(), 5, "le manifeste décrit cinq fichiers");
        for (name, asset) in [
            ("capri", "capri-macos-arm64"),
            ("capri-hook", "capri-hook-macos-arm64"),
            ("Info.plist", "Info.plist"),
            ("capri.exe", "capri-windows-x86_64.exe"),
            ("capri-hook.exe", "capri-hook-windows-x86_64.exe"),
        ] {
            assert!(manifest.contains(&format!("file_entry {name} {asset}\n")), "{name} {asset}");
        }
        for field in [
            "\"format\"",
            "\"version\"",
            "\"bundle\"",
            "\"targets\"",
            "\"macos-arm64\"",
            "\"windows-x86_64\"",
            "\"files\"",
            "\"name\"",
            "\"asset\"",
            "\"size\"",
            "\"sha256\"",
        ] {
            assert!(manifest.contains(field), "le script n'écrit pas {field}");
        }
        // le manifeste est fabriqué par le script, avec le numéro de bundle du dépôt
        assert!(workflow.contains("tools/release-manifest.sh release"));
        assert!(workflow.contains("tools/macos/bundle-format"));
        // une version se publie en brouillon complet, jamais comme préversion
        assert!(workflow.contains("--draft"));
        assert!(workflow.contains("--prerelease=false"));
        assert!(!workflow.contains("--prerelease\n") && !workflow.contains("--prerelease "));
    }

    /// Le manifeste que fabrique le vrai script est **le même** avec ou sans l'installeur dans le
    /// dossier de la version : il ne lit que les cinq fichiers qu'il décrit, jamais le dossier
    /// entier. Essayé avec de faux fichiers, jamais de vrais programmes ni de réseau.
    #[cfg(unix)]
    #[test]
    fn the_manifest_is_the_same_with_or_without_the_installer_in_the_release_folder() {
        use std::process::Command;
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/release-manifest.sh");
        let base = std::env::temp_dir().join(format!("capri-test-manifeste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (without, with) = (base.join("sans"), base.join("avec"));
        for dir in [&without, &with] {
            std::fs::create_dir_all(dir).unwrap();
            for name in [
                "capri-macos-arm64",
                "capri-hook-macos-arm64",
                "capri-windows-x86_64.exe",
                "capri-hook-windows-x86_64.exe",
                "Info.plist",
            ] {
                std::fs::write(dir.join(name), format!("faux {name}")).unwrap();
            }
        }
        std::fs::write(with.join(SETUP_ASSET), "faux installeur").unwrap();
        let manifest = |dir: &Path| {
            let output = Command::new("bash")
                .arg(&script)
                .args([dir.to_str().unwrap(), "9.8.7", "1", "3"])
                .output()
                .expect("bash");
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stdout).unwrap()
        };
        let (plain, joined) = (manifest(&without), manifest(&with));
        assert_eq!(plain, joined, "l'installeur change le manifeste");
        assert!(!joined.contains("setup") && joined.contains("\"version\": \"9.8.7\""), "{joined}");
        // sans l'un des cinq, le script refuse toujours : l'installeur ne le remplace pas
        std::fs::remove_file(with.join("Info.plist")).unwrap();
        let refused = Command::new("bash")
            .arg(&script)
            .args([with.to_str().unwrap(), "9.8.7", "1", "3"])
            .output()
            .expect("bash");
        assert!(!refused.status.success() && refused.stdout.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Les essais de la liste des images (`tools/images.list`, lue par `capri_core::images`),
    /// qui est la seule source de vérité : les scripts de téléchargement en recopient les valeurs
    /// à la main, et ces essais disent dès qu'ils s'en écartent. Ils lisent les scripts comme du
    /// texte (jamais exécutés) : sous Windows aussi, où les fins de ligne peuvent être `\r\n`.
    mod images_list {
        use capri_core::images::Catalog;

        /// Ce que dit un script de téléchargement d'un fichier : son dépôt, sa révision, le dossier
        /// d'origine, le dossier local (relatif à `assets/`, comme dans la liste), l'empreinte et
        /// le nom.
        #[derive(Debug, PartialEq, Eq)]
        struct Row {
            repository: String,
            revision: String,
            origin: String,
            local: String,
            digest: String,
            name: String,
        }

        /// Ce que dit la liste, dans son ordre.
        fn rows_of_the_list() -> Vec<Row> {
            Catalog::bundled()
                .expect("tools/images.list se lit")
                .images()
                .map(|image| Row {
                    repository: image.source().repository().to_owned(),
                    revision: image.source().revision().to_owned(),
                    origin: image.source().origin().to_owned(),
                    local: image.source().local().to_owned(),
                    digest: image.sha256().as_str().to_owned(),
                    name: image.name().to_owned(),
                })
                .collect()
        }

        /// Ce que dit `tools/fetch-assets.sh` : chaque `fetch <dépôt> <révision> <dossier d'origine>
        /// "$DEST[/dossier]" <<'LIST'`, puis ses lignes `<empreinte>  <nom>` jusqu'à `LIST`. Tout
        /// appel ou toute ligne qui n'a pas cette forme fait échouer l'essai.
        fn rows_of_the_shell_script(text: &str) -> Vec<Row> {
            let mut rows = Vec::new();
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(call) = line.strip_prefix("fetch ") else { continue };
                let words: Vec<&str> = call.split(' ').collect();
                assert_eq!(words.len(), 5, "appel de fetch inattendu : {line}");
                assert_eq!(words[4], "<<'LIST'", "{line}");
                let folder = words[3]
                    .strip_prefix("\"$DEST")
                    .and_then(|rest| rest.strip_suffix('"'))
                    .unwrap_or_else(|| panic!("dossier local inattendu : {line}"));
                let local = if folder.is_empty() {
                    "capri".to_owned()
                } else {
                    assert!(folder.starts_with('/'), "{line}");
                    format!("capri{folder}")
                };
                loop {
                    let entry = lines.next().unwrap_or_else(|| panic!("`LIST` manquant après : {line}"));
                    if entry == "LIST" {
                        break;
                    }
                    if entry.is_empty() {
                        continue;
                    }
                    let (digest, name) =
                        entry.split_once("  ").unwrap_or_else(|| panic!("ligne inattendue : {entry}"));
                    rows.push(Row {
                        repository: words[0].to_owned(),
                        revision: words[1].to_owned(),
                        origin: words[2].to_owned(),
                        local: local.clone(),
                        digest: digest.to_owned(),
                        name: name.to_owned(),
                    });
                }
            }
            rows
        }

        /// Le texte entre apostrophes au début de `text`, et ce qui suit l'apostrophe fermante.
        fn quoted(text: &str) -> (&str, &str) {
            let inside = text.strip_prefix('\'').unwrap_or_else(|| panic!("`'` attendue : {text}"));
            inside.split_once('\'').unwrap_or_else(|| panic!("`'` de fin manquante : {text}"))
        }

        /// Ce que dit `tools/fetch-assets.ps1` : chaque `Fetch '<dépôt>' '<révision>' '<dossier
        /// d'origine>' <dossier local> ([ordered]@{`, puis ses lignes `    '<nom>' = '<empreinte>'`
        /// jusqu'à `})`. Le dossier local est `$Dest` ou `(Join-Path $Dest '<dossier>')`.
        fn rows_of_the_powershell_script(text: &str) -> Vec<Row> {
            let mut rows = Vec::new();
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(call) = line.strip_prefix("Fetch ") else { continue };
                let (repository, rest) = quoted(call);
                let (revision, rest) = quoted(rest.strip_prefix(' ').expect(line));
                let (origin, rest) = quoted(rest.strip_prefix(' ').expect(line));
                let rest = rest.strip_prefix(' ').expect(line);
                let (local, rest) = if let Some(rest) = rest.strip_prefix("$Dest ") {
                    ("capri".to_owned(), rest)
                } else {
                    let rest = rest
                        .strip_prefix("(Join-Path $Dest ")
                        .unwrap_or_else(|| panic!("dossier local inattendu : {line}"));
                    let (folder, rest) = quoted(rest);
                    (format!("capri/{folder}"), rest.strip_prefix(") ").expect(line))
                };
                assert_eq!(rest, "([ordered]@{", "{line}");
                loop {
                    let entry = lines.next().unwrap_or_else(|| panic!("`}})` manquant après : {line}"));
                    if entry == "})" {
                        break;
                    }
                    let entry =
                        entry.strip_prefix("    ").unwrap_or_else(|| panic!("ligne inattendue : {entry}"));
                    let (name, rest) = quoted(entry);
                    let rest =
                        rest.strip_prefix(" = ").unwrap_or_else(|| panic!("ligne inattendue : {entry}"));
                    let (digest, rest) = quoted(rest);
                    assert_eq!(rest, "", "ligne inattendue : {entry}");
                    rows.push(Row {
                        repository: repository.to_owned(),
                        revision: revision.to_owned(),
                        origin: origin.to_owned(),
                        local: local.clone(),
                        digest: digest.to_owned(),
                        name: name.to_owned(),
                    });
                }
            }
            rows
        }

        /// `script` dit exactement ce que dit la liste, ligne pour ligne et dans le même ordre.
        fn assert_same(script: &str, found: Vec<Row>) {
            let listed = rows_of_the_list();
            for (index, (found, listed)) in found.iter().zip(&listed).enumerate() {
                assert_eq!(found, listed, "{script} : le fichier {} de la liste diffère", index + 1);
            }
            assert_eq!(
                found.len(),
                listed.len(),
                "{script} nomme {} fichiers, la liste {}",
                found.len(),
                listed.len()
            );
        }

        /// Les deux listes de chemins (triées) sont les mêmes ; sinon, ce qui manque d'un côté ou de l'autre.
        fn assert_same_paths(what: &str, listed: &[String], other: &[String]) {
            let only_listed: Vec<&String> = listed.iter().filter(|path| !other.contains(path)).collect();
            let only_other: Vec<&String> = other.iter().filter(|path| !listed.contains(path)).collect();
            assert!(
                only_listed.is_empty() && only_other.is_empty(),
                "{what} : seulement dans la liste {only_listed:?}, seulement dans l'autre {only_other:?}"
            );
            assert_eq!(listed, other, "{what} : l'ordre");
        }

        #[test]
        fn images_list_app_entries_are_exactly_the_images_the_code_reads_and_the_bundle_script_carries() {
            let catalog = Catalog::bundled().expect("tools/images.list se lit");
            let mut app: Vec<String> = catalog.app_images().map(|image| image.local_path()).collect();
            app.sort_unstable();
            assert_same_paths("la liste et ce que lit le code", &app, &super::images_the_code_reads());
            assert_same_paths(
                "la liste et `IMAGES` de bundle-macos.sh",
                &app,
                &super::bundle_script_images(),
            );
            // les autres, que l'app ne lit pas, ne sont pas non plus dans `IMAGES`
            let script = super::bundle_script_images();
            for image in catalog.images().filter(|image| !image.is_read_by_app()) {
                assert!(!script.contains(&image.local_path()), "{} est `extra`", image.local_path());
            }
        }

        #[test]
        fn images_list_is_the_one_the_shell_script_downloads() {
            let script = include_str!("../../../tools/fetch-assets.sh");
            let rows = rows_of_the_shell_script(script);
            assert!(!rows.is_empty());
            assert_same("fetch-assets.sh", rows);
        }

        #[test]
        fn images_list_is_the_one_the_powershell_script_downloads() {
            let script = include_str!("../../../tools/fetch-assets.ps1");
            let rows = rows_of_the_powershell_script(script);
            assert!(!rows.is_empty());
            assert_same("fetch-assets.ps1", rows);
        }

        /// Le texte d'un fichier du dépôt ramené à `\n`, comme à son extraction sous Unix.
        fn unix(text: &str) -> String {
            text.replace("\r\n", "\n")
        }

        /// Le même, converti en entier en `\r\n`, comme git peut l'extraire sous Windows (il n'y a
        /// pas de `.gitattributes`). Toujours à partir de la version en `\n` : le texte d'origine peut
        /// déjà être en `\r\n`, et un `replace('\n', "\r\n")` donnerait `\r\r\n`.
        fn windows(text: &str) -> String {
            unix(text).replace('\n', "\r\n")
        }

        /// Chaque lecteur, sur le vrai fichier converti en entier en `\r\n` : même résultat qu'en
        /// `\n`, et c'est celui de la liste. Les fichiers du dépôt peuvent être extraits des deux
        /// façons ; l'essai ne dépend pas de celle de cette machine.
        #[test]
        fn images_list_every_reader_gives_the_same_with_either_line_ending() {
            let shell = include_str!("../../../tools/fetch-assets.sh");
            let power = include_str!("../../../tools/fetch-assets.ps1");
            let bundle = include_str!("../../../tools/bundle-macos.sh");
            let list = capri_core::images::LIST;
            for text in [shell, power, bundle, list] {
                // la conversion fait bien ce qu'elle dit : plus un seul `\n` sans `\r`
                let converted = windows(text);
                assert!(!converted.is_empty() && !unix(text).contains('\r'));
                assert_eq!(converted.matches('\n').count(), converted.matches("\r\n").count());
                assert_eq!(unix(&converted), unix(text));
            }
            let listed = rows_of_the_list();
            assert_same("fetch-assets.sh en \\n", rows_of_the_shell_script(&unix(shell)));
            assert_same("fetch-assets.sh en \\r\\n", rows_of_the_shell_script(&windows(shell)));
            assert_same("fetch-assets.ps1 en \\n", rows_of_the_powershell_script(&unix(power)));
            assert_same("fetch-assets.ps1 en \\r\\n", rows_of_the_powershell_script(&windows(power)));
            assert_eq!(rows_of_the_shell_script(&windows(shell)), listed);
            assert_eq!(rows_of_the_powershell_script(&windows(power)), listed);
            // la liste elle-même
            let real = Catalog::bundled().unwrap();
            assert_eq!(Catalog::parse(&unix(list)).unwrap(), real);
            assert_eq!(Catalog::parse(&windows(list)).unwrap(), real);
            // la liste `IMAGES` du script de l'app
            let images = super::images_of_the_bundle_script(&unix(bundle));
            assert!(!images.is_empty());
            assert_eq!(super::images_of_the_bundle_script(&windows(bundle)), images);
            assert_eq!(images, super::bundle_script_images());
        }

        /// Les lecteurs de scripts ne se laissent pas tromper : ce qui s'écarte de la liste se voit.
        #[test]
        fn images_list_script_readers_see_what_departs_from_the_list() {
            let shell = unix(include_str!("../../../tools/fetch-assets.sh"));
            let power = unix(include_str!("../../../tools/fetch-assets.ps1"));
            let first = &rows_of_the_list()[0];
            let spoiled = shell.replacen(&first.digest, &"0".repeat(64), 1);
            assert_ne!(rows_of_the_shell_script(&spoiled), rows_of_the_list());
            let spoiled = power.replacen(&first.digest, &"0".repeat(64), 1);
            assert_ne!(rows_of_the_powershell_script(&spoiled), rows_of_the_list());
            // un fichier de moins dans un script ne passe pas (et, en `\r\n`, pas davantage)
            let fewer = shell.replacen(&format!("{}  {}\n", first.digest, first.name), "", 1);
            assert_ne!(fewer, shell, "la ligne retirée est bien trouvée");
            assert_eq!(rows_of_the_shell_script(&fewer).len() + 1, rows_of_the_list().len());
            assert_eq!(rows_of_the_shell_script(&windows(&fewer)).len() + 1, rows_of_the_list().len());
        }

        /// Avec les vraies images (`CAPRI_ASSETS`, le dossier qui contient `capri/`) : chaque
        /// fichier présent a la taille et l'empreinte de la liste. Se saute sans elles ; un fichier
        /// absent, lui, n'est pas une faute (les images ne sont pas toutes obligatoires).
        #[test]
        fn images_list_sizes_and_digests_match_the_real_images_when_present() {
            use capri_chat::update::digest;

            let Some(dir) = super::super::assets_dir() else { return };
            let catalog = Catalog::bundled().expect("tools/images.list se lit");
            let mut checked = 0;
            let mut wrong = Vec::new();
            for image in catalog.images() {
                let mut path = dir.clone();
                path.extend(image.local_path().split('/'));
                if !path.is_file() {
                    continue;
                }
                let bytes =
                    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                checked += 1;
                if bytes.len() as u64 != image.size() {
                    wrong.push(format!(
                        "{} : {} octets au lieu de {}",
                        image.local_path(),
                        bytes.len(),
                        image.size()
                    ));
                } else if digest::hex(&digest::sha256(&bytes)) != image.sha256().as_str() {
                    wrong.push(format!("{} : empreinte différente", image.local_path()));
                }
            }
            assert!(checked > 0, "son dessin indispensable au moins est là");
            assert!(wrong.is_empty(), "{checked} fichiers vérifiés, écarts : {wrong:#?}");
        }
    }

    mod standing {
        use std::path::Path;

        use capri_core::AlphaMask;
        use capri_core::sheets::stand::{self, CELL_WIDTH, Strip};

        use super::super::stand as loader;
        use super::directory;

        fn write(dir: &Path, strip: Strip, (width, height): (u32, u32)) {
            std::fs::create_dir_all(dir.join(stand::DIR)).unwrap();
            let mut image = image::RgbaImage::new(width, height);
            image.put_pixel(0, 0, image::Rgba([0, 255, 0, 255]));
            image.save(dir.join(stand::DIR).join(strip.file())).unwrap();
        }

        #[test]
        fn without_every_sheet_she_keeps_her_old_drawing() {
            let dir = directory("debout-incompletes");
            assert!(loader::load_from(&dir).is_none(), "aucune planche");
            write(&dir, Strip::Stand, Strip::Stand.strip_size());
            write(&dir, Strip::StandBlink, Strip::StandBlink.strip_size());
            assert!(loader::load_from(&dir).is_none(), "il manque la bouche");
            write(&dir, Strip::StandMouth, (220, 420));
            assert!(loader::load_from(&dir).is_none(), "une planche de la mauvaise taille");
            std::fs::write(dir.join(stand::DIR).join(Strip::StandMouth.file()), b"pas une image").unwrap();
            assert!(loader::load_from(&dir).is_none(), "une planche illisible");
            let _ = std::fs::remove_dir_all(&dir);
        }

        #[test]
        fn complete_sheets_are_put_in_grids() {
            let dir = directory("debout-completes");
            for strip in Strip::SET {
                write(&dir, strip, strip.strip_size());
            }
            // sans la variante de son clignement : sa pose debout quand même
            let sheets = loader::load_from(&dir).expect("toutes les planches nécessaires");
            assert!(sheets.extra(Strip::StandBlinkGlitch).is_none());
            std::fs::write(dir.join(stand::DIR).join(Strip::StandBlinkGlitch.file()), b"pas une image")
                .unwrap();
            let sheets = loader::load_from(&dir).expect("une variante illisible ne change rien");
            assert!(sheets.extra(Strip::StandBlinkGlitch).is_none());
            write(&dir, Strip::StandBlinkGlitch, Strip::StandBlinkGlitch.strip_size());
            let sheets = loader::load_from(&dir).expect("toutes les planches");
            let glitchy = sheets.extra(Strip::StandBlinkGlitch).expect("là");
            assert_eq!(glitchy.rgba.len(), (Strip::StandBlinkGlitch.grid_size().0 * 384 * 4) as usize);
            for strip in Strip::SET {
                let grid = sheets.get(strip);
                assert_eq!(grid.strip, strip);
                let (width, height) = strip.grid_size();
                assert_eq!(grid.width, width);
                assert_eq!(grid.rgba.len(), (width * height * 4) as usize);
                assert_eq!(grid.rgba[..4], [0, 255, 0, 255], "la première case reste en haut à gauche");
            }
            let _ = std::fs::remove_dir_all(&dir);
        }

        /// Les vraies planches, si `tools/fetch-assets.sh` les a téléchargées (rien n'est
        /// téléchargé ici) : les mesures de `capri_core::sheets::stand` doivent leur correspondre.
        #[test]
        fn the_real_sheets_match_their_measures_when_present() {
            let Some(dir) = super::super::assets_dir() else { return };
            if !Strip::SET.iter().all(|strip| dir.join(stand::DIR).join(strip.file()).is_file()) {
                return;
            }
            let sheets = loader::load_from(&dir).expect("les vraies planches ont la taille décrite");
            let cell =
                |strip: Strip, index: u32| stand::cell_pixels(strip, &sheets.get(strip).rgba, index).unwrap();
            let alpha = |pixels: &[u8], x: u32, y: u32| pixels[((y * CELL_WIDTH + x) * 4 + 3) as usize];
            let row_empty = |pixels: &[u8], y: u32| (0..CELL_WIDTH).all(|x| alpha(pixels, x, y) == 0);

            let first = cell(Strip::Stand, 0);
            let (mut tops, mut lowest) = (Vec::new(), 0);
            for index in 0..Strip::Stand.count() {
                let pixels = cell(Strip::Stand, index);
                let top = (0..stand::BOTTOM).find(|&y| !row_empty(&pixels, y)).unwrap();
                let bottom = (0..stand::BOTTOM).rev().find(|&y| !row_empty(&pixels, y)).unwrap();
                tops.push(top);
                lowest = lowest.max(bottom);
                // rien sous la pointe de son pied
                assert!((stand::BOTTOM..384).all(|y| row_empty(&pixels, y)), "dessin {index}");
                // ses pieds, comme le masque de clic les verra
                let mask = AlphaMask::from_rgba(CELL_WIDTH, 384, &pixels, 96, 0);
                let feet = mask.feet();
                assert!((feet - stand::feet_uv()).length() < 1e-4, "dessin {index} : {feet:?}");
                // pas de flottement : de la taille aux pieds, le dessin 0 décalé d'une ligne ou
                // plus lui ressemble moins que le dessin 0 tel quel
                let moved = |dy: i32| {
                    (190..stand::BOTTOM as i32 - 4)
                        .flat_map(|y| (0..CELL_WIDTH).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            (alpha(&pixels, x, y as u32) > 96) != (alpha(&first, x, (y + dy) as u32) > 96)
                        })
                        .count()
                };
                let still = moved(0);
                for dy in [-3, -2, -1, 1, 2, 3] {
                    assert!(
                        still < moved(dy),
                        "dessin {index} : décalé de {dy} lignes, il ressemble plus au dessin 0"
                    );
                }
            }
            assert_eq!(lowest + 1, stand::BOTTOM);
            assert_eq!(tops.iter().min(), Some(&stand::TOP));
            assert_eq!(tops.iter().max(), Some(&(stand::TOP + stand::HAIR_DROP)));
            // chacun des 60 dessins de sa boucle est montré : aucun n'est décalé de ses voisins, ni
            // de son visage (ses yeux, sa bouche) à ses pieds
            let cells: Vec<Vec<u8>> =
                (0..Strip::Stand.count()).map(|index| cell(Strip::Stand, index)).collect();
            for rows in [100..140, 300..stand::BOTTOM] {
                let shifted = super::shifted_neighbours(&cells, Strip::Stand.cell(), rows.clone());
                assert!(shifted.is_empty(), "lignes {rows:?} : {shifted:?}");
            }

            // la bouche ne dessine rien hors de sa boîte
            let ((x0, y0), (x1, y1)) = stand::MOUTH_BOX;
            for index in 0..Strip::StandMouth.count() {
                let pixels = cell(Strip::StandMouth, index);
                for y in 0..384 {
                    for x in 0..CELL_WIDTH {
                        if !(x0..=x1).contains(&x) || !(y0..=y1).contains(&y) {
                            assert_eq!(alpha(&pixels, x, y), 0, "bouche {index} en ({x}, {y})");
                        }
                    }
                }
            }

            // pour qu'elle guette : sa silhouette bande par bande, dans tous ses dessins debout (sa
            // variante glitchée comprise, si elle est là) ; chaque bande va exactement d'un bout à
            // l'autre de ce qui est dessiné
            let mut drawings: Vec<Vec<u8>> = [Strip::Stand, Strip::StandBlink, Strip::StandMouth]
                .into_iter()
                .flat_map(|strip| (0..strip.count()).map(move |index| (strip, index)))
                .map(|(strip, index)| cell(strip, index))
                .collect();
            if let Some(glitchy) = sheets.extra(Strip::StandBlinkGlitch) {
                let strip = Strip::StandBlinkGlitch;
                drawings.extend(
                    (0..strip.count()).map(|index| stand::cell_pixels(strip, &glitchy.rgba, index).unwrap()),
                );
            }
            let mut found = vec![(u32::MAX, 0u32); stand::OUTLINE.len()];
            for pixels in &drawings {
                for y in 0..384 {
                    for x in (0..CELL_WIDTH).filter(|&x| alpha(pixels, x, y) > 0) {
                        assert!((stand::TOP..stand::BOTTOM).contains(&y), "({x}, {y}) hors de ses bandes");
                        let band = &mut found[((y - stand::TOP) / stand::BAND) as usize];
                        *band = (band.0.min(x), band.1.max(x));
                    }
                }
            }
            assert_eq!(found, stand::OUTLINE, "sa silhouette, bande par bande");
            // sa hanche : le milieu de sa silhouette à sa ligne, dans chaque dessin de sa boucle
            for index in 0..Strip::Stand.count() {
                let pixels = cell(Strip::Stand, index);
                let row = stand::HIP.1 as u32;
                let solid: Vec<u32> = (0..CELL_WIDTH).filter(|&x| alpha(&pixels, x, row) > 96).collect();
                let middle = (solid[0] + solid[solid.len() - 1]) as f32 / 2.0;
                assert!((middle - stand::HIP.0).abs() <= 1.0, "dessin {index} : sa hanche en {middle}");
            }
            // ses yeux : le vert autour d'eux, au-dessus de son cou, dans chaque dessin de sa boucle
            // et de son clignement ; tous ensemble, exactement la boîte mesurée
            let green = |p: &[u8]| p[3] > 200 && p[1] > 150 && p[0] < 110 && p[2] < 160;
            let mut eyes = ((u32::MAX, u32::MAX), (0u32, 0u32));
            for strip in [Strip::Stand, Strip::StandBlink] {
                for index in 0..strip.count() {
                    let pixels = cell(strip, index);
                    for y in 95..128 {
                        for x in 0..CELL_WIDTH {
                            let at = ((y * CELL_WIDTH + x) * 4) as usize;
                            if green(&pixels[at..at + 4]) {
                                eyes =
                                    ((eyes.0.0.min(x), eyes.0.1.min(y)), (eyes.1.0.max(x), eyes.1.1.max(y)));
                            }
                        }
                    }
                }
            }
            assert_eq!(eyes, stand::EYES, "ses yeux");
            // (le lot 15) au-dessus du haut de ses yeux, rien de vert (ni ses yeux ni sa tenue) : ses
            // cheveux seulement, là où on la caresse
            let mut hair = None;
            for strip in [Strip::Stand, Strip::StandBlink] {
                for index in 0..strip.count() {
                    let above = super::green_above(&cell(strip, index), CELL_WIDTH, stand::EYES.0.1);
                    assert_eq!(above, 0, "{strip:?} {index} : du vert au-dessus de ses yeux");
                    hair =
                        super::hair_box(hair, &cell(strip, index), CELL_WIDTH, stand::EYES.0.1, CELL_WIDTH);
                }
            }
            assert_eq!(hair, Some(stand::HAIR), "ses cheveux au-dessus de ses yeux");

            // guettant, sur ses vrais dessins
            use capri_core::Vec2;
            use capri_core::perch::Side;
            let hip = Vec2::new(stand::HIP.0, stand::HIP.1);
            let corners = |x: u32, y: u32| {
                let (x, y) = (x as f32, y as f32);
                [Vec2::new(x, y), Vec2::new(x + 1.0, y), Vec2::new(x, y + 1.0), Vec2::new(x + 1.0, y + 1.0)]
            };
            for side in Side::ALL {
                let (angle, cut, o) = (stand::lean(side), stand::cut(side), side.outward());
                // de combien un point penché est dehors de la coupe (négatif : derrière la fenêtre)
                let out = |p: Vec2| (stand::turn(p, hip, angle).x - cut) * o;
                // ce qui se voit vraiment d'elle (les centres de ses pixels) : dans ce que dit
                // `lurk_bounds`, et, en bas, à gauche jusqu'à sa hanche, à droite pas plus bas que sa taille
                let bounds = stand::lurk_bounds(side);
                let mut lowest = f32::MIN;
                for pixels in &drawings {
                    for y in 0..384 {
                        for x in (0..CELL_WIDTH).filter(|&x| alpha(pixels, x, y) > 0) {
                            let center = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                            if out(center) < 0.0 {
                                continue;
                            }
                            let p = stand::turn(center, hip, angle) - Vec2::new(cut, hip.y);
                            assert!(bounds.to_unit(p).is_some(), "{side:?} : ({x}, {y}) hors de {bounds:?}");
                            lowest = lowest.max(p.y);
                        }
                    }
                }
                match side {
                    Side::Left => assert!((-10.0..0.0).contains(&lowest), "à gauche, jusqu'à {lowest}"),
                    Side::Right => assert!(lowest < -25.0, "à droite, jusqu'à {lowest}"),
                }
                // ses yeux, dans sa boucle et son clignement ordinaire : à `EYE_MARGIN` au moins ;
                // dans son clignement glitché : la marge mesurée, à peu près exactement
                let ((_, y0), (_, y1)) = stand::EYES;
                let margin = |pixels: &[u8]| {
                    let mut least = f32::MAX;
                    for y in y0..=y1 {
                        for x in 0..CELL_WIDTH {
                            let at = ((y * CELL_WIDTH + x) * 4) as usize;
                            if green(&pixels[at..at + 4]) {
                                least = corners(x, y).into_iter().map(out).fold(least, f32::min);
                            }
                        }
                    }
                    least
                };
                for strip in [Strip::Stand, Strip::StandBlink] {
                    for index in 0..strip.count() {
                        let least = margin(&cell(strip, index));
                        assert!(least >= stand::EYE_MARGIN, "{side:?}, {strip:?} {index} : {least}");
                    }
                }
                if let Some(glitchy) = sheets.extra(Strip::StandBlinkGlitch) {
                    let strip = Strip::StandBlinkGlitch;
                    let least = (0..strip.count())
                        .map(|index| margin(&stand::cell_pixels(strip, &glitchy.rgba, index).unwrap()))
                        .fold(f32::MAX, f32::min);
                    let measured = stand::GLITCHY_EYE_MARGIN[side.index()];
                    assert!(
                        (least - measured).abs() < 0.05,
                        "{side:?} : clignement glitché à {least}, pas {measured}"
                    );
                }
                // la marge de son masque de clic : la dilatation des pixels tout entiers derrière la
                // fenêtre ne passe jamais dehors au-delà de `lurk_edge`, qui en est la vraie portée
                let grow = super::super::GRAB_MARGIN as f32;
                let mut reach = f32::MIN;
                for strip in [Strip::Stand, Strip::StandBlink] {
                    for index in 0..strip.count() {
                        let pixels = cell(strip, index);
                        for y in 0..384 {
                            for x in (0..CELL_WIDTH)
                                .filter(|&x| alpha(&pixels, x, y) > super::super::ALPHA_THRESHOLD)
                            {
                                if corners(x, y).into_iter().any(|corner| out(corner) > 0.0) {
                                    continue;
                                }
                                let (x0, y0) = (x as f32 - grow, y as f32 - grow);
                                let (x1, y1) = (x as f32 + 1.0 + grow, y as f32 + 1.0 + grow);
                                for corner in [
                                    Vec2::new(x0, y0),
                                    Vec2::new(x1, y0),
                                    Vec2::new(x0, y1),
                                    Vec2::new(x1, y1),
                                ] {
                                    reach = reach.max(out(corner));
                                }
                            }
                        }
                    }
                }
                let edge = capri_core::look::lurk_edge(angle);
                assert!(
                    reach <= edge + 1e-3 && reach > edge - 1.0,
                    "{side:?} : portée {reach}, marge {edge}"
                );
            }
        }
    }

    /// Guettant, `look` compte la dilatation de son masque de clic pour qu'elle ne déborde pas dehors
    /// au bord de sa fenêtre (`look::lurk_edge`) : c'est celle de l'app.
    #[test]
    fn the_grab_margin_is_the_one_she_lurks_with() {
        assert_eq!(super::GRAB_MARGIN as f32, capri_core::look::MASK_GROW);
    }

    /// Les vraies images de l'intro, si `tools/fetch-assets.sh` les a téléchargées (rien n'est
    /// téléchargé ici) : toutes là, à la taille décrite, en RGBA 8 bits (décodées sans copie), à
    /// fond transparent. Seules la première et la dernière sont décodées : les 22 seraient lentes
    /// en version de débogage.
    #[test]
    fn the_real_intro_matches_its_description_when_present() {
        use capri_core::intro;

        let Some(dir) = super::assets_dir() else { return };
        let sequence = super::intro::Sequence::of(&intro::UP_CLOSE, &dir);
        if !sequence.present() {
            return;
        }
        assert_eq!(sequence.check(), Ok(()));
        for index in [0, intro::COUNT - 1] {
            let path = sequence.dir.join(intro::file(index));
            let decoded = image::ImageReader::open(&path).unwrap().decode().unwrap();
            assert_eq!(decoded.color(), image::ColorType::Rgba8, "image {index}");
            let pixels = sequence.decode(index).expect("lisible");
            assert_eq!(pixels.len(), (intro::SIZE.0 * intro::SIZE.1 * 4) as usize);
        }
        let last = sequence.decode(intro::COUNT - 1).expect("lisible");
        assert!(last.as_chunks::<4>().0.iter().any(|pixel| pixel[3] == 0), "à fond transparent");
    }

    /// Les vraies images du film, si `tools/fetch-assets.sh` les a téléchargées (rien n'est
    /// téléchargé ici) : toutes là, à la taille décrite, décodées en RGBA 8 bits, à fond transparent
    /// (une bonne part de l'une des deux images décodées). Seules deux sont décodées : en version de
    /// débogage, le décodeur est lent.
    #[test]
    fn the_real_film_matches_its_description_when_present() {
        use capri_core::intro;

        let Some(dir) = super::assets_dir() else { return };
        let film = intro::FILM;
        let sequence = super::intro::Sequence::of(film, &dir);
        if !sequence.present() {
            return;
        }
        assert_eq!(sequence.found(), film.files.len() as u32);
        assert_eq!(sequence.check(), Ok(()));
        // à fond transparent : une bonne part d'au moins une des deux (la première est pleine)
        let mut clearest = 0.0f64;
        for position in [0, film.len() - 3] {
            let image = usize::from(film.image(position).expect("son image"));
            let path = sequence.dir.join(film.files[image]);
            let started = std::time::Instant::now();
            let decoded = image::ImageReader::open(&path).unwrap().decode().unwrap();
            println!("{} décodée en {} ms", film.files[image], started.elapsed().as_millis());
            assert_eq!(decoded.color(), image::ColorType::Rgba8, "{}", film.files[image]);
            let pixels = sequence.decode(position).expect("lisible");
            assert_eq!(pixels.len(), (film.size.0 * film.size.1 * 4) as usize);
            let clear = pixels.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] == 0).count();
            let share = clear as f64 / (pixels.len() / 4) as f64;
            println!("{} : {:.0} % de pixels transparents", film.files[image], share * 100.0);
            clearest = clearest.max(share);
        }
        assert!(clearest > 0.2, "à fond transparent : {clearest}");
    }

    mod alive {
        use std::path::Path;

        use capri_core::sheets::life::{self, CELL_WIDTH, Strip};
        use capri_core::sheets::stand;

        use super::super::life as loader;
        use super::super::stand as stand_loader;
        use super::directory;

        fn write(dir: &Path, strip: Strip, (width, height): (u32, u32)) {
            std::fs::create_dir_all(dir.join(life::DIR)).unwrap();
            let mut image = image::RgbaImage::new(width, height);
            image.put_pixel(0, 0, image::Rgba([0, 0, 255, 255]));
            image.save(dir.join(life::DIR).join(strip.file())).unwrap();
        }

        #[test]
        fn without_every_sheet_she_comes_and_goes_at_once() {
            let dir = directory("vie-incompletes");
            assert!(loader::load_from(&dir).is_none(), "aucune planche");
            write(&dir, Strip::Arrive, Strip::Arrive.strip_size());
            let alone = loader::load_from(&dir).expect("son arrivée seule");
            assert!(!alone.appears(), "il manque le départ");
            write(&dir, Strip::Leave, (220, 420));
            assert!(!loader::load_from(&dir).unwrap().appears(), "une planche de la mauvaise taille");
            std::fs::write(dir.join(life::DIR).join(Strip::Leave.file()), b"pas une image").unwrap();
            assert!(!loader::load_from(&dir).unwrap().appears(), "une planche illisible");
            let _ = std::fs::remove_dir_all(&dir);
        }

        #[test]
        fn each_move_is_loaded_on_its_own() {
            let dir = directory("vie-gestes");
            // sa planche en l'air seule, sans son arrivée ni son départ : elle est là quand même
            write(&dir, Strip::Dangle, Strip::Dangle.strip_size());
            write(&dir, Strip::Walk, (220, 420));
            std::fs::write(dir.join(life::DIR).join(Strip::Grin.file()), b"pas une image").unwrap();
            let sheets = loader::load_from(&dir).expect("une planche");
            assert!(!sheets.appears());
            assert!(sheets.get(Strip::Dangle).is_some() && sheets.mask(Strip::Dangle).is_some());
            for strip in [Strip::Walk, Strip::Glitch, Strip::Grin, Strip::Arrive, Strip::Leave] {
                assert!(sheets.get(strip).is_none() && sheets.mask(strip).is_none(), "{strip:?}");
            }
            let mask = sheets.mask(Strip::Dangle).unwrap();
            assert_eq!(mask.size(), (CELL_WIDTH, 384));
            assert!(mask.hit(capri_core::Vec2::new(0.0, 0.0)), "la marque du coin de sa première case");
            let _ = std::fs::remove_dir_all(&dir);
        }

        /// Une planche transparente de la taille donnée, un pixel plein à chacun des points
        /// `marks` (en pixels de la bande).
        fn write_marked(dir: &Path, strip: Strip, (width, height): (u32, u32), marks: &[(u32, u32)]) {
            std::fs::create_dir_all(dir.join(life::DIR)).unwrap();
            let mut image = image::RgbaImage::new(width, height);
            for &(x, y) in marks {
                image.put_pixel(x, y, image::Rgba([0, 0, 255, 255]));
            }
            image.save(dir.join(life::DIR).join(strip.file())).unwrap();
        }

        #[test]
        fn complete_sheets_are_put_in_grids_and_only_her_arrival_catches_her() {
            // des marques à des places différentes dans les deux planches : dans l'arrivée, le coin
            // de sa première case et le milieu de sa dernière ; dans le départ, deux autres points
            let last = (Strip::Arrive.count() - 1) * CELL_WIDTH;
            let arrive = [(0, 0), (last + 120, 200)];
            let leave = [(200, 300), (5 * CELL_WIDTH + 60, 100)];
            let dir = directory("vie-completes");
            write_marked(&dir, Strip::Arrive, Strip::Arrive.strip_size(), &arrive);
            write_marked(&dir, Strip::Leave, Strip::Leave.strip_size(), &leave);
            let sheets = loader::load_from(&dir).expect("toutes les planches");
            assert!(sheets.appears());
            for (strip, (x, y)) in [(Strip::Arrive, arrive[0]), (Strip::Leave, leave[0])] {
                let grid = sheets.get(strip).expect("là");
                assert_eq!(grid.strip, strip);
                let (width, height) = strip.grid_size();
                assert_eq!(grid.width, width);
                assert_eq!(grid.rgba.len(), (width * height * 4) as usize);
                let at = ((y * width + x) * 4) as usize;
                assert_eq!(
                    grid.rgba[at..at + 4],
                    [0, 0, 255, 255],
                    "{strip:?} : la première case reste en haut à gauche"
                );
            }
            // le masque : l'union de toutes les cases de son arrivée, et seulement d'elle (celui de
            // son départ aussi : quand elle s'efface, rien d'autre ne l'attrape)
            let mask = sheets.mask(Strip::Arrive).expect("là");
            let leaving = sheets.mask(Strip::Leave).expect("là");
            for (x, y) in arrive.into_iter().chain(leave) {
                let uv = capri_core::Vec2::new((x % CELL_WIDTH) as f32 / CELL_WIDTH as f32, y as f32 / 384.0);
                assert_eq!(mask.hit(uv), leaving.hit(uv));
            }
            assert_eq!(mask.size(), (CELL_WIDTH, 384));
            let uv = |x: u32, y: u32| {
                capri_core::Vec2::new((x % CELL_WIDTH) as f32 / CELL_WIDTH as f32, y as f32 / 384.0)
            };
            for (x, y) in arrive {
                assert!(mask.hit(uv(x, y)), "la marque de l'arrivée en ({x}, {y})");
            }
            for (x, y) in leave {
                assert!(!mask.hit(uv(x, y)), "la marque du départ en ({x}, {y}) ne l'attrape pas");
            }
            assert!(!mask.hit(capri_core::Vec2::new(0.5, 0.5)), "rien ailleurs");
            let _ = std::fs::remove_dir_all(&dir);
        }

        /// Les colonnes pleines (alpha > 96) de la dernière ligne qui en a : le point le plus bas
        /// de sa silhouette, (milieu, ligne).
        fn lowest(pixels: &[u8], width: u32) -> (f32, u32) {
            let full = |x: u32, y: u32| pixels[((y * width + x) * 4 + 3) as usize] > 96;
            let row = (0..384).rev().find(|&y| (0..width).any(|x| full(x, y))).expect("une silhouette");
            let columns: Vec<u32> = (0..width).filter(|&x| full(x, row)).collect();
            let (first, last) = (columns[0], columns[columns.len() - 1]);
            ((first + last + 1) as f32 / 2.0, row)
        }

        /// Les lignes dessinées (alpha > 0), de la première à la dernière.
        fn rows(pixels: &[u8], width: u32) -> (u32, u32) {
            let drawn = |y: u32| (0..width).any(|x| pixels[((y * width + x) * 4 + 3) as usize] > 0);
            let top = (0..384).find(|&y| drawn(y)).expect("une silhouette");
            let bottom = (0..384).rev().find(|&y| drawn(y)).expect("une silhouette");
            (top, bottom)
        }

        /// Le centre du masque vert de ses yeux, lignes 90 à 139 (voir `life::EYES`).
        fn eyes(pixels: &[u8], width: u32) -> (f32, f32) {
            let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
            for y in 90..140 {
                for x in 0..width {
                    let p = &pixels[((y * width + x) * 4) as usize..][..4];
                    if p[3] > 200 && p[1] > 150 && p[0] < 140 && p[2] < 190 {
                        (sx, sy, n) = (sx + x as f32, sy + y as f32, n + 1.0);
                    }
                }
            }
            (sx / n, sy / n)
        }

        /// Les vraies planches, si `tools/fetch-assets.sh` les a téléchargées (rien n'est
        /// téléchargé ici) : les mesures de `capri_core::sheets::life` doivent leur correspondre,
        /// et la case de sa boucle debout, décalée de `life::STAND_LEFT`, doit mettre ses pieds sur
        /// ceux de la fin de son arrivée, à la même hauteur.
        #[test]
        fn the_real_life_sheets_match_their_measures_when_present() {
            let Some(dir) = super::super::assets_dir() else { return };
            let present = |folder: &str, file: &str| dir.join(folder).join(file).is_file();
            if !Strip::APPEAR.iter().all(|strip| present(life::DIR, strip.file()))
                || !stand::Strip::ALL.iter().all(|strip| present(stand::DIR, strip.file()))
            {
                return;
            }
            let sheets = loader::load_from(&dir).expect("les vraies planches ont la taille décrite");
            let standing = stand_loader::load_from(&dir).expect("les vraies planches debout");
            let cell = |strip: Strip, index: u32| {
                life::cell_pixels(strip, &sheets.get(strip).expect("là").rgba, index).unwrap()
            };
            let loop_cell = |index: u32| {
                stand::cell_pixels(stand::Strip::Stand, &standing.get(stand::Strip::Stand).rgba, index)
                    .unwrap()
            };
            let last = Strip::Arrive.count() - 1;
            let end = cell(Strip::Arrive, last);
            assert_eq!(
                end,
                cell(Strip::Arrive, last - 1),
                "les deux derniers dessins de l'arrivée sont les mêmes"
            );

            // ses pieds : le point le plus bas, sur la même ligne, au demi-pixel près une fois décalé
            let (x, row) = lowest(&end, CELL_WIDTH);
            assert_eq!((x, row), life::LOWEST);
            for index in [0, 58] {
                let (sx, srow) = lowest(&loop_cell(index), stand::CELL_WIDTH);
                assert_eq!((sx, srow), life::STAND_LOWEST, "dessin {index} de la boucle");
            }
            // chacun de ses dessins : ils sont tous montrés (`sheets::LOOP_HOLD`)
            for index in 0..stand::Strip::Stand.count() {
                let (sx, srow) = lowest(&loop_cell(index), stand::CELL_WIDTH);
                assert_eq!(srow, row, "dessin {index} : ses pieds sur la même ligne");
                assert!((sx + life::STAND_LEFT as f32 - x).abs() <= 1.0, "dessin {index} : {sx}");
            }
            // sa hauteur : la même dernière ligne, le haut de ses cheveux à 2 px près
            assert_eq!(rows(&end, CELL_WIDTH), (life::TOP, life::BOTTOM - 1));
            assert_eq!(rows(&loop_cell(0), stand::CELL_WIDTH), (stand::TOP, stand::BOTTOM - 1));
            // ses yeux le confirment
            let (ex, ey) = eyes(&end, CELL_WIDTH);
            let (sx, sy) = eyes(&loop_cell(0), stand::CELL_WIDTH);
            assert!((ex - life::EYES.0).abs() < 0.1 && (ey - life::EYES.1).abs() < 0.1, "({ex}, {ey})");
            assert!(
                (sx - life::STAND_EYES.0).abs() < 0.1 && (sy - life::STAND_EYES.1).abs() < 0.1,
                "({sx}, {sy})"
            );

            // le début de l'arrivée et la fin du départ : un trait, puis plus rien
            let (top, bottom) = rows(&cell(Strip::Arrive, 0), CELL_WIDTH);
            assert!(bottom - top < 16, "un trait : lignes {top} à {bottom}");
            let leave_last = cell(Strip::Leave, Strip::Leave.count() - 1);
            assert!(
                leave_last.as_chunks::<4>().0.iter().all(|p| p[3] == 0),
                "le dernier dessin du départ est vide"
            );
            // le départ commence là où l'arrivée finit : ses yeux au même endroit, au pixel près
            let (lx, ly) = eyes(&cell(Strip::Leave, 0), CELL_WIDTH);
            assert!((lx - ex).abs() < 1.0 && (ly - ey).abs() < 1.0, "({lx}, {ly})");

            // le masque de son arrivée l'attrape sur elle, pas dans le coin
            let mask = sheets.mask(Strip::Arrive).expect("là");
            let uv = |x: f32, y: f32| capri_core::Vec2::new(x / CELL_WIDTH as f32, y / 384.0);
            assert!(mask.hit(uv(life::EYES.0, life::EYES.1)), "son visage");
            assert!(!mask.hit(uv(2.0, 380.0)), "le coin de la case");
        }

        /// Les pixels pleins (alpha > 96) d'une case de `width` px de large.
        fn solid(pixels: &[u8], width: u32) -> std::collections::HashSet<(i32, i32)> {
            (0..384u32)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| pixels[((y * width + x) * 4 + 3) as usize] > 96)
                .map(|(x, y)| (x as i32, y as i32))
                .collect()
        }

        /// Combien de pixels pleins diffèrent entre `a` et `b` décalé de `dx`.
        fn apart(
            a: &std::collections::HashSet<(i32, i32)>,
            b: &std::collections::HashSet<(i32, i32)>,
            dx: i32,
        ) -> usize {
            let moved: std::collections::HashSet<(i32, i32)> = b.iter().map(|&(x, y)| (x + dx, y)).collect();
            a.symmetric_difference(&moved).count()
        }

        /// Le pied le plus bas parmi les colonnes `columns` : (milieu, ligne), alpha > 96.
        fn foot(pixels: &[u8], columns: std::ops::Range<u32>) -> (f32, u32) {
            let full = |x: u32, y: u32| pixels[((y * CELL_WIDTH + x) * 4 + 3) as usize] > 96;
            let row = (0..384).rev().find(|&y| columns.clone().any(|x| full(x, y))).expect("un pied");
            let hit: Vec<u32> = columns.filter(|&x| full(x, row)).collect();
            ((hit[0] + hit[hit.len() - 1] + 1) as f32 / 2.0, row)
        }

        /// Les vraies planches de ses gestes, si `tools/fetch-assets.sh` les a téléchargées (rien
        /// n'est téléchargé ici) : les mesures de `capri_core::sheets::life`, `sheets` et
        /// `sheets::stand` doivent leur correspondre. Elles s'alignent sur sa pose debout comme son
        /// arrivée (ses yeux au même endroit) ; sa marche se fait sur place, l'écart de ses pieds
        /// au sol est un pas, et elle regarde vers la gauche ; tenue en l'air, la mèche par où on la
        /// tient est au même endroit dans tous ses dessins ; ses variantes prennent la place des
        /// dessins qu'elles remplacent.
        #[test]
        fn the_real_moves_match_their_measures_when_present() {
            use capri_core::sheets::{self as perch, life::Facing};

            let Some(dir) = super::super::assets_dir() else { return };
            let present = |folder: &str, file: &str| dir.join(folder).join(file).is_file();
            let moves_here = Strip::AT_LAUNCH.iter().all(|strip| present(life::DIR, strip.file()))
                && perch::Strip::ALL.iter().all(|strip| present(perch::DIR, strip.file()))
                && stand::Strip::ALL.iter().all(|strip| present(stand::DIR, strip.file()));
            if !moves_here {
                return;
            }
            let sheets = loader::load_from(&dir).expect("les vraies planches ont la taille décrite");
            assert!(Strip::AT_LAUNCH.iter().all(|&strip| sheets.get(strip).is_some()));
            // son sommeil et son réveil debout ne sont jamais lus au lancement
            assert!(Strip::NAP.iter().all(|&strip| sheets.get(strip).is_none()));
            let cell = |strip: Strip, index: u32| {
                life::cell_pixels(strip, &sheets.get(strip).expect("là").rgba, index).unwrap()
            };

            // sur la toile de son arrivée : ses yeux au même endroit, au pixel près
            for (strip, index) in [(Strip::Walk, 0), (Strip::Glitch, 9), (Strip::Grin, 0), (Strip::Grin, 15)]
            {
                let (x, y) = eyes(&cell(strip, index), CELL_WIDTH);
                assert!(
                    (x - life::EYES.0).abs() < 1.5 && (y - life::EYES.1).abs() < 1.5,
                    "{strip:?} {index} : ({x}, {y})"
                );
            }
            // le glitch finit sur la fin de son arrivée, à quelques pixels près ; son sourire aussi
            let end = solid(&cell(Strip::Arrive, 13), CELL_WIDTH);
            for (strip, index, most) in [(Strip::Glitch, 9, 0.02), (Strip::Grin, 0, 0.08)] {
                let differ = apart(&solid(&cell(strip, index), CELL_WIDTH), &end, 0);
                assert!((differ as f64) < most * end.len() as f64, "{strip:?} {index} : {differ}");
            }

            // sa marche : sur place. Le pied posé ne bouge pas pendant que l'autre se lève
            let (left, right) = (0..145, 145..CELL_WIDTH);
            for index in 1..=5 {
                let (x, _) = foot(&cell(Strip::Walk, index), right.clone());
                assert!((164.0..=166.5).contains(&x), "dessin {index} : pied droit en {x}");
            }
            for index in 7..=11 {
                let (x, _) = foot(&cell(Strip::Walk, index), left.clone());
                assert!((127.0..=130.0).contains(&x), "dessin {index} : pied gauche en {x}");
            }
            // un pas : l'écart de ses pieds quand tous deux touchent le sol, aux mêmes places aux
            // dessins 0 et 6 (le pied levé retombe là d'où il est parti)
            for index in [0, 6] {
                let contact = cell(Strip::Walk, index);
                let ((lx, ly), (rx, ry)) = (foot(&contact, left.clone()), foot(&contact, right.clone()));
                assert_eq!((lx, ly, rx, ry), (126.5, 363, 168.0, 362), "dessin {index}");
                assert_eq!(rx - lx, life::WALK_STEP);
            }
            // elle regarde vers la gauche : dans le masque vert de son visage, son œil gauche (le
            // plus loin, en trois quarts) est plus petit que l'autre et collé au bord du masque
            let pixels = cell(Strip::Walk, 0);
            let (mut mask, mut near, mut far) = (Vec::new(), Vec::new(), Vec::new());
            for y in 110..135 {
                for x in 110..160 {
                    let p = &pixels[((y * CELL_WIDTH + x) * 4) as usize..][..4];
                    if p[3] > 200 && p[1] > 150 && p[0] < 140 && p[2] < 190 {
                        mask.push(x);
                    }
                    if p[3] > 200 && p[2] > 150 && p[0] < 120 && i32::from(p[2]) > i32::from(p[1]) + 20 {
                        if x < 132 { far.push(x) } else { near.push(x) }
                    }
                }
            }
            let (left, right) = (mask.iter().min().copied().unwrap(), mask.iter().max().copied().unwrap());
            let (far_edge, near_edge) =
                (far.iter().min().copied().unwrap(), near.iter().max().copied().unwrap());
            assert!(far.len() < near.len(), "son œil gauche {} px, le droit {} px", far.len(), near.len());
            assert!(
                far_edge - left < right - near_edge,
                "son œil gauche à {} px du bord du masque, le droit à {} px",
                far_edge - left,
                right - near_edge
            );
            assert_eq!(life::FACING, Facing::Left);

            // tenue en l'air : la mèche commune à ses 24 dessins, en haut
            let all: Vec<_> = (0..Strip::Dangle.count())
                .map(|index| solid(&cell(Strip::Dangle, index), CELL_WIDTH))
                .collect();
            let common: Vec<(i32, i32)> = all[0]
                .iter()
                .filter(|&&(x, y)| (20..41).contains(&y) && all.iter().all(|cells| cells.contains(&(x, y))))
                .cloned()
                .collect();
            let n = common.len() as f32;
            let grip = (
                common.iter().map(|&(x, _)| x as f32).sum::<f32>() / n,
                common.iter().map(|&(_, y)| y as f32).sum::<f32>() / n,
            );
            assert_eq!(common.len(), 119);
            assert!((grip.0 - life::GRIP.0).abs() < 0.1 && (grip.1 - life::GRIP.1).abs() < 0.1, "{grip:?}");
            assert_eq!(common.iter().map(|&(_, y)| y).min(), Some(28));
            // sept dessins identiques à d'autres
            for (a, b) in [(0, 12), (4, 16), (5, 17), (6, 18), (8, 20), (9, 21), (11, 23)] {
                assert_eq!(cell(Strip::Dangle, a), cell(Strip::Dangle, b), "{a} et {b}");
            }

            // son éclat assise : la même case large que son arrivée, finissant sur son dessin 0
            let perched = super::super::perch::load_from(&dir).expect("sa pose assise");
            let glitch = perched.extra(perch::Strip::PerchGlitch).expect("son éclat");
            let last =
                solid(&perch::cell_pixels(perch::Strip::PerchGlitch, &glitch.rgba, 9).unwrap(), perch::WIDE);
            let seated = solid(
                &perch::cell_pixels(perch::Strip::Perch, &perched.get(perch::Strip::Perch).rgba, 0).unwrap(),
                perch::NARROW,
            );
            let at = |dx: i32| apart(&last, &seated, dx);
            let shift = perch::WIDE_SHIFT as i32;
            assert!(
                at(shift) < at(shift - 6) && at(shift) < at(shift + 6),
                "{} {} {}",
                at(shift - 6),
                at(shift),
                at(shift + 6)
            );
            assert!((at(shift) as f64) < 0.15 * last.len() as f64, "{}", at(shift));
            // ses clignements glitchés : chaque case la plus proche du dessin qu'elle remplace
            let closest = |pixels: &[u8], width: u32, of: &dyn Fn(u32) -> Vec<u8>, count: u32| {
                let cells = solid(pixels, width);
                (0..count).min_by_key(|&index| apart(&cells, &solid(&of(index), width), 0)).unwrap()
            };
            let glitchy = perched.extra(perch::Strip::PerchBlinkGlitch).expect("son clignement glitché");
            let sitting = |index| {
                perch::cell_pixels(perch::Strip::Perch, &perched.get(perch::Strip::Perch).rgba, index)
                    .unwrap()
            };
            for index in 0..8 {
                let pixels =
                    perch::cell_pixels(perch::Strip::PerchBlinkGlitch, &glitchy.rgba, index).unwrap();
                assert_eq!(
                    closest(&pixels, perch::NARROW, &sitting, 60),
                    perch::BLINK_FROM + index,
                    "assise, case {index}"
                );
            }
            let standing = super::super::stand::load_from(&dir).expect("sa pose debout");
            let glitchy = standing.extra(stand::Strip::StandBlinkGlitch).expect("son clignement glitché");
            let idle = |index| {
                stand::cell_pixels(stand::Strip::Stand, &standing.get(stand::Strip::Stand).rgba, index)
                    .unwrap()
            };
            for index in 0..8 {
                let pixels =
                    stand::cell_pixels(stand::Strip::StandBlinkGlitch, &glitchy.rgba, index).unwrap();
                assert_eq!(
                    closest(&pixels, stand::CELL_WIDTH, &idle, 60),
                    stand::BLINK_FROM + index,
                    "debout, case {index}"
                );
            }

            // leurs masques de clic : sur elle, pas dans le coin
            for strip in Strip::MOVES {
                let mask = sheets.mask(strip).expect("là");
                assert!(
                    mask.hit(capri_core::Vec2::new(life::EYES.0 / 240.0, life::EYES.1 / 384.0)),
                    "{strip:?}"
                );
                assert!(!mask.hit(capri_core::Vec2::new(2.0 / 240.0, 380.0 / 384.0)), "{strip:?}");
            }
        }
    }

    /// Ses planches de repos : leurs en-têtes, et les mesures de `capri_core::sheets::lie` et
    /// `sheets::life` sur les vraies images, si `tools/fetch-assets.sh` les a téléchargées (rien
    /// n'est téléchargé ici).
    mod resting {
        use std::collections::HashSet;
        use std::path::Path;

        use capri_core::sheets::{lie, life};

        use super::super::rest::{self, Lying, Napping};
        use super::directory;

        /// Une bande d'essai de la taille donnée, transparente.
        fn write(dir: &Path, file: &str, (width, height): (u32, u32)) {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            image::RgbaImage::new(width, height).save(path).unwrap();
        }

        #[test]
        fn only_their_headers_say_whether_she_can_rest() {
            let dir = directory("repos");
            assert!(!rest::present_in::<Lying>(&dir) && !rest::present_in::<Napping>(&dir), "aucune");
            for strip in lie::Strip::ALL {
                write(&dir, &format!("{}/{}", lie::DIR, strip.file()), strip.strip_size());
            }
            assert!(rest::present_in::<Lying>(&dir));
            // une d'une autre taille, une illisible : non
            write(&dir, &format!("{}/{}", lie::DIR, lie::Strip::LieLeave.file()), (440, 250));
            assert!(!rest::present_in::<Lying>(&dir));
            std::fs::write(dir.join(lie::DIR).join(lie::Strip::LieLeave.file()), b"pas une image").unwrap();
            assert!(!rest::present_in::<Lying>(&dir));
            // son sommeil debout : les deux
            write(
                &dir,
                &format!("{}/{}", life::DIR, life::Strip::Sleep.file()),
                life::Strip::Sleep.strip_size(),
            );
            assert!(!rest::present_in::<Napping>(&dir), "il manque son réveil");
            write(
                &dir,
                &format!("{}/{}", life::DIR, life::Strip::Wake.file()),
                life::Strip::Wake.strip_size(),
            );
            assert!(rest::present_in::<Napping>(&dir));
            let _ = std::fs::remove_dir_all(&dir);
        }

        /// Une case d'une bande : ses pixels.
        fn cell(strip: &image::RgbaImage, width: u32, index: u32) -> image::RgbaImage {
            image::imageops::crop_imm(strip, index * width, 0, width, strip.height()).to_image()
        }

        /// Ses pixels pleins (alpha > 96).
        fn solid(cell: &image::RgbaImage) -> HashSet<(i32, i32)> {
            cell.enumerate_pixels()
                .filter(|(_, _, p)| p[3] > 96)
                .map(|(x, y, _)| (x as i32, y as i32))
                .collect()
        }

        /// Combien de pixels pleins diffèrent entre `a` et `b` décalé de (`dx`, `dy`).
        fn apart(a: &HashSet<(i32, i32)>, b: &HashSet<(i32, i32)>, (dx, dy): (i32, i32)) -> usize {
            let moved: HashSet<(i32, i32)> = b.iter().map(|&(x, y)| (x + dx, y + dy)).collect();
            a.symmetric_difference(&moved).count()
        }

        /// Le centre du masque vert de ses yeux, dans le rectangle donné.
        fn eyes(cell: &image::RgbaImage, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> (f32, f32) {
            let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
            for (x, y, p) in cell.enumerate_pixels() {
                if (x0..x1).contains(&x)
                    && (y0..y1).contains(&y)
                    && p[3] > 200
                    && p[1] > 150
                    && p[0] < 140
                    && p[2] < 190
                {
                    (sx, sy, n) = (sx + x as f32, sy + y as f32, n + 1.0);
                }
            }
            (sx / n, sy / n)
        }

        #[test]
        fn the_real_lying_sheets_match_their_measures_when_present() {
            let Some(dir) = super::super::assets_dir() else { return };
            if !rest::present_in::<Lying>(&dir) {
                return;
            }
            let read =
                |strip: lie::Strip| image::open(dir.join(lie::DIR).join(strip.file())).unwrap().into_rgba8();
            let (lying, talk, sleep, blink) = (
                read(lie::Strip::Lie),
                read(lie::Strip::LieTalk),
                read(lie::Strip::LieSleep),
                read(lie::Strip::LieBlink),
            );
            let (glitch, leave) = (read(lie::Strip::LieGlitch), read(lie::Strip::LieLeave));
            // sa place dans la case : l'union de ses boucles et de son clignement, alpha non nul
            let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
            for (strip, image) in [
                (lie::Strip::Lie, &lying),
                (lie::Strip::LieTalk, &talk),
                (lie::Strip::LieSleep, &sleep),
                (lie::Strip::LieBlink, &blink),
            ] {
                for index in 0..strip.count() {
                    for (x, y, p) in cell(image, lie::NARROW, index).enumerate_pixels() {
                        if p[3] > 0 {
                            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                        }
                    }
                }
            }
            assert_eq!((x0, x1 + 1), lie::SPAN);
            assert_eq!((y0, y1 + 1), (lie::TOP, lie::BOTTOM));
            // le bord : le trait où son départ s'efface (ses quatre dernières cases), autour de SEAT_Y
            for index in 8..12 {
                let last = cell(&leave, lie::WIDE, index);
                let rows: Vec<u32> =
                    last.enumerate_pixels().filter(|(_, _, p)| p[3] > 0).map(|(_, y, _)| y).collect();
                assert!(rows.iter().all(|&y| (141..=144).contains(&y)), "départ, case {index}");
                assert!((141..=144).contains(&lie::SEAT_Y));
            }
            // le dessous de ses hanches sur le bord, dans ses trois boucles (plus loin, ses jambes
            // pendent : à partir de la colonne 295 à 309 selon le dessin)
            for (image, index) in [(&lying, 0), (&lying, 24), (&lying, 30), (&talk, 14), (&sleep, 20)] {
                let drawing = cell(image, lie::NARROW, index);
                for x in 284..=293 {
                    let bottom =
                        (0..lie::CELL_HEIGHT).rev().find(|&y| drawing.get_pixel(x, y)[3] > 96).unwrap();
                    assert!((139..=143).contains(&bottom), "dessin {index}, colonne {x} : {bottom}");
                }
                // son épaule : là où le dessous de son torse, et non ses cheveux, est le plus bas
                let shoulder = (120..170)
                    .find(|&x| {
                        (0..lie::CELL_HEIGHT)
                            .rev()
                            .find(|&y| drawing.get_pixel(x, y)[3] > 96)
                            .is_some_and(|y| y <= 145)
                    })
                    .unwrap();
                assert!(
                    (lie::SHOULDER..=lie::SHOULDER + 1).contains(&shoulder),
                    "dessin {index} : {shoulder}"
                );
            }
            // sa hanche est au bout de ce qui repose sur le bord, là où ses jambes commencent à pendre
            const { assert!(lie::HIP > 294.0 && lie::HIP < 309.0) };
            // chacun des 60 dessins de sa boucle et de sa parole est montré : aucun n'est décalé de ses
            // voisins là où son torse repose sur le bord
            for image in [&lying, &talk] {
                let cells: Vec<Vec<u8>> =
                    (0..60).map(|index| cell(image, lie::NARROW, index).into_raw()).collect();
                let rows = lie::SEAT_Y - 22..lie::SEAT_Y + 4;
                let shifted = super::shifted_neighbours(&cells, (lie::NARROW, lie::CELL_HEIGHT), rows);
                assert!(shifted.is_empty(), "{shifted:?}");
            }
            // sa parole : la même silhouette que sa boucle, dessin pour dessin
            for index in [0, 13, 31, 47] {
                assert_eq!(
                    solid(&cell(&talk, lie::NARROW, index)),
                    solid(&cell(&lying, lie::NARROW, index)),
                    "dessin {index}"
                );
            }
            // son clignement : chaque case la plus proche des dessins 28 à 35 de sa boucle
            let loop_cells: Vec<HashSet<(i32, i32)>> =
                (0..60).map(|index| solid(&cell(&lying, lie::NARROW, index))).collect();
            for index in 0..8 {
                let cells = solid(&cell(&blink, lie::NARROW, index));
                let closest =
                    (0..60).min_by_key(|&drawing| apart(&cells, &loop_cells[drawing], (0, 0))).unwrap();
                assert_eq!(closest as u32, lie::BLINK_FROM + index, "clignement, case {index}");
            }
            // les cases larges : le même dessin, décalé de WIDE_SHIFT (la fin de son éclat, le début
            // de son départ, au plus près du dessin 0 de sa boucle)
            for (image, index) in [(&glitch, 9), (&leave, 0)] {
                let wide = solid(&cell(image, lie::WIDE, index));
                let best = (28..=40)
                    .flat_map(|dx| (-2..=2).map(move |dy| (dx, dy)))
                    .min_by_key(|&offset| apart(&wide, &loop_cells[0], offset))
                    .unwrap();
                assert!((best.0 - lie::WIDE_SHIFT as i32).abs() <= 1 && best.1.abs() <= 1, "{best:?}");
            }
            // son sommeil, un dessin sur trois : deux dessins montrés voisins diffèrent moins que deux
            // dessins voisins de sa boucle éveillée telle qu'elle était montrée jusqu'au 29 novembre
            // 2026, un sur deux ; plus que ceux de sa boucle éveillée montrée en entier aujourd'hui
            // (voir `lie`) : endormie, elle respire un peu moins fluide qu'éveillée, et coûte moins
            let shown = |image: &image::RgbaImage, step: usize| -> Vec<HashSet<(i32, i32)>> {
                (0..60).step_by(step).map(|index| solid(&cell(image, lie::NARROW, index as u32))).collect()
            };
            let most = |drawings: &[HashSet<(i32, i32)>]| {
                (0..drawings.len())
                    .map(|i| {
                        let (a, b) = (&drawings[i], &drawings[(i + 1) % drawings.len()]);
                        apart(a, b, (0, 0)) as f64 / a.len() as f64
                    })
                    .fold(0.0, f64::max)
            };
            let asleep = most(&shown(&sleep, lie::Strip::LieSleep.step() as usize));
            let (before, awake) =
                (most(&shown(&lying, 2)), most(&shown(&lying, lie::Strip::Lie.step() as usize)));
            assert!(asleep < before && asleep < 0.04, "endormie {asleep}, éveillée un sur deux {before}");
            assert!(awake < asleep && awake < 0.025, "éveillée {awake}, endormie {asleep}");
            // ses yeux, à la même place dans sa boucle et son sommeil (le haut de son visage)
            let (ex, ey) = eyes(&cell(&lying, lie::NARROW, 0), (110, 70, 150, 105));
            assert!((ex - 133.5).abs() < 1.0 && (ey - 89.2).abs() < 1.0, "({ex}, {ey})");
            // (le lot 15) le vert autour de son œil : dans sa boucle, son clignement et sa parole,
            // exactement la boîte mesurée ; au-dessus de leur haut, rien de vert (ses jambes, à droite,
            // ne montent pas si haut) : ses cheveux seulement, là où on la caresse
            let (mut found, mut hair) = (None, None);
            for (strip, image) in
                [(lie::Strip::Lie, &lying), (lie::Strip::LieBlink, &blink), (lie::Strip::LieTalk, &talk)]
            {
                for index in 0..strip.count() {
                    let drawing = cell(image, lie::NARROW, index);
                    let right = lie::HIP as u32;
                    hair = super::hair_box(hair, drawing.as_raw(), lie::NARROW, lie::EYES.0.1, right);
                    found = super::eye_box(found, drawing.as_raw(), lie::NARROW, (110..150, 70..105));
                    let above = super::green_above(drawing.as_raw(), lie::NARROW, lie::EYES.0.1);
                    assert_eq!(above, 0, "{strip:?} {index} : du vert au-dessus de ses yeux");
                    // au-dessus de ses yeux : ses cheveux (et leur halo), jusqu'à la colonne 194 ; à droite
                    // de sa hanche, rien que le halo de son genou replié (alpha sous 16, aux lignes 79 et
                    // 80 : il commence à la ligne de ses yeux), que sa zone laisse de côté
                    for (x, y, p) in
                        drawing.enumerate_pixels().filter(|(_, y, p)| *y < lie::EYES.0.1 && p[3] > 0)
                    {
                        let hair = x <= 194;
                        let knee = x as f32 > lie::HIP && p[3] < 16;
                        assert!(hair || knee, "{strip:?} {index} : ({x}, {y}), alpha {}", p[3]);
                    }
                }
            }
            assert_eq!(found, Some(lie::EYES), "ses yeux");
            assert_eq!(hair, Some(lie::HAIR), "ses cheveux au-dessus de ses yeux, à gauche de sa hanche");
            // le plus fermé de son clignement
            let cells: Vec<Vec<u8>> =
                (0..8).map(|index| cell(&blink, lie::NARROW, index).into_raw()).collect();
            let (covers, still) = super::closest_of(&cells, lie::NARROW, lie::EYES, lie::CLOSEST)
                .unwrap_or_else(|what| panic!("son clignement allongée : {what}"));
            assert_eq!(covers, [6, 102, 102, 102, 102, 102, 103, 4], "mesuré le 1er décembre 2026");
            assert_eq!(&still[1..=6], [115, 3, 5, 7, 8, 120], "mesuré le 1er décembre 2026");
        }

        #[test]
        fn the_real_nap_matches_its_measures_when_present() {
            let Some(dir) = super::super::assets_dir() else { return };
            let arrive = dir.join(life::DIR).join(life::Strip::Arrive.file());
            if !rest::present_in::<Napping>(&dir) || !arrive.is_file() {
                return;
            }
            let read = |strip: life::Strip| {
                image::open(dir.join(life::DIR).join(strip.file())).unwrap().into_rgba8()
            };
            let (sleep, wake, arrive) =
                (read(life::Strip::Sleep), read(life::Strip::Wake), read(life::Strip::Arrive));
            // son réveil finit sur la fin de son arrivée : ses yeux au même endroit, à un dixième près
            let end = cell(&wake, life::CELL_WIDTH, life::Strip::Wake.count() - 1);
            let arrived = cell(&arrive, life::CELL_WIDTH, life::Strip::Arrive.count() - 1);
            let (ex, ey) = eyes(&end, (0, 90, life::CELL_WIDTH, 140));
            assert!((ex - life::EYES.0).abs() < 0.2 && (ey - life::EYES.1).abs() < 0.2, "({ex}, {ey})");
            let (a, b) = (solid(&end), solid(&arrived));
            assert!((apart(&a, &b, (0, 0)) as f64) < 0.03 * b.len() as f64);
            // endormie, roulée dans ses cheveux, elle flotte un peu au-dessus de ses pieds debout
            for index in 0..life::Strip::Sleep.count() {
                let drawing = cell(&sleep, life::CELL_WIDTH, index);
                let lowest = (0..384)
                    .rev()
                    .find(|&y| (0..life::CELL_WIDTH).any(|x| drawing.get_pixel(x, y)[3] > 96))
                    .unwrap();
                assert_eq!(lowest, 354, "dessin {index}");
            }
        }
    }
}
