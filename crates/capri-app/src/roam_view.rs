//! Elle vit sa vie : elle change d'elle-même de place de temps en temps (« Vivre sa vie » dans
//! son menu, cochée par défaut), et sur un geste (« Changer de place »). Ce qu'elle fait et quand
//! est décidé par `capri_core::roam` ; ici, ce que l'app lui donne (la liste des fenêtres par
//! `perch_view`, qui la lit et la trie, l'overlay, le curseur), et ce qu'elle en dit.
//!
//! **La liste des fenêtres** n'est lue, en plus de ce que fait déjà `perch_view`, qu'une fois par
//! décision : quand elle choisit où aller, et jamais si elle ne s'assoit pas sur les fenêtres.
//! Quand elle va s'asseoir, sa fenêtre est relue juste avant qu'elle apparaisse sur son bord
//! (`PerchView::arrived`) : c'est la première lecture de sa veille posée, avancée d'au plus un
//! quart de seconde, pas une lecture de plus. Jamais quand elle est cachée : la boucle ne fait alors
//! aucun pas. Aucun réveil de la boucle en plus, aucun thread : à chaque pas, elle compare une
//! heure.
//!
//! **Pendant une répétition** de la vraie app (`update_setup::REHEARSALS`), elle ne part jamais
//! d'elle-même (`roam_setup::rehearsing`) : « Changer de place » reste permis. `CAPRI_CONFIG_DIR`
//! seule ne l'en empêche pas.
//!
//! **Ailleurs que sur macOS et Windows**, il n'y a ni liste des fenêtres ni curseur : elle ne
//! change de place que debout, en bas de l'écran, sans éviter le curseur, et seulement de loin en
//! loin (comme partout où elle n'a aucun bord : voir `capri_core::roam`), sans menu pour la
//! décocher (`roam.json`).
//!
//! **Les gestes de l'utilisateur** qui la font descendre de son bord (sa taille, « S'asseoir sur
//! les fenêtres » décochée) le lui disent par [`RoamView::touched`] : elle reste alors là comme
//! posée à la main, au lieu de croire son bord perdu.
//!
//! **Les bords de l'écran**, où elle guette quand il n'y a ni bord ni côté de fenêtre, ne demandent
//! aucune lecture de la liste : seulement ce que le système dit de la barre des menus et du Dock
//! (`Overlay::work_area`). **Sa timidité** (le curseur près d'elle quand elle guette) reçoit d'ici
//! ce qu'elle a à dire ou à montrer (`Busy::showing`, de `BannerView::has_something`).
//!
//! Le journal n'en dit que ce qu'elle décide et des nombres (« elle change de place : 4 bords
//! possibles », et la façon de son trajet : « dans un glitch », « par les dessins de son
//! artiste »), jamais rien d'une fenêtre. De Claude Code, ce qu'elle fait d'un appel, **une fois
//! par attente pour chaque réponse** (une même attente envoie plusieurs appels : chaque message
//! qui dit que Claude Code attend l'utilisateur en est un, l'outil qui pose la question, une
//! demande de permission, ses notifications d'attente, dont « permission_prompt » environ six
//! secondes après que la demande s'affiche d'après sa documentation ; et plusieurs sessions peuvent
//! attendre à la fois) ;
//! seule « elle vient près du curseur » s'écrit à chaque fois, puisqu'elle bouge ; et chaque fois
//! qu'elle le suit (« Claude Code attend encore : elle rejoint le curseur »), au plus une fois par
//! `capri_core::summon::FOLLOW_EVERY`. Jamais une position, rien de l'événement.

use capri_claude::Tone;
use capri_core::look::Look;
#[cfg(test)]
use capri_core::look::Way;
use capri_core::perch::{Lurk, LurkStature, Seen, Stature, Support};
use capri_core::roam::{Busy, Choice, Event, Hold, Holdup, Note, Roamer, Shyness, World};
use capri_core::summon::{self, Answer, Calls, Venue};
use capri_core::{Capri, Rect, Stance, Vec2};
use capri_platform::Overlay;

use crate::perch_view::{self, PerchView};

