//! macOS : la bulle, en AppKit. Ses vues sont dessinées ici pour rester lisibles et de sa couleur
//! même quand la fenêtre n'est pas la fenêtre clé, ce qui est son état ordinaire (les contrôles du
//! système y seraient tous gris).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey, NSAccessibilityAnnouncementRequestedNotification,
    NSAccessibilityButtonRole, NSAccessibilityCheckBoxRole, NSAccessibilityPostNotificationWithUserInfo,
    NSAccessibilityRadioButtonRole, NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua,
    NSBackgroundColorAttributeName, NSBackingStoreType, NSBezierPath, NSBorderType, NSButton, NSColor,
    NSEvent, NSEventModifierFlags, NSFont, NSFontAttributeName, NSFontWeightMedium, NSFontWeightRegular,
    NSFontWeightSemibold, NSForegroundColorAttributeName, NSLineBreakMode, NSMutableParagraphStyle, NSPanel,
    NSParagraphStyleAttributeName, NSScrollView, NSScrollerStyle, NSStatusWindowLevel,
    NSStringDrawingOptions, NSTextField, NSTextView, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
    NSWritingDirection,
};
use objc2_foundation::{
    NSAttributedString, NSAttributedStringKey, NSDictionary, NSMutableAttributedString, NSNumber, NSPoint,
    NSRect, NSSize, NSString,
};

use capri_core::bubble::{Bubble, Content, Guard, Picks, Press, Question, Reply, Text};
use capri_core::geom::{Rect, Vec2};
use capri_core::intro::glitch::VIOLET;

use super::BubbleError;
use crate::Overlay;
use crate::macos::edit_keys::EditKeysView;

/// Sa largeur, en points, et ce qui l'entoure.
const WIDTH: f64 = 440.0;
const PAD: f64 = 16.0;
/// Le décalage de sa copie violette, comme son bandeau.
const GHOST: f64 = 3.0;
const RADIUS: f64 = 14.0;
/// La plus grande hauteur du texte ; au-delà, il défile.
const MOST_TEXT: f64 = 230.0;
const MOST_CHOICES: f64 = 340.0;
const BUTTON_HEIGHT: f64 = 32.0;
const INSET: f64 = 10.0;

/// Une couleur sRGB.
type Ink = [u8; 4];
const NIGHT: Ink = [20, 16, 36, 252];
const BORDER: Ink = [214, 170, 255, 255];
const WELL: Ink = [9, 7, 18, 255];
const INK: Ink = [250, 246, 255, 255];
const QUIET: Ink = [184, 174, 208, 255];
const WARNING: Ink = [255, 184, 108, 255];
const MARK_FILL: Ink = [104, 52, 8, 255];
const REFUSE: Ink = [255, 122, 146, 255];

fn color([r, g, b, a]: Ink) -> Retained<NSColor> {
    let channel = |value: u8| f64::from(value) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(channel(r), channel(g), channel(b), channel(a))
}

/// Ce que fait un bouton.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Role {
    Reply(Reply),
    /// Un choix d'une question.
    Choice {
        question: usize,
        choice: usize,
    },
    /// Envoyer les choix cochés.
    Send,
    /// Faire défiler le texte d'une page.
    More,
}

/// Ce que les vues partagent. Tout se passe sur le thread principal.
struct Shared {
    clock: Instant,
    guard: Cell<Guard>,
    /// L'appui de souris en cours, s'il a commencé quand la garde le permettait.
    press: Cell<Option<Press>>,
    /// Un bouton suit la souris : ce qui arrive vient d'elle, jamais du clavier ni de VoiceOver, même
    /// si l'appui a cessé de compter entre-temps.
    tracking: Cell<bool>,
    bubble: RefCell<Option<Bubble>>,
    picks: RefCell<Picks>,
    replies: RefCell<Vec<(u64, Reply)>>,
    scroll: RefCell<Option<Retained<NSScrollView>>>,
}

impl Shared {
    fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }

    /// Ce que répondrait ce bouton maintenant ; `None` s'il ne répond rien (il coche, il défile).
    fn reply_of(&self, role: &Role) -> Option<Reply> {
        match role {
            Role::Reply(reply) => Some(reply.clone()),
            Role::Send => Some(Reply::Answer(self.picks.borrow().clone().into_inner())),
            Role::Choice { choice, .. } => {
                let at_once = self.bubble.borrow().as_ref().is_some_and(Bubble::answers_at_once);
                at_once.then(|| Reply::Answer(vec![vec![*choice]]))
            }
            Role::More => None,
        }
    }

    /// Ce bouton répond-il maintenant ? C'est ce que dit son aspect.
    fn is_live(&self, role: &Role) -> bool {
        let ready = match role {
            Role::Send => self.picks.borrow().complete(),
            Role::More => self.reach().is_some_and(|(bottom, height)| bottom < height - 2.0),
            _ => true,
        };
        let guard = self.guard.get();
        ready && self.reply_of(role).is_none_or(|reply| guard.allows(&reply, self.now()))
    }

    /// Un bouton de la demande `id` vient d'être pressé : par la souris si un bouton la suit, sinon
    /// par le clavier ou par VoiceOver. Un bouton ne vaut que pour la demande pour laquelle il a été
    /// fait : tenu pendant qu'une autre prend la place, il ne répond à rien.
    fn act(&self, id: u64, role: &Role) {
        let press = self.press.take();
        if self.bubble.borrow().as_ref().is_none_or(|bubble| bubble.id != id) {
            return;
        }
        let Some(reply) = self.reply_of(role) else {
            match role {
                Role::Choice { question, choice } => self.toggle(*question, *choice),
                _ => self.page_down(),
            }
            return;
        };
        let guard = self.guard.get();
        let accepted = if self.tracking.get() {
            press.is_some_and(|press| guard.release(press, &reply, self.now()))
        } else {
            guard.allows(&reply, self.now())
        };
        if accepted && self.is_live(role) {
            self.answer(reply);
        }
    }

    /// Rapporte cette réponse. Une demande n'en a qu'une : la bulle ne montre plus rien ensuite.
    fn answer(&self, reply: Reply) {
        if let Some(bubble) = self.bubble.borrow_mut().take() {
            self.replies.borrow_mut().push((bubble.id, reply));
        }
    }

    fn toggle(&self, question: usize, choice: usize) {
        let multiple = match self.bubble.borrow().as_ref().map(|bubble| &bubble.content) {
            Some(Content::Questions(questions)) => questions.get(question).is_some_and(|q| q.multiple),
            _ => return,
        };
        self.picks.borrow_mut().toggle(question, choice, multiple);
    }

    /// Le défilement : où en est le bas de ce qu'on voit, et la hauteur du tout.
    fn reach(&self) -> Option<(f64, f64)> {
        let scroll = self.scroll.borrow();
        let scroll = scroll.as_ref()?;
        let seen = scroll.contentView().bounds();
        Some((seen.origin.y + seen.size.height, scroll.documentView()?.frame().size.height))
    }

    fn page_down(&self) {
        let Some((bottom, height)) = self.reach() else { return };
        let page = self.scroll.borrow().as_ref().map_or(0.0, |scroll| scroll.contentSize().height);
        // une ligne reste en vue d'une page à l'autre
        self.scroll_to((bottom - 18.0).min(height - page));
    }

    fn scroll_to(&self, y: f64) {
        if let Some(scroll) = self.scroll.borrow().as_ref() {
            let clip = scroll.contentView();
            clip.scrollToPoint(NSPoint::new(0.0, y.max(0.0)));
            scroll.reflectScrolledClipView(&clip);
        }
    }
}

