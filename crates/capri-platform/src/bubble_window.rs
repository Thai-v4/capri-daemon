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

        pub fn tick(&self) {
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
    /// n'y a pas de place : la bulle est alors cachée, et ceci rend `false`. Si elle montre déjà
    /// cette demande, seul le nombre d'autres demandes est mis à jour, et `place` n'est pas appelé.
    pub fn present(
        &self,
        bubble: &Bubble,
        overlay: &Overlay,
        place: impl FnOnce(Vec2) -> Option<Vec2>,
    ) -> bool {
        self.0.present(bubble, overlay, place)
    }

    /// La déplace. Le délai de ses boutons recommence.
    pub fn move_to(&self, overlay: &Overlay, at: Vec2) {
        self.0.move_to(overlay, at);
    }

    /// La cache, et rend le clavier si elle l'avait.
    pub fn hide(&self) {
        self.0.hide();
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
    /// bout, et l'aspect de ses boutons.
    pub fn tick(&self) {
        self.0.tick();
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

    /// Pour les essais, en version de débogage : le bouton de ce titre, pressé comme le ferait
    /// VoiceOver, ou, précédé de `souris `, cliqué par un clic envoyé à cette fenêtre seule (`tenir ` : relâché trois secondes et demie après) ; ou `fin`, le texte défilé jusqu'au bout. Rend `false` s'il n'existe pas. Passe par
    /// la même garde que le reste.
    #[cfg(debug_assertions)]
    pub fn rehearse(&self, what: &str) -> bool {
        self.0.rehearse(what)
    }
}