pub struct RoamView {
    roamer: Roamer,
    /// La case de son menu, telle que retenue (le menu n'existe que sur macOS et Windows).
    #[cfg(any(target_os = "macos", windows))]
    enabled: bool,
    /// Une répétition de la vraie app : elle ne part pas d'elle-même, case cochée ou non.
    #[cfg(any(target_os = "macos", windows))]
    rehearsing: bool,
    /// Ce qu'elle a répondu aux appels de l'attente en cours, déjà écrit au journal : chaque
    /// réponse une fois par attente ([`Answer::Comes`] exceptée).
    answered: Vec<Answer>,
    /// Où en était sa venue près du curseur à la dernière ligne du journal détaillé ([`Beside`]).
    beside: Option<Beside>,
    /// Les lignes de ses notes écrites au journal, pour les essais.
    #[cfg(test)]
    written: Vec<String>,
    /// Les réponses aux appels écrites au journal, et ses suivis (`None`), pour les essais.
    #[cfg(test)]
    summoned: Vec<Option<Answer>>,
}

impl RoamView {
    /// Lancée (l'horloge de l'app à 0) : `enabled`, la case de son menu ; `seed`, la graine de sa
    /// vie.
    pub fn new(enabled: bool, rehearsing: bool, seed: u64, shyness: Shyness) -> Self {
        let mut roamer = Roamer::new(seed, 0.0, enabled && !rehearsing);
        roamer.set_shyness(shyness);
        Self {
            roamer,
            #[cfg(any(target_os = "macos", windows))]
            enabled,
            #[cfg(any(target_os = "macos", windows))]
            rehearsing,
            answered: Vec::new(),
            beside: None,
            #[cfg(test)]
            written: Vec::new(),
            #[cfg(test)]
            summoned: Vec::new(),
        }
    }

    /// Le réglage se change dans son menu, qui n'existe que sur macOS et Windows.
    #[cfg(any(target_os = "macos", windows))]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Le lui permettre (elle repart bientôt), ou le lui interdire (elle reste où elle est ; une
    /// place déjà en chemin est atteinte).
    #[cfg(any(target_os = "macos", windows))]
    pub fn set_enabled(&mut self, enabled: bool, now: f64) {
        self.enabled = enabled;
        self.roamer.set_enabled(enabled && !self.rehearsing, now);
    }

    /// Sa timidité, choisie dans la fenêtre de réglages (qui n'existe que sur macOS) : dès le pas
    /// suivant.
    #[cfg(any(target_os = "macos", windows))]
    pub fn set_shyness(&mut self, shyness: Shyness) {
        if shyness != self.roamer.shyness() {
            log::info!("timidité : {}", shyness.key());
        }
        self.roamer.set_shyness(shyness);
    }

    /// « Changer de place » : au prochain pas, si rien ne l'en empêche.
    #[cfg(any(target_os = "macos", windows))]
    pub fn ask(&mut self) {
        self.roamer.ask();
    }

    /// On vient de la montrer : elle reste un moment là où elle réapparaît.
    pub fn came_back(&mut self, now: f64, capri: &Capri) {
        self.roamer.came_back(now, capri);
    }

    /// Un pas, après `Look::update` : elle part, ou apparaît là où elle allait ; Claude Code l'appelle
    /// (`calls`, de `claude::react`) : elle vient près du curseur, ou y reste tant qu'il attend. Rend
    /// ce qu'elle a à dire au-dessus de sa tête, s'il y a lieu (seulement quand on lui a demandé de
    /// changer de place et qu'elle ne le peut pas).
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        look: &mut Look,
        capri: &mut Capri,
        desk: &mut dyn World,
        busy: Busy,
        calls: Calls,
        now: f64,
        frame: u64,
    ) -> Option<(&'static str, Tone)> {
        self.roamer.hear(calls);
        // plus personne n'attend : la prochaine attente redit tout
        if !calls.waiting {
            self.answered.clear();
        }
        let events = self.roamer.step(look, capri, desk, busy, now, frame);
        // au journal détaillé seulement : où en est sa venue près du curseur, quand cela change
        if log::log_enabled!(log::Level::Debug)
            && let Some(line) = self.trace(Beside::of(self.roamer.venue(), look, capri, &*desk, busy, calls))
        {
            log::debug!("{line}");
        }
        // chaque événement écrit sa ligne du journal ; elle dit le dernier qui a quelque chose à dire
        let mut said = None;
        for event in events {
            if let Event::Summoned(answer) = event
                && !self.first_answer(answer)
            {
                continue;
            }
            #[cfg(test)]
            match event {
                Event::Summoned(answer) => self.summoned.push(Some(answer)),
                Event::Follows => self.summoned.push(None),
                _ => {}
            }
            said = tell(event).or(said);
        }
        // ce qui la retient, quand le journal doit le dire (une fois chacun, jamais d'ordinaire)
        for note in self.roamer.take_notes() {
            let line = note_line(note, look);
            log::info!("{line}");
            #[cfg(test)]
            self.written.push(line);
        }
        said
    }

    /// La ligne du journal détaillé qui dit où en est sa venue près du curseur (`now`), si cela a
    /// changé depuis la dernière ; rien tant que Claude Code n'attend personne et qu'elle ne vient pas.
    fn trace(&mut self, now: Beside) -> Option<String> {
        let quiet = now.venue == Venue::Idle.describe() && !now.waiting;
        let now = (!quiet).then_some(now);
        if now == self.beside {
            return None;
        }
        self.beside = now;
        Some(match now {
            Some(now) => format!("près du curseur : {}", now.describe()),
            None => "près du curseur : plus rien n'attend".to_owned(),
        })
    }

    /// Cette réponse à un appel est-elle la première de l'attente en cours (à écrire au journal) ?
    /// « Elle vient près du curseur » l'est toujours : elle bouge à chaque fois.
    fn first_answer(&mut self, answer: Answer) -> bool {
        if answer == Answer::Comes {
            return true;
        }
        if self.answered.contains(&answer) {
            return false;
        }
        self.answered.push(answer);
        true
    }

    /// L'utilisateur vient d'agir sur elle (sa taille, la case « S'asseoir sur les fenêtres ») :
    /// si cela l'a fait quitter son bord, elle reste là, comme posée à la main.
    pub fn touched(&mut self, now: f64, capri: &Capri) {
        self.roamer.touched(now, capri);
    }
}