define_class!(
    // SAFETY:
    // - `NSPanel` accepte d'être sous-classé ; les méthodes surchargées ne touchent qu'à nos
    //   propres variables d'instance.
    // - `BubblePanel` n'implémente pas `Drop`.
    #[unsafe(super(NSPanel))]
    #[name = "CapriBubblePanel"]
    #[ivars = Rc<Shared>]
    struct BubblePanel;

    impl BubblePanel {
        /// Elle peut recevoir le clavier, mais seulement si on le lui donne.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }

        /// Échap, ⌘W, ⌘Q, ⌘H : la demande reste dans Claude. Toujours permis, sans délai : cela
        /// n'autorise ni ne refuse rien.
        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&AnyObject>) {
            self.ivars().answer(Reply::Later);
        }
    }
);

define_class!(
    // SAFETY:
    // - `NSView` accepte d'être sous-classé ; les méthodes surchargées n'ont pas d'état.
    // - `Page` n'implémente pas `Drop`.
    #[unsafe(super(NSView))]
    #[name = "CapriBubblePage"]
    #[ivars = bool]
    struct Page;

    impl Page {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// Le fond de la bulle : sa copie violette décalée, puis elle. Rien pour la page qui défile.
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            if !*self.ivars() {
                return;
            }
            let bounds = self.bounds();
            let size = NSSize::new(bounds.size.width - GHOST, bounds.size.height - GHOST);
            let ghost = NSRect::new(NSPoint::new(GHOST, GHOST), size);
            color([VIOLET[0], VIOLET[1], VIOLET[2], 200]).setFill();
            rounded(ghost, RADIUS).fill();
            let body = inset(NSRect::new(NSPoint::new(0.0, 0.0), size), 0.75);
            let body = rounded(body, RADIUS);
            color(NIGHT).setFill();
            body.fill();
            color(BORDER).setStroke();
            body.setLineWidth(1.5);
            body.stroke();
        }
    }
);

/// Ce que dit un bouton : son titre, ce que VoiceOver en lit, et ce qui s'y dessine.
struct Words<'a> {
    title: &'a str,
    spoken: &'a str,
    lines: Retained<NSAttributedString>,
}

struct ButtonIvars {
    shared: Rc<Shared>,
    /// La demande pour laquelle il a été fait.
    id: u64,
    role: Role,
    /// Ce qui s'écrit dessus, et dessous en plus petit.
    title: Retained<NSAttributedString>,
    /// Ce que montrait son dernier dessin : on ne le refait que s'il change.
    live: Cell<bool>,
    mark: Mark,
}

define_class!(
    // SAFETY:
    // - `NSButton` accepte d'être sous-classé ; `mouseDown:` appelle l'implémentation d'origine pour
    //   tout appui accepté, et `drawRect:` ne fait que dessiner.
    // - `BubbleButton` n'implémente pas `Drop`.
    #[unsafe(super(NSButton))]
    #[name = "CapriBubbleButton"]
    #[ivars = ButtonIvars]
    struct BubbleButton;

    impl BubbleButton {
        /// La bulle n'est presque jamais la fenêtre clé : le premier clic compte (s'il passe la
        /// garde), sinon il faudrait cliquer deux fois.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        /// Un clic sur un bouton ne prend pas le clavier à l'app en cours.
        #[unsafe(method(needsPanelToBecomeKey))]
        fn needs_panel_to_become_key(&self) -> bool {
            false
        }

        /// Atteint avec Tab quel que soit le réglage « Navigation au clavier » du système.
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            true
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.redraw();
            true
        }

        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            self.redraw();
            true
        }

        /// Un appui n'est suivi que si la garde le permet **au moment où il commence** : un clic déjà
        /// en route quand la bulle arrive ne presse rien, même relâché plus tard.
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let ButtonIvars { shared, role, .. } = self.ivars();
            let press = shared.guard.get().press(shared.now());
            if press.is_none() && *role != Role::More {
                return;
            }
            // Pendant qu'on tient le bouton, la boucle de Capri tourne encore : la demande peut être
            // résolue dans Claude, et la bulle refaite sans ce bouton. On le garde en vie jusqu'au
            // relâchement, que la garde refusera.
            let alive = self.retain();
            shared.press.set(press);
            shared.tracking.set(true);
            // SAFETY: appelle l'implémentation de `NSButton`, avec le même événement : elle suit la
            // souris jusqu'à son relâchement, et envoie l'action si c'est sur ce bouton, que `alive`
            // garde en vie jusque-là.
            let _: () = unsafe { msg_send![super(self), mouseDown: event] };
            let shared = &alive.ivars().shared;
            shared.tracking.set(false);
            shared.press.set(None);
        }

        /// Espace presse le bouton choisi ; ni Entrée, ni une touche tenue, ni un raccourci. Le reste
        /// (Tab, Échap) suit son chemin.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let held = NSEventModifierFlags::Command
                | NSEventModifierFlags::Control
                | NSEventModifierFlags::Option
                | NSEventModifierFlags::Shift;
            let space = event.charactersIgnoringModifiers().is_some_and(|key| key.to_string() == " ");
            if space && !event.isARepeat() && !event.modifierFlags().intersects(held) {
                self.ivars().press_by_key(self);
                return;
            }
            if !space {
                // SAFETY: appelle l'implémentation de `NSButton`, avec le même événement.
                let _: () = unsafe { msg_send![super(self), keyDown: event] };
            }
        }

        #[unsafe(method(capriPressed:))]
        fn pressed(&self, _sender: Option<&AnyObject>) {
            let ButtonIvars { shared, id, role, .. } = self.ivars();
            shared.act(*id, role);
            self.redraw();
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            self.draw();
        }
    }
);

impl ButtonIvars {
    /// Le même geste que VoiceOver : aucun appui de souris n'est en cours.
    fn press_by_key(&self, button: &BubbleButton) {
        self.shared.press.set(None);
        self.shared.act(self.id, &self.role);
        button.redraw();
    }
}

