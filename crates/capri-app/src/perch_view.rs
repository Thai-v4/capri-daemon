//! Elle s'assoit sur tes fenêtres (jalon 3) : quand lire la liste des fenêtres, et ce que Capri
//! en fait. Les décisions sont dans `capri_core::perch`, la liste dans `capri_platform::desk`.
//!
//! La liste n'est lue que quand elle sert :
//! - une fois quand on la lâche doucement ou qu'un lancer s'arrête, pour chercher un bord sous ses
//!   pieds ;
//! - pendant qu'elle est posée, à la cadence de `perch::Watch` : 4 fois par seconde quand rien ne
//!   bouge, à chaque rafraîchissement de l'écran (120 fois par seconde en ProMotion) pendant que sa
//!   fenêtre bouge ou qu'un bouton de la souris est enfoncé, et encore une demi-seconde après. La
//!   boucle se réveille alors aussi souvent (`hurried`, et `capri_core::pace`). Une lecture coûte
//!   0,16 à 0,17 ms en médiane et 0,25 à 0,4 ms en moyenne sur un MacBook Pro M5 Pro ; pendant
//!   qu'une fenêtre bouge, elle dure 3,5 ms, dont 0,15 ms de processeur : le reste est l'attente du
//!   serveur de fenêtres (voir le README) ;
//! - une fois quand elle choisit d'elle-même où aller, ou qu'on lui demande de changer de place
//!   (`roam_view`, [`PerchView::windows`]) ; et, quand elle y va s'asseoir, juste avant qu'elle
//!   apparaisse sur son bord ([`PerchView::arrived`]) : c'est la première lecture de sa veille
//!   posée, avancée, pour qu'elle n'apparaisse pas sur une fenêtre partie ou déplacée depuis
//!   qu'elle l'a choisie.
//!
//! Jamais pendant qu'on la tient ou qu'elle vole, jamais quand elle est cachée (la boucle ne
//! l'appelle pas), jamais quand c'est désactivé. Le journal n'en dit que des nombres.
//!
//! **Pour s'allonger** : de la lecture qu'elle fait déjà posée (ou après un changement de taille),
//! elle déduit aussi s'il y a la place pour elle allongée là où elle est
//! (`capri_core::perch::fits` : [`PerchView::room_to_lie`]). Aucune lecture de plus.
//!
//! **Quand elle guette** derrière le côté d'une fenêtre (sa vie l'y met, `roam_view`), elle suit sa
//! fenêtre comme posée : la même veille, à la même cadence (`perch::Watch`), la même lecture
//! (`capri_core::perch::follow_flank`), et rien d'autre. Son côté parti, recouvert, sorti de
//! l'écran, sans la place, ou la case décochée : elle ne guette plus, debout, là où elle est.
//!
//! **Depuis un bord de l'écran**, la même veille, à la même cadence, ne lit jamais la liste : elle
//! suit l'écran et ce que laissent la barre des menus et le Dock (`Overlay::work_area`,
//! `capri_core::perch::follow_edge`), et ne presse jamais la boucle (rien ne bouge avec elle). La
//! case « S'asseoir sur les fenêtres » n'y fait rien. Plus la place : elle ne guette plus, debout.

use capri_core::perch::{self, Kept, LurkStature, Seen, Stature, Watch};
use capri_core::{Capri, Rect, Stance, Vec2};
use capri_platform::Overlay;
use capri_platform::desk::{self, DeskError};

pub struct PerchView {
    enabled: bool,
    watch: Watch,
    /// D'après la dernière lecture faite posée : il y a la place pour elle allongée, là où elle est.
    room_to_lie: bool,
    /// Au pas précédent, on la tenait ou elle volait.
    moving: bool,
    /// Ce système n'a pas de liste des fenêtres, et le journal l'a déjà dit.
    told_unavailable: bool,
    /// En version de débogage, pendant `CAPRI_PERCH_REHEARSAL` : chaque lecture et chaque image
    /// dessinée pendant qu'elle est posée, pour mesurer son retard sur sa fenêtre.
    #[cfg(debug_assertions)]
    pub trace: Option<crate::perch_rehearsal::Trace>,
    /// En version de débogage : combien de fois la liste a été lue, et combien d'images ont été
    /// dessinées, depuis le lancement.
    #[cfg(debug_assertions)]
    pub reads: u64,
    #[cfg(debug_assertions)]
    pub drawn: u64,
    /// En version de débogage, pendant `CAPRI_PERCH_REHEARSAL` : faire comme si un bouton de la
    /// souris était enfoncé.
    #[cfg(debug_assertions)]
    pub pretend_pressed: bool,
}

