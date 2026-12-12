//! macOS : la fenêtre de réglages, un `NSPanel` qui affiche un `capri_core::form::Form`, à la
//! manière de Réglages Système : une barre latérale (le portrait et le titre du formulaire, puis
//! une entrée par rubrique, avec son icône et sa pastille d'état), et la page de la rubrique
//! choisie, faite de cartes arrondies.
//!
//! Dans une carte, chaque ligne a son libellé à gauche et son contrôle à droite, sur une grille
//! commune à la page ; des filets séparent les lignes. Une note d'état (`Control::Note`) est une
//! pastille de la couleur de son ton suivie de son texte ; une note discrète (`Tone::Quiet`) et un
//! texte (`Control::Text`) sont des légendes, petites et secondaires. Une ligne sans libellé qui
//! n'est qu'une note, un texte ou des boutons commente la ligne d'avant : elle se pose dessous,
//! sans filet. Une case à cocher est un interrupteur, à droite de son titre.
//!
//! Le panneau est non activant, comme celui du champ de saisie : il devient fenêtre clé sans faire
//! passer Capri au premier plan, et en se fermant il rend le clavier à la fenêtre d'avant. Sa barre
//! de titre est fondue dans le contenu (la barre latérale monte jusqu'en haut, sous les boutons de
//! la fenêtre). Sa vue de contenu fait marcher ⌘X, ⌘C, ⌘V, ⌘A, ⌘Z et ⌘W (`edit_keys`). Échap le
//! ferme.
//!
//! À chaque nouveau formulaire, un contrôle dont l'identifiant et la sorte n'ont pas changé est
//! gardé et mis à jour sur place, quelle que soit sa carte : les contrôles sont tous des enfants de
//! la page, et les cartes ne sont que leur fond. Le champ où l'on tape garde le clavier et ce qu'il
//! contient ; un champ en cours de saisie n'est jamais réécrit.
//!
//! Un champ secret n'est jamais rempli par le formulaire ; son contenu n'est lu qu'au moment où
//! l'on presse le bouton qui l'emporte (ou Entrée), puis le champ est vidé. Rien n'en est écrit
//! dans le journal.
//!
//! Le portrait (`Form::portrait`) est dessiné tel quel, découpé en rond à l'affichage
//! (`PortraitView`) : ses pixels ne sont pas modifiés ; ils sont étiquetés en sRGB, pour que le
//! système les convertisse pour l'écran.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Arc;

use capri_core::form::{
    Button, Card, Control, Form, FormEvent, Icon, Kind, Pixels, Rgb, Row, Secret, Section, Tone,
};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{
    AllocAnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAccessibility, NSBackingStoreType, NSBezierPath, NSBitmapFormat, NSBitmapImageRep, NSBorderType, NSBox,
    NSBoxType, NSButton, NSColor, NSColorSpace, NSControl, NSControlStateValueOff, NSControlStateValueOn,
    NSControlTextEditingDelegate, NSDeviceRGBColorSpace, NSFont, NSGraphicsContext, NSImage, NSImageView,
    NSMenuItem, NSPanel, NSPopUpButton, NSScrollView, NSSearchField, NSSearchFieldDelegate,
    NSSecureTextField, NSSwitch, NSTextField, NSTextFieldDelegate, NSTitlePosition, NSView,
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
    NSWindowCollectionBehavior, NSWindowDelegate, NSWindowOrderingMode, NSWindowStyleMask,
    NSWindowTitleVisibility,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};

use super::SettingsWindowError;
use crate::macos::edit_keys::EditKeysView;

/// Taille de la fenêtre, en points (fixe).
const WIDTH: f64 = 780.0;
const HEIGHT: f64 = 560.0;
/// Largeur de la barre latérale.
const SIDEBAR: f64 = 200.0;
/// La bande du titre de la rubrique, en haut de la page : elle ne défile pas.
const HEADER: f64 = 56.0;
/// Taille du titre de la rubrique.
const HEADER_SIZE: f64 = 20.0;

/// La page : marges des cartes, espace entre elles.
const MARGIN: f64 = 24.0;
const PAGE_TOP: f64 = 4.0;
const PAGE_BOTTOM: f64 = 24.0;
const CARD_GAP: f64 = 14.0;
const CARD_RADIUS: f64 = 10.0;
/// L'opacité du voile d'une carte, en clair (noir) et en sombre (blanc).
const CARD_VEIL: (f64, f64) = (0.05, 0.06);
/// Dans une carte : marges, espace autour d'une ligne, avant un commentaire.
const PAD_H: f64 = 16.0;
const PAD_V: f64 = 11.0;
const ATTACHED_GAP: f64 = 7.0;
/// La colonne des libellés, mesurée sur ceux de la page, entre ces bornes.
const LABEL_MIN: f64 = 90.0;
const LABEL_MAX: f64 = 170.0;
const COLUMN_GAP: f64 = 16.0;
/// Entre deux boutons côte à côte (ce qui se voit d'eux).
const BUTTON_GAP: f64 = 8.0;
/// Une note d'état : sa pastille, et la hauteur de sa première ligne (texte de 12 points).
const DOT: f64 = 8.0;
const DOT_GAP: f64 = 7.0;
const NOTE_SIZE: f64 = 12.0;
const NOTE_LINE: f64 = 15.0;
/// Une légende (texte, note discrète).
const CAPTION_SIZE: f64 = 11.0;

/// La barre latérale : sous les boutons de la fenêtre, le portrait et le titre, puis les rubriques.
const SIDE_TOP: f64 = 46.0;
const SIDE_MARGIN: f64 = 16.0;
const PORTRAIT: f64 = 48.0;
const PORTRAIT_GAP: f64 = 10.0;
const SIDE_ROWS_GAP: f64 = 20.0;
const SIDE_INSET: f64 = 10.0;
const SIDE_ROW: f64 = 28.0;
const SIDE_ROW_GAP: f64 = 2.0;
const SIDE_ICON: f64 = 18.0;
const SIDE_RADIUS: f64 = 6.0;
const BADGE: f64 = 7.0;

/// Ce que désigne l'étiquette (`tag`) d'un contrôle.
#[derive(Clone, Debug)]
struct Binding {
    id: String,
    role: Role,
}

#[derive(Clone, Debug)]
enum Role {
    Field,
    /// Entrée presse le bouton `submit`.
    Secret {
        submit: Option<String>,
    },
    Choice,
    Check,
    /// Le bouton emporte le contenu de ce champ secret.
    Button {
        secret: Option<String>,
    },
    /// Une entrée de la barre latérale : la rubrique de ce rang.
    Section(usize),
}

/// Ce que les rappels d'AppKit et la fenêtre partagent. Tout se passe sur le thread principal ;
/// les rappels n'empruntent qu'avec `try_borrow`, au cas où AppKit rappellerait pendant une mise
/// à jour.
#[derive(Default)]
struct Shared {
    events: RefCell<VecDeque<FormEvent>>,
    bindings: RefCell<HashMap<isize, Binding>>,
    /// Les champs de texte (pas les secrets), par identifiant : pour valider une saisie en cours.
    fields: RefCell<HashMap<String, Retained<NSTextField>>>,
    /// Les champs secrets, par identifiant : pour les lire au moment d'un appui, et les vider.
    secrets: RefCell<HashMap<String, Retained<NSTextField>>>,
    /// Les boutons, par identifiant, et le champ secret que chacun emporte.
    buttons: RefCell<HashMap<String, Option<String>>>,
    /// La barre latérale et la rubrique montrée.
    chrome: RefCell<Option<Chrome>>,
    open: Cell<bool>,
    next_tag: Cell<isize>,
}

impl Shared {
    fn push(&self, event: FormEvent) {
        if let Ok(mut events) = self.events.try_borrow_mut() {
            events.push_back(event);
        }
    }

    fn bind(&self, control: &NSControl, id: &str, role: Role) {
        let tag = self.next_tag.get() + 1;
        self.next_tag.set(tag);
        control.setTag(tag);
        self.bindings.borrow_mut().insert(tag, Binding { id: id.to_owned(), role });
    }

    fn binding(&self, control: &NSControl) -> Option<Binding> {
        self.bindings.try_borrow().ok()?.get(&control.tag()).cloned()
    }

    /// Une saisie en cours est validée avant toute action : l'action porte sur ce qui est affiché.
    fn commit_pending(&self) {
        let fields: Vec<(String, Retained<NSTextField>)> = match self.fields.try_borrow() {
            Ok(fields) => fields.iter().map(|(id, field)| (id.clone(), field.clone())).collect(),
            Err(_) => return,
        };
        for (id, field) in fields {
            if field.currentEditor().is_some() {
                field.validateEditing();
                self.push(FormEvent::Committed { id, value: field.stringValue().to_string() });
            }
        }
    }