impl BubbleButton {
    /// Un bouton de cette largeur (ou de celle de son titre), haut comme il faut.
    fn create(
        mtm: MainThreadMarker,
        shared: &Rc<Shared>,
        role: Role,
        words: Words,
        width: Option<f64>,
        mark: Mark,
    ) -> Retained<Self> {
        let Words { title, spoken, lines } = words;
        let wanted = width.map_or(WIDTH, |width| width - 2.0 * INSET - mark.width());
        let text = measure(&lines, wanted);
        let size = NSSize::new(
            width.unwrap_or(text.width.ceil() + 2.0 * PAD),
            if matches!(role, Role::Choice { .. }) { text.height.ceil() + 14.0 } else { BUTTON_HEIGHT },
        );
        // une bulle se compose toujours avec sa demande déjà là (`build`)
        let id = shared.bubble.borrow().as_ref().map_or(0, |bubble| bubble.id);
        let ivars =
            ButtonIvars { shared: Rc::clone(shared), id, role, title: lines, live: Cell::new(false), mark };
        let this = mtm.alloc::<Self>().set_ivars(ivars);
        // SAFETY: initialiseur désigné de `NSButton` (celui de `NSView`), qui prend un NSRect, appelé
        // sur le thread principal.
        let button: Retained<Self> =
            unsafe { msg_send![super(this), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), size)] };
        button.setTitle(&NSString::from_str(title));
        // un choix à cocher se dit comme tel, avec son état (`tell_picked`), pas comme un bouton
        // SAFETY: des constantes d'AppKit, des chaînes que le système garde en vie.
        let role = unsafe {
            match mark {
                Mark::None => NSAccessibilityButtonRole,
                Mark::Box => NSAccessibilityCheckBoxRole,
                Mark::Dot => NSAccessibilityRadioButtonRole,
            }
        };
        // AppKit présente à VoiceOver la cellule du bouton, pas le bouton : c'est elle qu'on nomme
        // (vérifié par `spoken` ; nommé sur le bouton, il n'aurait pas de nom)
        if let Some(cell) = button.cell() {
            cell.setAccessibilityLabel(Some(&NSString::from_str(spoken)));
            cell.setAccessibilityRole(Some(role));
            // éteint tant que `refresh` n'a pas dit le contraire, comme `live`
            cell.setAccessibilityEnabled(false);
        }
        button.tell_picked();
        // SAFETY: la cible est le bouton lui-même, qui se survit ; le sélecteur désigne
        // `capriPressed:`, définie plus haut, qui prend l'expéditeur comme toute action.
        unsafe {
            button.setTarget(Some(&button));
            button.setAction(Some(sel!(capriPressed:)));
        }
        button
    }

    /// Pour VoiceOver : ce choix est-il retenu ?
    fn tell_picked(&self) {
        let ButtonIvars { shared, role, mark, .. } = self.ivars();
        if let Role::Choice { question, choice } = role
            && *mark != Mark::None
            && let Some(cell) = self.cell()
        {
            let picked = shared.picks.borrow().has(*question, *choice);
            let value = NSNumber::new_bool(picked);
            // SAFETY: la valeur d'une case est un nombre, 0 ou 1, comme le demande ce rôle.
            unsafe { cell.setAccessibilityValue(Some(&value)) };
        }
    }

    fn redraw(&self) {
        let view: &NSView = self;
        view.setNeedsDisplay(true);
    }

    fn draw(&self) {
        let ButtonIvars { shared, role, title, live, mark, .. } = self.ivars();
        let on = shared.is_live(role);
        live.set(on);
        let pressed = self.isHighlighted();
        let focused = self.window().is_some_and(|window| {
            window.isKeyWindow()
                && window
                    .firstResponder()
                    .is_some_and(|first| std::ptr::eq(&raw const *first, (&raw const *self).cast()))
        });
        let (fill, edge) = match role {
            Role::Reply(Reply::Allow) | Role::Send => (Some([VIOLET[0], VIOLET[1], VIOLET[2], 255]), None),
            Role::Reply(Reply::Deny) => (None, Some(REFUSE)),
            Role::Reply(Reply::Later) => (None, None),
            Role::Choice { question, choice } if shared.picks.borrow().has(*question, *choice) => {
                (Some([74, 44, 122, 255]), Some(BORDER))
            }
            Role::Choice { .. } => (Some([38, 31, 62, 255]), Some([96, 80, 140, 255])),
            _ => (None, Some([96, 80, 140, 255])),
        };
        let strength = if on { 1.0 } else { 0.38 };
        let tinted = |ink: Ink| color(ink).colorWithAlphaComponent(f64::from(ink[3]) / 255.0 * strength);
        let bounds = self.bounds();
        let shape = rounded(inset(bounds, 1.5), 8.0);
        if let Some(fill) = fill {
            tinted(fill).setFill();
            shape.fill();
        }
        if pressed && on {
            color([255, 255, 255, 60]).setFill();
            shape.fill();
        }
        if let Some(edge) = edge {
            tinted(edge).setStroke();
            shape.setLineWidth(1.0);
            shape.stroke();
        }
        if focused {
            // l'anneau du clavier, bien visible sur tous
            color(INK).setStroke();
            let ring = rounded(inset(bounds, 1.0), 8.5);
            ring.setLineWidth(2.0);
            ring.stroke();
        }
        let left = mark.width();
        if let Role::Choice { question, choice } = role
            && *mark != Mark::None
        {
            self.draw_mark(*mark, shared.picks.borrow().has(*question, *choice), &tinted(INK));
        }
        // la croix prend toute la place : elle n'a pas de bord
        let margin = if matches!(role, Role::Reply(Reply::Later)) { 0.0 } else { INSET };
        let room = bounds.size.width - 2.0 * margin - left;
        let text = measure(title, room);
        let x = if matches!(role, Role::Choice { .. }) {
            INSET + left
        } else {
            (bounds.size.width - text.width) / 2.0
        };
        let y = ((bounds.size.height - text.height) / 2.0).round();
        let faded = NSMutableAttributedString::from_attributed_nsstring(title);
        if !on {
            // SAFETY: l'attribut et sa valeur (une couleur) sont du type qu'AppKit attend, sur toute
            // la longueur du texte.
            unsafe {
                faded.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &color([INK[0], INK[1], INK[2], 120]),
                    objc2_foundation::NSRange::new(0, faded.length()),
                );
            }
        }
        use objc2_app_kit::NSAttributedStringNSExtendedStringDrawing;
        faded.drawWithRect_options_context(
            NSRect::new(NSPoint::new(x, y), NSSize::new(room, text.height)),
            NSStringDrawingOptions::UsesLineFragmentOrigin,
            None,
        );
    }

    fn draw_mark(&self, mark: Mark, picked: bool, ink: &NSColor) {
        let middle = self.bounds().size.height / 2.0;
        let square = NSRect::new(NSPoint::new(INSET + 1.0, middle - 7.0), NSSize::new(14.0, 14.0));
        let shape = rounded(square, if mark == Mark::Dot { 7.0 } else { 3.5 });
        ink.setStroke();
        shape.setLineWidth(1.25);
        shape.stroke();
        if !picked {
            return;
        }
        if mark == Mark::Dot {
            ink.setFill();
            rounded(inset(square, 3.5), 3.5).fill();
            return;
        }
        let tick = NSBezierPath::bezierPath();
        tick.moveToPoint(NSPoint::new(square.origin.x + 3.2, middle + 0.4));
        tick.lineToPoint(NSPoint::new(square.origin.x + 6.0, middle + 3.4));
        tick.lineToPoint(NSPoint::new(square.origin.x + 11.0, middle - 3.4));
        tick.setLineWidth(2.0);
        tick.stroke();
    }
}