/// Ce que l'app lui donne, le temps d'un pas.
pub struct Desk<'a> {
    pub perch: &'a mut PerchView,
    pub overlay: &'a Overlay,
    /// L'horloge de l'app, en secondes.
    pub now: f64,
    /// Le curseur, en pixels de l'overlay, tel que lu à ce pas.
    pub cursor: Option<Vec2>,
}

/// Où en est sa venue près du curseur, pour le journal détaillé (`RUST_LOG=debug`) : de quoi savoir
/// pourquoi elle ne rejoint pas le curseur quand Claude Code attend encore. **Jamais une position** :
/// du curseur, seulement s'il est près d'elle, loin d'elle ou hors de son écran (`summon::near`,
/// `summon::on_screen`, comme sa vie les lit) ; rien de l'événement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Beside {
    venue: &'static str,
    /// Une session attend encore l'utilisateur.
    waiting: bool,
    cursor: &'static str,
    /// Ce qui la retiendrait de le rejoindre, dans l'ordre où sa vie le regarde.
    held: &'static str,
}

impl Beside {
    fn of(venue: Venue, look: &Look, capri: &Capri, desk: &dyn World, busy: Busy, calls: Calls) -> Self {
        let cursor = match desk.cursor() {
            None => "inconnu",
            Some(cursor) if !summon::on_screen(cursor, desk.screen()) => "hors de son écran",
            Some(cursor) if summon::near(look.visible(capri), cursor, look.stature().height) => "près d'elle",
            Some(_) => "loin d'elle",
        };
        let held = if matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. }) {
            "tenue ou en vol"
        } else if !look.is_here() {
            "pas là"
        } else if busy.talking {
            "on se parle"
        } else if look.gesture().is_some() {
            "un geste en cours"
        } else if look.is_resting() {
            "elle se repose"
        } else {
            "rien"
        };
        Self { venue: venue.describe(), waiting: calls.waiting, cursor, held }
    }

    fn describe(self) -> String {
        format!(
            "{}, Claude Code {}, le curseur {}, ce qui la retient : {}",
            self.venue,
            if self.waiting { "attend" } else { "n'attend pas" },
            self.cursor,
            self.held
        )
    }
}

impl World for Desk<'_> {
    fn screen(&self) -> Rect {
        perch_view::screen(self.overlay)
    }

    fn cursor(&self) -> Option<Vec2> {
        self.cursor
    }

    fn work_area(&self) -> Option<Rect> {
        self.overlay.work_area()
    }

    fn perch_allowed(&self) -> bool {
        self.perch.is_enabled()
    }

    fn seen(&mut self, stature: Stature) -> Option<Vec<Seen>> {
        self.perch.windows(stature, self.overlay)
    }

    fn recheck(&mut self, capri: &mut Capri, stature: Stature, lurking: Option<LurkStature>) {
        self.perch.arrived(capri, self.overlay, self.now, stature, lurking);
    }
}