    /// Lit le champ secret `id` et le vide.
    fn take_secret(&self, id: &str) -> Option<Secret> {
        let field = self.secrets.try_borrow().ok()?.get(id).cloned()?;
        field.validateEditing();
        let secret = Secret::new(field.stringValue().to_string());
        // l'éditeur de texte du champ garde sa copie tant que la saisie n'est pas abandonnée
        field.abortEditing();
        field.setStringValue(&NSString::from_str(""));
        // et ⌘Z ne doit pas pouvoir remettre la clé dans le champ
        if let Some(undo) = field.window().and_then(|window| window.undoManager()) {
            undo.removeAllActions();
        }
        Some(secret)
    }

    fn press(&self, id: String, secret: Option<String>) {
        self.commit_pending();
        let secret = secret.and_then(|secret| self.take_secret(&secret));
        self.push(FormEvent::Pressed { id, secret });
    }

    /// Montre la rubrique de ce rang.
    fn select(&self, index: usize) {
        if let Ok(mut chrome) = self.chrome.try_borrow_mut()
            && let Some(chrome) = chrome.as_mut()
        {
            chrome.show(index);
        }
    }
}

/// Une entrée de la barre latérale, et la page qu'elle montre.
struct Entry {
    id: String,
    title: String,
    /// Le fond de l'entrée choisie, dans la couleur d'accent.
    highlight: Retained<NSBox>,
    icon: Retained<NSImageView>,
    label: Retained<NSTextField>,
    badge: Retained<NSBox>,
    /// Transparent, par-dessus le reste : il reçoit le clic.
    button: Retained<NSButton>,
    page: Retained<NSScrollView>,
}

/// La barre latérale et l'en-tête de la page : ce qu'un clic sur une rubrique change.
struct Chrome {
    header: Retained<NSTextField>,
    entries: Vec<Entry>,
    selected: usize,
    accent: Retained<NSColor>,
}

impl Chrome {
    fn show(&mut self, index: usize) {
        if index >= self.entries.len() {
            return;
        }
        self.selected = index;
        for (at, entry) in self.entries.iter().enumerate() {
            let chosen = at == index;
            entry.page.setHidden(!chosen);
            entry.highlight.setHidden(!chosen);
            entry.highlight.setFillColor(&self.accent);
            let ink = if chosen { NSColor::whiteColor() } else { NSColor::labelColor() };
            entry.label.setTextColor(Some(&ink));
            let tint = if chosen { NSColor::whiteColor() } else { NSColor::secondaryLabelColor() };
            entry.icon.setContentTintColor(Some(&tint));
        }
        if let Some(entry) = self.entries.get(index) {
            set_text(&self.header, &entry.title);
        }
    }

    fn selected_id(&self) -> Option<&str> {
        self.entries.get(self.selected).map(|entry| entry.id.as_str())
    }
}

define_class!(
    // SAFETY:
    // - `NSPanel` accepte d'être sous-classé ; les méthodes surchargées n'utilisent que des
    //   méthodes publiques du panneau.
    // - `SettingsPanel` n'implémente pas `Drop`.
    #[unsafe(super(NSPanel))]
    #[name = "CapriSettingsPanel"]
    struct SettingsPanel;

    impl SettingsPanel {
        /// Elle existe pour recevoir le clavier, quand on l'ouvre.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        /// Échap la ferme.
        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&AnyObject>) {
            self.performClose(None);
        }
    }
);