/// Ce qui dit, à gauche d'un choix, s'il est retenu. Rien : le choix répond tout de suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    None,
    /// Une case : plusieurs réponses à la fois.
    Box,
    /// Un rond : une seule.
    Dot,
}

impl Mark {
    /// Ce qu'elle prend à gauche du texte.
    fn width(self) -> f64 {
        if self == Self::None { 0.0 } else { 24.0 }
    }
}

fn rounded(rect: NSRect, radius: f64) -> Retained<NSBezierPath> {
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius)
}

fn inset(rect: NSRect, by: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(rect.origin.x + by, rect.origin.y + by),
        NSSize::new(rect.size.width - 2.0 * by, rect.size.height - 2.0 * by),
    )
}

fn measure(text: &NSAttributedString, width: f64) -> NSSize {
    use objc2_app_kit::NSAttributedStringNSExtendedStringDrawing;
    let most = NSSize::new(width, 10_000.0);
    text.boundingRectWithSize_options_context(most, NSStringDrawingOptions::UsesLineFragmentOrigin, None).size
}

/// Du texte de cette police et de cette couleur. `anywhere` : coupé n'importe où, pour que rien ne
/// dépasse ; sinon entre les mots. Toujours de gauche à droite.
fn styled(
    text: &str,
    font: &NSFont,
    ink: Ink,
    fill: Option<Ink>,
    anywhere: bool,
) -> Retained<NSAttributedString> {
    let paragraph = NSMutableParagraphStyle::new();
    paragraph.setLineBreakMode(if anywhere {
        NSLineBreakMode::ByCharWrapping
    } else {
        NSLineBreakMode::ByWordWrapping
    });
    paragraph.setBaseWritingDirection(NSWritingDirection::LeftToRight);
    paragraph.setLineSpacing(2.0);
    let ink = color(ink);
    let fill = fill.map(color);
    // SAFETY: des constantes d'AppKit, des chaînes que le système garde en vie.
    let (font_key, paragraph_key, ink_key, fill_key) = unsafe {
        (
            NSFontAttributeName,
            NSParagraphStyleAttributeName,
            NSForegroundColorAttributeName,
            NSBackgroundColorAttributeName,
        )
    };
    let mut keys: Vec<&NSAttributedStringKey> = vec![font_key, paragraph_key, ink_key];
    let mut values: Vec<&AnyObject> = vec![font, &paragraph, &ink];
    if let Some(fill) = &fill {
        keys.push(fill_key);
        values.push(fill);
    }
    let attributes = NSDictionary::from_slices(&keys, &values);
    // SAFETY: chaque attribut a une valeur du type qu'AppKit attend (police, style de paragraphe,
    // couleurs).
    unsafe {
        NSAttributedString::initWithString_attributes(
            <NSAttributedString as objc2::AnyThread>::alloc(),
            &NSString::from_str(text),
            Some(&attributes),
        )
    }
}

fn font(size: f64, bold: bool) -> Retained<NSFont> {
    // SAFETY: deux constantes d'AppKit.
    let weight = unsafe { if bold { NSFontWeightSemibold } else { NSFontWeightRegular } };
    NSFont::systemFontOfSize_weight(size, weight)
}

/// Ce texte et ses marques, bien visibles, dans cette police.
fn revealed(into: &NSMutableAttributedString, text: &Text, font: &NSFont, ink: Ink, anywhere: bool) {
    for piece in text.pieces() {
        let (ink, fill) = if piece.mark { (WARNING, Some(MARK_FILL)) } else { (ink, None) };
        into.appendAttributedString(&styled(&piece.text, font, ink, fill, anywhere));
    }
}

/// La plaque sur laquelle on écrit la commande.
fn text_view(mtm: MainThreadMarker, content: &NSAttributedString, width: f64) -> Retained<NSTextView> {
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 10.0));
    let view = NSTextView::initWithFrame(mtm.alloc(), frame);
    view.setEditable(false);
    view.setSelectable(true);
    view.setDrawsBackground(true);
    view.setBackgroundColor(&color(WELL));
    view.setTextContainerInset(NSSize::new(6.0, INSET));
    view.setHorizontallyResizable(false);
    view.setVerticallyResizable(true);
    // SAFETY: ces objets appartiennent à la vue, qui vit pendant tout ce bloc, sur le thread principal.
    let height = unsafe {
        if let Some(storage) = view.textStorage() {
            storage.setAttributedString(content);
        }
        view.layoutManager().zip(view.textContainer()).map(|(layout, container)| {
            layout.ensureLayoutForTextContainer(&container);
            layout.usedRectForTextContainer(&container).size.height
        })
    };
    let height = height.unwrap_or(0.0).ceil() + 2.0 * INSET;
    view.setFrameSize(NSSize::new(width, height));
    view
}

pub struct BubbleWindow {
    mtm: MainThreadMarker,
    panel: Retained<BubblePanel>,
    shared: Rc<Shared>,
    /// La demande montrée, et sa taille.
    shown: Cell<Option<u64>>,
    buttons: RefCell<Vec<Retained<BubbleButton>>>,
    others: RefCell<Option<Retained<NSTextField>>>,
    /// « Fais défiler… », tant que le texte n'a pas été vu jusqu'au bout.
    hint: RefCell<Option<Retained<NSTextField>>>,
}

