//! Ce qui s'affiche au-dessus de Capri, côté application : une ligne de bandeau ou sa bulle de
//! parole, son image, et où elle se dessine.
//!
//! Quatre sources se partagent cette place, de la plus à la moins prioritaire :
//! 1. ce qu'on est en train de lui dire au micro : elle écoute, et montre ce qu'elle comprend ;
//! 2. ce que Capri est en train de dire (`chat::Chat`) : on vient de lui parler, on attend sa
//!    réponse, et rien ne doit la masquer — pas même Claude Code qui attend l'utilisateur, ce qui
//!    peut durer des minutes ;
//! 3. un message de l'app elle-même, pendant quelques secondes ;
//! 4. l'activité de Claude Code (`claude::Feed`), qui reprend la place dès qu'elle se tait.
//!
//! Avec le miroir, la ligne que Claude a écrite pour elle devient une prise de parole (2), mais
//! seulement quand elle est libre : elle est là (ni en train d'apparaître ni de s'effacer),
//! personne ne lui parle au micro, elle ne répond pas à l'utilisateur, et elle a fini ce qu'elle
//! disait. Sinon la ligne attend (la plus récente seulement, pas trop longtemps :
//! `capri_claude::mirror::Waiting`). Cachée, ou en train de s'effacer, elle ne la dit pas.
//!
//! Son bonjour, après l'intro du lancement ([`BannerView::expect_greeting`], puis
//! [`BannerView::intro_over`]), est lui aussi une prise de parole (2), dite par le même chemin que
//! la ligne du miroir, avant elle, et seulement quand elle est libre : il attend qu'elle ait fini de
//! se matérialiser. Lui parler (au clavier ou au micro), la faire taire, repartir de zéro ou la
//! cacher avant le fait oublier, pendant l'intro comme après (`capri_chat::greeting::Hello`).
//!
//! Un message de l'app qui doit être vu (une version plus récente existe : [`BannerView::announce`])
//! attend lui aussi son tour : il ne s'affiche que quand elle est visible et là, libre de même, et
//! qu'aucun autre message de l'app n'est affiché. Le plus récent seulement.
//!
//! L'animation et le placement sont dans `capri-core`, le tracé du texte dans `capri-render`.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use capri_chat::dictation::{Dictation, EndOfSpeech, Said};
use capri_chat::greeting::Hello;
use capri_claude::{Headline, Tone};
use capri_core::{Banner, Rect, Vec2, place_banner};
use capri_platform::{Ear, EarEvent};
use capri_render::banner::{BannerPainter, BannerStyle};
use capri_render::{Renderer, SpriteDraw, SpriteImage};

use crate::chat::Chat;
use crate::claude::Feed;
use crate::{brain_setup, ear_setup, hook_setup};

/// Le suivi de Claude Code est relu à cette cadence (en pas de 60 Hz) même sans nouveau message :
/// c'est ce qui fait expirer un texte.
const REFRESH_EVERY: u32 = 15;
/// Durée d'un message de l'app elle-même.
const NOTICE_FOR: Duration = Duration::from_secs(5);
/// Écart entre le bandeau et sa tête, et décalage de sa copie violette, en points.
const GAP_POINTS: f32 = 8.0;
const GHOST_POINTS: f32 = 1.5;

const NIGHT: [u8; 4] = [20, 16, 36, 240];
/// Les couleurs de sa bulle de parole.
const SPEECH_STYLE: BannerStyle =
    BannerStyle { text: [250, 246, 255, 255], fill: NIGHT, border: [214, 170, 255, 255] };
/// Les couleurs de ce qu'elle entend : c'est toi qui parles, pas elle.
const HEARING_STYLE: BannerStyle =
    BannerStyle { text: [232, 250, 255, 255], fill: NIGHT, border: [86, 204, 242, 255] };
/// Ce qu'elle affiche tant qu'elle n'a encore rien compris.
const LISTENING: &str = "Je t'écoute…";

/// Ce qui occupe la place au-dessus d'elle.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shown {
    /// Une ligne : l'activité de Claude Code, ou un message de l'app.
    Line(Headline),
    /// Une page de ce que Capri dit ; `more` : une autre suit.
    Speech { text: String, more: bool },
    /// Ce qu'elle comprend de ce qu'on lui dit au micro.
    Hearing(String),
}

pub struct BannerView {
    feed: Option<Feed>,
    chat: Chat,
    /// Le dossier de ses réglages, où relire si le miroir est encore activé.
    settings: Option<PathBuf>,
    /// Son oreille, créée la première fois qu'on lui parle au micro.
    ear: Option<Ear>,
    /// La prise de parole en cours, s'il y en a une.
    dictation: Dictation,
    started: Instant,
    banner: Banner<Shown>,
    /// Un message de l'app, affiché jusqu'à l'instant donné.
    notice: Option<(Headline, Instant)>,
    /// Un message de l'app qui attend qu'elle soit libre pour s'afficher.
    announcement: Option<Headline>,
    /// Son bonjour : attendu pendant l'intro, puis qu'elle soit là et libre pour être dit.
    hello: Hello,
    painter: Painter,
    painted: Option<Painted>,
    ticks: u32,
    refresh: bool,
    /// Dernier dessin (deux images d'animation) pour lequel sa parole a été relue.
    spoken_drawing: u64,
    /// La dernière raison de refus d'encaisser écrite au journal (`claude::react`, `listen_only`).
    refusals: crate::claude::Refusals,
    /// La bulle où l'on répond à Claude Code est ouverte au-dessus d'elle : pas de bandeau, et ce qui
    /// attendait son tour attend encore.
    answering: bool,
}

/// Le traceur de texte, dont la création (lecture des polices du système) se fait en tâche de fond.
enum Painter {
    Loading(Receiver<BannerPainter>),
    Ready(Box<BannerPainter>),
    Unavailable,
}

