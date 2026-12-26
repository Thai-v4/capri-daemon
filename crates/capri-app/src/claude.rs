//! Ce que Claude Code est en train de faire, d'après les événements que `capri-hook` envoie.
//!
//! Un thread attend les lignes sur le canal local et les passe à la boucle principale, qui tient
//! à jour le suivi des sessions. Aucun modèle n'est appelé : tout vient des hooks.
//!
//! Avec le miroir, une fin de tour peut porter la ligne que Claude a écrite pour Capri : elle
//! attend ici (`capri_claude::mirror::Waiting` : la plus récente seulement, pas trop longtemps)
//! que Capri soit libre de la dire. Elle n'est jamais écrite dans le journal, sa longueur
//! seulement. Des événements, le journal n'écrit que leur forme pour lui
//! (`capri_claude::protocol::Message::for_log`), jamais un texte écrit par Claude.
//!
//! Quand la session principale finit son tour (`Message::ends_main_turn`), elle le retient
//! jusqu'à ce que la boucle le relève ([`Feed::take_signals`]) : Capri sourit alors, si elle est
//! libre (`capri_core::look::Look::cheer`). De même quand Claude Code attend une réponse de
//! l'utilisateur (`Message::waits_for_the_user` : une permission, une question, une notification
//! qui l'attend) : endormie, Capri se réveille, et sa vie la fait venir près du curseur
//! (`capri_core::summon`), où elle reste tant qu'une session attend (le suivi des sessions,
//! `Tracker::awaits_the_user`) ; et quand une commande échoue dans la session principale, sans que
//! l'utilisateur l'ait interrompue (`Message::fails_in_main_session`) : elle encaisse
//! (`capri_core::look::Look::jolt`). Ce qu'elle en fait, dans l'ordre, est écrit une fois :
//! [`react`]. Rien d'autre n'en est gardé (ni l'erreur, ni l'outil, ni la question).

use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use capri_claude::mirror::Waiting;
use capri_claude::protocol::{Event, MAX_LINE_BYTES, Said};
use capri_claude::{Headline, Message, Tracker};
use capri_core::Capri;
use capri_core::look::{Absence, Look, Unjolted};
use capri_core::summon::Calls;
use capri_ipc::{Endpoint, IpcError, Listener};

/// Ce que Claude Code a fait depuis le dernier pas, relevé une seule fois ([`Feed::take_signals`]),
/// et ce qu'il fait encore.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signals {
    /// La session principale a fini son tour (`Message::ends_main_turn`).
    pub turn_end: bool,
    /// Un message a dit que Claude Code attend une réponse de l'utilisateur
    /// (`Message::waits_for_the_user`).
    pub called: bool,
    /// Une commande a échoué dans la session principale, sans interruption
    /// (`Message::fails_in_main_session`).
    pub failed: bool,
    /// Une session attend encore l'utilisateur, maintenant (`Tracker::awaits_the_user`).
    pub waiting: bool,
}

/// Ce qu'elle fait de ce que Claude Code a fait depuis le dernier pas, à l'image `frame` : une
/// commande a échoué, elle encaisse (`Look::jolt`, sur ce qu'elle est avant tout le reste : une
/// erreur ne la réveille pas) ; la session principale a fini son tour, elle sourit (`Look::cheer`) ;
/// Claude Code attend une réponse, endormie, elle se réveille (`Look::stir`). Chacun seulement si
/// elle le peut, et le journal le dit. Rend ce que sa vie doit en savoir pour venir près du curseur
/// (`capri_core::roam::Roamer::hear`).
pub fn react(
    signals: Signals,
    look: &mut Look,
    capri: &mut Capri,
    frame: u64,
    refusals: &mut Refusals,
) -> Calls {
    if signals.failed
        // hors de la macro : elle n'évalue ses arguments que si le niveau est écrit
        && let Some(line) = failed(look, capri, frame, refusals)
    {
        log::info!("{line}");
    }
    if signals.turn_end && look.cheer(capri, frame) {
        log::debug!("Claude Code a fini son tour : elle sourit");
    }
    if signals.called && look.stir(capri, frame) {
        log::debug!("Claude Code attend une réponse : elle se réveille");
    }
    Calls { called: signals.called, waiting: signals.waiting }
}