impl BubbleWindow {
    pub fn new() -> Result<Self, BubbleError> {
        let mtm = MainThreadMarker::new().ok_or(BubbleError::NotMainThread)?;
        let shared = Rc::new(Shared {
            clock: Instant::now(),
            guard: Cell::new(Guard::new(0.0)),
            press: Cell::new(None),
            tracking: Cell::new(false),
            bubble: RefCell::new(None),
            picks: RefCell::new(Picks::default()),
            replies: RefCell::new(Vec::new()),
            scroll: RefCell::new(None),
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH + GHOST, 100.0));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let this = mtm.alloc::<BubblePanel>().set_ivars(Rc::clone(&shared));
        // SAFETY: initialiseur désigné de `NSPanel`, avec les types d'arguments de sa signature
        // (NSRect, NSWindowStyleMask, NSBackingStoreType, BOOL), appelé sur le thread principal.
        let panel: Retained<BubblePanel> = unsafe {
            msg_send![
                super(this),
                initWithContentRect: frame,
                styleMask: style,
                backing: NSBackingStoreType::Buffered,
                defer: false,
            ]
        };
        // SAFETY: le panneau est tenu par un `Retained` ; sans ce réglage, AppKit le libérerait une
        // seconde fois à sa fermeture.
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setTitle(&NSString::from_str("Répondre à Claude Code"));
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        panel.setHidesOnDeactivate(false);
        // le clavier seulement quand une vue en a besoin (un clic dans le texte) ou qu'on le donne
        panel.setBecomesKeyOnlyIfNeeded(true);
        panel.setLevel(NSStatusWindowLevel + 1);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        // sombre comme elle, quel que soit le système : barre de défilement et sélection comprises
        // SAFETY: une constante d'AppKit, une chaîne que le système garde en vie.
        panel.setAppearance(NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }).as_deref());
        panel.setAutorecalculatesKeyViewLoop(true);
        Ok(Self {
            mtm,
            panel,
            shared,
            shown: Cell::new(None),
            buttons: RefCell::new(Vec::new()),
            others: RefCell::new(None),
            hint: RefCell::new(None),
        })
    }

    pub fn present(
        &self,
        bubble: &Bubble,
        overlay: &Overlay,
        place: impl FnOnce(Vec2) -> Option<Vec2>,
    ) -> bool {
        if self.shown.get() == Some(bubble.id) {
            self.set_others(bubble);
            return true;
        }
        let had_keyboard = self.has_keyboard();
        let size = self.build(bubble);
        let scale = overlay.scale_factor();
        let Some(at) = place(Vec2::new((size.width * scale) as f32, (size.height * scale) as f32)) else {
            self.hide();
            return false;
        };
        self.panel.setFrame_display(NSRect::new(self.origin(overlay, at, size), size), true);
        let mut guard = self.shared.guard.get();
        guard.renew(self.shared.now());
        self.shared.guard.set(guard);
        self.shown.set(Some(bubble.id));
        self.tick();
        self.panel.orderFrontRegardless();
        if had_keyboard {
            // elle garde le clavier qu'on lui avait donné, mais plus sur un bouton
            self.focus();
        }
        self.announce(bubble);
        true
    }

    /// Le coin bas gauche, dans le repère d'AppKit, d'une bulle dont le coin haut gauche est là.
    fn origin(&self, overlay: &Overlay, at: Vec2, size: NSSize) -> NSPoint {
        let (frame, scale) = (overlay.0.frame(), overlay.scale_factor());
        NSPoint::new(
            frame.origin.x + f64::from(at.x) / scale,
            frame.origin.y + frame.size.height - f64::from(at.y) / scale - size.height,
        )
    }

    pub fn move_to(&self, overlay: &Overlay, at: Vec2) {
        let size = self.panel.frame().size;
        self.panel.setFrameOrigin(self.origin(overlay, at, size));
        let mut guard = self.shared.guard.get();
        guard.moved(self.shared.now());
        self.shared.guard.set(guard);
    }

    pub fn hide(&self) {
        self.shown.set(None);
        self.shared.bubble.borrow_mut().take();
        self.panel.orderOut(None);
    }

    pub fn shown(&self) -> Option<u64> {
        self.shown.get()
    }

    pub fn rect(&self, overlay: &Overlay) -> Rect {
        let (mine, frame, scale) = (self.panel.frame(), overlay.0.frame(), overlay.scale_factor());
        let x = (mine.origin.x - frame.origin.x) * scale;
        let y = (frame.origin.y + frame.size.height - mine.origin.y - mine.size.height) * scale;
        let size = Vec2::new((mine.size.width * scale) as f32, (mine.size.height * scale) as f32);
        Rect::new(Vec2::new(x as f32, y as f32), size)
    }

    pub fn tick(&self) {
        if self.shown.get().is_none() {
            return;
        }
        let mouse = self.panel.convertPointFromScreen(NSEvent::mouseLocation());
        let on_button = self.buttons.borrow().iter().any(|button| {
            let rect = button.convertRect_toView(button.bounds(), None);
            let (dx, dy) = (mouse.x - rect.origin.x, mouse.y - rect.origin.y);
            (0.0..=rect.size.width).contains(&dx) && (0.0..=rect.size.height).contains(&dy)
        });
        let mut guard = self.shared.guard.get();
        guard.pointer(on_button);
        if self.shared.reach().is_none_or(|(bottom, height)| bottom >= height - 2.0) {
            guard.seen_end();
        }
        self.shared.guard.set(guard);
        self.refresh();
    }

    /// L'aspect des boutons suit ce qu'ils feraient ; redessinés seulement s'ils changent.
    fn refresh(&self) {
        for button in self.buttons.borrow().iter() {
            let live = self.shared.is_live(&button.ivars().role);
            if live != button.ivars().live.get() {
                if let Some(cell) = button.cell() {
                    cell.setAccessibilityEnabled(live);
                }
                button.redraw();
            }
            button.tell_picked();
        }
        if let Some(hint) = self.hint.borrow().as_ref() {
            hint.setHidden(self.shared.guard.get().has_read());
        }
    }

    pub fn focus(&self) {
        if self.shown.get().is_none() {
            return;
        }
        // jamais un bouton : le texte de la demande, d'où Tab mène aux boutons
        let text = self.shared.scroll.borrow().as_ref().and_then(|scroll| scroll.documentView());
        self.panel.makeKeyWindow();
        self.panel.makeFirstResponder(text.as_deref().map(|view| view as &_));
    }

    pub fn has_keyboard(&self) -> bool {
        self.shown.get().is_some() && self.panel.isKeyWindow()
    }

    pub fn drain(&self) -> Vec<(u64, Reply)> {
        std::mem::take(&mut self.shared.replies.borrow_mut())
    }

    /// Le dire à VoiceOver : la bulle ne prend pas le clavier, sans cela rien ne signalerait qu'elle
    /// est là.
    fn announce(&self, bubble: &Bubble) {
        let text = format!("{}. Projet {}.", bubble.heading, bubble.project.shown());
        let text = NSString::from_str(&text);
        // SAFETY: des constantes d'AppKit ; l'élément est notre panneau, et le dictionnaire a la
        // forme que demande cette notification (l'annonce, une chaîne).
        unsafe {
            let info = NSDictionary::from_slices(&[NSAccessibilityAnnouncementKey], &[&*text as &AnyObject]);
            NSAccessibilityPostNotificationWithUserInfo(
                &self.panel,
                NSAccessibilityAnnouncementRequestedNotification,
                Some(&info),
            );
        }
    }

    fn set_others(&self, bubble: &Bubble) {
        if let Some(label) = self.others.borrow().as_ref() {
            let text = NSString::from_str(&bubble.waiting().unwrap_or_default());
            if label.stringValue() != text {
                label.setStringValue(&text);
                label.setHidden(bubble.others == 0);
            }
        }
    }

    fn label(&self, text: &NSAttributedString, width: f64) -> Retained<NSTextField> {
        let label = NSTextField::labelWithAttributedString(text, self.mtm);
        let size = NSSize::new(width, measure(text, width).height.ceil() + 1.0);
        label.setFrameSize(size);
        label
    }

    /// Refait son contenu pour cette demande. Rend sa taille.
    fn build(&self, bubble: &Bubble) -> NSSize {
        *self.shared.bubble.borrow_mut() = Some(bubble.clone());
        self.shared.press.set(None);
        let (questions, boxed) = match &bubble.content {
            Content::Questions(questions) => (questions.len(), !bubble.answers_at_once()),
            Content::Permission { .. } => (0, false),
        };
        *self.shared.picks.borrow_mut() = Picks::new(questions);
        *self.shared.scroll.borrow_mut() = None;
        *self.hint.borrow_mut() = None;
        let mut buttons = Vec::new();
        let page = self.page(true);
        let inner = WIDTH - 2.0 * PAD;
        let mut y = PAD - 2.0;
        let add = |view: &NSView, x: f64, y: f64| {
            view.setFrameOrigin(NSPoint::new(x, y));
            page.addSubview(view);
        };

        // ce que Claude demande, et la croix
        let title = self.label(&styled(&bubble.heading, &font(15.0, true), INK, None, false), inner - 28.0);
        add(&title, PAD, y);
        let close =
            self.button(Role::Reply(Reply::Later), "✕", "Fermer, et répondre dans Claude", Some(26.0));
        add(&close, WIDTH - PAD - 22.0, y - 6.0);
        y += title.frame().size.height + 2.0;

        // le projet, son dossier, et combien d'autres attendent
        let project = NSMutableAttributedString::new();
        revealed(&project, &bubble.project, &font(12.0, true), BORDER, true);
        if let Some(origin) = &bubble.origin {
            project.appendAttributedString(&styled("  ·  ", &font(12.0, false), QUIET, None, true));
            revealed(&project, origin, &font(12.0, false), QUIET, true);
        }
        let project = self.label(&project, inner);
        add(&project, PAD, y);
        y += project.frame().size.height;
        let path = NSMutableAttributedString::new();
        revealed(&path, &bubble.path, &font(11.0, false), QUIET, true);
        let path = self.label(&path, inner);
        add(&path, PAD, y);
        y += path.frame().size.height + 8.0;

        let hidden = bubble.hidden();
        if hidden > 0 {
            let text = if hidden == 1 {
                "Attention : 1 caractère caché ou trompeur, montré entre ⟦ ⟧.".to_owned()
            } else {
                format!("Attention : {hidden} caractères cachés ou trompeurs, montrés entre ⟦ ⟧.")
            };
            let warning = self.label(&styled(&text, &font(12.0, true), WARNING, None, false), inner);
            add(&warning, PAD, y);
            y += warning.frame().size.height + 6.0;
        }

        // la demande elle-même, entière
        let (document, most): (Retained<NSView>, f64) = match &bubble.content {
            Content::Permission { .. } => {
                let text = permission_text(bubble);
                let mut view = text_view(self.mtm, &text, inner);
                if view.frame().size.height > MOST_TEXT {
                    // la barre de défilement prend sa place : le texte est recomposé à côté d'elle
                    view = text_view(self.mtm, &text, inner - SCROLLER);
                }
                view.setAccessibilityLabel(Some(&NSString::from_str("Ce que Claude veut lancer")));
                (Retained::into_super(Retained::into_super(view)), MOST_TEXT)
            }
            Content::Questions(questions) => {
                let mut view = self.questions(questions, boxed, inner, &mut buttons);
                if view.frame().size.height > MOST_CHOICES {
                    buttons.clear();
                    view = self.questions(questions, boxed, inner - SCROLLER, &mut buttons);
                }
                (Retained::into_super(view), MOST_CHOICES)
            }
        };
        let tall = document.frame().size.height;
        let scroll = NSScrollView::initWithFrame(
            self.mtm.alloc(),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(inner, tall.min(most))),
        );
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setDrawsBackground(false);
        scroll.setHasVerticalScroller(tall > most);
        // toujours visible : elle dit qu'il reste à lire
        scroll.setScrollerStyle(NSScrollerStyle::Legacy);
        scroll.setAutohidesScrollers(false);
        scroll.setDocumentView(Some(&document));
        add(&scroll, PAD, y);
        y += tall.min(most) + 10.0;
        *self.shared.scroll.borrow_mut() = Some(scroll);

        if tall > most {
            let text = if questions == 0 {
                "Fais défiler jusqu'au bout pour pouvoir autoriser."
            } else {
                "Il y en a plus bas."
            };
            let hint = self.label(&styled(text, &font(12.0, false), WARNING, None, false), inner - 120.0);
            let more = self.button(Role::More, "Voir la suite", "Voir la suite du texte", None);
            let width = more.frame().size.width;
            add(&hint, PAD, y + (BUTTON_HEIGHT - hint.frame().size.height) / 2.0);
            add(&more, WIDTH - PAD - width, y);
            buttons.push(more);
            *self.hint.borrow_mut() = Some(hint);
            y += BUTTON_HEIGHT + 8.0;
        }

        // ses réponses
        let session = if questions == 0 { "Voir la session" } else { "Répondre dans la session" };
        let session = self.button(Role::Reply(Reply::Session), session, session, None);
        add(&session, PAD, y);
        buttons.push(session);
        let mut right = WIDTH - PAD;
        let answers: &[(Role, &str, &str)] = if questions == 0 {
            &[
                (Role::Reply(Reply::Allow), "Autoriser", "Autoriser, cette fois seulement"),
                (Role::Reply(Reply::Deny), "Refuser", "Refuser"),
            ]
        } else if boxed {
            &[(Role::Send, "Envoyer", "Envoyer mes réponses")]
        } else {
            &[]
        };
        // placés de droite à gauche, mais ajoutés de gauche à droite : l'ordre où VoiceOver les lit,
        // « Refuser » avant « Autoriser », comme à l'écran et avec Tab
        let mut placed = Vec::new();
        for (role, title, spoken) in answers {
            let button = self.button(role.clone(), title, spoken, None);
            right -= button.frame().size.width;
            placed.push((button, right));
            right -= 8.0;
        }
        for (button, x) in placed.into_iter().rev() {
            add(&button, x, y);
            buttons.push(button);
        }
        buttons.push(close);
        y += BUTTON_HEIGHT;

        // combien d'autres attendent : une ligne gardée, pour que la bulle ne bouge pas s'il en vient
        let waiting = bubble.waiting().unwrap_or_default();
        let others = NSTextField::labelWithString(&NSString::from_str(&waiting), self.mtm);
        others.setFont(Some(&font(11.0, false)));
        others.setTextColor(Some(&color(QUIET)));
        others.setFrameSize(NSSize::new(inner, 15.0));
        others.setHidden(waiting.is_empty()); // rien à lire : VoiceOver ne s'y arrête pas
        add(&others, PAD, y + 5.0);
        y += 20.0;

        let size = NSSize::new(WIDTH + GHOST, (y + 6.0 + GHOST).ceil());
        page.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        // la vue qui le porte fait marcher ⌘C dans le texte, et ⌘W, ⌘Q, ⌘H ferment la bulle seule
        let root = EditKeysView::create(self.mtm, NSRect::new(NSPoint::new(0.0, 0.0), size));
        root.addSubview(&page);
        self.panel.setContentSize(size);
        self.panel.setContentView(Some(&root));
        self.panel.recalculateKeyViewLoop();
        *self.buttons.borrow_mut() = buttons;
        *self.others.borrow_mut() = Some(others);
        size
    }

    fn page(&self, backdrop: bool) -> Retained<Page> {
        let this = self.mtm.alloc::<Page>().set_ivars(backdrop);
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH + GHOST, 10.0));
        // SAFETY: initialiseur désigné de `NSView`, qui prend un NSRect, appelé sur le thread
        // principal.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn button(&self, role: Role, title: &str, spoken: &str, width: Option<f64>) -> Retained<BubbleButton> {
        let dark = matches!(role, Role::Reply(Reply::Allow) | Role::Send);
        let ink = if dark { [255, 255, 255, 255] } else { INK };
        let lines = styled(title, &medium(13.0), ink, None, false);
        BubbleButton::create(self.mtm, &self.shared, role, Words { title, spoken, lines }, width, Mark::None)
    }

    /// Les questions et leurs choix, l'une sous l'autre.
    fn questions(
        &self,
        questions: &[Question],
        boxed: bool,
        width: f64,
        buttons: &mut Vec<Retained<BubbleButton>>,
    ) -> Retained<Page> {
        let page = self.page(false);
        let mut y = 0.0;
        for (at, question) in questions.iter().enumerate() {
            if at > 0 {
                y += 12.0;
            }
            let text = NSMutableAttributedString::new();
            revealed(&text, &question.text, &font(13.5, true), INK, false);
            if question.multiple {
                text.appendAttributedString(&styled(
                    "  (plusieurs réponses possibles)",
                    &font(12.0, false),
                    QUIET,
                    None,
                    false,
                ));
            }
            let label = self.label(&text, width);
            label.setFrameOrigin(NSPoint::new(0.0, y));
            page.addSubview(&label);
            y += label.frame().size.height + 6.0;
            let mark = match (boxed, question.multiple) {
                (false, _) => Mark::None,
                (true, true) => Mark::Box,
                (true, false) => Mark::Dot,
            };
            for (rank, choice) in question.choices.iter().enumerate() {
                let lines = NSMutableAttributedString::new();
                revealed(&lines, &choice.label, &medium(13.0), INK, false);
                if !choice.detail.is_empty() {
                    lines.appendAttributedString(&styled("\n", &font(12.0, false), QUIET, None, false));
                    revealed(&lines, &choice.detail, &font(12.0, false), QUIET, false);
                }
                let title = choice.label.shown();
                let spoken = format!("{title}. {}", choice.detail.shown());
                let button = BubbleButton::create(
                    self.mtm,
                    &self.shared,
                    Role::Choice { question: at, choice: rank },
                    Words { title: &title, spoken: &spoken, lines: Retained::into_super(lines) },
                    Some(width),
                    mark,
                );
                button.setFrameOrigin(NSPoint::new(0.0, y));
                page.addSubview(&button);
                y += button.frame().size.height + 5.0;
                buttons.push(button);
            }
        }
        page.setFrameSize(NSSize::new(width, y));
        page
    }

    #[cfg(debug_assertions)]
    pub fn for_shots(bubble: &Bubble) -> Result<Self, BubbleError> {
        let mtm = MainThreadMarker::new().ok_or(BubbleError::NotMainThread)?;
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Prohibited);
        let window = Self::new()?;
        window.build(bubble);
        // telle qu'elle est une fois le délai passé
        window.shared.guard.set(Guard::new(-10.0));
        Ok(window)
    }

    #[cfg(debug_assertions)]
    pub fn shoot(&self, end: bool) -> Option<Vec<u8>> {
        use objc2_app_kit::NSBitmapImageFileType;
        let (_, height) = self.shared.reach()?;
        let seen = self.shared.scroll.borrow().as_ref()?.contentSize().height;
        self.shared.scroll_to(if end { height - seen } else { 0.0 });
        let mut guard = self.shared.guard.get();
        if end || height <= seen + 2.0 {
            guard.seen_end();
        }
        self.shared.guard.set(guard);
        self.refresh();
        let view = self.panel.contentView()?;
        view.layoutSubtreeIfNeeded();
        let bounds = view.bounds();
        let rep = view.bitmapImageRepForCachingDisplayInRect(bounds)?;
        view.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
        // SAFETY: un dictionnaire de propriétés vide est permis ; le type PNG est une constante
        // d'AppKit.
        let data = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(data.to_vec())
    }

    #[cfg(debug_assertions)]
    pub fn scrolls(&self) -> bool {
        self.shared.reach().is_some_and(|(bottom, height)| height > bottom + 2.0)
    }

    #[cfg(debug_assertions)]
    pub fn rehearse(&self, what: &str) -> bool {
        if what == "fin" {
            if let Some((_, height)) = self.shared.reach() {
                self.shared.scroll_to(height);
            }
            return true;
        }
        let (title, by_mouse) = match (what.strip_prefix("souris "), what.strip_prefix("tenir ")) {
            (Some(title), _) => (title, Some(0.0)),
            (_, Some(title)) => (title, Some(3.5)),
            _ => (what, None),
        };
        let button = self.buttons.borrow().iter().find(|button| button.title().to_string() == title).cloned();
        let Some(button) = button else { return false };
        if let Some(held) = by_mouse {
            return self.rehearse_click(&button, held);
        }
        // SAFETY: un clic simulé sur notre bouton, sans expéditeur, comme le permet `NSControl`.
        unsafe { button.performClick(None) };
        true
    }
}