/// L'image actuellement confiée au rendu.
#[derive(Clone, Copy)]
struct Painted {
    generation: u64,
    size: Vec2,
}

impl BannerView {
    /// Commence à écouter Claude Code et à charger les polices.
    pub fn new() -> Self {
        let (sender, receiver) = channel();
        let loading = std::thread::Builder::new().name("capri-polices".to_owned()).spawn(move || {
            let started = Instant::now();
            let painter = BannerPainter::new();
            log::debug!("polices du bandeau prêtes en {:?}", started.elapsed());
            let _ = sender.send(painter);
        });
        let painter = match loading {
            Ok(_) => Painter::Loading(receiver),
            Err(err) => {
                log::warn!("pas de bandeau : {err}");
                Painter::Unavailable
            }
        };
        let settings = brain_setup::config_dir()
            .inspect_err(|err| log::warn!("pas de dossier de réglages, donc pas de cerveau : {err:#}"))
            .ok();
        Self {
            feed: Feed::start(),
            chat: Chat::new(settings.clone()),
            settings,
            ear: None,
            dictation: Dictation::new(),
            started: Instant::now(),
            banner: Banner::new(),
            notice: None,
            announcement: None,
            hello: Hello::default(),
            painter,
            painted: None,
            ticks: 0,
            refresh: false,
            spoken_drawing: u64::MAX,
            refusals: crate::claude::Refusals::default(),
            answering: false,
        }
    }

    /// Quand Capri est cachée, ou s'efface (`look` : où elle en est), ou pendant une intro
    /// (`intro`) : continuer à suivre Claude Code, sans rien dessiner. Elle ne parle pas dans le
    /// vide : ce qu'elle disait attend son retour.
    pub fn listen_only(&mut self, look: &capri_core::look::Look, intro: bool) {
        if let Some(feed) = &mut self.feed {
            feed.pump();
            // une fin de tour pendant qu'elle n'est pas là ne la fera pas sourire à son retour, une
            // commande qui a échoué ne la fera pas encaisser ; Claude Code qui l'appelle pendant
            // qu'elle change de place (`Look::is_traveling` : son propre trajet, jamais cachée ni pour
            // une intro) la fera venir près du curseur une fois là (`capri_core::summon`) ; cachée,
            // non : elle reste cachée, et montrée de nouveau elle ne vient pas pour un appel d'avant
            //
            // une commande ratée ainsi oubliée : le journal dit où elle en est (rien, cachée)
            if feed.forget_signals(look.is_traveling())
                // hors de la macro : elle n'évalue ses arguments que si le niveau est écrit
                && let Some(line) = self.refusals.line(crate::claude::forgotten_why(look, intro))
            {
                log::info!("{line}");
            }
        }
        self.chat.pump();
        self.pump_ear();
        self.chat.hold();
        self.refresh = true;
    }

    /// Le raccourci vient d'être enfoncé. Si elle écoute déjà en écoute libre, ce nouvel appui
    /// termine tout de suite et envoie ce qui a été compris ; si la touche est déjà enfoncée
    /// (répétition), rien ; sinon elle commence à écouter, la touche enfoncée : le relâchement
    /// dira si c'était un appui bref (écoute libre) ou maintenu (`listen_release`).
    pub fn listen_press(&mut self) {
        if self.dictation.is_free() {
            self.listen_stop();
        } else if !self.dictation.is_listening() {
            self.listen_begin(false);
        }
    }

    /// Le raccourci vient d'être relâché. Maintenu, cela termine ; après un appui bref, le micro
    /// reste ouvert et c'est la détection de fin de phrase (ou un nouvel appui) qui le fermera.
    pub fn listen_release(&mut self) {
        if self.dictation.released(self.now_ms()) {
            self.listen_stop();
        }
    }

    /// Le menu : un clic commence à écouter en écoute libre, un second termine tout de suite.
    #[cfg(any(target_os = "macos", windows))]
    pub fn listen_toggle(&mut self) {
        if self.dictation.is_listening() { self.listen_stop() } else { self.listen_begin(true) }
    }

    /// Elle se tait et écoute. Si elle ne peut pas écouter, elle dit pourquoi. `free` : écoute
    /// libre d'emblée (le menu), sans touche à maintenir.
    fn listen_begin(&mut self, free: bool) {
        self.hello.forget(); // on lui parle avant : son bonjour est oublié
        self.chat.hush(); // on ne s'écoute pas parler, et on ne lui coupe pas la parole à moitié
        if self.ear.is_none() {
            self.ear = Ear::new();
        }
        let started = match &mut self.ear {
            Some(ear) => ear.start().map_err(|err| {
                log::info!("pas d'écoute : {err}");
                ear_setup::explain(&err)
            }),
            None => Err("Je ne sais pas encore t'écouter sur ce système"),
        };
        match started {
            Ok(()) if free => self.dictation.begin_free(self.now_ms()),
            Ok(()) => self.dictation.begin_held(self.now_ms()),
            Err(why) => self.notify(why, Tone::Failed),
        }
        self.refresh = true;
    }

    /// On a fini de lui parler : le micro se ferme, et ce qui a été dit part dès que le système
    /// a rendu son dernier mot.
    fn listen_stop(&mut self) {
        if !self.dictation.is_listening() {
            return;
        }
        if let Some(ear) = &mut self.ear {
            ear.stop();
        }
        self.dictation.end(self.now_ms());
        self.refresh = true;
    }