impl PerchView {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            watch: Watch::new(),
            room_to_lie: false,
            moving: false,
            told_unavailable: false,
            #[cfg(debug_assertions)]
            trace: None,
            #[cfg(debug_assertions)]
            reads: 0,
            #[cfg(debug_assertions)]
            drawn: 0,
            #[cfg(debug_assertions)]
            pretend_pressed: false,
        }
    }

    /// Un bouton de la souris est-il enfoncé (l'indice qu'une fenêtre va peut-être bouger) ?
    fn mouse_down(&self) -> bool {
        #[cfg(debug_assertions)]
        if self.pretend_pressed {
            return true;
        }
        desk::mouse_down()
    }

    /// À chaque pas de la boucle, après celui de Capri, à l'instant `now` (secondes) : si elle
    /// vient de s'arrêter (lâchée doucement, ou au bout d'un lancer), se pose-t-elle sur un bord ?
    /// Posée, elle suit sa fenêtre, ou la quitte ; guettant, de même. `period` : la durée d'un
    /// rafraîchissement de l'écran, en secondes ; `statures` : ce qu'il lui faut sur un bord, pour
    /// s'y allonger, et pour guetter.
    pub fn tick(&mut self, capri: &mut Capri, overlay: &Overlay, now: f64, period: f64, statures: Statures) {
        let moving = matches!(capri.stance(), Stance::Held { .. } | Stance::Thrown { .. });
        if std::mem::replace(&mut self.moving, moving) && capri.stance() == Stance::Floating {
            self.settle(capri, overlay, now, statures.seated);
        }
        self.ride(capri, overlay, now, period, statures);
    }

    /// D'après la dernière lecture faite posée : y a-t-il la place pour elle allongée, là où elle
    /// est (`perch::fits`) ? Jamais quand elle n'est pas posée.
    pub fn room_to_lie(&self) -> bool {
        self.room_to_lie
    }

    /// De cette lecture (`seen`), posée en `spot` : la place pour elle allongée (`lying`), ou non.
    fn measure_room(&mut self, seen: &[Seen], overlay: &Overlay, spot: perch::Spot, lying: Option<Stature>) {
        self.room_to_lie = lying.is_some_and(|lying| perch::fits(seen, screen(overlay), lying, spot));
    }

    /// Posée, est-elle pressée (un bouton de la souris enfoncé, ou sa fenêtre qui vient de
    /// bouger) ? Alors la boucle doit se réveiller à chaque rafraîchissement de l'écran.
    pub fn hurried(&self, capri: &Capri, now: f64) -> bool {
        #[cfg(debug_assertions)]
        if self.trace.as_ref().is_some_and(|trace| trace.legacy) {
            return false; // la répétition « avant » : la boucle à 60 Hz, comme avant ce réglage
        }
        // depuis un bord de l'écran, rien ne bouge avec elle : jamais pressée
        let watched =
            capri.perched().is_some() || capri.lurking().is_some_and(|lurk| lurk.spot.window().is_some());
        self.enabled && watched && self.watch.hurried(now, self.mouse_down())
    }

    /// S'assoit-elle sur les fenêtres ? Le réglage se change dans son menu, qui n'existe que sur
    /// macOS et Windows.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Le lui permettre, ou le lui interdire : posée, elle repart aussitôt ; guettant derrière une
    /// fenêtre, elle ne guette plus (depuis un bord de l'écran, rien ne change).
    #[cfg(any(target_os = "macos", windows))]
    pub fn set_enabled(&mut self, enabled: bool, capri: &mut Capri) {
        self.enabled = enabled;
        // la règle est dans `capri_core` (`Capri::leave_windows`) : un bord, un côté de fenêtre
        match (!enabled).then(|| capri.leave_windows()).flatten() {
            Some(capri_core::body::WindowsLeft::Ledge) => log::debug!("quitte le bord : désactivé"),
            Some(capri_core::body::WindowsLeft::Side) => log::debug!("ne guette plus : désactivé"),
            None => {}
        }
    }

    /// Elle vient de changer de taille : posée, la place au-dessus de son bord lui suffit-elle
    /// encore ? Oui : elle y reste, ses pieds glissés s'il le faut pour tenir dans l'écran ; non
    /// (ou la liste illisible) : elle repart flotter, là où elle est. Et allongée ? Guettant, de
    /// même : elle reste sur son côté, glissée le long de lui s'il le faut, ou ne guette plus.
    pub fn resized(&mut self, capri: &mut Capri, overlay: &Overlay, now: f64, statures: Statures) {
        self.room_to_lie = false;
        if capri.lurking().is_some() {
            return self.follow_flank(
                capri,
                overlay,
                now,
                0.0,
                statures,
                true,
                " après avoir changé de taille",
            );
        }
        let Some(spot) = capri.perched() else { return };
        let stature = statures.seated;
        let Some(seen) = self.read(stature, overlay) else {
            log::debug!("quitte le bord : liste des fenêtres illisible");
            return capri.take_off();
        };
        match perch::follow(&seen, screen(overlay), stature, spot) {
            Ok(perch) => {
                capri.ride(perch);
                self.watch.saw(now, rect_of(&seen, spot.window));
                self.measure_room(&seen, overlay, perch.spot, statures.lying);
            }
            Err(why) => {
                log::debug!("quitte le bord après avoir changé de taille : {}", why.describe());
                capri.take_off();
            }
        }
    }

    /// Guettant, la veille de son côté (`perch::Watch::flank`, à sa cadence : `period`, un bouton
    /// de la souris enfoncé ; `now_please` : relire tout de suite, après un changement de taille ou à
    /// son arrivée) : elle le suit, ou ne guette plus (`when` : pour le journal). Depuis un bord de
    /// l'écran, sans lire la liste, et même la case décochée. Sans effet si elle ne guette pas.
    #[allow(clippy::too_many_arguments)]
    fn follow_flank(
        &mut self,
        capri: &mut Capri,
        overlay: &Overlay,
        now: f64,
        period: f64,
        statures: Statures,
        now_please: bool,
        when: &str,
    ) {
        let Some(lurk) = capri.lurking() else { return };
        let on_window = lurk.spot.window().is_some();
        let Some(lurking) = statures.lurking else {
            log::debug!("ne guette plus : plus ses planches debout");
            return capri.take_off();
        };
        if now_please {
            self.watch.wake();
        }
        let mouse_down = self.mouse_down();
        // ce que laissent la barre des menus et le Dock, demandé seulement depuis un bord de l'écran
        let area = || edge_area(overlay, statures.seated.height);
        // la veille est à part le temps de la lecture, que fait `self` (jamais depuis un bord de l'écran)
        let mut watch = std::mem::take(&mut self.watch);
        // la case « S'asseoir » : la règle est dans la veille (`perch::Watch::flank`)
        let allowed = self.enabled;
        let kept =
            watch.flank(lurk.spot, now, mouse_down, period, screen(overlay), area, lurking, allowed, || {
                self.read(statures.seated, overlay)
            });
        self.watch = watch;
        match kept {
            Kept::Waiting => {}
            Kept::Follows(lurk) => capri.ride_flank(lurk),
            Kept::Lost(None) => {
                log::debug!("ne guette plus{when} : liste des fenêtres illisible");
                capri.take_off();
            }
            Kept::Lost(Some(why)) => {
                let said = if on_window { why.describe_side() } else { why.describe_edge() };
                log::debug!("ne guette plus{when} : {said}");
                capri.take_off();
            }
            Kept::Off => {
                log::debug!("ne guette plus{when} : désactivé");
                capri.take_off();
            }
        }
    }

    /// Elle revient d'être cachée : posée, elle relit la liste tout de suite.
    pub fn wake(&mut self) {
        self.watch.wake();
    }

    /// Elle vient d'être posée sur le bord qu'elle a choisi (`roam_view`), ou mise derrière le côté
    /// qu'elle a choisi, à l'instant `now`, et va y apparaître : sa fenêtre relue tout de suite,
    /// comme le ferait sa veille posée. Toujours là, elle la suit ; partie, déplacée hors de sa
    /// portée, la liste illisible, ou si elle ne s'assoit plus sur les fenêtres : elle la quitte, et
    /// apparaîtra debout. `lurking` : ce qui se voit d'elle quand elle guette.
    pub fn arrived(
        &mut self,
        capri: &mut Capri,
        overlay: &Overlay,
        now: f64,
        stature: Stature,
        lurking: Option<LurkStature>,
    ) {
        // la place pour s'allonger sera sue à la lecture suivante de sa veille posée
        self.room_to_lie = false;
        if let Some(lurk) = capri.lurking() {
            let statures = Statures { seated: stature, lying: None, lurking };
            let when = if lurk.spot.window().is_some() { " sur le côté choisi" } else { " au bord choisi" };
            return self.follow_flank(capri, overlay, now, 0.0, statures, true, when);
        }
        let Some(spot) = capri.perched() else { return };
        if !self.enabled {
            return capri.take_off();
        }
        self.watch.wake();
        let Some(seen) = self.read(stature, overlay) else {
            log::debug!("ne se pose pas sur le bord choisi : liste des fenêtres illisible");
            return capri.take_off();
        };
        match perch::follow(&seen, screen(overlay), stature, spot) {
            Ok(perch) => {
                capri.ride(perch);
                self.watch.saw(now, rect_of(&seen, spot.window));
            }
            Err(why) => {
                log::debug!("ne se pose pas sur le bord choisi : {}", why.describe());
                capri.take_off();
            }
        }
    }

    /// Les fenêtres qui comptent, lues maintenant, pour choisir où aller (`roam_view`) ; `None` si
    /// le système ne les donne pas.
    pub fn windows(&mut self, stature: Stature, overlay: &Overlay) -> Option<Vec<Seen>> {
        self.read(stature, overlay)
    }

    /// En version de débogage, pour `CAPRI_PERCH_REHEARSAL` : comme si on venait de la lâcher là
    /// où elle est.
    #[cfg(debug_assertions)]
    pub fn rehearse_settle(&mut self, capri: &mut Capri, overlay: &Overlay, now: f64, stature: Stature) {
        self.settle(capri, overlay, now, stature);
    }

    /// Elle vient de s'arrêter, à l'instant `now`, debout : se pose-t-elle sur un bord ? Sur un
    /// bord près de ses pieds, qui lui laisse la place une fois posée (`stature`).
    fn settle(&mut self, capri: &mut Capri, overlay: &Overlay, now: f64, stature: Stature) {
        self.room_to_lie = false;
        if !self.enabled || capri.stance() != Stance::Floating {
            return;
        }
        let Some(seen) = self.read(stature, overlay) else { return };
        let desk = overlay.desk_frame();
        let counted = format!(
            "{} fenêtres comptées ; overlay à ({}, {}) dans leur repère, {} px par unité",
            seen.len(),
            desk.origin.x,
            desk.origin.y,
            desk.pixels_per_unit
        );
        let Some(perch) = perch::landing(&seen, screen(overlay), stature, capri.feet()) else {
            log::debug!("aucun bord sous ses pieds ({counted})");
            return;
        };
        capri.land(perch);
        self.watch.wake();
        self.watch.saw(now, rect_of(&seen, perch.spot.window));
        log::debug!(
            "posée sur un bord : ses pieds en ({:.0}, {:.0}) px ({counted})",
            perch.feet.x,
            perch.feet.y
        );
    }

    /// Posée, elle suit sa fenêtre, ou la quitte ; et sait s'il y a la place pour elle allongée.
    /// Guettant, elle suit sa fenêtre, ou ne guette plus.
    fn ride(&mut self, capri: &mut Capri, overlay: &Overlay, now: f64, period: f64, statures: Statures) {
        let Statures { seated: stature, lying, .. } = statures;
        if capri.lurking().is_some() {
            self.room_to_lie = false;
            return self.follow_flank(capri, overlay, now, period, statures, false, "");
        }
        let Some(spot) = capri.perched() else {
            self.room_to_lie = false;
            return;
        };
        if !self.enabled {
            self.room_to_lie = false;
            return capri.take_off();
        }
        // la répétition « avant » : la cadence d'avant ce réglage, une lecture par image d'animation
        #[cfg(debug_assertions)]
        let period = match self.trace.as_mut() {
            Some(trace) if trace.legacy => {
                if trace.same_frame_as_before(now) {
                    return;
                }
                1.0 / capri_core::FRAME_RATE
            }
            _ => period,
        };
        if !self.watch.due(now, self.mouse_down(), period) {
            return;
        }
        let Some(seen) = self.read(stature, overlay) else {
            log::debug!("quitte le bord : liste des fenêtres illisible");
            self.room_to_lie = false;
            return capri.take_off();
        };
        #[cfg(debug_assertions)]
        if let Some(trace) = self.trace.as_mut() {
            trace.read(rect_of(&seen, spot.window));
        }
        match perch::follow(&seen, screen(overlay), stature, spot) {
            Ok(perch) => {
                capri.ride(perch);
                self.watch.saw(now, rect_of(&seen, spot.window));
                self.measure_room(&seen, overlay, perch.spot, lying);
            }
            Err(why) => {
                log::debug!("quitte le bord : {}", why.describe());
                self.room_to_lie = false;
                capri.take_off();
            }
        }
    }

    /// Les fenêtres qui comptent, en pixels de l'overlay ; `None` si le système ne les donne pas.
    fn read(&mut self, stature: Stature, overlay: &Overlay) -> Option<Vec<Seen>> {
        #[cfg(debug_assertions)]
        let (started, cpu) = {
            self.reads += 1;
            (std::time::Instant::now(), desk::thread_cpu_time())
        };
        let listed = desk::windows();
        #[cfg(debug_assertions)]
        if let Some(trace) = self.trace.as_mut() {
            trace.timed(started.elapsed(), cpu, desk::thread_cpu_time());
        }
        match listed {
            Ok(windows) => Some(perch::sift(&windows, overlay.desk_frame(), screen(overlay), stature.height)),
            Err(DeskError::Unavailable) => {
                if !std::mem::replace(&mut self.told_unavailable, true) {
                    log::info!("pas de liste des fenêtres sur ce système : elle ne s'assoit pas dessus");
                }
                None
            }
            Err(err) => {
                log::debug!("fenêtres : {err}");
                None
            }
        }
    }
}