define_class!(
    // SAFETY:
    // - `NSView` accepte d'être sous-classé ; la seule méthode surchargée rend une constante.
    // - `PageView` n'implémente pas `Drop`.
    #[unsafe(super(NSView))]
    #[name = "CapriSettingsPage"]
    struct PageView;

    impl PageView {
        /// Les lignes se posent de haut en bas.
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

/// Ce que dessine le portrait : l'image, et la couleur du rond derrière elle.
struct PortraitIvars {
    image: RefCell<Option<Retained<NSImage>>>,
    backdrop: RefCell<Retained<NSColor>>,
}

define_class!(
    // SAFETY:
    // - `NSView` accepte d'être sous-classé ; `drawRect:` ne dessine que dans le contexte que
    //   AppKit lui donne, et rétablit son état avant de rendre la main.
    // - `PortraitView` n'implémente pas `Drop`.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "CapriSettingsPortrait"]
    #[ivars = PortraitIvars]
    struct PortraitView;

    impl PortraitView {
        /// Un rond de la couleur d'accent, très pâle, et l'image par-dessus, découpée au même
        /// rond. L'image n'est que mise à l'échelle de la vue (elle est carrée comme elle).
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            let bounds = self.bounds();
            let round = NSBezierPath::bezierPathWithOvalInRect(bounds);
            NSGraphicsContext::saveGraphicsState_class();
            round.addClip();
            if let Ok(backdrop) = self.ivars().backdrop.try_borrow() {
                backdrop.setFill();
                round.fill();
            }
            if let Ok(image) = self.ivars().image.try_borrow()
                && let Some(image) = image.as_ref()
            {
                image.drawInRect(bounds);
            }
            NSGraphicsContext::restoreGraphicsState_class();
        }
    }
);

impl PortraitView {
    fn create(mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(PortraitIvars {
            image: RefCell::new(None),
            backdrop: RefCell::new(NSColor::clearColor()),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(PORTRAIT, PORTRAIT));
        // SAFETY: initialiseur désigné de `NSView`, qui prend un NSRect, appelé sur le thread
        // principal.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}

define_class!(
    // SAFETY:
    // - `NSObject` n'a pas d'exigence de sous-classement ; les méthodes ajoutées ne touchent qu'à
    //   nos variables d'instance et aux contrôles qui nous les envoient.
    // - `Target` n'implémente pas `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CapriSettingsTarget"]
    #[ivars = Rc<Shared>]
    struct Target;

    impl Target {
        #[unsafe(method(capriPressed:))]
        fn pressed(&self, sender: Option<&AnyObject>) {
            if let Some(Binding { id, role: Role::Button { secret } }) = self.binding(sender) {
                self.ivars().press(id, secret);
            }
        }

        /// Entrée dans un champ secret : le bouton qu'il désigne.
        #[unsafe(method(capriSecretEntered:))]
        fn secret_entered(&self, sender: Option<&AnyObject>) {
            let Some(Binding { role: Role::Secret { submit: Some(submit) }, .. }) = self.binding(sender) else {
                return;
            };
            let secret = self.ivars().buttons.try_borrow().ok().and_then(|buttons| buttons.get(&submit).cloned());
            if let Some(secret) = secret {
                self.ivars().press(submit, secret);
            }
        }

        /// Un champ de recherche envoie son action à chaque frappe, et quand on le vide par sa
        /// croix, ce que son délégué ne voit pas.
        #[unsafe(method(capriSearched:))]
        fn searched(&self, sender: Option<&AnyObject>) {
            let Some(field) = sender.and_then(|sender| sender.downcast_ref::<NSTextField>()) else { return };
            if let Some(Binding { id, role: Role::Field }) = self.ivars().binding(field) {
                let value = field.stringValue().to_string();
                self.ivars().push(FormEvent::Edited { id, value });
            }
        }

        #[unsafe(method(capriChose:))]
        fn chose(&self, sender: Option<&AnyObject>) {
            let Some(popup) = sender.and_then(|sender| sender.downcast_ref::<NSPopUpButton>()) else { return };
            if let Some(Binding { id, role: Role::Choice }) = self.ivars().binding(popup) {
                self.ivars().commit_pending();
                if let Ok(index) = usize::try_from(popup.indexOfSelectedItem()) {
                    self.ivars().push(FormEvent::Chose { id, index });
                }
            }
        }

        #[unsafe(method(capriToggled:))]
        fn toggled(&self, sender: Option<&AnyObject>) {
            let Some(switch) = sender.and_then(|sender| sender.downcast_ref::<NSSwitch>()) else { return };
            if let Some(Binding { id, role: Role::Check }) = self.ivars().binding(switch) {
                self.ivars().commit_pending();
                let checked = switch.state() == NSControlStateValueOn;
                self.ivars().push(FormEvent::Toggled { id, checked });
            }
        }

        /// Une rubrique choisie dans la barre latérale. Comme un changement d'onglet : le champ en
        /// cours de saisie rend le clavier, ce qui valide sa saisie.
        #[unsafe(method(capriShowSection:))]
        fn show_section(&self, sender: Option<&AnyObject>) {
            let Some(button) = sender.and_then(|sender| sender.downcast_ref::<NSButton>()) else { return };
            if let Some(Binding { role: Role::Section(index), .. }) = self.ivars().binding(button) {
                if let Some(window) = button.window() {
                    window.makeFirstResponder(None);
                }
                self.ivars().select(index);
            }
        }
    }

    unsafe impl NSObjectProtocol for Target {}

    unsafe impl NSControlTextEditingDelegate for Target {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            self.text_changed(notification, false);
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn control_text_did_end_editing(&self, notification: &NSNotification) {
            self.text_changed(notification, true);
        }
    }

    unsafe impl NSTextFieldDelegate for Target {}

    unsafe impl NSSearchFieldDelegate for Target {}

    unsafe impl NSWindowDelegate for Target {
        #[unsafe(method(windowWillClose:))]
        fn window_will_close(&self, _notification: &NSNotification) {
            if self.ivars().open.replace(false) {
                self.ivars().push(FormEvent::Closed);
            }
        }
    }
);

impl Target {
    fn create(mtm: MainThreadMarker, shared: Rc<Shared>) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(shared);
        // SAFETY: l'initialiseur de `NSObject`, sans argument.
        unsafe { msg_send![super(this), init] }
    }

    fn binding(&self, sender: Option<&AnyObject>) -> Option<Binding> {
        self.ivars().binding(sender?.downcast_ref::<NSControl>()?)
    }

    /// Le texte d'un champ a changé, ou sa saisie est finie. Jamais un champ secret : ils n'ont
    /// pas de délégué.
    fn text_changed(&self, notification: &NSNotification, ended: bool) {
        let Some(object) = notification.object() else { return };
        let Some(field) = object.downcast_ref::<NSTextField>() else { return };
        let Some(Binding { id, role: Role::Field }) = self.ivars().binding(field) else { return };
        // pendant la saisie, le texte est dans l'éditeur du champ
        let value = match field.currentEditor() {
            Some(editor) => editor.string().to_string(),
            None => field.stringValue().to_string(),
        };
        self.ivars().push(if ended {
            FormEvent::Committed { id, value }
        } else {
            FormEvent::Edited { id, value }
        });
    }
}

/// Le contrôle d'une ligne.
enum Widget {
    /// Un texte : une légende.
    Text(Retained<NSTextField>),
    /// Une note : sa pastille, son texte, et si elle a une pastille (pas une note discrète).
    Note(Retained<NSBox>, Retained<NSTextField>, bool),
    Field(Retained<NSTextField>),
    Secret(Retained<NSTextField>),
    Choice(Retained<NSPopUpButton>, Vec<String>),
    /// L'interrupteur, et le titre de la case.
    Check(Retained<NSSwitch>, Retained<NSTextField>),
    /// Les boutons, avec leur identifiant.
    Buttons(Vec<(String, Retained<NSButton>)>),
}

impl Widget {
    fn views(&self) -> Vec<&NSView> {
        match self {
            Self::Text(field) | Self::Field(field) | Self::Secret(field) => vec![field],
            Self::Note(dot, text, _) => vec![dot, text],
            Self::Choice(popup, _) => vec![popup],
            Self::Check(switch, title) => vec![switch, title],
            Self::Buttons(buttons) => buttons.iter().map(|(_, button)| -> &NSView { button }).collect(),
        }
    }

    /// Une ligne qui n'a rien à montrer : un texte ou une note vides.
    fn is_empty(&self) -> bool {
        match self {
            Self::Text(text) | Self::Note(_, text, _) => text.stringValue().length() == 0,
            _ => false,
        }
    }
}

struct RowView {
    id: String,
    kind: Kind,
    label: Retained<NSTextField>,
    widget: Widget,
}

impl RowView {
    fn labeled(&self) -> bool {
        self.label.stringValue().length() > 0
    }

    /// La cache ou la montre ; la pastille d'une note discrète reste cachée.
    fn set_hidden(&self, hidden: bool) {
        self.label.setHidden(hidden || !self.labeled());
        for view in self.widget.views() {
            view.setHidden(hidden);
        }
        if let Widget::Note(dot, _, dotted) = &self.widget {
            dot.setHidden(hidden || !dotted);
        }
    }

    /// Une ligne sans libellé qui n'est qu'une note, un texte ou des boutons : elle commente la
    /// ligne d'avant.
    fn comments(&self) -> bool {
        !self.labeled() && matches!(self.kind, Kind::Note | Kind::Text | Kind::Buttons(_))
    }

    /// Son libellé se pose-t-il dans la colonne des libellés, son contrôle à côté ?
    fn uses_column(&self) -> bool {
        self.labeled() && !matches!(self.kind, Kind::Text | Kind::Check)
    }
}

/// Une carte : son fond, et les lignes qu'elle porte (leur rang dans la page).
struct CardView {
    id: String,
    frame: Retained<NSBox>,
    rows: Vec<usize>,
}

/// La page d'une rubrique : une vue qui défile.
struct Page {
    id: String,
    scroll: Retained<NSScrollView>,
    view: Retained<PageView>,
    rows: Vec<RowView>,
    cards: Vec<CardView>,
    /// Les filets entre les lignes, réutilisés d'une mise en page à l'autre.
    rules: RefCell<Vec<Retained<NSBox>>>,
}

pub struct SettingsWindow {
    mtm: MainThreadMarker,
    pages: RefCell<Vec<Page>>,
    panel: Retained<SettingsPanel>,
    content: Retained<EditKeysView>,
    /// La barre latérale : le conteneur des entrées, le portrait, le titre.
    side: Retained<PageView>,
    portrait: Retained<PortraitView>,
    shown_portrait: RefCell<Option<Arc<Pixels>>>,
    title: Retained<NSTextField>,
    shared: Rc<Shared>,
    target: Retained<Target>,
}

impl SettingsWindow {
    pub fn open(form: &Form) -> Result<Self, SettingsWindowError> {
        let window = Self::build(form)?;
        window.panel.center();
        window.show();
        Ok(window)
    }

    /// La fenêtre et ce formulaire, sans la montrer.
    fn build(form: &Form) -> Result<Self, SettingsWindowError> {
        let mtm = MainThreadMarker::new().ok_or(SettingsWindowError::NotMainThread)?;
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT));
        // une vraie fenêtre (titre, bouton de fermeture), mais non activante : elle prend le
        // clavier sans faire passer Capri au premier plan ; son contenu monte sous la barre de
        // titre, rendue transparente
        let style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::NonactivatingPanel
            | NSWindowStyleMask::FullSizeContentView;
        let panel = mtm.alloc::<SettingsPanel>().set_ivars(());
        // SAFETY: initialiseur désigné de `NSPanel`, avec les types d'arguments de sa signature
        // (NSRect, NSWindowStyleMask, NSBackingStoreType, BOOL), appelé sur le thread principal.
        let panel: Retained<SettingsPanel> = unsafe {
            msg_send![
                super(panel),
                initWithContentRect: frame,
                styleMask: style,
                backing: NSBackingStoreType::Buffered,
                defer: false,
            ]
        };
        // SAFETY: le panneau est tenu par un `Retained` ; sans ce réglage, AppKit le libérerait
        // une seconde fois à sa fermeture.
        unsafe { panel.setReleasedWhenClosed(false) };
        // un panneau se cache par défaut quand son app n'est pas active : la nôtre ne l'est jamais
        panel.setHidesOnDeactivate(false);
        panel.setTitle(&NSString::from_str(&form.title));
        // le titre reste celui de la fenêtre (pour l'accessibilité) ; il se lit dans la barre
        // latérale
        panel.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        panel.setTitlebarAppearsTransparent(true);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::MoveToActiveSpace // sur le bureau où l'on est
                | NSWindowCollectionBehavior::FullScreenAuxiliary, // même au-dessus du plein écran
        );
        panel.setAutorecalculatesKeyViewLoop(true);

        let content = EditKeysView::create(mtm, frame);

        // la barre latérale : le matériau du système, jusqu'en haut de la fenêtre
        let effect = NSVisualEffectView::initWithFrame(
            mtm.alloc(),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(SIDEBAR, HEIGHT)),
        );
        effect.setMaterial(NSVisualEffectMaterial::Sidebar);
        effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        // le panneau n'est jamais la fenêtre principale d'une app active : sans cela, la barre
        // serait toujours dessinée comme une fenêtre inactive
        effect.setState(NSVisualEffectState::Active);
        content.addSubview(&effect);
        let side = flipped_view(mtm, NSSize::new(SIDEBAR, HEIGHT));
        effect.addSubview(&side);
        let portrait = PortraitView::create(mtm);
        side.addSubview(&portrait);
        let title = NSTextField::wrappingLabelWithString(&NSString::from_str(&form.title), mtm);
        title.setFont(Some(&NSFont::boldSystemFontOfSize(NSFont::systemFontSize())));
        title.setTextColor(Some(&NSColor::labelColor()));
        title.setMaximumNumberOfLines(2);
        side.addSubview(&title);

        // l'en-tête de la page : le titre de la rubrique
        let header = NSTextField::labelWithString(&NSString::from_str(""), mtm);
        header.setFont(Some(&NSFont::boldSystemFontOfSize(HEADER_SIZE)));
        header.setTextColor(Some(&NSColor::labelColor()));
        let header_height = header.intrinsicContentSize().height.ceil();
        header.setFrame(NSRect::new(
            NSPoint::new(SIDEBAR + MARGIN, HEIGHT - (HEADER + header_height) / 2.0),
            NSSize::new(WIDTH - SIDEBAR - 2.0 * MARGIN, header_height),
        ));
        content.addSubview(&header);
        panel.setContentView(Some(&content));

        let shared = Rc::new(Shared::default());
        let target = Target::create(mtm, Rc::clone(&shared));
        panel.setDelegate(Some(ProtocolObject::from_ref(&*target)));
        *shared.chrome.borrow_mut() =
            Some(Chrome { header, entries: Vec::new(), selected: 0, accent: NSColor::controlAccentColor() });

        let window = Self {
            mtm,
            pages: RefCell::new(Vec::new()),
            panel,
            content,
            side,
            portrait,
            shown_portrait: RefCell::new(None),
            title,
            shared,
            target,
        };
        window.update(form);
        Ok(window)
    }

    pub fn show(&self) {
        self.shared.open.set(true);
        // au premier plan même si Capri n'est pas l'app active, puis le clavier, sans activer l'app
        self.panel.orderFrontRegardless();
        self.panel.makeKeyWindow();
    }

    pub fn is_open(&self) -> bool {
        self.shared.open.get()
    }

    pub fn close(&self) {
        self.panel.close();
    }

    pub fn drain(&self) -> Vec<FormEvent> {
        self.shared.events.borrow_mut().drain(..).collect()
    }

    pub fn has_keyboard(&self) -> bool {
        self.panel.isKeyWindow()
    }

    #[cfg(debug_assertions)]
    pub fn rehearse_typing(&self, id: &str, text: &str) {
        let field = self.shared.secrets.borrow().get(id).or(self.shared.fields.borrow().get(id)).cloned();
        if let Some(field) = field {
            field.setStringValue(&NSString::from_str(text));
        }
    }

    #[cfg(debug_assertions)]
    pub fn rehearse_press(&self, id: &str) {
        let secret = self.shared.buttons.borrow().get(id).cloned();
        if let Some(secret) = secret {
            self.shared.press(id.to_owned(), secret);
        }
    }

    /// Pour la regarder en images (version de débogage) : la fenêtre, jamais montrée, dans un
    /// processus qui n'a ni icône dans le Dock ni menu.
    #[cfg(debug_assertions)]
    pub fn for_shots(form: &Form) -> Result<Self, SettingsWindowError> {
        let mtm = MainThreadMarker::new().ok_or(SettingsWindowError::NotMainThread)?;
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Prohibited);
        Self::build(form)
    }

    /// La rubrique `section`, rendue en PNG par la vue de la fenêtre elle-même, en clair ou en
    /// sombre ; `end` : sa page défilée jusqu'en bas. `None` si la rubrique n'existe pas ou si le
    /// rendu échoue.
    #[cfg(debug_assertions)]
    pub fn shoot(&self, section: &str, dark: bool, end: bool) -> Option<Vec<u8>> {
        use objc2_app_kit::{
            NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
            NSBitmapImageFileType,
        };
        use objc2_foundation::NSDictionary;
        // SAFETY: deux constantes d'AppKit, des chaînes que le système garde en vie.
        let name = unsafe { if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        let appearance = NSAppearance::appearanceNamed(name)?;
        let pages = self.pages.borrow();
        let index = pages.iter().position(|page| page.id == section)?;
        // l'apparence et la rubrique montrée d'avant sont remises ensuite : la fenêtre peut être
        // à l'écran (la répétition)
        let before =
            (self.panel.appearance(), self.shared.chrome.borrow().as_ref().map(|chrome| chrome.selected));
        // comme un clic dans la barre latérale : la saisie en cours finit avant de changer de page
        self.panel.makeFirstResponder(None);
        self.panel.setAppearance(Some(&appearance));
        self.shared.select(index);
        let page = &pages[index];
        layout(page);
        let clip = page.scroll.contentView();
        let scrolled = clip.bounds().origin;
        let bottom = (page.view.frame().size.height - clip.bounds().size.height).max(0.0);
        clip.scrollToPoint(NSPoint::new(0.0, if end { bottom } else { 0.0 }));
        page.scroll.reflectScrolledClipView(&clip);
        // le cadre de la fenêtre (la vue au-dessus du contenu) : il peint son fond, que la vue de
        // contenu laisse transparent, et la barre de titre
        // SAFETY: la vue de contenu est dans la fenêtre, qui la retient, sur le thread principal ;
        // sa vue parente est le cadre de la fenêtre, que la fenêtre retient aussi.
        let frame = unsafe { self.content.superview() }?;
        frame.layoutSubtreeIfNeeded();
        let bounds = frame.bounds();
        let rep = frame.bitmapImageRepForCachingDisplayInRect(bounds)?;
        frame.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
        self.panel.setAppearance(before.0.as_deref());
        if let Some(selected) = before.1 {
            self.shared.select(selected);
        }
        // et sa page défilée comme elle l'était
        clip.scrollToPoint(scrolled);
        page.scroll.reflectScrolledClipView(&clip);
        // SAFETY: un dictionnaire de propriétés vide est permis ; le type PNG est une constante
        // d'AppKit.
        let data = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(data.to_vec())
    }

    /// La page de la rubrique `section` dépasse-t-elle de la fenêtre ?
    #[cfg(debug_assertions)]
    pub fn scrolls(&self, section: &str) -> bool {
        let pages = self.pages.borrow();
        pages.iter().find(|page| page.id == section).is_some_and(|page| {
            layout(page);
            page.view.frame().size.height > page.scroll.contentSize().height + 0.5
        })
    }

    pub fn update(&self, form: &Form) {
        self.panel.setTitle(&NSString::from_str(&form.title));
        set_text(&self.title, &form.title);
        let accent = match form.accent {
            Some(rgb) => srgb(rgb),
            None => NSColor::controlAccentColor(),
        };
        self.update_portrait(form.portrait.as_ref(), &accent);
        let mut pages = self.pages.borrow_mut();
        let same_sections = pages.len() == form.sections.len()
            && pages.iter().zip(&form.sections).all(|(page, section)| page.id == section.id);
        if !same_sections {
            self.rebuild(&mut pages, &form.sections);
        }
        for (page, section) in pages.iter_mut().zip(&form.sections) {
            self.update_page(page, section, &accent);
        }
        drop(pages);
        if let Some(chrome) = self.shared.chrome.borrow_mut().as_mut() {
            chrome.accent = accent;
            for (entry, section) in chrome.entries.iter_mut().zip(&form.sections) {
                entry.title.clone_from(&section.title);
                set_text(&entry.label, &section.title);
                if entry.button.title().to_string() != section.title {
                    entry.button.setTitle(&NSString::from_str(&section.title));
                }
                entry.icon.setImage(symbol(section.icon).as_deref());
                match section.badge.and_then(badge_color) {
                    Some(color) => {
                        entry.badge.setFillColor(&color);
                        entry.badge.setHidden(false);
                    }
                    None => entry.badge.setHidden(true),
                }
            }
            let selected = chrome.selected;
            chrome.show(selected);
        }
        self.layout_side();
    }

    /// Le portrait, s'il a changé.
    fn update_portrait(&self, portrait: Option<&Arc<Pixels>>, accent: &NSColor) {
        *self.portrait.ivars().backdrop.borrow_mut() = accent.colorWithAlphaComponent(0.18);
        let mut shown = self.shown_portrait.borrow_mut();
        if shown.as_ref() != portrait {
            *self.portrait.ivars().image.borrow_mut() = portrait.and_then(|pixels| image_of(pixels));
            shown.clone_from(&portrait.cloned());
        }
        self.portrait.setHidden(self.portrait.ivars().image.borrow().is_none());
        self.portrait.setNeedsDisplay(true);
    }

    /// Refait les pages et les entrées de la barre latérale : d'autres rubriques. La rubrique
    /// montrée reste la même si elle existe encore.
    fn rebuild(&self, pages: &mut Vec<Page>, sections: &[Section]) {
        let mut chrome = self.shared.chrome.borrow_mut();
        let Some(chrome) = chrome.as_mut() else { return };
        let was = chrome.selected_id().map(str::to_owned);
        for page in pages.drain(..) {
            for row in &page.rows {
                self.forget(row);
            }
            page.scroll.removeFromSuperview();
        }
        for entry in chrome.entries.drain(..) {
            self.shared.bindings.borrow_mut().remove(&entry.button.tag());
            entry.highlight.removeFromSuperview();
            entry.icon.removeFromSuperview();
            entry.label.removeFromSuperview();
            entry.badge.removeFromSuperview();
            entry.button.removeFromSuperview();
        }
        for (index, section) in sections.iter().enumerate() {
            let page = self.new_page(section);
            chrome.entries.push(self.new_entry(index, section, &page.scroll));
            pages.push(page);
        }
        chrome.selected =
            was.and_then(|was| sections.iter().position(|section| section.id == was)).unwrap_or_default();
    }

    fn new_entry(&self, index: usize, section: &Section, page: &Retained<NSScrollView>) -> Entry {
        let mtm = self.mtm;
        let highlight = filled_box(mtm, SIDE_RADIUS);
        let icon = NSImageView::new(mtm);
        let label = NSTextField::labelWithString(&NSString::from_str(&section.title), mtm);
        label.setFont(Some(&NSFont::systemFontOfSize(NSFont::systemFontSize())));
        let badge = filled_box(mtm, BADGE / 2.0);
        // transparent : il ne dessine rien, et son titre, celui de la rubrique, est ce que lit
        // l'accessibilité
        // SAFETY: la cible survit au bouton (la fenêtre la retient), et AppKit ne garde qu'une
        // référence faible sur sa cible ; le sélecteur désigne `capriShowSection:`, définie plus
        // haut, qui prend l'expéditeur en argument.
        let button = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(&section.title),
                Some(self.target()),
                Some(sel!(capriShowSection:)),
                mtm,
            )
        };
        button.setTransparent(true);
        self.shared.bind(&button, &section.id, Role::Section(index));
        for view in [&*highlight as &NSView, &icon, &label, &badge, &button] {
            self.side.addSubview(view);
        }
        Entry {
            id: section.id.clone(),
            title: section.title.clone(),
            highlight,
            icon,
            label,
            badge,
            button,
            page: page.clone(),
        }
    }

    fn new_page(&self, section: &Section) -> Page {
        let mtm = self.mtm;
        let frame = NSRect::new(NSPoint::new(SIDEBAR, 0.0), NSSize::new(WIDTH - SIDEBAR, HEIGHT - HEADER));
        let scroll = NSScrollView::initWithFrame(mtm.alloc(), frame);
        scroll.setHasVerticalScroller(true);
        scroll.setAutohidesScrollers(true);
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setDrawsBackground(false);
        scroll.setHidden(true);
        let view = flipped_view(mtm, scroll.contentSize());
        scroll.setDocumentView(Some(&view));
        self.content.addSubview(&scroll);
        Page {
            id: section.id.clone(),
            scroll,
            view,
            rows: Vec::new(),
            cards: Vec::new(),
            rules: RefCell::new(Vec::new()),
        }
    }

    /// Met la page à jour : les contrôles gardés le sont sur place, les autres sont créés ou
    /// retirés ; les cartes de même identifiant gardent leur fond ; puis tout est reposé.
    fn update_page(&self, page: &mut Page, section: &Section, accent: &NSColor) {
        let mut old: Vec<RowView> = std::mem::take(&mut page.rows);
        let mut rows = Vec::new();
        let mut old_cards: Vec<CardView> = std::mem::take(&mut page.cards);
        let mut cards = Vec::with_capacity(section.cards.len());
        for card in &section.cards {
            let mut indices = Vec::with_capacity(card.rows.len());
            for row in &card.rows {
                let kind = row.control.kind();
                let kept = old
                    .iter()
                    .position(|view| view.id == row.id && view.kind == kind)
                    .map(|at| old.remove(at));
                let view = match kept {
                    Some(mut view) => {
                        self.refresh(&mut view, row, accent);
                        view
                    }
                    None => self.create(&page.view, row, accent),
                };
                indices.push(rows.len());
                rows.push(view);
            }
            cards.push(self.card_view(&page.view, &mut old_cards, card, indices));
        }
        for gone in old {
            self.forget(&gone);
            gone.label.removeFromSuperview();
            for view in gone.widget.views() {
                view.removeFromSuperview();
            }
        }
        for gone in old_cards {
            gone.frame.removeFromSuperview();
        }
        page.rows = rows;
        page.cards = cards;
        layout(page);
    }

    /// Le fond d'une carte : celui de même identifiant s'il y en avait un, sinon un nouveau, posé
    /// sous les contrôles de la page.
    fn card_view(&self, page: &PageView, old: &mut Vec<CardView>, card: &Card, rows: Vec<usize>) -> CardView {
        if let Some(at) = old.iter().position(|view| view.id == card.id) {
            let mut kept = old.remove(at);
            kept.rows = rows;
            return kept;
        }
        let frame = filled_box(self.mtm, CARD_RADIUS);
        frame.setFillColor(&card_fill());
        frame.setBorderColor(&NSColor::separatorColor());
        frame.setBorderWidth(0.5);
        page.addSubview_positioned_relativeTo(&frame, NSWindowOrderingMode::Below, None);
        CardView { id: card.id.clone(), frame, rows }
    }

    /// Oublie les liens d'une ligne qui disparaît.
    fn forget(&self, row: &RowView) {
        let tags: Vec<isize> = match &row.widget {
            Widget::Text(_) | Widget::Note(..) => Vec::new(),
            Widget::Field(field) | Widget::Secret(field) => vec![field.tag()],
            Widget::Choice(popup, _) => vec![popup.tag()],
            Widget::Check(switch, _) => vec![switch.tag()],
            Widget::Buttons(buttons) => buttons.iter().map(|(_, button)| button.tag()).collect(),
        };
        let mut bindings = self.shared.bindings.borrow_mut();
        for tag in tags {
            bindings.remove(&tag);
        }
        drop(bindings);
        self.shared.fields.borrow_mut().remove(&row.id);
        self.shared.secrets.borrow_mut().remove(&row.id);
        if let Widget::Buttons(buttons) = &row.widget {
            let mut known = self.shared.buttons.borrow_mut();
            for (id, _) in buttons {
                known.remove(id);
            }
        }
    }

    fn target(&self) -> &AnyObject {
        &self.target
    }

    fn create(&self, page: &PageView, row: &Row, accent: &NSColor) -> RowView {
        let mtm = self.mtm;
        let label = NSTextField::labelWithString(&NSString::from_str(&row.label), mtm);
        label.setFont(Some(&NSFont::systemFontOfSize(NSFont::systemFontSize())));
        label.setTextColor(Some(&NSColor::labelColor()));
        page.addSubview(&label);
        let wrapping = || {
            let text = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
            text.setSelectable(true);
            text
        };
        let widget = match &row.control {
            Control::Text { .. } => Widget::Text(wrapping()),
            Control::Note { .. } => Widget::Note(filled_box(mtm, DOT / 2.0), wrapping(), false),
            Control::Field { search, .. } => {
                let field: Retained<NSTextField> = if *search {
                    let search = NSSearchField::new(mtm);
                    // SAFETY: la cible survit au champ (la fenêtre la retient), et AppKit ne garde
                    // qu'une référence faible sur son délégué et sa cible ; le sélecteur désigne
                    // `capriSearched:`, définie plus haut, qui prend l'expéditeur en argument.
                    unsafe {
                        search.setDelegate(Some(ProtocolObject::from_ref(&*self.target)));
                        search.setTarget(Some(self.target()));
                        search.setAction(Some(sel!(capriSearched:)));
                    }
                    Retained::into_super(search)
                } else {
                    let field = NSTextField::textFieldWithString(&NSString::from_str(""), mtm);
                    // SAFETY: comme ci-dessus.
                    unsafe { field.setDelegate(Some(ProtocolObject::from_ref(&*self.target))) };
                    field
                };
                self.shared.bind(&field, &row.id, Role::Field);
                self.shared.fields.borrow_mut().insert(row.id.clone(), field.clone());
                Widget::Field(field)
            }
            Control::Secret { submit, .. } => {
                let secret: Retained<NSTextField> = Retained::into_super(NSSecureTextField::new(mtm));
                // l'action ne part que sur Entrée, pas quand le champ perd le clavier
                if let Some(cell) = secret.cell() {
                    cell.setSendsActionOnEndEditing(false);
                }
                // SAFETY: la cible survit au champ ; le sélecteur désigne `capriSecretEntered:`,
                // définie plus haut, qui prend l'expéditeur en argument comme toute action.
                unsafe {
                    secret.setTarget(Some(self.target()));
                    secret.setAction(Some(sel!(capriSecretEntered:)));
                }
                self.shared.bind(&secret, &row.id, Role::Secret { submit: submit.clone() });
                self.shared.secrets.borrow_mut().insert(row.id.clone(), secret.clone());
                Widget::Secret(secret)
            }
            Control::Choice { .. } => {
                let popup = NSPopUpButton::initWithFrame_pullsDown(mtm.alloc(), NSRect::ZERO, false);
                popup.setAutoenablesItems(false);
                // SAFETY: la cible survit à la liste ; le sélecteur désigne `capriChose:`.
                unsafe {
                    popup.setTarget(Some(self.target()));
                    popup.setAction(Some(sel!(capriChose:)));
                }
                self.shared.bind(&popup, &row.id, Role::Choice);
                Widget::Choice(popup, Vec::new())
            }
            Control::Check { .. } => {
                let switch = NSSwitch::new(mtm);
                // SAFETY: la cible survit à l'interrupteur ; le sélecteur désigne `capriToggled:`.
                unsafe {
                    switch.setTarget(Some(self.target()));
                    switch.setAction(Some(sel!(capriToggled:)));
                }
                self.shared.bind(&switch, &row.id, Role::Check);
                // un interrupteur n'a pas de titre à lui : celui de la case est son nom pour
                // l'accessibilité (VoiceOver), donné ici et à chaque mise à jour (`refresh`)
                if let Control::Check { title, .. } = &row.control {
                    switch.setAccessibilityLabel(Some(&NSString::from_str(title)));
                }
                Widget::Check(switch, NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm))
            }
            Control::Buttons(buttons) => {
                Widget::Buttons(buttons.iter().map(|button| self.new_button(button)).collect())
            }
        };
        for view in widget.views() {
            page.addSubview(view);
        }
        let mut view = RowView { id: row.id.clone(), kind: row.control.kind(), label, widget };
        self.refresh(&mut view, row, accent);
        view
    }

    fn new_button(&self, button: &Button) -> (String, Retained<NSButton>) {
        // SAFETY: la cible survit au bouton ; le sélecteur désigne `capriPressed:`.
        let view = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(&button.title),
                Some(self.target()),
                Some(sel!(capriPressed:)),
                self.mtm,
            )
        };
        self.shared.bind(&view, &button.id, Role::Button { secret: button.secret.clone() });
        (button.id.clone(), view)
    }

    /// Accorde les contrôles d'une ligne à sa description.
    fn refresh(&self, view: &mut RowView, row: &Row, accent: &NSColor) {
        set_text(&view.label, &row.label);
        match (&mut view.widget, &row.control) {
            (Widget::Text(text), Control::Text { text: value }) => {
                set_text(text, value);
                caption(text);
            }
            (Widget::Note(dot, label, dotted), Control::Note { text, tone }) => {
                set_text(label, text);
                *dotted = tone_color(*tone).is_some();
                dot.setHidden(!*dotted);
                match tone_color(*tone) {
                    Some(color) => {
                        dot.setFillColor(&color);
                        label.setFont(Some(&NSFont::systemFontOfSize(NOTE_SIZE)));
                        let ink = if *tone == Tone::Busy {
                            NSColor::secondaryLabelColor()
                        } else {
                            NSColor::labelColor()
                        };
                        label.setTextColor(Some(&ink));
                    }
                    None => {
                        // une note discrète : une légende, sans pastille
                        dot.setFillColor(&NSColor::clearColor());
                        caption(label);
                    }
                }
            }
            (Widget::Field(field), Control::Field { value, placeholder, enabled, .. }) => {
                // ce qu'on est en train de taper n'est jamais réécrit
                if field.currentEditor().is_none() {
                    set_text(field, value);
                }
                field.setPlaceholderString(Some(&NSString::from_str(placeholder)));
                field.setEnabled(*enabled);
            }
            (Widget::Secret(secret), Control::Secret { placeholder, enabled, submit }) => {
                secret.setPlaceholderString(Some(&NSString::from_str(placeholder)));
                secret.setEnabled(*enabled);
                if let Some(binding) = self.shared.bindings.borrow_mut().get_mut(&secret.tag()) {
                    binding.role = Role::Secret { submit: submit.clone() };
                }
            }
            (Widget::Choice(popup, shown), Control::Choice { options, selected, enabled }) => {
                if shown != options {
                    popup.removeAllItems();
                    if let Some(menu) = popup.menu() {
                        for option in options {
                            // un menu, et pas `addItemWithTitle:` : deux options de même nom
                            // restent deux options
                            // SAFETY: un élément sans action, avec un titre et un équivalent clavier
                            // vides valides ; le menu le retient.
                            let item = unsafe {
                                NSMenuItem::initWithTitle_action_keyEquivalent(
                                    self.mtm.alloc(),
                                    &NSString::from_str(option),
                                    None,
                                    &NSString::from_str(""),
                                )
                            };
                            menu.addItem(&item);
                        }
                    }
                    shown.clone_from(options);
                }
                if let Ok(selected) = isize::try_from(*selected)
                    && selected < popup.numberOfItems()
                    && popup.indexOfSelectedItem() != selected
                {
                    popup.selectItemAtIndex(selected);
                }
                popup.setEnabled(*enabled && !options.is_empty());
            }
            (Widget::Check(switch, title_view), Control::Check { title, checked, enabled }) => {
                if title_view.stringValue().to_string() != *title {
                    set_text(title_view, title);
                    switch.setAccessibilityLabel(Some(&NSString::from_str(title)));
                }
                switch.setState(if *checked { NSControlStateValueOn } else { NSControlStateValueOff });
                switch.setEnabled(*enabled);
                // avec un libellé, le titre de la case passe dessous, en légende
                if row.label.is_empty() {
                    title_view.setFont(Some(&NSFont::systemFontOfSize(NSFont::systemFontSize())));
                    let ink =
                        if *enabled { NSColor::labelColor() } else { NSColor::disabledControlTextColor() };
                    title_view.setTextColor(Some(&ink));
                } else {
                    caption(title_view);
                }
            }
            (Widget::Buttons(views), Control::Buttons(buttons)) => {
                for ((id, view), button) in views.iter_mut().zip(buttons) {
                    if *id != button.id {
                        // un autre bouton à la même place : il change de lien
                        self.shared.buttons.borrow_mut().remove(id);
                        self.shared.bindings.borrow_mut().remove(&view.tag());
                        self.shared.bind(view, &button.id, Role::Button { secret: button.secret.clone() });
                        id.clone_from(&button.id);
                    } else if let Some(binding) = self.shared.bindings.borrow_mut().get_mut(&view.tag()) {
                        binding.role = Role::Button { secret: button.secret.clone() };
                    }
                    self.shared.buttons.borrow_mut().insert(button.id.clone(), button.secret.clone());
                    if view.title().to_string() != button.title {
                        view.setTitle(&NSString::from_str(&button.title));
                    }
                    view.setEnabled(button.enabled);
                    // le bouton principal, dans la couleur d'accent ; éteint, comme les autres
                    let bezel = (button.primary && button.enabled).then_some(accent);
                    view.setBezelColor(bezel);
                }
            }
            // la sorte ne change jamais pour une même vue : `update_page` en crée une autre
            _ => {}
        }
    }

    /// Pose la barre latérale : le portrait et le titre, puis une entrée par rubrique.
    fn layout_side(&self) {
        let with_portrait = !self.portrait.isHidden();
        let title_x = if with_portrait { SIDE_MARGIN + PORTRAIT + PORTRAIT_GAP } else { SIDE_MARGIN };
        let title_width = SIDEBAR - title_x - SIDE_MARGIN;
        let title_height = text_height(&self.title, title_width);
        let band = if with_portrait { PORTRAIT.max(title_height) } else { title_height };
        self.portrait.setFrame(NSRect::new(
            NSPoint::new(SIDE_MARGIN, SIDE_TOP + (band - PORTRAIT) / 2.0),
            NSSize::new(PORTRAIT, PORTRAIT),
        ));
        self.title.setFrame(NSRect::new(
            NSPoint::new(title_x, SIDE_TOP + (band - title_height) / 2.0),
            NSSize::new(title_width, title_height),
        ));
        let chrome = self.shared.chrome.borrow();
        let Some(chrome) = chrome.as_ref() else { return };
        let mut y = SIDE_TOP + band + SIDE_ROWS_GAP;
        let width = SIDEBAR - 2.0 * SIDE_INSET;
        for entry in &chrome.entries {
            let row = NSRect::new(NSPoint::new(SIDE_INSET, y), NSSize::new(width, SIDE_ROW));
            entry.highlight.setFrame(row);
            entry.button.setFrame(row);
            entry.icon.setFrame(NSRect::new(
                NSPoint::new(SIDE_INSET + 6.0, y + (SIDE_ROW - SIDE_ICON) / 2.0),
                NSSize::new(SIDE_ICON, SIDE_ICON),
            ));
            let label_x = SIDE_INSET + 6.0 + SIDE_ICON + 8.0;
            let label_height = entry.label.intrinsicContentSize().height.ceil();
            entry.label.setFrame(NSRect::new(
                NSPoint::new(label_x, y + (SIDE_ROW - label_height) / 2.0),
                NSSize::new(SIDE_INSET + width - label_x - BADGE - 14.0, label_height),
            ));
            entry.badge.setFrame(NSRect::new(
                NSPoint::new(SIDE_INSET + width - 8.0 - BADGE, y + (SIDE_ROW - BADGE) / 2.0),
                NSSize::new(BADGE, BADGE),
            ));
            y += SIDE_ROW + SIDE_ROW_GAP;
        }
    }
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        // plus aucun rappel vers nous, puis la fenêtre disparaît
        self.panel.setDelegate(None);
        self.shared.open.set(false);
        self.panel.close();
        // la barre latérale retient les pages : on la lâche
        self.shared.chrome.borrow_mut().take();
    }
}