    fn now_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    /// Prend en compte ce que son oreille a compris depuis le dernier appel.
    fn pump_ear(&mut self) {
        let Some(ear) = &mut self.ear else { return };
        let mut said = None;
        for event in ear.drain() {
            self.refresh = true;
            match event {
                EarEvent::Heard { text, last } => {
                    // la longueur seulement : ce qui se dit n'est jamais écrit dans le journal
                    log::debug!("entendu : {} caractères (définitif : {last})", text.chars().count());
                    said = said.or(self.dictation.transcribed(
                        &text,
                        last,
                        self.started.elapsed().as_millis() as u64,
                    ));
                }
                EarEvent::Failed => {
                    log::debug!("l'écoute s'est terminée sans texte définitif");
                    said = said.or(self.dictation.failed());
                }
                EarEvent::PermissionAnswered => {
                    let text = format!("C'est noté. Appuie sur {} pour me parler", ear_setup::SHORTCUT);
                    self.notice = Some((Headline { text, tone: Tone::Done }, Instant::now() + NOTICE_FOR));
                }
            }
        }
        let now = self.started.elapsed().as_millis() as u64;
        // la fin de la phrase, détectée seule (écoute libre), ou la borne dure : le micro se
        // ferme, il n'est jamais ouvert plus longtemps que cela
        if said.is_none()
            && let Some(why) = self.dictation.due(now)
        {
            log::debug!("fin de l'écoute : {why:?}");
            if why == EndOfSpeech::NothingHeard {
                // pas un mot : on ne laisse pas au système le temps d'un dernier texte
                ear.cancel();
                said = self.dictation.failed();
            } else {
                ear.stop();
                self.dictation.end(now);
            }
            self.refresh = true;
        }
        if said.is_none() {
            said = self.dictation.tick(now);
            if said.is_some() {
                ear.cancel(); // le dernier mot n'est pas venu : on n'attend plus rien de cette écoute
            }
        }
        match said {
            Some(Said::Message(message)) => self.say(&message),
            Some(Said::Nothing) => self.notify("Je n'ai rien entendu", Tone::Failed),
            None => {}
        }
    }

    /// Fait dire quelque chose à Capri pendant quelques secondes.
    pub fn notify(&mut self, text: impl Into<String>, tone: Tone) {
        self.notice = Some((Headline { text: text.into(), tone }, Instant::now() + NOTICE_FOR));
        self.refresh = true;
    }

    /// Fait dire quelque chose à Capri pendant quelques secondes, mais à son tour : dès qu'elle
    /// est visible et libre (personne ne lui parle au micro, elle ne parle pas, aucun autre
    /// message de l'app n'est affiché). Un nouveau remplace celui qui attendait encore.
    pub fn announce(&mut self, text: impl Into<String>, tone: Tone) {
        self.announcement = Some(Headline { text: text.into(), tone });
        self.refresh = true;
    }

    /// Oublie le message qui attendait son tour, s'il y en a un.
    #[cfg(any(target_os = "macos", windows))]
    pub fn forget_announcement(&mut self) {
        self.announcement = None;
    }

    /// Le message qui attendait son tour s'affiche, si elle est libre (`here` : ni en train
    /// d'apparaître ni de s'effacer).
    fn deliver_announcement(&mut self, here: bool) {
        let notice_shown = self.notice.as_ref().is_some_and(|(_, until)| Instant::now() < *until);
        if !here
            || self.announcement.is_none()
            || notice_shown
            || self.dictation.is_active()
            || self.chat.is_busy()
        {
            return;
        }
        if let Some(headline) = self.announcement.take() {
            log::debug!("message de l'app affiché à son tour");
            self.notice = Some((headline, Instant::now() + NOTICE_FOR));
            self.refresh = true;
        }
    }

    /// L'intro commence : son bonjour, `line`, viendra après elle, si rien ne le fait oublier.
    pub fn expect_greeting(&mut self, line: &'static str) {
        self.hello = Hello::expect(line);
    }

    /// L'intro est finie ; `greets` : elle s'est jouée. Son bonjour, s'il est encore attendu, est
    /// dit dès qu'elle est là et libre, sans geste en cours (avant la ligne de Claude Code qui
    /// attendrait) : tombée du ciel, elle se relève d'abord.
    pub fn intro_over(&mut self, greets: bool) {
        self.hello.intro_over(greets);
        self.refresh = true;
    }

    /// Son bonjour est-il attendu, ou en attente d'être dit ? Elle ne commence alors aucun geste
    /// d'elle-même (`Look::set_greeting_due`).
    pub fn greeting_due(&self) -> bool {
        self.hello.is_due()
    }

    /// Oublie son bonjour, s'il n'a pas encore été dit (pendant l'intro comme après).
    pub fn forget_greeting(&mut self) {
        self.hello.forget();
    }

    /// Son bonjour, s'il attend et qu'elle est libre : là (`here`), personne ne lui parle au micro,
    /// et elle ne parle pas déjà.
    fn deliver_greeting(&mut self, here: bool) {
        let free = here && !self.dictation.is_active() && !self.chat.is_busy();
        if let Some(line) = self.hello.take(free) {
            self.chat.greet(line);
            self.refresh = true;
        }
    }

    /// L'utilisateur lui dit quelque chose : elle répond dans sa bulle.
    pub fn say(&mut self, message: &str) {
        self.hello.forget(); // on lui parle avant : son bonjour est oublié
        log::debug!("message de {} caractères", message.chars().count());
        self.chat.say(message);
        self.refresh = true;
    }

    /// La fait taire : elle arrête de répondre, sa bulle s'efface, et la ligne de Claude Code qui
    /// attendait son tour est oubliée.
    #[cfg(any(target_os = "macos", windows))]
    pub fn hush(&mut self) {
        self.hello.forget(); // pendant l'intro aussi : il n'y aura pas de bonjour
        self.chat.hush();
        if let Some(feed) = &mut self.feed {
            feed.drop_said();
        }
        self.refresh = true;
    }

