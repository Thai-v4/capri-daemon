//! La bulle où l'on répond à Claude Code : elle affiche ce que décrit `capri_core::bubble`, sans
//! savoir ce qu'est Claude Code, et rapporte la réponse.
//!
//! macOS : un `NSPanel` non activant. Elle apparaît **sans prendre ni le premier plan ni le
//! clavier** ; elle ne prend le clavier que si on le lui demande ([`BubbleWindow::focus`], ou un clic
//! dans le texte de la commande), et le rend en se fermant. Aucun bouton n'est choisi d'avance,
//! aucune touche n'autorise : au clavier, il faut aller sur un bouton (Tab) puis appuyer sur Espace.
//!
//! Chaque appui passe par `capri_core::bubble::Guard` : ici ne se décide rien.
//!
//! Ailleurs : [`BubbleError::Unavailable`].

use capri_core::bubble::{Bubble, Reply};
use capri_core::geom::{Rect, Vec2};

use crate::Overlay;

#[cfg(target_os = "macos")]
#[path = "macos/bubble_window.rs"]
mod imp;

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    /// Pas encore de bulle sur ce système : rien ne peut être créé.
    pub enum BubbleWindow {}

    impl BubbleWindow {
        pub fn new() -> Result<Self, BubbleError> {
            Err(BubbleError::Unavailable)
        }

        pub fn present(&self, _: &Bubble, _: &Overlay, _: impl FnOnce(Vec2) -> Option<Vec2>) -> bool {
            match *self {}
        }

        pub fn move_to(&self, _: &Overlay, _: Vec2) {
            match *self {}
        }

        pub fn hide(&self) {
            match *self {}
        }

        pub fn shown(&self) -> Option<u64> {
            match *self {}
        }

        pub fn rect(&self, _: &Overlay) -> Rect {
            match *self {}
        }

        pub fn forget(&self) {
            match *self {}
        }

        pub fn tick(&self) -> bool {
            match *self {}
        }

        pub fn focus(&self) {
            match *self {}
        }

        pub fn has_keyboard(&self) -> bool {
            match *self {}
        }

        pub fn drain(&self) -> Vec<(u64, Reply)> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn for_shots(_: &Bubble) -> Result<Self, BubbleError> {
            Err(BubbleError::Unavailable)
        }

        #[cfg(debug_assertions)]
        pub fn shoot(&self, _: bool) -> Option<Vec<u8>> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn scrolls(&self) -> bool {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn for_rehearsal(&self) {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn spoken(&self) -> Vec<String> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn keyboard_order(&self) -> Vec<String> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn press_key(&self, _: &str, _: &str) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn rehearse(&self, _: &str) -> bool {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn click_while_frozen(&self, _: &str, _: f64, _: f64, _: bool) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn click_in_time(&self, _: &str) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn marked_breaks(&self) -> usize {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn answer_late(&self, _: &str, _: f64, _: f64) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn is_recomposed(&self, _: &Bubble) -> bool {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn answer_unseen(&self, _: &str) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn answer_once_moved(&self, _: &str, _: bool) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn answer_on_waking(&self, _: &str) -> Option<Reply> {
            match *self {}
        }

        #[cfg(debug_assertions)]
        pub fn answer_while_stalled(&self, _: &str, _: f64) -> Option<Reply> {
            match *self {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BubbleError {
    #[error("pas encore de bulle de réponse sur ce système")]
    Unavailable,
    #[error("la bulle de réponse doit être créée sur le thread principal")]
    NotMainThread,
}

/// La bulle. Une seule, qui montre une demande à la fois. À créer et à utiliser sur le thread
/// principal.
pub struct BubbleWindow(imp::BubbleWindow);

impl BubbleWindow {
    /// Encore cachée.
    pub fn new() -> Result<Self, BubbleError> {
        imp::BubbleWindow::new().map(Self)
    }

    /// Montre cette demande, sans prendre ni le premier plan ni le clavier. `place` reçoit la taille
    /// de la bulle et rend son coin haut gauche (en pixels physiques de l'overlay), ou `None` s'il
    /// n'y a pas de place : la bulle est alors cachée, et ceci rend `false` ; elle reste composée pour
    /// le prochain essai. Si elle montre déjà
    /// cette demande, seul le nombre d'autres demandes est mis à jour, et `place` n'est pas appelé.
    pub fn present(
        &self,
        bubble: &Bubble,
        overlay: &Overlay,
        place: impl FnOnce(Vec2) -> Option<Vec2>,
    ) -> bool {
        self.0.present(bubble, overlay, place)
    }

    /// La déplace. Tout recommence : le délai de ses boutons, la souris, la lecture.
    pub fn move_to(&self, overlay: &Overlay, at: Vec2) {
        self.0.move_to(overlay, at);
    }

    /// La cache, et rend le clavier si elle l'avait. Elle garde ce qu'elle montrait, pour le remontrer.
    pub fn hide(&self) {
        self.0.hide();
    }

    /// La cache et oublie tout ce qu'elle montrait : il n'y a plus de demande.
    pub fn forget(&self) {
        self.0.forget();
    }

    /// Le numéro de la demande qu'elle montre.
    pub fn shown(&self) -> Option<u64> {
        self.0.shown()
    }

    /// Où elle est, en pixels physiques de l'overlay.
    pub fn rect(&self, overlay: &Overlay) -> Rect {
        self.0.rect(overlay)
    }

    /// À chaque pas, tant qu'elle est montrée : où est la souris, le texte a-t-il été vu jusqu'au
    /// bout, et l'aspect de ses boutons. Rend `true` si tout a recommencé : elle n'était pas visible,
    /// macOS l'a déplacée, ou trop de temps a passé. Où est la souris par rapport à elle n'est alors
    /// plus connu : il faut la reposer.
    pub fn tick(&self) -> bool {
        self.0.tick()
    }

    /// Lui donne le clavier, sur le texte de la demande, jamais sur un bouton.
    pub fn focus(&self) {
        self.0.focus();
    }

    pub fn has_keyboard(&self) -> bool {
        self.0.has_keyboard()
    }

    /// Les réponses données depuis le dernier appel, chacune avec le numéro de sa demande.
    pub fn drain(&self) -> Vec<(u64, Reply)> {
        self.0.drain()
    }

    /// Pour la regarder en images, en version de débogage : jamais montrée, dans un processus qui
    /// ne doit rien faire d'autre.
    #[cfg(debug_assertions)]
    pub fn for_shots(bubble: &Bubble) -> Result<Self, BubbleError> {
        imp::BubbleWindow::for_shots(bubble).map(Self)
    }

    /// La bulle rendue en PNG par ses propres vues, son texte en haut ou défilé jusqu'en bas.
    #[cfg(debug_assertions)]
    pub fn shoot(&self, end: bool) -> Option<Vec<u8>> {
        self.0.shoot(end)
    }

    #[cfg(debug_assertions)]
    pub fn scrolls(&self) -> bool {
        self.0.scrolls()
    }

    /// Pour une répétition : invisible, et la vraie souris la traverse. Seuls ses gestes simulés
    /// comptent, et personne ne voit passer de fausses demandes.
    #[cfg(debug_assertions)]
    pub fn for_rehearsal(&self) {
        self.0.for_rehearsal();
    }

    /// Ce que VoiceOver trouve dans la bulle, dans l'ordre, pour les essais : « rôle | nom | valeur »,
    /// et « (éteint) » pour un bouton qui ne répond pas.
    #[cfg(debug_assertions)]
    pub fn spoken(&self) -> Vec<String> {
        self.0.spoken()
    }

    /// Le parcours au clavier (Tab), pour les essais : d'abord là où l'on arrive.
    #[cfg(debug_assertions)]
    pub fn keyboard_order(&self) -> Vec<String> {
        self.0.keyboard_order()
    }

    /// Une touche envoyée au bouton de ce titre, pour les essais ; rend ce que la bulle a répondu.
    #[cfg(debug_assertions)]
    pub fn press_key(&self, title: &str, key: &str) -> Option<Reply> {
        self.0.press_key(title, key)
    }

    /// Pour les essais, en version de débogage, par la même garde que le reste ; rend `false` si le
    /// bouton n'existe pas :
    /// - le titre d'un bouton, pressé comme le ferait VoiceOver ;
    /// - `souris ` et ce titre : un clic envoyé à cette fenêtre seule ; `tenir ` : relâché trois
    ///   secondes et demie après ;
    /// - `fin` : le texte défilé jusqu'au bout ;
    /// - `masquer`, `remontrer`, `déplacer` : la fenêtre, comme le ferait macOS, sans prévenir.
    #[cfg(debug_assertions)]
    pub fn rehearse(&self, what: &str) -> bool {
        self.0.rehearse(what)
    }
}

/// Les gestes que la garde doit refuser, joués sur la vraie fenêtre, jamais montrée
/// ([`BubbleWindow::for_shots`]) : ce que la bulle répond.
#[cfg(debug_assertions)]
impl BubbleWindow {
    /// Un clic sur ce bouton `clicked` secondes après l'apparition, Capri figée pendant `stall`
    /// secondes, le clic traité avant ou après (`late`) que la boucle ait repris.
    pub fn click_while_frozen(&self, title: &str, clicked: f64, stall: f64, late: bool) -> Option<Reply> {
        self.0.click_while_frozen(title, clicked, stall, late)
    }

    /// Combien de lignes de la commande la bulle signale comme coupées par elle.
    pub fn marked_breaks(&self) -> usize {
        self.0.marked_breaks()
    }

    /// Un clic, puis Espace, faits `made` secondes après l'apparition et traités à `handled` seulement,
    /// la boucle ayant tourné tout du long.
    pub fn answer_late(&self, title: &str, made: f64, handled: f64) -> Option<Reply> {
        self.0.answer_late(title, made, handled)
    }

    /// Un clic ordinaire, une fois le délai passé : le témoin.
    pub fn click_in_time(&self, title: &str) -> Option<Reply> {
        self.0.click_in_time(title)
    }

    /// Cachée faute de place, puis essayée de nouveau : tout est-il refait ?
    pub fn is_recomposed(&self, bubble: &Bubble) -> bool {
        self.0.is_recomposed(bubble)
    }

    /// Un clic puis Espace, alors que macOS dit que la fenêtre n'est pas visible.
    pub fn answer_unseen(&self, title: &str) -> Option<Reply> {
        self.0.answer_unseen(title)
    }

    /// Un clic puis Espace alors que macOS vient de déplacer la fenêtre, traités après le pas suivant de
    /// la boucle (`ticked`) ou avant lui.
    pub fn answer_once_moved(&self, title: &str, ticked: bool) -> Option<Reply> {
        self.0.answer_once_moved(title, ticked)
    }

    /// Un clic puis Espace au réveil de la machine, traités avant le pas suivant.
    pub fn answer_on_waking(&self, title: &str) -> Option<Reply> {
        self.0.answer_on_waking(title)
    }

    /// Un clic puis Espace alors que la boucle, prête, est figée depuis `stall` secondes.
    pub fn answer_while_stalled(&self, title: &str, stall: f64) -> Option<Reply> {
        self.0.answer_while_stalled(title, stall)
    }
}
