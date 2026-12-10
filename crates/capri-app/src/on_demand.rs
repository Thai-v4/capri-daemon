//! Des planches chargées à la demande, pour ce qu'elle ne fait qu'une petite partie du temps (se
//! reposer : sa pose allongée, son sommeil debout ; plus tard, d'autres jeux). Elles ne sont pas
//! gardées sur la carte graphique en permanence.
//!
//! **Au lancement**, seuls leurs en-têtes sont lus (`assets::rest`) : de quoi savoir si elle
//! pourra s'en servir, sans rien décoder. Quand elle en veut (`capri_core::look::Look::wants`) :
//! - un thread (« capri-repos ») lit chaque planche, la décode, en range les dessins montrés en
//!   grille (`Shown::pack_strip_owned` : dans la bande même quand elle les garde tous, sans seconde
//!   allocation de sa taille ; sinon une grille plus petite, à part), les prémultiplie, et la passe
//!   à la boucle, puis attend qu'elle l'ait confiée et lâchée avant de lire la suivante : **une seule
//!   grande planche en mémoire à la fois** (sa boucle allongée et sa parole pèsent 22,3 Mo chacune,
//!   et l'allocateur garde en réserve ce qui a été tenu en même temps) ; il fait aussi leurs masques
//!   de clic (l'union de leurs dessins), puis s'arrête ;
//! - la boucle confie chaque grille à la carte graphique dès qu'elle arrive (une toile neuve,
//!   peinte en place : une copie en mémoire, sans attendre), **sans jamais attendre le thread** ; la
//!   dernière arrivée, elle donne ses masques à son dessin, qui peut alors s'en servir.
//!
//! **Quand elle n'en veut plus** depuis [`KEEP`], ses textures sont lâchées, et la carte graphique
//! les rend tout de suite (`Renderer::settle`), même si plus rien ne se dessine ensuite.
//!
//! **Le repli** : une planche absente, illisible, d'une autre taille (le fichier a pu changer
//! depuis le lancement), ou refusée par la carte graphique, et tout ce qui a été confié est lâché,
//! une ligne au journal (le nom du fichier et des nombres) ; elle s'en passe jusqu'à son prochain
//! lancement. Jamais une panne.
//!
//! **Un seul chargement à la fois, tous jeux confondus** ([`LOADING`]) : chaque thread tient un verrou
//! commun le temps de lire, décoder, serrer une planche et attendre que la boucle l'ait confiée et
//! lâchée ; un autre jeu voulu en même temps attend son tour sur son thread. La boucle ne prend jamais
//! ce verrou : elle n'attend jamais.
//!
//! **Pour un autre jeu** : un type qui décrit ses planches ([`Kind`] : leurs fichiers, leurs
//! grilles montrées, les masques auxquels chacune s'ajoute), et un `OnDemand` de plus.
//!
//! **Ses deux côtés** (le lot 7) : un `OnDemand` charge un jeu d'un côté ([`OnDemand::sided`]). De son
//! côté tourné, il lit les planches `_flipped` de son artiste et **retourne chacune de leurs cases**
//! (`sheets::mirror_cells`), juste après les avoir décodées, avant d'en faire ses masques et sa
//! grille : la carte graphique reçoit son vrai dessin tourné, et rien ne change au rendu. C'est le seul
//! miroir de l'app, et il ne lit jamais que des planches `_flipped`. Ses planches assises ordinaires,
//! confiées au lancement, y entrent déjà là ([`OnDemand::ready`]) : lâchées quand elle n'en veut plus,
//! elles se rechargent de même. Les planches qu'il lit peuvent être choisies au lancement
//! ([`OnDemand::sided`] : sa pose assise tournée n'a ses planches facultatives que si l'ordinaire les
//! a).

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use capri_core::AlphaMask;
use capri_core::sheets::{self, Aspect, Shown};
use capri_render::ImageId;

use crate::intro_view::Canvas;

/// Un seul chargement à la fois, tous jeux confondus (voir le module) : jamais deux grandes planches
/// décodées en mémoire en même temps. Seuls les threads de chargement le prennent.
static LOADING: Mutex<()> = Mutex::new(());

/// Combien de planches sont décodées et pas encore confiées, au plus (pour les essais).
#[cfg(test)]
static IN_FLIGHT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
static MOST_IN_FLIGHT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Une planche en route, pour les essais : comptée tant qu'elle n'est pas confiée.
struct InFlight;