    /// Si elle est libre, elle dit la ligne que Claude Code a écrite pour elle : elle est là
    /// (`here`), personne ne lui parle au micro, elle ne répond pas à l'utilisateur et ne parle
    /// pas déjà. Sinon la ligne attend son tour.
    fn relay_claude(&mut self, here: bool) {
        if !here || self.dictation.is_active() || self.chat.is_busy() {
            return;
        }
        let Some(said) = self.feed.as_mut().and_then(Feed::take_said) else { return };
        // le miroir a pu être désactivé depuis que le hook l'a lu : dans le doute, elle se tait
        let enabled = self
            .settings
            .as_deref()
            .is_some_and(|directory| hook_setup::load_mirror(directory).is_ok_and(|mirror| mirror.enabled));
        if !enabled {
            log::debug!("phrase de Claude Code ignorée : le miroir est désactivé");
            return;
        }
        // la longueur seulement : ce que Claude a écrit n'est jamais écrit dans le journal
        log::debug!("Claude Code lui fait dire {} caractères", said.text().chars().count());
        self.chat.relay(said.text());
        self.refresh = true;
    }

    /// La bulle où l'on répond à Claude Code vient de s'ouvrir, ou de se fermer.
    pub fn set_answering(&mut self, answering: bool) {
        if self.answering == answering {
            return;
        }
        (self.answering, self.refresh) = (answering, true);
        // un message de l'app tombé pendant que la bulle prenait la place n'a pas été vu : il a
        // droit à tout son temps, maintenant
        if let Some((_, until)) = self.notice.as_mut().filter(|_| !answering) {
            *until = Instant::now() + NOTICE_FOR;
        }
    }

    /// Garder, ou non, les événements de Claude Code pour cette bulle ; et ceux qui sont arrivés.
    pub fn keep_heard(&mut self, keep: bool) {
        if let Some(feed) = &mut self.feed {
            feed.keep_heard(keep);
        }
    }

    /// Un refus depuis cette bulle a arrêté Claude dans cette session : elle n'attend plus.
    pub fn claude_stopped(&mut self, session: &str) {
        if let Some(feed) = &mut self.feed {
            feed.stopped(session);
        }
        self.refresh = true;
    }

    pub fn take_heard(&mut self) -> Vec<capri_claude::Message> {
        self.feed.as_mut().map(Feed::take_heard).unwrap_or_default()
    }

    /// La mémoire des raisons de refus d'encaisser, que `claude::react` partage avec `listen_only`.
    pub fn refusals(&mut self) -> &mut crate::claude::Refusals {
        &mut self.refusals
    }

    /// Ce que Claude Code a fait depuis le dernier appel, et s'il attend encore l'utilisateur (voir
    /// `Feed::take_signals`) ; rien sans canal.
    pub fn take_signals(&mut self) -> crate::claude::Signals {
        self.feed.as_mut().map(Feed::take_signals).unwrap_or_default()
    }

    /// Bouge-t-elle les lèvres (voir `Chat::is_talking`) ?
    pub fn is_talking(&self) -> bool {
        self.chat.is_talking()
    }

    /// Se parle-t-on : on lui parle au micro (ou son dernier mot est encore attendu), ou elle
    /// parle, répond ou va répondre (`Chat::is_busy`) ? Elle ne change pas de place pendant ce
    /// temps.
    pub fn is_engaged(&self) -> bool {
        self.dictation.is_active() || self.chat.is_busy()
    }

    /// A-t-elle quelque chose à dire ou à montrer, à l'image `frame` : au-dessus de sa tête (ce
    /// qu'on lui dit, sa parole, un message de l'app, la ligne de Claude Code ou son activité, y
    /// compris en train de s'effacer), ou qui attend d'y être (la ligne de Claude Code, un message
    /// de l'app, son bonjour) ? Guettant, elle n'est alors pas timide (`capri_core::roam::Busy`).
    fn has_something(&self, frame: u64) -> bool {
        self.banner.pose(frame).is_some()
            || self.notice.as_ref().is_some_and(|(_, until)| Instant::now() < *until)
            || self.announcement.is_some()
            || self.hello.is_due()
            || self.is_engaged()
            || self.feed.as_ref().is_some_and(Feed::has_said)
    }

    /// Ce qui la retient, pour sa vie (`capri_core::roam::Busy`), à l'image `frame` : on se parle (ou
    /// le champ de saisie est ouvert, `input_open`) ; le curseur est sur elle (`hovered`) ; elle a
    /// quelque chose à dire ou à montrer ([`BannerView::has_something`]). Écrit ici une fois, et
    /// essayé.
    pub fn busy(&self, frame: u64, input_open: bool, hovered: bool) -> capri_core::roam::Busy {
        capri_core::roam::Busy {
            talking: self.is_engaged() || input_open,
            hovered,
            showing: self.has_something(frame),
        }
    }

    /// Arrête sa voix tout de suite, sans toucher à sa bulle.
    #[cfg(any(target_os = "macos", windows))]
    pub fn silence(&mut self) {
        self.chat.silence();
    }

    /// Ses réglages de la voix ont changé : ce qu'elle dit continue avec les nouveaux.
    #[cfg(any(target_os = "macos", windows))]
    pub fn refresh_voice(&mut self) {
        self.chat.refresh_voice();
    }

    /// Repart de zéro : elle se tait et oublie la conversation.
    #[cfg(any(target_os = "macos", windows))]
    pub fn forget(&mut self) {
        self.hello.forget(); // pendant l'intro aussi : il n'y aura pas de bonjour
        self.chat.forget();
        if let Some(feed) = &mut self.feed {
            feed.drop_said();
        }
        self.notify("C'est oublié, on repart de zéro", Tone::Done);
    }

    /// La densité de l'écran a changé : l'image est à retracer.
    pub fn rescaled(&mut self) {
        self.painted = None;
    }