#[cfg(debug_assertions)]
impl BubbleWindow {
    /// Pendant une répétition, invisible, et la vraie souris la traverse : personne ne répond à sa
    /// place, et rien ne passe sur l'écran de qui travaille.
    pub fn for_rehearsal(&self) {
        self.panel.setAlphaValue(0.0);
        self.panel.setIgnoresMouseEvents(true);
    }

    /// Ce que l'accessibilité du système dit de la bulle, demandé comme le ferait VoiceOver : les
    /// éléments de sa fenêtre, dans l'ordre, sans leurs conteneurs.
    pub fn spoken(&self) -> Vec<String> {
        fn walk(element: &AnyObject, into: &mut Vec<String>) {
            // SAFETY: tout élément rendu par `accessibilityChildren` répond aux questions du
            // protocole NSAccessibility, posées ici telles que `NSAccessibilityProtocols.h` les
            // déclare ; les objets rendus sont retenus par `Retained`.
            unsafe {
                let ignored: bool = !msg_send![element, isAccessibilityElement];
                let role: Option<Retained<NSString>> = msg_send![element, accessibilityRole];
                let role = role.map(|role| role.to_string()).unwrap_or_default();
                let container =
                    matches!(role.as_str(), "AXWindow" | "AXScrollArea" | "AXGroup" | "AXUnknown");
                if !ignored && !container {
                    let label: Option<Retained<NSString>> = msg_send![element, accessibilityLabel];
                    let title: Option<Retained<NSString>> = msg_send![element, accessibilityTitle];
                    let value: Option<Retained<AnyObject>> = msg_send![element, accessibilityValue];
                    let enabled: bool = msg_send![element, isAccessibilityEnabled];
                    let value = value.map(|value| {
                        let text: Retained<NSString> = msg_send![&*value, description];
                        text.to_string()
                    });
                    let name = [label, title].into_iter().flatten().map(|text| text.to_string());
                    into.push(format!(
                        "{role} | {} | {}{}",
                        name.into_iter().find(|name| !name.is_empty()).unwrap_or_default(),
                        value.unwrap_or_default(),
                        if enabled { "" } else { " (éteint)" },
                    ));
                }
                let children: Option<Retained<objc2_foundation::NSArray<AnyObject>>> =
                    msg_send![element, accessibilityChildren];
                if container || ignored {
                    for child in children.iter().flat_map(|children| children.iter()) {
                        walk(&child, into);
                    }
                }
            }
        }
        let mut spoken = Vec::new();
        self.refresh();
        walk(&self.panel, &mut spoken);
        spoken
    }