/// Une commande a échoué, à l'image `frame` : elle encaisse si elle le peut (`Look::jolt`) ; rend la
/// ligne du journal : « elle encaisse », ou pourquoi elle n'encaisse pas, une fois par raison
/// (voir [`Refusals`] ; rien si elle est cachée).
pub(crate) fn failed(
    look: &mut Look,
    capri: &mut Capri,
    frame: u64,
    refusals: &mut Refusals,
) -> Option<String> {
    // pourquoi elle n'encaisserait pas, sur ce qu'elle est avant : rien n'est changé
    let why = look.unjolted(capri, frame);
    if look.jolt(capri, frame) {
        refusals.took();
        Some("une commande a échoué : elle encaisse".to_owned())
    } else {
        refusals.line(why)
    }
}

/// La dernière raison de refus écrite au journal : Claude Code compte comme erreur une commande qui
/// sort en erreur sans gravité, une session chargée en produit des centaines par heure, et le
/// journal est borné. Une raison de refus ne s'écrit donc que si elle diffère de la dernière
/// écrite ; quand elle encaisse, la mémoire est remise à zéro. Une seule mémoire pour [`react`] et
/// `BannerView::listen_only`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Refusals {
    /// `None` : rien d'écrit depuis qu'elle a encaissé (ou depuis le lancement) ; `Some(raison)`,
    /// où la raison est celle de `Look::unjolted`, `None` si inconnue.
    last: Option<Option<Unjolted>>,
}

impl Refusals {
    /// La ligne à écrire pour ce refus, s'il y en a une, et la mémoire mise à jour. Jamais rien
    /// pour [`unjolted_line`] qui se tait (cachée, « elle vient d'en encaisser une »), et ceux-là
    /// ne touchent pas à la mémoire.
    pub fn line(&mut self, why: Option<Unjolted>) -> Option<String> {
        let line = unjolted_line(why)?;
        if self.last == Some(why) {
            return None;
        }
        self.last = Some(why);
        Some(line)
    }

    /// Elle vient d'encaisser : la même raison se réécrira à la fois suivante.
    pub fn took(&mut self) {
        self.last = None;
    }
}

/// La ligne du journal d'une commande qui a échoué sans qu'elle encaisse, avec ce qui l'en a
/// empêchée (`Look::unjolted` : des états de son dessin, rien de l'erreur), de la même forme que
/// « une commande a échoué : elle encaisse ». Rien si elle est cachée (c'est voulu : l'utilisateur
/// peut la masquer des heures pendant que Claude Code travaille), ni pour `Unjolted::TooSoon` (le
/// cas ordinaire : la ligne « elle encaisse » de moins de dix secondes plus haut le dit déjà).
/// Les raisons ne s'écrivent qu'au changement : voir [`Refusals`].
pub fn unjolted_line(why: Option<Unjolted>) -> Option<String> {
    if matches!(why, Some(Unjolted::Away(Absence::Hidden) | Unjolted::TooSoon)) {
        return None;
    }
    let why = why.map_or("raison inconnue", Unjolted::describe);
    Some(format!("une commande a échoué : elle n'encaisse pas ({why})"))
}

/// Une commande a échoué pendant qu'elle n'est pas là pour y réagir, et `BannerView::listen_only`
/// l'oublie : la raison, où elle en est, un seul état (`Look::absence`), à écrire par
/// [`Refusals::line`] ; cachée, [`unjolted_line`] se tait. `intro` : une intro se joue (pendant le
/// film du lancement, son dessin, pas encore entré en scène, se croit là : seule l'app sait que le
/// film se joue).
pub fn forgotten_why(look: &Look, intro: bool) -> Option<Unjolted> {
    match look.absence() {
        Some(absence) => Some(Unjolted::Away(absence)),
        None if intro => Some(Unjolted::Away(Absence::Intro)),
        None => None,
    }
}