    /// À chaque pas : met à jour ce qui s'affiche et, si cela a changé, son image. `here` : elle
    /// est là, ni en train d'apparaître ni de s'effacer (`Look::is_here`) ; sinon, la ligne de
    /// Claude Code et le message de l'app qui attendent leur tour attendent encore. `still` : aucun
    /// geste ne se joue (`Look::gesture`) ; sinon son bonjour attend encore (il couperait le geste).
    pub fn update(&mut self, frame: u64, scale: f64, renderer: &mut Renderer, here: bool, still: bool) {
        let fresh = self.feed.as_mut().is_some_and(Feed::pump);
        self.chat.pump();
        self.pump_ear();
        // la bulle est à la place de sa tête : ce qui attend son tour attend qu'elle se ferme
        let here = here && !self.answering;
        // son bonjour d'abord : il vient d'avant la ligne de Claude Code qui attendrait
        self.deliver_greeting(here && still);
        self.relay_claude(here);
        // après la ligne de Claude Code : sa parole passe avant un message de l'app
        self.deliver_announcement(here);
        self.ticks = self.ticks.wrapping_add(1);
        // sa parole avance « en deux », comme son bandeau et ses suites jouées une fois
        let speaking = self.chat.is_speaking() && frame / 2 != self.spoken_drawing;
        if fresh || speaking || self.refresh || self.ticks.is_multiple_of(REFRESH_EVERY) {
            self.refresh = false;
            self.spoken_drawing = frame / 2;
            self.choose(frame);
        }

        if let Painter::Loading(receiver) = &self.painter {
            match receiver.try_recv() {
                Ok(painter) => self.painter = Painter::Ready(Box::new(painter)),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    log::warn!("pas de bandeau : le chargement des polices a échoué");
                    self.painter = Painter::Unavailable;
                }
            }
        }

        match self.banner.pose(frame) {
            Some(pose) if self.painted.is_none_or(|painted| painted.generation != pose.generation) => {
                if let (Painter::Ready(painter), Some(shown)) =
                    (&mut self.painter, self.banner.content(frame))
                {
                    let image = match shown {
                        Shown::Line(headline) => {
                            painter.paint(&headline.text, &style(headline.tone), scale as f32)
                        }
                        Shown::Speech { text, more } => {
                            painter.paint_speech(text, *more, &SPEECH_STYLE, scale as f32)
                        }
                        Shown::Hearing(text) => {
                            painter.paint_speech(text, false, &HEARING_STYLE, scale as f32)
                        }
                    };
                    let sprite = SpriteImage { width: image.width, height: image.height, rgba: &image.rgba };
                    match renderer.set_banner(Some(sprite)) {
                        Ok(()) => {
                            let size = Vec2::new(image.width as f32, image.height as f32);
                            self.painted = Some(Painted { generation: pose.generation, size });
                        }
                        Err(err) => log::warn!("bandeau non affiché : {err}"),
                    }
                }
            }
            Some(_) => {}
            None => {
                if self.painted.take().is_some() {
                    let _ = renderer.set_banner(None);
                }
            }
        }
    }

    /// Décide de ce qui occupe la place au-dessus d'elle à partir de l'image `frame`.
    fn choose(&mut self, frame: u64) {
        // la bulle ouverte, un message de l'app attend qu'elle se ferme : son temps ne court pas
        if !self.answering && self.notice.as_ref().is_some_and(|(_, until)| Instant::now() >= *until) {
            self.notice = None;
        }
        if let Some(heard) = self.dictation.heard() {
            let hearing =
                Shown::Hearing(if heard.is_empty() { LISTENING.to_owned() } else { heard.to_owned() });
            // ce qu'elle comprend s'allonge et se corrige : pas d'à-coup
            let already_hearing = matches!(self.banner.content(frame), Some(Shown::Hearing(_)));
            return if already_hearing {
                self.banner.revise(hearing, frame)
            } else {
                self.banner.set(Some(hearing), frame)
            };
        }
        if let Some((text, more)) = self.chat.page() {
            let page = Shown::Speech { text, more };
            // un texte qui s'allonge ou une page qui tourne : pas d'à-coup
            let already_speaking = matches!(self.banner.content(frame), Some(Shown::Speech { .. }));
            return if already_speaking {
                self.banner.revise(page, frame)
            } else {
                self.banner.set(Some(page), frame)
            };
        }
        let line = match &self.notice {
            // la bulle est à sa place : le message l'attend
            _ if self.answering => None,
            Some((headline, _)) => Some(headline.clone()),
            None => self.feed.as_mut().and_then(Feed::headline),
        };
        self.banner.set(line.map(Shown::Line), frame);
    }

    /// Où et comment dessiner le bandeau à l'image `frame`, s'il y a lieu. `capri` : là où elle
    /// se tient (sans son flottement, pour que le texte reste lisible) ; `bounds` : l'écran.
    pub fn draw(&self, frame: u64, capri: Rect, bounds: Rect, scale: f64) -> Option<SpriteDraw> {
        let pose = self.banner.pose(frame)?;
        let painted = self.painted.filter(|painted| painted.generation == pose.generation)?;
        let unit = scale as f32;
        let at = place_banner(capri, painted.size, bounds, GAP_POINTS * unit);
        let size = painted.size * pose.scale;
        let min = at + (painted.size - size) * 0.5;
        let ghost = (GHOST_POINTS * unit).round();
        Some(SpriteDraw {
            min: [min.x.round(), min.y.round()],
            size: [size.x.round(), size.y.round()],
            ghost: [ghost, ghost],
            ghost_strength: capri_render::GHOST,
            // le texte ne « bout » pas : il doit rester lisible, et ne coûte rien au repos
            boil_seed: 0,
            boil: 0.0,
            opacity: pose.opacity,
            crop: capri_render::Crop::WHOLE,
            tint: capri_render::Tint::NONE,
            turn: capri_render::Turn::NONE,
            keep: capri_render::Keep::ALL,
        })
    }
}