    /// Le parcours au clavier, sans l'écran ni le vrai clavier : là où l'on arrive, puis ce que
    /// chaque Tab atteint, jusqu'à revenir au départ. Un texte n'a pas de titre.
    pub fn keyboard_order(&self) -> Vec<String> {
        let text = self.shared.scroll.borrow().as_ref().and_then(|scroll| scroll.documentView());
        self.panel.makeFirstResponder(text.as_deref().map(|view| view as &_));
        let name = || {
            let first = self.panel.firstResponder();
            let button = first.and_then(|first| first.downcast::<BubbleButton>().ok());
            button.map_or_else(|| "(texte)".to_owned(), |button| button.title().to_string())
        };
        let mut order = vec![name()];
        while order.len() < 40 {
            self.panel.selectNextKeyView(None);
            let next = name();
            if next == order[0] {
                break;
            }
            order.push(next);
        }
        order
    }

    /// La touche `key`, envoyée au bouton de ce titre comme s'il avait été atteint avec Tab. Rend ce
    /// que la bulle a répondu.
    pub fn press_key(&self, title: &str, key: &str) -> Option<Reply> {
        use objc2_app_kit::NSEventType;
        let button =
            self.buttons.borrow().iter().find(|button| button.title().to_string() == title).cloned()?;
        self.panel.makeFirstResponder(Some(&button));
        // les codes de touches d'un clavier de Mac : Entrée, Espace
        let code = if key == "\r" { 36 } else { 49 };
        let key = NSString::from_str(key);
        let event = |kind| {
            NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind, NSPoint::new(0.0, 0.0), NSEventModifierFlags::empty(), 0.0, self.panel.windowNumber(), None, &key, &key, false, code,
            )
        };
        // une fenêtre qui n'est pas la fenêtre clé ne transmet pas les touches : on suit ici le même
        // chemin qu'elle, l'équivalent clavier d'abord, puis le bouton choisi
        let (down, up) = (event(NSEventType::KeyDown)?, event(NSEventType::KeyUp)?);
        if !self.panel.performKeyEquivalent(&down) {
            button.keyDown(&down);
            button.keyUp(&up);
        }
        self.drain().pop().map(|(_, reply)| reply)
    }

    /// Un clic de souris sur ce bouton, envoyé à cette fenêtre seulement : ni la vraie souris ni une
    /// autre app ne sont concernées. Le relâchement attend dans la file de l'app que le bouton, qui
    /// suit la souris, vienne le chercher.
    /// `held` : combien de secondes le bouton est tenu.
    fn rehearse_click(&self, button: &BubbleButton, held: f64) -> bool {
        use objc2_app_kit::{NSApplication, NSEventType};
        use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
        let bounds = button.bounds();
        let middle = NSPoint::new(bounds.size.width / 2.0, bounds.size.height / 2.0);
        let at = button.convertPoint_toView(middle, None);
        let event = |kind| {
            NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind, at, NSEventModifierFlags::empty(), 0.0, self.panel.windowNumber(), None, 0, 1, 1.0,
            )
        };
        let (Some(down), Some(up)) = (event(NSEventType::LeftMouseDown), event(NSEventType::LeftMouseUp))
        else {
            return false;
        };
        let app = NSApplication::sharedApplication(self.mtm);
        if held > 0.0 {
            let app = app.clone();
            let release = block2::RcBlock::new(move |_: std::ptr::NonNull<NSTimer>| {
                app.postEvent_atStart(&up, false);
            });
            // SAFETY: le minuteur ne se déclenche qu'une fois, sur la boucle principale où il est
            // ajouté, y compris pendant qu'un bouton suit la souris (« common modes »).
            unsafe {
                let timer = NSTimer::timerWithTimeInterval_repeats_block(held, false, &release);
                NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
            }
        } else {
            app.postEvent_atStart(&up, false);
        }
        // par la file de l'app, comme un vrai clic : la boucle continue de tourner pendant qu'on tient
        app.postEvent_atStart(&down, true);
        true
    }
}