/// Une vue retournée (de haut en bas), de cette taille.
fn flipped_view(mtm: MainThreadMarker, size: NSSize) -> Retained<PageView> {
    let view = mtm.alloc::<PageView>().set_ivars(());
    // SAFETY: initialiseur désigné de `NSView`, qui prend un NSRect, appelé sur le thread
    // principal.
    unsafe { msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), size)] }
}

/// Une boîte d'un aplat de couleur (transparent ; à donner ensuite), aux coins arrondis, sans bord
/// ni titre.
fn filled_box(mtm: MainThreadMarker, radius: f64) -> Retained<NSBox> {
    let frame = NSBox::new(mtm);
    frame.setBoxType(NSBoxType::Custom);
    frame.setTitlePosition(NSTitlePosition::NoTitle);
    frame.setBorderWidth(0.0);
    frame.setCornerRadius(radius);
    frame.setFillColor(&NSColor::clearColor());
    frame
}

/// Un filet horizontal entre deux lignes.
fn rule(mtm: MainThreadMarker) -> Retained<NSBox> {
    let rule = NSBox::new(mtm);
    rule.setBoxType(NSBoxType::Separator);
    rule.setTitlePosition(NSTitlePosition::NoTitle);
    rule
}

/// Une légende : petite et secondaire.
fn caption(text: &NSTextField) {
    text.setFont(Some(&NSFont::systemFontOfSize(CAPTION_SIZE)));
    text.setTextColor(Some(&NSColor::secondaryLabelColor()));
}