/// Les couleurs du bandeau selon ce qu'il annonce.
fn style(tone: Tone) -> BannerStyle {
    match tone {
        Tone::Working => BannerStyle { text: [246, 240, 255, 255], fill: NIGHT, border: [115, 41, 224, 255] },
        // le rouge de Capri : c'est le seul cas où elle réclame ton attention
        Tone::Waiting => {
            BannerStyle { text: [255, 255, 255, 255], fill: [224, 35, 78, 245], border: [255, 214, 224, 255] }
        }
        Tone::Done => BannerStyle { text: [236, 255, 248, 255], fill: NIGHT, border: [64, 220, 170, 255] },
        Tone::Failed => BannerStyle { text: [255, 244, 236, 255], fill: NIGHT, border: [255, 138, 64, 255] },
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::keys::memory::MemoryKeys;

    /// Un bandeau sans polices, sans oreille, sans trousseau ni dossier de réglages, et, s'il y en a
    /// un, ce suivi de Claude Code : ce que l'app en lit pour sa vie, sans écran.
    fn quiet(feed: Option<Feed>) -> BannerView {
        BannerView {
            feed,
            chat: Chat::with_keys(None, Arc::new(MemoryKeys::default())),
            settings: None,
            ear: None,
            dictation: Dictation::new(),
            started: Instant::now(),
            banner: Banner::new(),
            notice: None,
            announcement: None,
            hello: Hello::default(),
            painter: Painter::Unavailable,
            painted: None,
            ticks: 0,
            refresh: false,
            spoken_drawing: u64::MAX,
            refusals: crate::claude::Refusals::default(),
            answering: false,
        }
    }

    #[test]
    fn a_message_of_the_app_waits_for_the_bubble_to_close() {
        let mut view = quiet(None);
        view.set_answering(true);
        view.notify("Un message", Tone::Failed);
        // bien plus tard, la bulle toujours ouverte : rien au-dessus d'elle, et rien de perdu
        view.notice.as_mut().expect("le message").1 = Instant::now();
        view.choose(10);
        assert!(view.banner.content(10).is_none() && view.notice.is_some());
        // elle se ferme : il s'affiche, avec tout son temps
        view.set_answering(false);
        view.choose(20);
        assert!(matches!(view.banner.content(20), Some(Shown::Line(line)) if line.text == "Un message"));
        assert!(view.notice.as_ref().is_some_and(|(_, until)| *until > Instant::now() + NOTICE_FOR / 2));
        // puis il s'en va comme d'habitude
        view.notice.as_mut().expect("le message").1 = Instant::now();
        view.choose(30);
        assert!(view.notice.is_none());
    }

    #[test]
    fn what_holds_her_back_says_whatever_she_has_to_say_or_show() {
        // rien : ni parole, ni curseur, rien à montrer
        let view = quiet(None);
        assert_eq!(view.busy(0, false, false), capri_core::roam::Busy::default());
        // le champ de saisie ouvert : on se parle ; le curseur sur elle : survolée
        assert!(view.busy(0, true, false).talking && view.busy(0, false, true).hovered);
        // son bonjour attendu (pendant l'intro, puis tant qu'il n'est pas dit)
        let mut view = quiet(None);
        view.expect_greeting("Salut");
        assert!(view.busy(0, false, false).showing, "son bonjour l'attend");
        view.forget_greeting();
        assert!(!view.busy(0, false, false).showing);
        // un message de l'app qui attend son tour
        let mut view = quiet(None);
        view.announce("Une version plus récente existe", capri_claude::Tone::Done);
        assert!(view.busy(0, false, false).showing, "un message de l'app l'attend");
        // un message de l'app affiché, puis au-dessus de sa tête
        let mut view = quiet(None);
        view.notify("Bonjour", capri_claude::Tone::Done);
        assert!(view.busy(0, false, false).showing, "un message de l'app");
        view.notice = None;
        view.choose(0);
        assert!(!view.busy(0, false, false).showing);
        view.banner.set(
            Some(Shown::Line(Headline { text: "Claude lit".into(), tone: capri_claude::Tone::Working })),
            0,
        );
        assert!(view.busy(0, false, false).showing, "quelque chose au-dessus de sa tête");
    }

    #[test]
    fn a_line_from_claude_waiting_for_her_is_something_to_say() {
        let mut base = std::env::temp_dir();
        if cfg!(unix) && base.as_os_str().len() > 55 {
            base = std::path::PathBuf::from("/tmp");
        }
        let dir = base.join(format!("capri-test-bandeau-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let endpoint =
            capri_ipc::Endpoint::at(dir.join(if cfg!(windows) { "hook-pipe.txt" } else { "hook.sock" }));
        let feed = Feed::start_at(endpoint.clone()).expect("le canal s'ouvre");
        let mut view = quiet(Some(feed));
        assert!(!view.busy(0, false, false).showing);
        let message = capri_claude::protocol::Message {
            v: capri_claude::protocol::VERSION,
            session: "s".into(),
            cwd: None,
            at_ms: 1,
            agent: None,
            event: capri_claude::protocol::Event::TurnEnd {
                said: Some(capri_claude::protocol::Said::new("Bien joué.".to_owned())),
            },
        };
        capri_ipc::send_line(&endpoint, &message.encode().unwrap(), Duration::from_secs(2)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let feed = view.feed.as_mut().unwrap();
        while !feed.pump() {
            assert!(Instant::now() < deadline, "le message n'arrive pas");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(view.busy(0, false, false).showing, "la ligne de Claude Code l'attend");
        drop(view);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Un canal neuf, au chemin court, propre à cet essai.
    fn channel(name: &str) -> (capri_ipc::Endpoint, std::path::PathBuf) {
        let mut base = std::env::temp_dir();
        if cfg!(unix) && base.as_os_str().len() > 55 {
            base = std::path::PathBuf::from("/tmp");
        }
        let dir = base.join(format!("capri-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let endpoint =
            capri_ipc::Endpoint::at(dir.join(if cfg!(windows) { "hook-pipe.txt" } else { "hook.sock" }));
        (endpoint, dir)
    }

    /// Un bureau sans fenêtres, le curseur en `cursor`.
    struct Bare {
        cursor: Option<Vec2>,
    }

    impl capri_core::roam::World for Bare {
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
        fn seen(&mut self, _stature: capri_core::perch::Stature) -> Option<Vec<capri_core::perch::Seen>> {
            None
        }
        fn recheck(
            &mut self,
            _capri: &mut capri_core::Capri,
            _stature: capri_core::perch::Stature,
            _lurking: Option<capri_core::perch::LurkStature>,
        ) {
        }
    }

    /// Capri debout, là, en bas à droite, avec ses planches debout (masques pleins).
    fn her() -> (capri_core::look::Look, capri_core::Capri) {
        use capri_core::look::{Look, Moves, Wardrobe};
        use capri_core::sheets::{self, stand};
        let full =
            |w: u32, h: u32| capri_core::AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: None,
            life: None,
            moves: Moves::default(),
        };
        let look = Look::new(wardrobe, 600.0);
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut capri = capri_core::Capri::new(look.standing_size(), screen, Vec2::new(2400.0, 1200.0));
        capri.set_feet(look.standing_feet());
        capri.step(0.0, 0);
        (look, capri)
    }

    /// Une commande a échoué : la ligne du journal dit qu'elle encaisse, ou pourquoi elle n'encaisse
    /// pas (`claude::failed`, que `claude::react` écrit), d'après les seuls états de son dessin, et
    /// seulement quand la raison diffère de la dernière écrite (`claude::Refusals`) ; jamais « elle
    /// vient d'en encaisser une », et encaisser remet la mémoire à zéro. La même forme, avec la même
    /// mémoire, quand elle n'est pas là pour y réagir (`listen_only`, `claude::forgotten_why`), avec
    /// un seul état, et rien quand elle est cachée.
    #[test]
    fn a_failed_command_says_whether_she_takes_it_and_else_why_once() {
        use crate::claude::{Refusals, failed, forgotten_why, unjolted_line};
        use capri_core::look::{Absence, Unjolted, Way};

        let line = |why: &str| Some(format!("une commande a échoué : elle n'encaisse pas ({why})"));
        let (mut look, mut capri) = her();
        let mut refusals = Refusals::default();
        look.set_greeting_due(true);
        // même raison trois fois : une ligne
        assert_eq!(failed(&mut look, &mut capri, 100, &mut refusals), line("son bonjour attend d'être dit"));
        assert_eq!(failed(&mut look, &mut capri, 100, &mut refusals), None);
        assert_eq!(failed(&mut look, &mut capri, 100, &mut refusals), None);
        look.set_greeting_due(false);
        assert_eq!(
            failed(&mut look, &mut capri, 101, &mut refusals).as_deref(),
            Some("une commande a échoué : elle encaisse")
        );
        // « elle vient d'en encaisser une » : jamais écrit
        assert_eq!(failed(&mut look, &mut capri, 102, &mut refusals), None);
        assert_eq!(unjolted_line(Some(Unjolted::TooSoon)), None);
        // la raison change : une ligne de plus, et la même ensuite se tait
        look.set_conversing(true);
        let later = 101 + capri_core::look::JOLT_EVERY;
        assert_eq!(failed(&mut look, &mut capri, later, &mut refusals), line("on se parle"));
        assert_eq!(failed(&mut look, &mut capri, later, &mut refusals), None);
        // après « elle encaisse », la même raison se réécrit (un dessin neuf : le geste d'avant,
        // qu'aucun pas ne finit ici, n'est pas ce qu'on essaie)
        let (mut look, mut capri) = her();
        look.set_conversing(false);
        assert_eq!(
            failed(&mut look, &mut capri, later, &mut refusals).as_deref(),
            Some("une commande a échoué : elle encaisse")
        );
        look.set_conversing(true);
        assert_eq!(
            failed(&mut look, &mut capri, later + capri_core::look::JOLT_EVERY, &mut refusals),
            line("on se parle")
        );
        assert_eq!(unjolted_line(None), line("raison inconnue"));
        // pas là : un seul état, sans parenthèses imbriquées ; cachée, rien
        for (absence, why) in [
            (Absence::Appearing, "elle apparaît"),
            (Absence::Traveling, "elle est en chemin"),
            (Absence::Vanishing, "elle s'efface pour une intro"),
            (Absence::Intro, "une intro se joue"),
        ] {
            assert_eq!(unjolted_line(Some(Unjolted::Away(absence))), line(why));
        }
        assert_eq!(unjolted_line(Some(Unjolted::Away(Absence::Hidden))), None);
        // ce qu'écrit `listen_only`, d'après son dessin : pendant le film du lancement, elle se croit
        // là, et c'est l'intro ; en chemin ; cachée, rien, pendant une intro comme ailleurs ; là, hors
        // intro, une raison inconnue
        let why_line =
            |look: &capri_core::look::Look, intro| Refusals::default().line(forgotten_why(look, intro));
        let (look, _) = her();
        assert_eq!(why_line(&look, true), line("une intro se joue"));
        assert_eq!(why_line(&look, false), line("raison inconnue"));
        let (mut look, mut capri) = her();
        assert!(look.travel(&mut capri, 0, Way::Glitch));
        assert_eq!(why_line(&look, false), line("elle est en chemin"));
        let (mut look, mut capri) = her();
        look.vanish(&mut capri, 0);
        assert!(look.is_hidden());
        assert_eq!(why_line(&look, false), None);
        assert_eq!(why_line(&look, true), None);
        // cachée, la mémoire n'est pas touchée : la raison d'avant se tait encore
        let mut refusals = Refusals::default();
        assert!(refusals.line(Some(Unjolted::Talking)).is_some());
        assert_eq!(refusals.line(Some(Unjolted::Away(Absence::Hidden))), None);
        assert_eq!(refusals.line(Some(Unjolted::Talking)), None);
        // `react` et `listen_only` partagent la mémoire : en chemin, la raison écrite par l'un se tait
        // chez l'autre
        let (mut look, mut capri) = her();
        assert!(look.travel(&mut capri, 0, Way::Glitch));
        let mut shared = Refusals::default();
        assert_eq!(failed(&mut look, &mut capri, 100, &mut shared), line("elle est en chemin"));
        assert_eq!(shared.line(forgotten_why(&look, false)), None);
        // oubliée faute d'être là : dite une fois, par `listen_only`
        let (endpoint, dir) = channel("oubliee");
        let mut feed = Feed::start_at(endpoint.clone()).expect("le canal s'ouvre");
        assert!(!feed.forget_signals(false), "rien n'a échoué");
        let message = capri_claude::Message {
            v: capri_claude::protocol::VERSION,
            session: "s".into(),
            cwd: None,
            at_ms: 1,
            agent: None,
            event: capri_claude::protocol::Event::ToolFailed {
                tool: "Bash".into(),
                id: None,
                error: None,
                interrupted: false,
                duration_ms: None,
            },
        };
        capri_ipc::send_line(&endpoint, &message.encode().unwrap(), std::time::Duration::from_secs(2))
            .unwrap();
        let started = std::time::Instant::now();
        while !feed.forget_signals(false) {
            assert!(started.elapsed() < std::time::Duration::from_secs(5), "le message n'arrive pas");
            std::thread::sleep(std::time::Duration::from_millis(5));
            feed.pump();
        }
        assert!(!feed.forget_signals(false), "une seule fois");
        drop(feed);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Un pas de l'app (`Running::tick`, `App::about_to_wait`), à l'image `frame` ; rend ce que
    /// Claude Code lui a fait faire.
    fn tick(
        view: &mut BannerView,
        roam: &mut crate::roam_view::RoamView,
        desk: &mut Bare,
        look: &mut capri_core::look::Look,
        capri: &mut capri_core::Capri,
        frame: u64,
    ) -> crate::claude::Signals {
        capri.step(1.0 / 24.0, frame);
        if look.is_gone() {
            // cachée : la boucle ne fait pas de pas
            view.listen_only(look, false);
            return crate::claude::Signals::default();
        }
        if look.is_away() {
            view.listen_only(look, false);
        } else if let Some(feed) = view.feed.as_mut() {
            feed.pump();
        }
        look.update(capri, frame, false, false);
        let signals = view.take_signals();
        let calls = crate::claude::react(signals, look, capri, frame, view.refusals());
        let now = frame as f64 / 24.0;
        roam.step(look, capri, desk, capri_core::roam::Busy::default(), calls, now, frame);
        signals
    }

    /// Claude Code l'appelle pendant qu'elle est en chemin vers une autre place (elle ne fait que
    /// s'effacer et réapparaître : `Look::is_away`), ou pendant qu'elle est cachée ; l'app fait ce
    /// qu'elle fait (`Running::tick`, `App::about_to_wait`) : `listen_only` tant qu'elle est partie ou
    /// s'efface, sinon le suivi relevé, puis `take_signals`, `claude::react` et sa vie
    /// (`RoamView::step`). En chemin, l'appel lui parvient une fois là, et elle vient près du curseur ;
    /// cachée, il est oublié, et montrée de nouveau elle ne vient pas. Une erreur et une fin de tour
    /// arrivées pendant ce temps sont oubliées dans les deux cas.
    #[test]
    fn a_call_on_her_way_reaches_her_once_there_but_hidden_it_is_forgotten() {
        use capri_claude::protocol::{Event, Message, VERSION};
        use capri_core::look::Way;

        use crate::roam_view::RoamView;

        for hidden in [false, true] {
            let (endpoint, dir) = channel(if hidden { "cachee" } else { "en-chemin" });
            let mut view = quiet(Some(Feed::start_at(endpoint.clone()).expect("le canal s'ouvre")));
            let (mut look, mut capri) = her();
            let mut roam = RoamView::new(true, false, 7, capri_core::roam::Shyness::Normal);
            let cursor = Vec2::new(600.0, 500.0);
            let mut desk = Bare { cursor: Some(cursor) };
            let mut frame = 24;
            if hidden {
                look.vanish(&mut capri, frame);
                assert!(look.is_hidden());
            } else {
                assert!(look.travel(&mut capri, frame, Way::Glitch));
            }
            let send = |event: Event| {
                let message =
                    Message { v: VERSION, session: "s".into(), cwd: None, at_ms: 1, agent: None, event };
                capri_ipc::send_line(&endpoint, &message.encode().unwrap(), Duration::from_secs(2)).unwrap();
            };
            send(Event::ToolFailed {
                tool: "Bash".into(),
                id: None,
                error: None,
                interrupted: false,
                duration_ms: None,
            });
            send(Event::TurnEnd { said: None });
            send(Event::NeedsPermission { tool: "Bash".into(), summary: None });
            // jusqu'à ce que l'appel soit relevé (le suivi le dit en attente)
            let started = Instant::now();
            let seen = loop {
                frame += 1;
                let signals = tick(&mut view, &mut roam, &mut desk, &mut look, &mut capri, frame);
                if signals.waiting || (hidden && view.take_signals().waiting) {
                    break signals;
                }
                assert!(started.elapsed() < Duration::from_secs(5), "les messages n'arrivent pas");
                std::thread::sleep(Duration::from_millis(5));
            };
            // ni l'erreur ni la fin du tour ; l'appel, seulement en chemin
            assert!(!seen.failed && !seen.turn_end, "{seen:?}");
            assert_eq!(seen.called, !hidden, "{seen:?}");
            if hidden {
                look.appear(&mut capri, frame);
                roam.came_back(frame as f64 / 24.0, &capri);
            }
            for _ in 0..24 * 6 {
                frame += 1;
                tick(&mut view, &mut roam, &mut desk, &mut look, &mut capri, frame);
            }
            let close = capri_core::summon::near(look.visible(&capri), cursor, 600.0);
            assert_eq!(close, !hidden, "cachée {hidden} : elle en {:?}", capri.feet());
            assert!(look.is_here());
            drop(view);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