impl InFlight {
    fn new() -> Self {
        #[cfg(test)]
        {
            use std::sync::atomic::Ordering::SeqCst;
            let now = IN_FLIGHT.fetch_add(1, SeqCst) + 1;
            MOST_IN_FLIGHT.fetch_max(now, SeqCst);
        }
        InFlight
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        #[cfg(test)]
        IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Le nom d'un jeu pour le journal, sans rien allouer : « pose assise », ou « pose assise, de son
/// côté tourné ».
#[derive(Clone, Copy)]
struct Named(&'static str, Aspect);

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.1 {
            Aspect::Ordinary => f.write_str(self.0),
            Aspect::Turned => write!(f, "{}, de son côté tourné", self.0),
        }
    }
}

/// Ses planches sont gardées tant de temps après qu'elle n'en veut plus : une minute (elle se
/// rassoit puis se rallonge, la carte graphique ne recommence pas tout).
pub const KEEP: Duration = Duration::from_secs(60);

/// Un jeu de planches chargé à la demande.
pub trait Kind: 'static {
    /// Une de ses planches.
    type Strip: Copy + PartialEq + Send + 'static;
    /// Ses masques de clic, faits sur le thread.
    type Masks: Send + 'static;
    /// Pour le journal : « pose allongée ».
    const NAME: &'static str;
    /// La taille des cases de chacun de ses masques de clic.
    const MASKS: &'static [(u32, u32)];
    /// Ses planches, toutes nécessaires, dans l'ordre où elles sont lues.
    fn strips() -> &'static [Self::Strip];
    /// Son fichier, dans le dossier des images (`capri/laydown/laydown.png`).
    fn file(strip: Self::Strip) -> String;
    /// Ses dessins montrés, serrés dans la grille confiée à la carte graphique.
    fn shown(strip: Self::Strip) -> Shown;
    /// Le masque de clic (un indice de [`Kind::MASKS`]) auquel s'ajoutent ses dessins, s'il y en a un.
    fn mask(strip: Self::Strip) -> Option<usize>;
    /// Ses masques, faits.
    fn masks(masks: Vec<AlphaMask>) -> Self::Masks;
}

/// Ce que le thread passe à la boucle.
enum Loaded<K: Kind> {
    /// Une planche, en grille, prémultipliée.
    Grid { strip: K::Strip, size: (u32, u32), pixels: Vec<u8> },
    /// Toutes là : leurs masques de clic.
    Done(K::Masks),
    /// Une planche manque, est illisible, ou n'a pas la bonne taille : pour le journal.
    Failed(String),
}

enum State<K: Kind, Id> {
    /// Ses planches manquaient au lancement, ou un chargement a échoué : jamais.
    Never,
    /// Rien de chargé.
    Idle,
    /// Le thread les prépare (et attend `done` avant chaque planche) ; celles déjà confiées.
    Loading { from: Receiver<Loaded<K>>, done: SyncSender<()>, ids: Vec<(K::Strip, Id)>, started: Instant },
    /// Toutes confiées ; depuis quand elle n'en veut plus.
    Ready { ids: Vec<(K::Strip, Id)>, unwanted: Option<Instant> },
}

/// Ce qui vient de changer, à dire à son dessin.
pub enum Change<M> {
    Nothing,
    /// Toutes confiées : leurs masques de clic.
    Dressed(M),
    /// Lâchées.
    Undressed,
    /// Un chargement a échoué : elle s'en passe jusqu'à son prochain lancement.
    Failed,
}

/// Un jeu de planches chargé à la demande, confié à une carte graphique dont les images portent
/// des numéros `Id` (ceux de `capri-render`, ou d'une fausse dans les essais).
pub struct OnDemand<K: Kind, Id: Copy = ImageId> {
    state: State<K, Id>,
    /// Le dossier des images, où ses planches étaient au lancement.
    dir: PathBuf,
    /// De quel côté : l'ordinaire, ou ses planches `_flipped` retournées.
    aspect: Aspect,
    /// Ses planches, toutes nécessaires, dans l'ordre où elles sont lues.
    strips: Vec<K::Strip>,
}