/// Change le texte d'un champ s'il est différent : réécrire le même texte ferait perdre la
/// sélection.
fn set_text(field: &NSTextField, text: &str) {
    if field.stringValue().to_string() != text {
        field.setStringValue(&NSString::from_str(text));
    }
}

/// La hauteur d'un texte qui passe à la ligne à cette largeur ; 0 s'il est vide.
fn text_height(text: &NSTextField, width: f64) -> f64 {
    if text.stringValue().length() == 0 {
        return 0.0;
    }
    let bounds = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 10_000.0));
    text.cell().map_or(NOTE_LINE, |cell| cell.cellSizeForBounds(bounds).height.ceil())
}

/// La couleur de la pastille d'une note : celles du système, qui suivent le thème clair ou
/// sombre. `None` : une note discrète, sans pastille.
fn tone_color(tone: Tone) -> Option<Retained<NSColor>> {
    match tone {
        Tone::Quiet => None,
        Tone::Busy => Some(NSColor::systemGrayColor()),
        Tone::Good => Some(NSColor::systemGreenColor()),
        Tone::Warning => Some(NSColor::systemOrangeColor()),
        Tone::Bad => Some(NSColor::systemRedColor()),
    }
}

/// La pastille d'une rubrique : seulement ce qui est bon, à reprendre ou en panne.
fn badge_color(tone: Tone) -> Option<Retained<NSColor>> {
    match tone {
        Tone::Good | Tone::Warning | Tone::Bad => tone_color(tone),
        Tone::Quiet | Tone::Busy => None,
    }
}