/// Où elle va guetter, pour le journal : le côté d'une fenêtre, ou le bord de l'écran (gauche ou
/// droit), rien d'autre.
fn lurking(lurk: &Lurk) -> String {
    match lurk.spot.support {
        Support::Window(_) => format!("guetter derrière le côté {} d'une fenêtre", lurk.spot.side.describe()),
        Support::Screen => format!("guetter depuis le bord {} de l'écran", lurk.spot.side.edge()),
    }
}

/// La ligne du journal d'une note de sa vie (`capri_core::roam::Note`) : des états en mots et des
/// secondes, rien de Claude Code au-delà de ce qu'un appel est arrivé. Retenue faute d'être là
/// (`Hold::Away`), la ligne dit où elle en est à cet instant (`Look::absence`) ; redevenue là entre
/// temps, une formule générale.
fn note_line(note: Note, look: &Look) -> String {
    match note {
        Note::Unanswered { kept } => format!(
            "Claude Code attendait : l'appel est resté sans réponse, gardé {kept:.0} s parce qu'elle \
             n'était pas là (elle apparaissait, s'effaçait ou était en chemin)"
        ),
        Note::HeldLong(why) => {
            let why = match (why, look.absence()) {
                (Holdup::Held(Hold::Away), Some(absence)) => absence.describe(),
                (Holdup::Held(Hold::Away), None) => "elle n'était pas là, elle vient d'y revenir",
                (why, _) => why.describe(),
            };
            format!("sa vie est retenue depuis {:.0} s : {why}", capri_core::roam::HELD_LONG)
        }
    }
}