impl<K: Kind, Id: Copy> OnDemand<K, Id> {
    /// `dir` : le dossier des images, si ses planches y sont (leurs en-têtes, lus au lancement) ;
    /// `None` : jamais.
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self::sided(dir, Aspect::Ordinary, K::strips().to_vec())
    }

    /// [`OnDemand::new`], de son côté `aspect`, ses planches étant `strips` (toutes nécessaires).
    pub fn sided(dir: Option<PathBuf>, aspect: Aspect, strips: Vec<K::Strip>) -> Self {
        match dir {
            Some(dir) => Self { state: State::Idle, dir, aspect, strips },
            None => Self { state: State::Never, dir: PathBuf::new(), aspect, strips },
        }
    }

    /// Un jeu déjà confié (au lancement : `ids`, une image par planche de `strips`), pris dans le
    /// dossier `dir` : là tout de suite, lâché comme les autres quand elle n'en veut plus, et rechargé de
    /// même quand elle en veut de nouveau.
    pub fn ready(dir: PathBuf, aspect: Aspect, strips: Vec<K::Strip>, ids: Vec<(K::Strip, Id)>) -> Self {
        Self { state: State::Ready { ids, unwanted: None }, dir, aspect, strips }
    }

    /// Pour le journal : « pose assise », ou « pose assise, de son côté tourné ».
    fn name(&self) -> Named {
        Named(K::NAME, self.aspect)
    }

    /// Ses planches sont-elles toutes confiées (pour les essais) ?
    #[cfg(test)]
    pub fn is_ready(&self) -> bool {
        matches!(self.state, State::Ready { .. })
    }

    /// Ses planches sont-elles là, et rien n'a échoué (pour les essais) ?
    #[cfg(test)]
    pub fn is_available(&self) -> bool {
        !matches!(self.state, State::Never)
    }

    /// L'image confiée pour cette planche, une fois toutes confiées.
    pub fn image(&self, strip: K::Strip) -> Option<Id> {
        match &self.state {
            State::Ready { ids, .. } => {
                ids.iter().find(|(confided, _)| *confided == strip).map(|&(_, id)| id)
            }
            State::Never | State::Idle | State::Loading { .. } => None,
        }
    }

    /// Le thread est-il en route (pour les essais) ?
    #[cfg(test)]
    pub fn is_loading(&self) -> bool {
        matches!(self.state, State::Loading { .. })
    }

    /// Un pas, à l'instant `now` : `wanted`, en veut-elle maintenant ? Commence le chargement,
    /// confie ce qui est prêt à la carte graphique `gpu`, ou lâche tout. Ne bloque jamais sur le
    /// thread.
    pub fn step(&mut self, wanted: bool, now: Instant, gpu: &mut impl Canvas<Id = Id>) -> Change<K::Masks> {
        let name = self.name();
        match &mut self.state {
            State::Never => Change::Nothing,
            State::Idle if !wanted => Change::Nothing,
            State::Idle => match spawn::<K>(self.dir.clone(), self.aspect, self.strips.clone()) {
                Ok((from, done)) => {
                    log::debug!("{name} : chargement");
                    self.state = State::Loading { from, done, ids: Vec::new(), started: now };
                    Change::Nothing
                }
                Err(err) => self.fail(&format!("pas de thread pour les lire ({err})"), gpu),
            },
            State::Loading { from, done, ids, started } => loop {
                match from.try_recv() {
                    Ok(Loaded::Grid { strip, size, pixels }) => {
                        let confided = gpu.create(size).and_then(|id| {
                            ids.push((strip, id));
                            gpu.paint(id, &pixels)
                        });
                        // la grille lâchée, puis le thread prévenu qu'il peut lire la suivante :
                        // jamais deux grandes planches en mémoire à la fois
                        drop(pixels);
                        if let Err(err) = confided {
                            return self.fail(&format!("refusée par la carte graphique ({err})"), gpu);
                        }
                        let _ = done.try_send(());
                    }
                    Ok(Loaded::Done(masks)) => {
                        let bytes: u64 = self
                            .strips
                            .iter()
                            .map(|&strip| {
                                let (w, h) = K::shown(strip).grid_size();
                                u64::from(w) * u64::from(h) * 4
                            })
                            .sum();
                        log::info!(
                            "{} : chargée en {} ms, {:.1} Mo de mémoire graphique",
                            name,
                            now.saturating_duration_since(*started).as_millis(),
                            bytes as f64 / 1_000_000.0
                        );
                        let ids = std::mem::take(ids);
                        self.state = State::Ready { ids, unwanted: (!wanted).then_some(now) };
                        return Change::Dressed(masks);
                    }
                    Ok(Loaded::Failed(why)) => return self.fail(&why, gpu),
                    Err(TryRecvError::Empty) => return Change::Nothing,
                    // le thread s'est arrêté sans rien dire
                    Err(TryRecvError::Disconnected) => return self.fail("le thread s'est arrêté", gpu),
                }
            },
            State::Ready { unwanted, .. } if wanted => {
                *unwanted = None;
                Change::Nothing
            }
            State::Ready { ids, unwanted } => {
                let since = *unwanted.get_or_insert(now);
                if now.saturating_duration_since(since) < KEEP {
                    return Change::Nothing;
                }
                for &(_, id) in ids.iter() {
                    gpu.remove(id);
                }
                // rendues tout de suite, même si plus rien ne se dessine ensuite (cachée)
                gpu.settle();
                log::info!("{name} : rendue à la carte graphique");
                self.state = State::Idle;
                Change::Undressed
            }
        }
    }

    /// Le chargement a échoué (`why`, pour le journal) : ce qui a été confié est lâché, et elle
    /// s'en passe jusqu'à son prochain lancement.
    fn fail(&mut self, why: &str, gpu: &mut impl Canvas<Id = Id>) -> Change<K::Masks> {
        if let State::Loading { ids, .. } | State::Ready { ids, .. } = &self.state {
            for &(_, id) in ids {
                gpu.remove(id);
            }
            gpu.settle();
        }
        log::warn!("{} : {why} ; elle s'en passe jusqu'à son prochain lancement", self.name());
        self.state = State::Never;
        Change::Failed
    }
}