/// Le fond d'une carte : un voile noir sur le fond clair, blanc sur le fond sombre, choisi à
/// chaque dessin d'après l'apparence (une couleur faite par `colorWithAlphaComponent:` ne suivrait
/// pas un changement d'apparence).
fn card_fill() -> Retained<NSColor> {
    use objc2_app_kit::{NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua};
    use objc2_foundation::NSArray;
    let light = NSColor::colorWithSRGBRed_green_blue_alpha(0.0, 0.0, 0.0, CARD_VEIL.0);
    let dark = NSColor::colorWithSRGBRed_green_blue_alpha(1.0, 1.0, 1.0, CARD_VEIL.1);
    let provider = block2::RcBlock::new(move |appearance: NonNull<NSAppearance>| -> NonNull<NSColor> {
        // SAFETY: AppKit passe une apparence valide, le temps de l'appel.
        let appearance = unsafe { appearance.as_ref() };
        // SAFETY: deux constantes d'AppKit, des chaînes que le système garde en vie.
        let (aqua, dark_aqua) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
        let names = NSArray::from_slice(&[aqua, dark_aqua]);
        let is_dark =
            appearance.bestMatchFromAppearancesWithNames(&names).is_some_and(|name| &*name == dark_aqua);
        NonNull::from(&**if is_dark { &dark } else { &light })
    });
    // SAFETY: le bloc rend toujours une des deux couleurs qu'il retient lui-même ; la couleur
    // dynamique retient le bloc, donc elles vivent au moins aussi longtemps qu'elle.
    unsafe { NSColor::colorWithName_dynamicProvider(None, &provider) }
}