/// Ce qu'il lui faut sur les fenêtres, tel que son dessin le dit : sur un bord (`Look::stature`),
/// pour s'y allonger (`Look::lying_stature`) et pour guetter derrière un côté
/// (`Look::lurk_stature`), si elle le peut.
#[derive(Clone, Copy, Debug)]
pub struct Statures {
    pub seated: Stature,
    pub lying: Option<Stature>,
    pub lurking: Option<LurkStature>,
}

impl Statures {
    pub fn of(look: &capri_core::look::Look) -> Self {
        Self { seated: look.stature(), lying: look.lying_stature(), lurking: look.lurk_stature() }
    }
}

/// L'overlay, en ses pixels : la zone où elle vit.
pub fn screen(overlay: &Overlay) -> Rect {
    let (width, height) = overlay.size();
    Rect::new(Vec2::ZERO, Vec2::new(width as f32, height as f32))
}

/// La part de l'overlay où elle guette depuis ses bords, à sa hauteur debout `height` : ce que
/// laissent la barre des menus, l'encoche et le Dock, lu maintenant (`perch::edge_area`).
pub fn edge_area(overlay: &Overlay, height: f32) -> Rect {
    perch::edge_area(screen(overlay), overlay.work_area(), height)
}

fn rect_of(seen: &[Seen], window: u64) -> Option<Rect> {
    seen.iter().find(|seen| seen.id == window).map(|seen| seen.rect)
}