/// Le journal (ce qu'elle décide, et des nombres), et ce qu'elle dit quand on lui a demandé de
/// changer de place sans qu'elle le puisse.
fn tell(event: Event) -> Option<(&'static str, Tone)> {
    let benches =
        |count: usize| format!("{count} {}", if count <= 1 { "bord possible" } else { "bords possibles" });
    let sides =
        |count: usize| format!("{count} {}", if count <= 1 { "côté possible" } else { "côtés possibles" });
    let rims = |count: usize| {
        format!(
            "{count} {}",
            if count <= 1 { "bord de l'écran possible" } else { "bords de l'écran possibles" }
        )
    };
    match event {
        Event::Leaves { to, benches: count, flanks, edges, asked, walking, way } => {
            log::info!(
                "elle change de place{} : {}, {}, {}, {}{}",
                if asked { " (demandé)" } else { "" },
                benches(count),
                sides(flanks),
                rims(edges),
                match (to, walking) {
                    (Choice::Ledge(_), _) => "elle va s'asseoir sur l'un d'eux".to_owned(),
                    (Choice::Flank(lurk), _) => format!("elle va {}", lurking(&lurk)),
                    (_, true) => "elle va en marchant ailleurs en bas de l'écran".to_owned(),
                    (_, false) => "elle va se tenir debout en bas de l'écran".to_owned(),
                },
                way.map_or_else(String::new, |way| format!(", {}", way.describe()))
            );
            None
        }
        Event::Stays { benches: count, flanks, edges, asked } => {
            log::debug!(
                "elle reste où elle est{} : {}, {}, {}, aucune autre place",
                if asked { " (demandé)" } else { "" },
                benches(count),
                sides(flanks),
                rims(edges)
            );
            asked.then_some(("Je ne vois pas d'autre place où aller", Tone::Done))
        }
        Event::Shies { to, again } => {
            if again {
                log::info!("timide : le curseur approche, elle se retire et ressortira là une fois parti");
            } else {
                log::info!("timide : le curseur approche, elle se retire pour {}", lurking(&to));
            }
            None
        }
        Event::Arrived { seated, lurking, lost } => {
            log::debug!(
                "arrivée {}",
                match (seated, lurking, lost) {
                    (true, _, _) => "assise",
                    (false, true, _) => "là où elle guette",
                    (false, false, true) => "debout : le bord ou le côté où elle allait n'y était plus",
                    (false, false, false) => "debout",
                }
            );
            None
        }
        Event::TurnedBack => {
            log::debug!("on lui parle en chemin : elle revient sur ses pas");
            None
        }
        Event::Halted => {
            log::debug!("on lui parle pendant qu'elle marche : elle s'arrête là");
            None
        }
        Event::Fidgeted => {
            log::debug!("assise, un éclat");
            None
        }
        Event::Refused(hold) => {
            log::debug!("elle ne change pas de place : {}", hold.describe());
            match hold {
                Hold::Talking => Some(("Pas pendant qu'on se parle", Tone::Done)),
                Hold::Music => Some(("Pas maintenant, j'écoute ta musique", Tone::Done)),
                Hold::Carried | Hold::Away | Hold::Walking => None,
            }
        }
        Event::LiesDown => {
            log::info!("repos : elle s'allonge sur son bord");
            None
        }
        Event::FallsAsleep { lying } => {
            log::info!("repos : elle s'endort {}", if lying { "allongée" } else { "debout" });
            None
        }
        Event::WakesUp { lying, woken } => {
            log::info!(
                "repos : elle se réveille {}, {}",
                if lying { "allongée" } else { "debout" },
                if woken { "on s'est occupé d'elle" } else { "d'elle-même" }
            );
            None
        }
        Event::SitsUp { asleep } => {
            log::info!("repos : elle se rassoit{}", if asleep { ", réveillée" } else { "" });
            None
        }
        Event::Unsettled { why, asleep } => {
            log::info!(
                "repos : {}, elle n'est plus allongée{}",
                why.describe(),
                if asleep { " (elle dormait)" } else { "" }
            );
            None
        }
        // rien de l'événement de Claude Code : ce qu'elle fait, seulement
        Event::Summoned(answer) => {
            // tout ce qu'elle répond à un appel se dit, qu'elle vienne ou non : le 7 décembre 2026,
            // elle n'est pas venue pendant dix minutes et son journal ne disait pas ce qui la retenait
            // (une réponse par appel, donc peu de lignes ; rien de l'événement, seulement sa décision)
            log::info!("Claude Code attend : {}", answer.describe());
            None
        }
        // rien de l'événement, ni du curseur : qu'elle le rejoint
        Event::Follows => {
            log::info!("Claude Code attend encore : elle rejoint le curseur");
            None
        }
        Event::Resumes { long } => {
            if long {
                log::info!("Claude Code attend depuis cinq minutes : elle reprend sa vie");
            } else {
                log::debug!("Claude Code n'attend plus : elle reprend sa vie");
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un bureau sans fenêtres, le curseur en `cursor`.
    struct Bare {
        cursor: Option<Vec2>,
    }

    impl World for Bare {
        fn screen(&self) -> Rect {
            Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0))
        }
        fn cursor(&self) -> Option<Vec2> {
            self.cursor
        }
        fn work_area(&self) -> Option<Rect> {
            None
        }
        fn perch_allowed(&self) -> bool {
            false
        }
        fn seen(&mut self, _stature: Stature) -> Option<Vec<Seen>> {
            None
        }
        fn recheck(&mut self, _capri: &mut Capri, _stature: Stature, _lurking: Option<LurkStature>) {}
    }

    /// Capri debout, là, avec ses planches debout (masques pleins : rien n'est lu sur le disque).
    fn her() -> (Look, Capri) {
        use capri_core::AlphaMask;
        use capri_core::look::{Moves, Wardrobe};
        use capri_core::sheets::{self, stand};
        let full = |w: u32, h: u32| AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: None,
            life: None,
            moves: Moves::default(),
        };
        let look = Look::new(wardrobe, 600.0);
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut capri = Capri::new(look.standing_size(), screen, Vec2::new(2400.0, 1200.0));
        capri.set_feet(look.standing_feet());
        capri.step(0.0, 0);
        (look, capri)
    }

    #[test]
    fn what_claude_code_says_reaches_her_life_and_she_comes_beside_the_cursor() {
        let (mut look, mut capri) = her();
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        let mut desk = Bare { cursor: Some(Vec2::new(600.0, 500.0)) };
        let (busy, quiet) = (Busy::default(), Calls::default());
        assert_eq!(view.step(&mut look, &mut capri, &mut desk, busy, quiet, 1.0, 24), None);
        assert!(!look.is_traveling());
        // Claude Code l'appelle, et attend encore à l'heure dite : elle vient, sans un mot au-dessus
        // de sa tête
        let called = Calls { called: true, waiting: true };
        let waiting = Calls { called: false, waiting: true };
        assert_eq!(view.step(&mut look, &mut capri, &mut desk, busy, called, 2.0, 48), None);
        assert!(!look.is_traveling(), "pas avant le délai");
        let later = 2.0 + capri_core::summon::WAITS_AT_LEAST;
        assert_eq!(view.step(&mut look, &mut capri, &mut desk, busy, waiting, later, 96), None);
        assert!(look.is_traveling() && look.picture(&capri).glitch.is_some());
        // pendant une répétition (sa vie arrêtée), elle ne vient pas
        let (mut look, mut capri) = her();
        let mut view = RoamView::new(true, true, 7, Shyness::Normal);
        view.step(&mut look, &mut capri, &mut desk, busy, called, 2.0, 48);
        view.step(&mut look, &mut capri, &mut desk, busy, waiting, later, 96);
        assert!(!look.is_traveling());
    }

    /// Ce que son journal dit de ce qui retient sa vie (`Note`) : écrit par `RoamView::step`, une
    /// fois par épisode, jamais dans sa vie ordinaire ; et un appel resté sans réponse faute d'être
    /// là, une fois.
    #[test]
    fn what_holds_her_is_written_once_and_never_in_her_ordinary_life() {
        let mut desk = Bare { cursor: Some(Vec2::new(600.0, 500.0)) };
        let quiet = Calls::default();
        let step =
            |view: &mut RoamView, look: &mut Look, capri: &mut Capri, desk: &mut Bare, busy, calls, frame| {
                capri.step(1.0 / 24.0, frame);
                look.update(capri, frame, false, false);
                view.step(look, capri, desk, busy, calls, frame as f64 / 24.0, frame);
            };
        // sa vie ordinaire, une demi-heure : rien
        let (mut look, mut capri) = her();
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        for frame in 1..24 * 1800 {
            step(&mut view, &mut look, &mut capri, &mut desk, Busy::default(), quiet, frame);
        }
        assert!(view.written.is_empty(), "{:?}", view.written);
        // le curseur sur elle trois minutes : une ligne, une seule
        let (mut look, mut capri) = her();
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        let hovered = Busy { talking: false, hovered: true, showing: false };
        for frame in 1..24 * 180 {
            step(&mut view, &mut look, &mut capri, &mut desk, hovered, quiet, frame);
        }
        assert_eq!(view.written, ["sa vie est retenue depuis 60 s : le curseur est sur elle"]);
        // son apparition qui ne finit pas (son dessin n'avance plus) : l'appel gardé, puis sans
        // réponse quand l'attente prend fin ; sa vie retenue, une fois
        let (mut look, mut capri) = her();
        assert!(look.travel(&mut capri, 0, Way::Glitch));
        let mut frame = 0;
        while !look.is_between() {
            frame += 1;
            capri.step(1.0 / 24.0, frame);
            look.update(&mut capri, frame, false, false);
        }
        look.arrive(&mut capri, frame);
        assert!(!look.is_here() && !look.is_hidden() && frame < 24);
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        for frame in frame + 1..24 * 120 {
            capri.step(1.0 / 24.0, frame);
            let calls = Calls { called: frame == 24, waiting: frame < 24 * 30 };
            view.step(&mut look, &mut capri, &mut desk, Busy::default(), calls, frame as f64 / 24.0, frame);
        }
        assert_eq!(
            view.written,
            [
                "Claude Code attendait : l'appel est resté sans réponse, gardé 27 s parce qu'elle n'était \
                 pas là (elle apparaissait, s'effaçait ou était en chemin)",
                "sa vie est retenue depuis 60 s : elle apparaît",
            ]
        );
        assert_eq!(capri_core::roam::HELD_LONG, 60.0, "les lignes disent « 60 s »");
        // revenue là au moment d'écrire : une formule générale, jamais « cachée »
        let (look, _) = her();
        let line = note_line(Note::HeldLong(Holdup::Held(Hold::Away)), &look);
        assert_eq!(line, "sa vie est retenue depuis 60 s : elle n'était pas là, elle vient d'y revenir");
        assert!(!line.contains("cachée"));
        // une autre raison garde sa phrase
        assert_eq!(
            note_line(Note::HeldLong(Holdup::Hovered), &look),
            "sa vie est retenue depuis 60 s : le curseur est sur elle"
        );
    }

    /// Une attente, plusieurs appels : « déjà près du curseur » une fois ; elle le suit, et c'est
    /// écrit ; une nouvelle attente redit tout.
    #[test]
    fn each_answer_is_written_once_per_wait_and_following_is_written() {
        let (mut look, mut capri) = her();
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        let seen = look.visible(&capri);
        let mut desk = Bare { cursor: Some(Vec2::new(seen.min.x - 100.0, seen.min.y + 200.0)) };
        let calls_at = [24, 24 * 5, 24 * 9, 24 * 30, 24 * 37];
        let mut far = None;
        for frame in 1..24 * 45 {
            if frame == 24 * 12 {
                desk.cursor = Some(Vec2::new(600.0, 500.0));
            }
            // une fois près de lui, le curseur bouge à peine (le même endroit, à côté d'elle)
            let calls =
                Calls { called: calls_at.contains(&frame), waiting: !(24 * 35..24 * 37).contains(&frame) };
            capri.step(1.0 / 24.0, frame);
            look.update(&mut capri, frame, false, false);
            view.step(&mut look, &mut capri, &mut desk, Busy::default(), calls, frame as f64 / 24.0, frame);
            if far.is_none() && view.summoned.contains(&None) {
                far = Some(frame);
            }
        }
        // près d'elle : une ligne pour trois appels ; le curseur loin trois secondes, elle le rejoint ;
        // près de lui de nouveau dans la même attente : rien ; une nouvelle attente : de nouveau
        assert_eq!(view.summoned, [Some(Answer::Near), None, Some(Answer::Near)]);
        assert_eq!(far, Some(24 * 12 + (capri_core::summon::FOLLOW_AFTER * 24.0) as u64));
        assert!(capri.feet().x < 1500.0, "près du curseur : {:?}", capri.feet());
    }

    /// Sa venue au journal détaillé (`Beside`) : du curseur, seulement inconnu, hors de son écran,
    /// près d'elle ou loin d'elle ; aucun chiffre dans la ligne ; et une ligne seulement quand
    /// quelque chose change, rien tant que rien n'attend.
    #[test]
    fn the_trace_of_her_venue_never_says_a_position_nor_the_same_thing_twice() {
        let (look, mut capri) = her();
        let seen = look.visible(&capri);
        let (busy, quiet) = (Busy::default(), Calls::default());
        let waiting = Calls { called: false, waiting: true };
        let staying = Venue::Staying { until: 312.5 };
        let (far, off, on) = (Vec2::new(300.0, 300.0), Vec2::new(500.0, -300.0), seen.min + seen.size * 0.5);
        let of = |venue, cursor, capri: &Capri, calls| {
            Beside::of(venue, &look, capri, &Bare { cursor }, busy, calls)
        };
        assert_eq!(of(staying, None, &capri, waiting).cursor, "inconnu");
        assert_eq!(of(staying, Some(off), &capri, waiting).cursor, "hors de son écran");
        assert_eq!(of(staying, Some(on), &capri, waiting).cursor, "près d'elle");
        assert_eq!(of(staying, Some(far), &capri, waiting).cursor, "loin d'elle");
        assert_eq!(of(staying, Some(far), &capri, waiting).held, "rien");
        let talking = Beside::of(
            staying,
            &look,
            &capri,
            &Bare { cursor: Some(far) },
            Busy { talking: true, hovered: false, showing: false },
            waiting,
        );
        assert_eq!(talking.held, "on se parle");
        // aucun chiffre, quoi qu'elle en dise
        let venues =
            [Venue::Idle, Venue::Coming { until: 123.25 }, staying, Venue::Dismissed { until: 789.0 }];
        for venue in venues {
            for cursor in [None, Some(off), Some(on), Some(far)] {
                for calls in [quiet, waiting] {
                    let line = of(venue, cursor, &capri, calls).describe();
                    assert!(!line.chars().any(|c| c.is_ascii_digit()), "{line}");
                }
            }
        }
        // tenue : dit comme tel
        capri.grab(capri.position() + Vec2::new(30.0, 30.0), 1.0);
        assert_eq!(of(staying, Some(far), &capri, waiting).held, "tenue ou en vol");
        let (_, capri) = her();
        // rien tant que rien n'attend ; une ligne quand cela change, jamais deux fois la même
        let mut view = RoamView::new(true, false, 7, Shyness::Normal);
        let idle = of(Venue::Idle, Some(far), &capri, quiet);
        assert_eq!(view.trace(idle), None);
        assert_eq!(view.trace(of(Venue::Idle, Some(on), &capri, quiet)), None);
        let line = view.trace(of(staying, Some(far), &capri, waiting));
        assert!(line.as_deref().is_some_and(|line| line.contains("elle attend avec lui")), "{line:?}");
        assert_eq!(view.trace(of(staying, Some(far), &capri, waiting)), None);
        // (un autre instant de fin ne change rien à la ligne)
        assert_eq!(view.trace(of(Venue::Staying { until: 400.0 }, Some(far), &capri, waiting)), None);
        let line = view.trace(of(staying, Some(on), &capri, waiting));
        assert!(line.as_deref().is_some_and(|line| line.contains("près d'elle")), "{line:?}");
        assert_eq!(view.trace(of(staying, Some(on), &capri, waiting)), None);
        assert_eq!(view.trace(idle).as_deref(), Some("près du curseur : plus rien n'attend"));
        assert_eq!(view.trace(idle), None);
    }

    #[test]
    fn she_only_speaks_when_asked_and_unable() {
        assert_eq!(
            tell(Event::Leaves {
                to: Choice::Floor(Vec2::ZERO),
                benches: 4,
                flanks: 0,
                edges: 2,
                asked: true,
                walking: true,
                way: None
            }),
            None
        );
        for way in [None, Some(Way::Glitch), Some(Way::Drawn)] {
            let leaves = Event::Leaves {
                to: Choice::Floor(Vec2::ZERO),
                benches: 1,
                flanks: 0,
                edges: 0,
                asked: false,
                walking: false,
                way,
            };
            assert_eq!(tell(leaves), None, "{way:?}");
        }
        // la façon de son trajet, pour le journal : rien d'autre que nos mots
        assert_eq!(Way::Glitch.describe(), "dans un glitch");
        assert_eq!(Way::Drawn.describe(), "par les dessins de son artiste");
        assert_eq!(tell(Event::TurnedBack), None);
        assert_eq!(tell(Event::Halted), None);
        assert_eq!(tell(Event::Fidgeted), None);
        assert_eq!(tell(Event::Refused(Hold::Walking)), None, "elle arrive bientôt");
        assert_eq!(tell(Event::Arrived { seated: false, lurking: false, lost: true }), None);
        assert_eq!(tell(Event::Arrived { seated: false, lurking: true, lost: false }), None);
        assert_eq!(
            tell(Event::Stays { benches: 0, flanks: 2, edges: 2, asked: false }),
            None,
            "d'elle-même, sans un mot"
        );
        assert!(tell(Event::Stays { benches: 1, flanks: 0, edges: 0, asked: true }).is_some());
        // timide : rien au-dessus de sa tête, ni ailleurs, ni là même
        let lurk = capri_core::perch::edges(
            capri_core::Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0)),
            capri_core::look::lurking_stature(600.0),
        )[0]
        .at(1000.0);
        assert_eq!(tell(Event::Shies { to: lurk, again: false }), None);
        assert_eq!(tell(Event::Shies { to: lurk, again: true }), None);
        assert_eq!(lurking(&lurk), "guetter depuis le bord droit de l'écran");
        assert!(tell(Event::Refused(Hold::Talking)).is_some());
        assert!(tell(Event::Refused(Hold::Music)).is_some());
        assert_eq!(tell(Event::Refused(Hold::Away)), None);
        assert_eq!(tell(Event::Refused(Hold::Carried)), None);
        // Claude Code l'appelle : rien au-dessus de sa tête, quoi qu'elle en fasse
        for answer in [
            Answer::Comes,
            Answer::Near,
            Answer::Again,
            Answer::Held(Hold::Talking),
            Answer::NoRoom,
            Answer::Dismissed,
            Answer::Off,
        ] {
            assert_eq!(tell(Event::Summoned(answer)), None, "{answer:?}");
        }
        assert_eq!(Answer::Comes.describe(), "elle vient près du curseur");
        assert_eq!(tell(Event::Follows), None);
        assert_eq!(tell(Event::Resumes { long: true }), None);
        assert_eq!(tell(Event::Resumes { long: false }), None);
        // son repos : rien au-dessus de sa tête
        for event in [
            Event::LiesDown,
            Event::FallsAsleep { lying: true },
            Event::FallsAsleep { lying: false },
            Event::WakesUp { lying: true, woken: true },
            Event::WakesUp { lying: false, woken: false },
            Event::SitsUp { asleep: true },
            Event::Unsettled { why: capri_core::look::Unsettled::NoRoom, asleep: true },
            Event::Unsettled { why: capri_core::look::Unsettled::LedgeGone, asleep: false },
        ] {
            assert_eq!(tell(event), None, "{event:?}");
        }
    }
}