/// Une couleur sRGB opaque.
fn srgb(rgb: Rgb) -> Retained<NSColor> {
    let channel = |value: u8| f64::from(value) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(channel(rgb.r), channel(rgb.g), channel(rgb.b), 1.0)
}

/// Le symbole du système d'une icône (macOS 11 et suivants) ; `None` sans icône, ou si le système
/// n'a pas de symboles.
fn symbol(icon: Icon) -> Option<Retained<NSImage>> {
    let name = match icon {
        Icon::None => return None,
        Icon::Brain => "brain.head.profile",
        Icon::Waveform => "waveform",
        Icon::Terminal => "terminal",
        Icon::Eye => "eye",
    };
    // avant macOS 11, la méthode (de classe : on la cherche dans la métaclasse) n'existe pas :
    // l'appeler lèverait une exception
    if !NSImage::class().metaclass().responds_to(sel!(imageWithSystemSymbolName:accessibilityDescription:)) {
        return None;
    }
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
}

/// Une image d'AppKit faite de ces pixels, copiés tels quels.
fn image_of(pixels: &Pixels) -> Option<Retained<NSImage>> {
    let width = isize::try_from(pixels.width()).ok()?;
    let height = isize::try_from(pixels.height()).ok()?;
    let row = width.checked_mul(4)?;
    // SAFETY: sans plans donnés (pointeur nul), la représentation alloue elle-même son tampon ;
    // les arguments sont cohérents entre eux (4 échantillons de 8 bits, alpha compris, entrelacés :
    // 32 bits par pixel et `width × 4` octets par ligne), et le nom de l'espace colorimétrique est
    // une constante d'AppKit, qu'il garde en vie.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width,
            height,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            NSBitmapFormat::AlphaNonpremultiplied,
            row,
            32,
        )
    }?;
    let data = rep.bitmapData();
    if data.is_null() || rep.bytesPerRow() != row || rep.pixelsHigh() != height {
        return None;
    }
    // SAFETY: le tampon de la représentation fait `bytesPerRow × pixelsHigh` octets (vérifiés plus
    // haut), soit exactement la longueur de `rgba` (garantie par `Pixels::new`) ; les deux ne se
    // recouvrent pas.
    unsafe { std::ptr::copy_nonoverlapping(pixels.rgba().as_ptr(), data, pixels.rgba().len()) };
    // ses pixels sont en sRGB (`Pixels`) : étiquetés comme tels, ils sont convertis pour l'écran ;
    // sans étiquette possible, la représentation d'origine (l'espace de l'écran)
    let rep = rep.bitmapImageRepByRetaggingWithColorSpace(&NSColorSpace::sRGBColorSpace()).unwrap_or(rep);
    let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(width as f64, height as f64));
    image.addRepresentation(&rep);
    Some(image)
}