/// Lance le thread qui prépare les planches de `K`, prises dans le dossier d'images `dir` : de quoi
/// recevoir ce qu'il prépare, et de quoi lui dire qu'une grille reçue a été confiée et lâchée.
fn spawn<K: Kind>(
    dir: PathBuf,
    aspect: Aspect,
    strips: Vec<K::Strip>,
) -> std::io::Result<(Receiver<Loaded<K>>, SyncSender<()>)> {
    // une place : une grille attend la boucle, pas plus ; et le thread ne lit la planche suivante
    // qu'une fois celle-ci confiée et lâchée (`done`) : une seule grande planche en mémoire à la fois
    let (sender, from) = sync_channel(1);
    let (done, confided) = sync_channel(1);
    std::thread::Builder::new()
        .name("capri-repos".to_owned())
        .spawn(move || prepare::<K>(&dir, aspect, &strips, &sender, &confided))?;
    Ok((from, done))
}

/// Le travail du thread : chaque planche lue, décodée (de son côté tourné, la planche `_flipped`,
/// chacune de ses cases retournée), rangée en grille dans sa bande même (ou serrée à part quand elle
/// ne garde pas tous ses dessins), prémultipliée et passée à la boucle, puis il attend qu'elle l'ait
/// confiée et lâchée avant de lire la suivante ; enfin leurs masques. Il s'arrête à la première
/// planche qui manque, ou dès que plus personne n'attend (la boucle a lâché ses canaux).
fn prepare<K: Kind>(
    dir: &Path,
    aspect: Aspect,
    strips: &[K::Strip],
    sender: &SyncSender<Loaded<K>>,
    confided: &Receiver<()>,
) {
    let mut unions: Vec<Vec<u8>> =
        K::MASKS.iter().map(|&(w, h)| vec![0u8; (w as usize) * (h as usize)]).collect();
    for &strip in strips {
        // son tour : aucun autre jeu ne lit, ne décode ni n'attend qu'une de ses planches soit confiée
        let _turn = LOADING.lock().unwrap_or_else(PoisonError::into_inner);
        let _flight = InFlight::new();
        let file = aspect.file(&K::file(strip));
        let shown = K::shown(strip);
        let mut image = match image::open(dir.join(&file)) {
            Ok(image) => image.into_rgba8(),
            Err(err) => {
                let _ = sender.send(Loaded::Failed(format!("{file} absente ou illisible ({err})")));
                return;
            }
        };
        let (width, height) = image.dimensions();
        // son côté tourné : le vrai dessin de son artiste, chaque case de sa planche `_flipped`
        // retournée (une planche d'une autre taille est refusée plus bas, telle quelle)
        if aspect == Aspect::Turned && shown.strip_size() == (width, height) {
            sheets::mirror_cells(&mut image, width, height, shown.cell().0);
        }
        if shown.strip_size() == (width, height)
            && let Some(index) = K::mask(strip)
            && let (Some(union), Some(&cell)) = (unions.get_mut(index), K::MASKS.get(index))
        {
            accumulate(union, cell, &image, shown);
        }
        // rangée dans la bande même quand elle garde tous ses dessins : aucune seconde allocation
        let mut pixels = match shown.pack_strip_owned(width, height, image.into_raw()) {
            Ok(pixels) => pixels,
            Err(wrong) => {
                let (w, h) = wrong.expected;
                let _ = sender
                    .send(Loaded::Failed(format!("{file} mesure {width} × {height} au lieu de {w} × {h}")));
                return;
            }
        };
        capri_render::premultiply_in_place(&mut pixels);
        if sender.send(Loaded::Grid { strip, size: shown.grid_size(), pixels }).is_err() {
            return;
        }
        // confiée et lâchée par la boucle (ou elle n'attend plus rien) : le tour d'un autre
        if confided.recv().is_err() {
            return;
        }
    }
    // toutes confiées : ses masques
    let masks = unions
        .iter()
        .zip(K::MASKS)
        .map(|(union, &(w, h))| {
            let rgba: Vec<u8> = union.iter().flat_map(|&alpha| [0, 0, 0, alpha]).collect();
            AlphaMask::from_rgba(w, h, &rgba, crate::assets::ALPHA_THRESHOLD, crate::assets::GRAB_MARGIN)
        })
        .collect();
    let _ = sender.send(Loaded::Done(K::masks(masks)));
}