pub struct Feed {
    messages: Receiver<Message>,
    tracker: Tracker,
    /// La ligne de Claude pour Capri qui attend d'être dite.
    waiting: Waiting,
    /// La session principale a fini son tour depuis la dernière fois qu'on l'a relevé.
    turn_end: bool,
    /// Claude Code attend une réponse de l'utilisateur depuis la dernière fois qu'on l'a relevé.
    awaits: bool,
    /// Une commande a échoué dans la session principale depuis la dernière fois qu'on l'a relevé.
    failed: bool,
    /// Origine de l'horloge du suivi.
    origin: Instant,
    endpoint: Endpoint,
    /// Les événements depuis le dernier relevé, pour la bulle où l'on répond (`answers_view`) :
    /// seulement si elle est allumée.
    heard: Vec<Message>,
    keep_heard: bool,
}

impl Drop for Feed {
    /// Le thread d'écoute ne s'arrête qu'avec le processus : c'est ici qu'on range le canal.
    fn drop(&mut self) {
        capri_ipc::retire(&self.endpoint);
    }
}

impl Feed {
    /// Ouvre le canal et commence à écouter. `None` si c'est impossible : Capri vit très bien
    /// sans bandeau.
    pub fn start() -> Option<Self> {
        let endpoint = Endpoint::for_current_user()
            .inspect_err(|err| log::warn!("pas de canal pour Claude Code : {err}"))
            .ok()?;
        Self::start_at(endpoint)
    }

    /// Comme [`Feed::start`], sur ce canal.
    pub(crate) fn start_at(endpoint: Endpoint) -> Option<Self> {
        let mut listener = match Listener::bind(&endpoint, MAX_LINE_BYTES) {
            Ok(listener) => listener,
            Err(IpcError::AlreadyRunning) => {
                log::warn!("une autre Capri écoute déjà Claude Code : pas de bandeau dans celle-ci");
                return None;
            }
            Err(err) => {
                log::warn!("impossible d'écouter Claude Code sur {} : {err}", endpoint.path().display());
                return None;
            }
        };

        let (sender, messages) = channel();
        std::thread::Builder::new()
            .name("capri-claude".to_owned())
            .spawn(move || {
                loop {
                    match listener.next_line() {
                        Ok(line) => match Message::decode(&line) {
                            // la boucle principale est partie : plus personne à prévenir
                            Ok(message) => {
                                if sender.send(message).is_err() {
                                    break;
                                }
                            }
                            Err(err) => log::debug!("message de hook ignoré : {err}"),
                        },
                        Err(err) => {
                            log::warn!("écoute de Claude Code interrompue : {err}");
                            break;
                        }
                    }
                }
            })
            .inspect_err(|err| log::warn!("impossible de lancer l'écoute de Claude Code : {err}"))
            .ok()?;

        log::info!("à l'écoute de Claude Code sur {}", endpoint.path().display());
        Some(Self {
            messages,
            tracker: Tracker::new(),
            waiting: Waiting::new(),
            turn_end: false,
            awaits: false,
            failed: false,
            origin: Instant::now(),
            endpoint,
            heard: Vec::new(),
            keep_heard: false,
        })
    }