/// La place de la barre de défilement.
const SCROLLER: f64 = 16.0;

fn medium(size: f64) -> Retained<NSFont> {
    // SAFETY: une constante d'AppKit.
    NSFont::systemFontOfSize_weight(size, unsafe { NSFontWeightMedium })
}

/// Tout ce que l'outil recevra : la commande d'abord, puis chaque autre champ sous son nom.
fn permission_text(bubble: &Bubble) -> Retained<NSMutableAttributedString> {
    let text = NSMutableAttributedString::new();
    let Content::Permission { fields } = &bubble.content else { return text };
    // SAFETY: une constante d'AppKit.
    let mono = NSFont::monospacedSystemFontOfSize_weight(12.5, unsafe { NSFontWeightRegular });
    let small = font(11.0, true);
    for (at, field) in fields.iter().enumerate() {
        if at > 0 {
            text.appendAttributedString(&styled("\n\n", &small, QUIET, None, true));
        }
        if !field.name.is_empty() {
            revealed(&text, &field.name, &small, QUIET, true);
            text.appendAttributedString(&styled("\n", &small, QUIET, None, true));
        }
        if field.value.is_empty() {
            text.appendAttributedString(&styled("(vide)", &small, QUIET, None, true));
        }
        revealed(&text, &field.value, &mono, INK, true);
    }
    text
}