/// Ajoute à `union` (l'alpha d'une case de `cell` pixels) l'alpha de chaque dessin de la bande
/// `strip` (tous, montrés ou non, comme les masques de ses autres poses), si ses cases ont cette
/// taille.
fn accumulate(union: &mut [u8], cell: (u32, u32), strip: &image::RgbaImage, shown: Shown) {
    let (cw, ch) = cell;
    if shown.cell() != cell || union.len() != (cw as usize) * (ch as usize) {
        return;
    }
    for index in 0..shown.drawings() {
        for y in 0..ch {
            for x in 0..cw {
                let alpha = strip.get_pixel(index * cw + x, y)[3];
                let at = &mut union[(y * cw + x) as usize];
                *at = (*at).max(alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use capri_core::sheets::life::{self, Strip};
    use capri_render::RenderError;

    use super::*;
    use crate::on_demand::Kind;

    /// Un petit jeu d'essai : le sommeil et le réveil debout, de vraies tailles, dans un dossier
    /// d'essai.
    struct Nap;

    impl Kind for Nap {
        type Strip = Strip;
        type Masks = Vec<AlphaMask>;
        const NAME: &'static str = "essai";
        const MASKS: &'static [(u32, u32)] = &[(240, 384)];
        fn strips() -> &'static [Strip] {
            &Strip::NAP
        }
        fn file(strip: Strip) -> String {
            format!("{}/{}", life::DIR, strip.file())
        }
        fn shown(strip: Strip) -> Shown {
            life::shown(strip)
        }
        fn mask(strip: Strip) -> Option<usize> {
            (strip == Strip::Sleep).then_some(0)
        }
        fn masks(masks: Vec<AlphaMask>) -> Vec<AlphaMask> {
            masks
        }
    }

    /// Six planches de vraies tailles (celles de sa vie debout, de 240 px), pour un jeu qui en
    /// confie plusieurs, comme sa pose allongée.
    struct Six;

    impl Kind for Six {
        type Strip = Strip;
        type Masks = Vec<AlphaMask>;
        const NAME: &'static str = "essai à six";
        const MASKS: &'static [(u32, u32)] = &[(240, 384)];
        fn strips() -> &'static [Strip] {
            &[Strip::Arrive, Strip::Leave, Strip::Walk, Strip::Glitch, Strip::Sleep, Strip::Wake]
        }
        fn file(strip: Strip) -> String {
            format!("{}/{}", life::DIR, strip.file())
        }
        fn shown(strip: Strip) -> Shown {
            life::shown(strip)
        }
        fn mask(_strip: Strip) -> Option<usize> {
            Some(0)
        }
        fn masks(masks: Vec<AlphaMask>) -> Vec<AlphaMask> {
            masks
        }
    }

    /// Une fausse carte graphique.
    #[derive(Default)]
    struct Fake {
        made: Vec<(u32, u32)>,
        painted: usize,
        removed: Vec<u32>,
        settled: usize,
        refuse: bool,
        /// Elle refuse la grille n° tant (depuis 1), et seulement elle.
        refuse_at: Option<usize>,
        /// Combien de grilles lui ont été demandées.
        asked: usize,
        /// Ce qui lui a été peint, image par image.
        pixels: Vec<(u32, Vec<u8>)>,
    }

    impl Canvas for Fake {
        type Id = u32;
        fn create(&mut self, size: (u32, u32)) -> Result<u32, RenderError> {
            self.asked += 1;
            if self.refuse || self.refuse_at == Some(self.asked) {
                return Err(RenderError::TooLarge { width: size.0, height: size.1, max: 16 });
            }
            self.made.push(size);
            Ok(self.made.len() as u32)
        }
        fn paint(&mut self, id: u32, pixels: &[u8]) -> Result<(), RenderError> {
            assert!(id >= 1 && !pixels.is_empty());
            self.painted += 1;
            self.pixels.push((id, pixels.to_vec()));
            Ok(())
        }
        fn remove(&mut self, id: u32) {
            self.removed.push(id);
        }
        fn settle(&mut self) {
            self.settled += 1;
        }
    }

    /// Un dossier d'essai, retiré à la fin, même en cas d'échec.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("capri-test-a-la-demande-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join(life::DIR)).unwrap();
            Self(dir)
        }

        fn write(&self, strip: Strip, size: (u32, u32)) {
            let mut image = image::RgbaImage::new(size.0, size.1);
            image.put_pixel(5, 5, image::Rgba([255, 0, 0, 255]));
            image.save(self.0.join(life::DIR).join(strip.file())).unwrap();
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Fait des pas jusqu'à ce que quelque chose change (une minute au plus : un garde-fou contre
    /// un blocage, pas une mesure. Les chargements de tous les essais du processus se suivent un à
    /// un, par le verrou commun `LOADING`, et se font en version de débogage : sur un runner chargé
    /// de la CI, cinq secondes n'ont pas suffi le 10 décembre 2026).
    fn until_change<K: Kind<Masks = Vec<AlphaMask>>>(
        demand: &mut OnDemand<K, u32>,
        gpu: &mut Fake,
        now: Instant,
    ) -> Change<Vec<AlphaMask>> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            match demand.step(true, now, gpu) {
                Change::Nothing => {}
                change => return change,
            }
            assert!(Instant::now() < deadline, "rien n'arrive");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn its_sheets_are_loaded_when_wanted_kept_a_while_then_let_go() {
        let scratch = Scratch::new("chargees");
        scratch.write(Strip::Sleep, Strip::Sleep.strip_size());
        scratch.write(Strip::Wake, Strip::Wake.strip_size());
        let mut gpu = Fake::default();
        let mut demand = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        let start = Instant::now();
        // pas voulues : rien
        assert!(matches!(demand.step(false, start, &mut gpu), Change::Nothing));
        assert!(!demand.is_loading());
        // voulues : le thread, puis les deux grilles confiées, et le masque
        let Change::Dressed(masks) = until_change(&mut demand, &mut gpu, start) else {
            panic!("elles devaient être là")
        };
        assert_eq!(gpu.made, [life::shown(Strip::Sleep).grid_size(), life::shown(Strip::Wake).grid_size()]);
        assert_eq!(gpu.painted, 2);
        assert_eq!(masks.len(), 1);
        assert!(
            masks[0].hit(capri_core::Vec2::new(5.5 / 240.0, 5.5 / 384.0)),
            "le point plein de chaque case"
        );
        assert!(demand.image(Strip::Sleep).is_some() && demand.image(Strip::Wake).is_some());
        // plus voulues : gardées un moment, puis lâchées et rendues
        assert!(matches!(demand.step(false, start, &mut gpu), Change::Nothing));
        assert!(matches!(demand.step(false, start + KEEP / 2, &mut gpu), Change::Nothing));
        // voulues de nouveau entre-temps : l'attente repart de zéro
        assert!(matches!(demand.step(true, start + KEEP / 2, &mut gpu), Change::Nothing));
        assert!(matches!(demand.step(false, start + KEEP, &mut gpu), Change::Nothing));
        assert!(gpu.removed.is_empty());
        assert!(matches!(demand.step(false, start + KEEP * 2, &mut gpu), Change::Undressed));
        assert_eq!(gpu.removed.len(), 2);
        assert_eq!(gpu.settled, 1);
        assert!(demand.image(Strip::Sleep).is_none());
    }

    #[test]
    fn a_missing_or_wrong_sheet_or_a_refusal_lets_everything_go_and_never_again() {
        // le réveil absent (disparu depuis le lancement)
        let scratch = Scratch::new("absente");
        scratch.write(Strip::Sleep, Strip::Sleep.strip_size());
        let mut gpu = Fake::default();
        let mut demand = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        let now = Instant::now();
        assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Failed));
        assert_eq!(gpu.removed.len(), gpu.made.len(), "ce qui a été confié est lâché");
        assert!(!demand.is_available());
        // jamais plus, même voulues
        assert!(matches!(demand.step(true, now, &mut gpu), Change::Nothing));
        assert!(!demand.is_loading());
        // d'une autre taille
        scratch.write(Strip::Wake, (100, 100));
        let mut gpu = Fake::default();
        let mut demand = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Failed));
        assert_eq!(gpu.removed.len(), gpu.made.len());
        // illisible
        std::fs::write(scratch.0.join(life::DIR).join(Strip::Wake.file()), b"pas une image").unwrap();
        let mut gpu = Fake::default();
        let mut demand = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Failed));
        assert_eq!(gpu.removed.len(), gpu.made.len());
        // refusées par la carte graphique
        scratch.write(Strip::Wake, Strip::Wake.strip_size());
        let mut gpu = Fake { refuse: true, ..Fake::default() };
        let mut demand = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Failed));
        assert!(gpu.made.is_empty() && gpu.removed.is_empty());
        // absentes au lancement : jamais rien
        let mut demand = OnDemand::<Nap, u32>::new(None);
        assert!(matches!(demand.step(true, now, &mut Fake::default()), Change::Nothing));
        assert!(!demand.is_loading() && !demand.is_available());
    }

    /// Une grille refusée au milieu de son chargement (la 2e, la 4e, la dernière), comme la première
    /// : toutes celles déjà confiées sont lâchées et rendues, aucune n'est montrée, et jamais plus.
    #[test]
    fn a_grid_refused_midway_lets_every_one_confided_go() {
        let scratch = Scratch::new("refus-en-route");
        for &strip in Six::strips() {
            scratch.write(strip, strip.strip_size());
        }
        let now = Instant::now();
        // toutes acceptées : six grilles confiées
        let mut gpu = Fake::default();
        let mut demand = OnDemand::<Six, u32>::new(Some(scratch.0.clone()));
        assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Dressed(_)));
        assert_eq!((gpu.made.len(), gpu.painted, gpu.removed.len()), (6, 6, 0));
        for refused in [1, 2, 4, 6] {
            let mut gpu = Fake { refuse_at: Some(refused), ..Fake::default() };
            let mut demand = OnDemand::<Six, u32>::new(Some(scratch.0.clone()));
            assert!(matches!(until_change(&mut demand, &mut gpu, now), Change::Failed), "la {refused}e");
            assert_eq!(gpu.made.len(), refused - 1, "la {refused}e : celles d'avant confiées");
            let mut removed = gpu.removed.clone();
            removed.sort_unstable();
            assert_eq!(removed, (1..refused as u32).collect::<Vec<_>>(), "la {refused}e : toutes lâchées");
            assert_eq!(gpu.settled, 1, "la {refused}e : rendues tout de suite");
            assert!(Six::strips().iter().all(|&strip| demand.image(strip).is_none()), "la {refused}e");
            // jamais plus, même voulues
            assert!(matches!(demand.step(true, now, &mut gpu), Change::Nothing));
            assert!(!demand.is_loading() && !demand.is_available(), "la {refused}e");
        }
    }

    /// Le lot 7 : de son côté tourné, il lit ses planches `_flipped`, jamais les ordinaires, et retourne
    /// chacune de leurs cases avant d'en faire ses masques et sa grille.
    #[test]
    fn her_turned_side_reads_the_flipped_sheets_and_turns_each_cell_over() {
        let scratch = Scratch::new("tournee");
        let flipped = |strip: Strip| scratch.0.join(life::DIR).join(Aspect::Turned.file(strip.file()));
        for strip in [Strip::Sleep, Strip::Wake] {
            let (w, h) = strip.strip_size();
            let mut image = image::RgbaImage::new(w, h);
            // un pixel plein près du bord gauche de chaque case
            for index in 0..strip.count() {
                image.put_pixel(index * life::CELL_WIDTH + 1, 5, image::Rgba([255, 0, 0, 255]));
            }
            image.save(flipped(strip)).unwrap();
        }
        let now = Instant::now();
        // seulement les ordinaires (absentes ici) ne suffisent pas, ni l'inverse
        let mut gpu = Fake::default();
        let mut ordinary = OnDemand::<Nap, u32>::new(Some(scratch.0.clone()));
        assert!(
            matches!(until_change(&mut ordinary, &mut gpu, now), Change::Failed),
            "pas de planche ordinaire"
        );
        let mut gpu = Fake::default();
        let mut turned =
            OnDemand::<Nap, u32>::sided(Some(scratch.0.clone()), Aspect::Turned, Nap::strips().to_vec());
        let Change::Dressed(masks) = until_change(&mut turned, &mut gpu, now) else { panic!("tournée") };
        assert!(turned.is_ready());
        // retournée : le pixel est près du bord droit de sa case, plus près du gauche
        let uv = |x: f32| capri_core::Vec2::new(x / 240.0, 5.5 / 384.0);
        assert!(masks[0].hit(uv(238.5)), "retournée");
        assert!(!masks[0].hit(uv(1.5)), "telle quelle");
        // ses planches ordinaires là aussi : jamais lues de ce côté (elles n'ont pas ce pixel)
        scratch.write(Strip::Sleep, Strip::Sleep.strip_size());
        scratch.write(Strip::Wake, Strip::Wake.strip_size());
        let mut gpu = Fake::default();
        let mut turned =
            OnDemand::<Nap, u32>::sided(Some(scratch.0.clone()), Aspect::Turned, Nap::strips().to_vec());
        let Change::Dressed(masks) = until_change(&mut turned, &mut gpu, now) else { panic!("tournée") };
        assert!(masks[0].hit(uv(238.5)) && !masks[0].hit(uv(5.5)));
        // une planche tournée d'une autre taille : refusée, et jamais plus
        image::RgbaImage::new(100, 100).save(flipped(Strip::Wake)).unwrap();
        let mut gpu = Fake::default();
        let mut turned =
            OnDemand::<Nap, u32>::sided(Some(scratch.0.clone()), Aspect::Turned, Nap::strips().to_vec());
        assert!(matches!(until_change(&mut turned, &mut gpu, now), Change::Failed));
        assert_eq!(gpu.removed.len(), gpu.made.len());
        assert!(!turned.is_available());
    }

    /// Un jeu confié au lancement (sa pose assise ordinaire) : là tout de suite, lâché `KEEP` après
    /// qu'elle n'en veut plus, puis rechargé de son dossier quand elle en veut de nouveau.
    #[test]
    fn a_set_given_at_launch_is_let_go_when_unwanted_and_loaded_again_when_wanted() {
        let scratch = Scratch::new("au-lancement");
        scratch.write(Strip::Sleep, Strip::Sleep.strip_size());
        scratch.write(Strip::Wake, Strip::Wake.strip_size());
        let mut gpu = Fake::default();
        let ids = vec![(Strip::Sleep, 101), (Strip::Wake, 102)];
        let mut demand =
            OnDemand::<Nap, u32>::ready(scratch.0.clone(), Aspect::Ordinary, Nap::strips().to_vec(), ids);
        assert_eq!((demand.image(Strip::Sleep), demand.image(Strip::Wake)), (Some(101), Some(102)));
        let start = Instant::now();
        assert!(matches!(demand.step(true, start, &mut gpu), Change::Nothing));
        assert!(matches!(demand.step(false, start, &mut gpu), Change::Nothing));
        assert!(matches!(demand.step(false, start + KEEP / 2, &mut gpu), Change::Nothing));
        assert!(matches!(demand.step(false, start + KEEP, &mut gpu), Change::Undressed));
        assert_eq!((gpu.removed.clone(), gpu.settled), (vec![101, 102], 1));
        assert!(demand.image(Strip::Sleep).is_none());
        // voulu de nouveau : rechargé, d'autres images
        let Change::Dressed(_) = until_change(&mut demand, &mut gpu, start + KEEP * 2) else {
            panic!("rechargé")
        };
        assert_eq!(demand.image(Strip::Sleep), Some(1));
    }

    /// Une planche asymétrique, de toutes ses couleurs : chaque pixel porte sa case, sa colonne et sa
    /// ligne, à moitié opaque (sa couleur prémultipliée en dépend).
    fn asymmetric(strip: Strip) -> image::RgbaImage {
        let (w, h) = strip.strip_size();
        image::RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([
                (x / life::CELL_WIDTH * 40) as u8,
                (x % life::CELL_WIDTH) as u8,
                (y % 256) as u8,
                200,
            ])
        })
    }

    /// Ce que la carte graphique doit recevoir d'une bande (ordinaire : telle quelle ; tournée : chaque
    /// case retournée), serrée et prémultipliée.
    fn expected(strip: Strip, image: &image::RgbaImage, turned: bool) -> Vec<u8> {
        let (w, h) = image.dimensions();
        let mut raw = image.clone().into_raw();
        if turned {
            assert!(sheets::mirror_cells(&mut raw, w, h, life::CELL_WIDTH));
        }
        let mut packed = life::shown(strip).pack_strip(w, h, &raw).expect("la bonne taille");
        capri_render::premultiply_in_place(&mut packed);
        packed
    }

    /// Défaut 4 de la relecture : le seul miroir est celui d'une planche `_flipped`. Une planche
    /// ordinaire, relue (sa pose assise lâchée puis rechargée), donne exactement les pixels de son
    /// fichier, jamais retournés ; une planche tournée, ceux de son fichier `_flipped`, chaque case
    /// retournée.
    #[test]
    fn only_a_flipped_sheet_is_ever_mirrored() {
        let scratch = Scratch::new("miroir");
        for strip in [Strip::Sleep, Strip::Wake] {
            asymmetric(strip).save(scratch.0.join(life::DIR).join(strip.file())).unwrap();
            // sa planche tournée : une autre image (sa bande ordinaire retournée, puis décalée d'un cran)
            let mut flipped = asymmetric(strip);
            image::imageops::flip_horizontal_in_place(&mut flipped);
            flipped.pixels_mut().for_each(|p| p.0[2] = p.0[2].wrapping_add(7));
            flipped.save(scratch.0.join(life::DIR).join(Aspect::Turned.file(strip.file()))).unwrap();
        }
        let start = Instant::now();
        // l'ordinaire, donnée au lancement, lâchée, puis rechargée : les pixels de son fichier
        let mut gpu = Fake::default();
        let ids = vec![(Strip::Sleep, 101), (Strip::Wake, 102)];
        let mut ordinary =
            OnDemand::<Nap, u32>::ready(scratch.0.clone(), Aspect::Ordinary, Nap::strips().to_vec(), ids);
        assert!(matches!(ordinary.step(false, start, &mut gpu), Change::Nothing));
        assert!(matches!(ordinary.step(false, start + KEEP, &mut gpu), Change::Undressed));
        let Change::Dressed(_) = until_change(&mut ordinary, &mut gpu, start + KEEP * 2) else {
            panic!("rechargée")
        };
        for (index, strip) in [Strip::Sleep, Strip::Wake].into_iter().enumerate() {
            let file = image::open(scratch.0.join(life::DIR).join(strip.file())).unwrap().into_rgba8();
            assert!(gpu.pixels[index].1 == expected(strip, &file, false), "{strip:?} : telle quelle");
        }
        // la tournée : son fichier `_flipped`, chaque case retournée
        let mut gpu = Fake::default();
        let mut turned =
            OnDemand::<Nap, u32>::sided(Some(scratch.0.clone()), Aspect::Turned, Nap::strips().to_vec());
        let Change::Dressed(_) = until_change(&mut turned, &mut gpu, start) else { panic!("tournée") };
        for (index, strip) in [Strip::Sleep, Strip::Wake].into_iter().enumerate() {
            let path = scratch.0.join(life::DIR).join(Aspect::Turned.file(strip.file()));
            let file = image::open(path).unwrap().into_rgba8();
            assert!(gpu.pixels[index].1 == expected(strip, &file, true), "{strip:?} : retournée");
        }
    }

    /// Décision D de la relecture : un seul chargement à la fois, tous jeux confondus. Trois jeux voulus
    /// en même temps : jamais deux planches décodées et pas encore confiées à la fois ; et la boucle
    /// n'attend jamais (chaque pas rend la main).
    #[test]
    fn one_load_at_a_time_whatever_the_set() {
        let scratch = Scratch::new("un-a-la-fois");
        for &strip in Six::strips() {
            scratch.write(strip, strip.strip_size());
        }
        let mut gpu = Fake::default();
        let mut sets: Vec<OnDemand<Six, u32>> =
            (0..3).map(|_| OnDemand::<Six, u32>::new(Some(scratch.0.clone()))).collect();
        let now = Instant::now();
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut dressed = [false; 3];
        while !dressed.iter().all(|&d| d) {
            for (set, done) in sets.iter_mut().zip(&mut dressed) {
                let before = Instant::now();
                if let Change::Dressed(_) = set.step(true, now, &mut gpu) {
                    *done = true;
                }
                assert!(before.elapsed() < Duration::from_millis(500), "un pas qui attend");
            }
            assert!(Instant::now() < deadline, "rien n'arrive");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(gpu.made.len(), 18);
        let most = MOST_IN_FLIGHT.load(std::sync::atomic::Ordering::SeqCst);
        assert!(most <= 1, "{most} planches décodées à la fois");
    }
}