/// La grille d'une page : le bord gauche et le bord droit du contenu des cartes, la colonne des
/// contrôles, et la largeur de celle des libellés.
struct Grid {
    left: f64,
    right: f64,
    control: f64,
    column: f64,
}

/// Pose les lignes de la page, carte par carte, de haut en bas.
fn layout(page: &Page) {
    let width = page.scroll.contentSize().width;
    let card_x = MARGIN;
    let card_width = (width - 2.0 * MARGIN).max(200.0);
    let left = card_x + PAD_H;
    let right = card_x + card_width - PAD_H;
    let column = page
        .rows
        .iter()
        .filter(|row| row.uses_column())
        .map(|row| row.label.intrinsicContentSize().width.ceil())
        .fold(LABEL_MIN, f64::max)
        .min(LABEL_MAX);
    let grid = Grid { left, right, control: left + column + COLUMN_GAP, column };
    let mut rules = page.rules.borrow_mut();
    let mut used_rules = 0;
    let mut y = PAGE_TOP;
    for card in &page.cards {
        let top = y;
        let mut groups = 0;
        // où se posent les commentaires de la ligne en cours
        let mut comment_x = left;
        for &index in &card.rows {
            let row = &page.rows[index];
            if row.widget.is_empty() {
                row.set_hidden(true);
                continue;
            }
            row.set_hidden(false);
            if row.comments() && groups > 0 {
                y += ATTACHED_GAP - PAD_V;
                y += layout_attached(row, y, comment_x, &grid);
                y += PAD_V;
                continue;
            }
            if groups > 0 {
                if rules.len() <= used_rules {
                    let new = rule(MainThreadMarker::from(&*page.view));
                    page.view.addSubview(&new);
                    rules.push(new);
                }
                let line = &rules[used_rules];
                line.setHidden(false);
                line.setFrame(NSRect::new(NSPoint::new(left, y - 0.5), NSSize::new(right - left, 1.0)));
                used_rules += 1;
            }
            groups += 1;
            y += PAD_V;
            let (height, x) = layout_main(row, y, &grid);
            comment_x = x;
            y += height + PAD_V;
        }
        card.frame.setHidden(groups == 0);
        card.frame.setFrame(NSRect::new(NSPoint::new(card_x, top), NSSize::new(card_width, y - top)));
        if groups > 0 {
            y += CARD_GAP;
        }
    }
    for line in rules.iter().skip(used_rules) {
        line.setHidden(true);
    }
    let content = page.scroll.contentSize();
    let height = (y - CARD_GAP + PAGE_BOTTOM).max(content.height);
    page.view.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height)));
}

/// Pose une ligne principale à la hauteur `y`. Rend sa hauteur, et où poser ce qui la commente.
fn layout_main(row: &RowView, y: f64, grid: &Grid) -> (f64, f64) {
    let label_height = row.label.intrinsicContentSize().height.ceil();
    let place_label = |first_line: f64| {
        row.label.setFrame(NSRect::new(
            NSPoint::new(grid.left, y + ((first_line - label_height) / 2.0).max(0.0)),
            NSSize::new(grid.column, label_height),
        ));
    };
    let x = if row.uses_column() { grid.control } else { grid.left };
    let end = grid.right;
    match &row.widget {
        Widget::Text(text) => {
            // avec un libellé : le libellé en titre, la légende dessous, sur toute la largeur
            let mut top = y;
            if row.labeled() {
                row.label.setFrame(NSRect::new(
                    NSPoint::new(grid.left, y),
                    NSSize::new(grid.right - grid.left, label_height),
                ));
                top += label_height + 4.0;
            }
            let height = text_height(text, grid.right - grid.left);
            text.setFrame(NSRect::new(
                NSPoint::new(grid.left, top),
                NSSize::new(grid.right - grid.left, height),
            ));
            (top + height - y, grid.left)
        }
        Widget::Note(dot, text, dotted) => {
            let height = layout_note(dot, text, *dotted, y, x, end);
            place_label(NOTE_LINE);
            (height, x)
        }
        Widget::Field(field) | Widget::Secret(field) => {
            let height = place(field, x, y, end - x);
            place_label(height);
            (height, x)
        }
        Widget::Choice(popup, _) => {
            let height = place(popup, x, y, end - x);
            place_label(height);
            (height, x)
        }
        Widget::Check(switch, title) => {
            let size = switch.intrinsicContentSize();
            let text_width = grid.right - grid.left - size.width - COLUMN_GAP;
            let (heading, below) = if row.labeled() {
                (label_height, text_height(title, text_width))
            } else {
                (text_height(title, text_width), 0.0)
            };
            let text = heading + if below > 0.0 { 2.0 + below } else { 0.0 };
            let height = text.max(size.height);
            let top = y + (height - text) / 2.0;
            if row.labeled() {
                row.label.setFrame(NSRect::new(
                    NSPoint::new(grid.left, top),
                    NSSize::new(text_width, label_height),
                ));
                title.setFrame(NSRect::new(
                    NSPoint::new(grid.left, top + label_height + 2.0),
                    NSSize::new(text_width, below),
                ));
            } else {
                title.setFrame(NSRect::new(NSPoint::new(grid.left, top), NSSize::new(text_width, heading)));
            }
            place(switch, grid.right - size.width, y + (height - size.height) / 2.0, size.width);
            (height, grid.left)
        }
        Widget::Buttons(buttons) => {
            let height = layout_buttons(buttons, y, grid.right);
            place_label(height);
            (height, x)
        }
    }
}

/// Pose une ligne qui commente la précédente, dessous, à partir de `x`. Rend sa hauteur.
fn layout_attached(row: &RowView, y: f64, x: f64, grid: &Grid) -> f64 {
    match &row.widget {
        Widget::Text(text) => {
            let height = text_height(text, grid.right - x);
            text.setFrame(NSRect::new(NSPoint::new(x, y), NSSize::new(grid.right - x, height)));
            height
        }
        Widget::Note(dot, text, dotted) => layout_note(dot, text, *dotted, y, x, grid.right),
        Widget::Buttons(buttons) => layout_buttons(buttons, y, grid.right),
        // seuls une note, un texte ou des boutons commentent (`RowView::comments`)
        _ => layout_main(row, y, grid).0,
    }
}

/// Pose une note entre `x` et `end` : sa pastille (si elle en a une), puis son texte. Rend sa
/// hauteur.
fn layout_note(dot: &NSBox, text: &NSTextField, dotted: bool, y: f64, x: f64, end: f64) -> f64 {
    let text_x = if dotted { x + DOT + DOT_GAP } else { x };
    let height = text_height(text, end - text_x);
    text.setFrame(NSRect::new(NSPoint::new(text_x, y), NSSize::new(end - text_x, height)));
    dot.setFrame(NSRect::new(NSPoint::new(x, y + (NOTE_LINE - DOT) / 2.0), NSSize::new(DOT, DOT)));
    height
}

/// Pose des boutons côte à côte, alignés à droite sur `right`. Rend leur hauteur.
fn layout_buttons(buttons: &[(String, Retained<NSButton>)], y: f64, right: f64) -> f64 {
    let mut x = right;
    let mut height: f64 = 0.0;
    for (_, button) in buttons.iter().rev() {
        let width = button.intrinsicContentSize().width.ceil();
        x -= width;
        height = height.max(place(button, x, y, width));
        x -= BUTTON_GAP;
    }
    height
}

/// Pose un contrôle d'après ce qui se voit de lui (son rectangle d'alignement, celui que mesure
/// sa taille naturelle) : de `x` à `x + width`, son haut en `y`, à sa hauteur naturelle. Son cadre
/// peut dépasser (l'ombre d'un bouton, la marge d'une liste). Rend sa hauteur visible.
fn place(view: &NSView, x: f64, y: f64, width: f64) -> f64 {
    let height = view.intrinsicContentSize().height.ceil();
    let frame = view.frameForAlignmentRect(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)));
    view.setFrame(frame);
    height
}