    fn now_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }

    /// Prend en compte les messages arrivés depuis le dernier appel. `true` s'il y en a eu.
    pub fn pump(&mut self) -> bool {
        let now_ms = self.now_ms();
        let mut any = false;
        while let Ok(mut message) = self.messages.try_recv() {
            // sa forme pour le journal : ni résumé, ni message, ni erreur, ni chemin, ni modèle, ni
            // identifiant de session, seulement des noms, des catégories, des durées et des longueurs
            log::debug!("Claude Code : {}", message.for_log());
            self.turn_end |= message.ends_main_turn();
            self.awaits |= message.waits_for_the_user();
            self.failed |= message.fails_in_main_session();
            match &mut message.event {
                Event::TurnEnd { said } => {
                    if let Some(said) = said.take() {
                        self.waiting.offer(said, &message.session, now_ms);
                    }
                }
                // un nouveau prompt, ou la fin de la session : sa phrase d'avant serait périmée
                Event::TurnStart | Event::SessionEnd { .. } => self.waiting.moved_on(&message.session),
                _ => {}
            }
            self.tracker.apply(&message, now_ms);
            if self.keep_heard {
                self.heard.push(message);
            }
            any = true;
        }
        any
    }

    /// La ligne de Claude pour Capri à dire maintenant, s'il y en a une qui n'est pas périmée.
    /// Rendue une seule fois.
    pub fn take_said(&mut self) -> Option<Said> {
        let now_ms = self.now_ms();
        self.waiting.take(now_ms)
    }

    /// Une ligne de Claude pour Capri attend-elle d'être dite (sans la prendre) ?
    pub fn has_said(&self) -> bool {
        self.waiting.is_waiting(self.now_ms())
    }

    /// Ce que Claude Code a fait depuis le dernier appel (sa fin de tour, un appel à l'utilisateur,
    /// une commande qui échoue : rendus une seule fois), et si une session attend encore
    /// l'utilisateur maintenant.
    pub fn take_signals(&mut self) -> Signals {
        let now_ms = self.now_ms();
        Signals {
            turn_end: std::mem::take(&mut self.turn_end),
            called: std::mem::take(&mut self.awaits),
            failed: std::mem::take(&mut self.failed),
            waiting: self.tracker.awaits_the_user(now_ms),
        }
    }

    /// L'utilisateur vient de refuser depuis la bulle : cette session s'est arrêtée.
    pub fn stopped(&mut self, session: &str) {
        let now_ms = self.now_ms();
        self.tracker.stopped(session, now_ms);
    }

    /// Garder, ou non, les événements pour la bulle.
    pub fn keep_heard(&mut self, keep: bool) {
        self.keep_heard = keep;
        self.heard.clear();
    }

    /// Les événements depuis le dernier appel, s'ils sont gardés.
    pub fn take_heard(&mut self) -> Vec<Message> {
        std::mem::take(&mut self.heard)
    }

    /// Oublie ce que Claude Code a fait depuis le dernier relevé, sans l'avoir relevé (elle n'est pas
    /// là pour y réagir) : sa fin de tour, une commande qui a échoué, et son appel à l'utilisateur,
    /// sauf `keep_call` (elle est en chemin, et l'appel l'attendra là-bas).
    /// Rend `true` si une commande qui avait échoué est ainsi oubliée (pour le journal).
    pub fn forget_signals(&mut self, keep_call: bool) -> bool {
        self.turn_end = false;
        self.awaits &= keep_call;
        std::mem::take(&mut self.failed)
    }

    /// Oublie la ligne qui attendait : on a fait taire Capri (depuis son menu).
    #[cfg(any(target_os = "macos", windows, test))]
    pub fn drop_said(&mut self) {
        self.waiting.clear();
    }

    /// Ce que le bandeau doit dire maintenant.
    pub fn headline(&mut self) -> Option<Headline> {
        let now_ms = self.now_ms();
        self.tracker.headline(now_ms)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    /// Un canal neuf, au chemin court, propre à ce test.
    fn endpoint(name: &str) -> Endpoint {
        let mut base = std::env::temp_dir();
        if cfg!(unix) && base.as_os_str().len() > 55 {
            base = PathBuf::from("/tmp");
        }
        let dir = base.join(format!("capri-test-feed-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Endpoint::at(dir.join(if cfg!(windows) { "hook-pipe.txt" } else { "hook.sock" }))
    }

    /// Envoie cet événement comme le ferait `capri-hook`, et attend que le suivi l'ait reçu.
    fn deliver(feed: &mut Feed, endpoint: &Endpoint, event: Event) {
        let message = Message {
            v: capri_claude::protocol::VERSION,
            session: "s".into(),
            cwd: None,
            at_ms: 1,
            agent: None,
            event,
        };
        capri_ipc::send_line(endpoint, &message.encode().unwrap(), Duration::from_secs(2)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !feed.pump() {
            assert!(Instant::now() < deadline, "le message n'arrive pas");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn said(text: &str) -> Option<Said> {
        Some(Said::new(text.to_owned()))
    }

    #[test]
    fn the_latest_line_for_capri_waits_for_her_and_the_banner_still_says_claude_is_done() {
        let endpoint = endpoint("phrase");
        let mut feed = Feed::start_at(endpoint.clone()).expect("le canal s'ouvre");
        assert_eq!(feed.take_said(), None);
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: said("Première.") });
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: said("Seconde.") });
        assert_eq!(feed.take_said(), said("Seconde."), "la plus récente seulement");
        assert_eq!(feed.take_said(), None, "une seule fois");
        assert_eq!(
            feed.headline().map(|h| h.text).as_deref(),
            Some("Claude a fini"),
            "le bandeau, comme avant"
        );
        // la fin de son tour, une fois
        assert!(feed.take_signals().turn_end);
        assert!(!feed.take_signals().turn_end);

        // une fin de tour sans phrase n'efface pas celle qui attend ; la faire taire, si
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: said("Encore.") });
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: None });
        assert_eq!(feed.take_said(), said("Encore."));
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: said("Tue.") });
        feed.drop_said();
        assert_eq!(feed.take_said(), None);
        // un nouveau prompt dans la même session : la phrase du tour d'avant n'est plus dite
        deliver(&mut feed, &endpoint, Event::TurnEnd { said: said("Périmée.") });
        deliver(&mut feed, &endpoint, Event::TurnStart);
        assert_eq!(feed.take_said(), None);
        // un sous-agent qui finit n'est pas la fin de son tour
        assert!(feed.take_signals().turn_end);
        deliver(&mut feed, &endpoint, Event::AgentEnd { agent_type: None, agent_id: None });
        assert!(!feed.take_signals().turn_end);
        // Claude Code attend l'utilisateur : l'appel une fois, l'attente tant qu'elle dure ; un outil
        // ordinaire, non
        assert_eq!(feed.take_signals(), Signals::default());
        deliver(&mut feed, &endpoint, Event::NeedsPermission { tool: "Bash".into(), summary: None });
        assert_eq!(feed.take_signals(), Signals { called: true, waiting: true, ..Signals::default() });
        assert_eq!(feed.take_signals(), Signals { waiting: true, ..Signals::default() }, "une seule fois");
        // l'outil part (la permission accordée), puis finit : plus personne n'attend
        deliver(&mut feed, &endpoint, Event::ToolStart { tool: "Bash".into(), id: None, summary: None });
        assert!(!feed.take_signals().called, "un outil ordinaire n'appelle personne");
        deliver(&mut feed, &endpoint, Event::ToolEnd { tool: "Bash".into(), id: None, duration_ms: None });
        assert_eq!(feed.take_signals(), Signals::default(), "il a repris : plus personne n'attend");
        // une commande qui échoue : une fois ; interrompue par l'utilisateur, non
        let failed = |interrupted: bool| Event::ToolFailed {
            tool: "Bash".into(),
            id: None,
            error: Some("Exit code 1".into()),
            interrupted,
            duration_ms: None,
        };
        deliver(&mut feed, &endpoint, failed(true));
        assert!(!feed.take_signals().failed);
        deliver(&mut feed, &endpoint, failed(false));
        assert_eq!(feed.take_signals(), Signals { failed: true, ..Signals::default() });
        assert!(!feed.take_signals().failed, "une seule fois");
        drop(feed);
        assert!(!endpoint.path().exists(), "le canal est rangé");
        let _ = std::fs::remove_dir_all(endpoint.path().parent().unwrap());
    }

    #[test]
    fn a_command_failing_inside_a_sub_agent_does_not_count() {
        let endpoint = endpoint("agent");
        let mut feed = Feed::start_at(endpoint.clone()).expect("le canal s'ouvre");
        let message = Message {
            v: capri_claude::protocol::VERSION,
            session: "s".into(),
            cwd: None,
            at_ms: 1,
            agent: Some("Explore".into()),
            event: Event::ToolFailed {
                tool: "Bash".into(),
                id: None,
                error: None,
                interrupted: false,
                duration_ms: None,
            },
        };
        capri_ipc::send_line(&endpoint, &message.encode().unwrap(), Duration::from_secs(2)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !feed.pump() {
            assert!(Instant::now() < deadline, "le message n'arrive pas");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(feed.take_signals(), Signals::default());
        drop(feed);
        let _ = std::fs::remove_dir_all(endpoint.path().parent().unwrap());
    }

    /// Capri debout, là, avec ses planches debout et de vie, son sourire et son sommeil debout
    /// (masques pleins : rien n'est lu sur le disque).
    fn her() -> (Look, Capri) {
        use capri_core::look::{Moves, NapMasks, Wants, Wardrobe};
        use capri_core::sheets::{self, life, stand};
        use capri_core::{AlphaMask, Rect, Vec2};
        let full = |w: u32, h: u32| AlphaMask::from_rgba(w, h, &vec![255; (w * h * 4) as usize], 96, 0);
        let body = || full(life::CELL_WIDTH, sheets::CELL_HEIGHT);
        let wardrobe = Wardrobe {
            cutout: full(220, 420),
            stand: Some(full(stand::CELL_WIDTH, sheets::CELL_HEIGHT)),
            perch: None,
            life: Some(body()),
            moves: Moves { grin: Some(body()), ..Moves::default() },
        };
        let mut look = Look::new(wardrobe, 600.0);
        look.offer(Wants { lying: false, sleeping: true });
        look.dress_sleeping(Some(NapMasks { sleep: body(), wake: body() }));
        let screen = Rect::new(Vec2::ZERO, Vec2::new(3024.0, 1964.0));
        let mut capri = Capri::new(look.standing_size(), screen, Vec2::new(1000.0, 800.0));
        capri.set_feet(look.standing_feet());
        capri.step(0.0, 0);
        look.enter(&mut capri, 0);
        for frame in [1, 100] {
            capri.step(0.0, frame);
            look.update(&mut capri, frame, false, false);
        }
        assert!(look.is_here());
        (look, capri)
    }

    #[test]
    fn what_claude_code_did_makes_her_jolt_grin_or_wake_and_tells_her_life_whether_it_waits() {
        use capri_core::look::{Gesture, Rest};
        // rien : rien ne se joue, et sa vie n'apprend rien
        let mut r = Refusals::default();
        let (mut look, mut c) = her();
        assert_eq!(react(Signals::default(), &mut look, &mut c, 100, &mut r), Calls::default());
        assert_eq!(look.gesture(), None);
        // une commande qui échoue : elle encaisse
        let failed = Signals { failed: true, ..Signals::default() };
        assert_eq!(react(failed, &mut look, &mut c, 100, &mut r), Calls::default());
        assert_eq!(look.gesture(), Some(Gesture::Jolt));
        // sa fin de tour : elle sourit
        let (mut look, mut c) = her();
        react(Signals { turn_end: true, ..Signals::default() }, &mut look, &mut c, 100, &mut r);
        assert_eq!(look.gesture(), Some(Gesture::Grin));
        // une erreur et la fin du tour ensemble : elle encaisse d'abord, un geste à la fois
        let (mut look, mut c) = her();
        react(Signals { turn_end: true, failed: true, ..Signals::default() }, &mut look, &mut c, 100, &mut r);
        assert_eq!(look.gesture(), Some(Gesture::Jolt));
        // Claude Code l'appelle et attend : sa vie le sait, et l'appel une fois
        let (mut look, mut c) = her();
        let called = Signals { called: true, waiting: true, ..Signals::default() };
        assert_eq!(react(called, &mut look, &mut c, 100, &mut r), Calls { called: true, waiting: true });
        let waiting = Signals { waiting: true, ..Signals::default() };
        assert_eq!(react(waiting, &mut look, &mut c, 101, &mut r), Calls { called: false, waiting: true });
        // endormie debout : l'appel la réveille ; une erreur, non (ni le glitch, ni le réveil)
        let (mut look, mut c) = her();
        assert!(look.doze(&mut c, 100));
        react(failed, &mut look, &mut c, 101, &mut r);
        assert_eq!((look.rest(), look.gesture()), (Rest::Asleep { lying: false }, None));
        react(
            Signals { called: true, failed: true, waiting: true, ..Signals::default() },
            &mut look,
            &mut c,
            102,
            &mut r,
        );
        assert_eq!(
            (look.rest(), look.gesture()),
            (Rest::Waking, None),
            "réveillée par l'appel, pas d'erreur"
        );
    }
}
