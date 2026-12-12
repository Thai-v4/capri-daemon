//! Un formulaire de réglages, décrit sans rien savoir de l'écran : des rubriques faites de
//! lignes, et ce que l'utilisateur y fait.
//!
//! La fenêtre qui l'affiche (`capri_platform::SettingsWindow`) ne connaît que ces types : ni
//! fournisseurs, ni clés, ni voix. Le modèle des réglages (`capri_chat::settings`) produit un
//! [`Form`] à partir de son état et reçoit des [`FormEvent`] ; l'app fait le lien.
//!
//! Chaque ligne porte un identifiant stable : c'est lui qui désigne la ligne dans les
//! événements, et qui permet à la fenêtre de garder le même champ (et ce qu'on est en train d'y
//! taper) d'un affichage à l'autre. Les identifiants commencent par celui de leur rubrique :
//! `brain.provider`, `voice.enabled`.
//!
//! Un champ secret ([`Control::Secret`]) n'a jamais de valeur dans la description : on ne peut
//! pas y remettre un secret. Ce qui y a été tapé n'en sort qu'une fois, dans un [`Secret`], quand
//! on appuie sur le bouton qui le demande, et le champ est vidé aussitôt.
//!
//! Sa présentation aussi est décrite ici, et seulement par des choses neutres : les lignes d'une
//! rubrique sont groupées en cartes ([`Card`]), une rubrique a une icône ([`Icon`], un nom que la
//! fenêtre traduit en symbole du système) et une pastille d'état ([`Section::badge`]), un bouton
//! peut être le bouton principal de sa carte ([`Button::primary`]), et le formulaire peut avoir un
//! portrait en tête ([`Pixels`]) et une couleur d'accent ([`Rgb`]). La fenêtre ne sait pas plus
//! qu'avant de qui est le portrait ni d'où vient la couleur.

use std::fmt;
use std::sync::Arc;

/// Tout le formulaire : son titre et ses rubriques, dans l'ordre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Form {
    pub title: String,
    /// Une image en tête de la fenêtre, à côté du titre. `None` : pas d'image, et rien d'autre ne
    /// change.
    pub portrait: Option<Arc<Pixels>>,
    /// La couleur de la rubrique choisie et des boutons principaux. `None` : celle du système.
    pub accent: Option<Rgb>,
    pub sections: Vec<Section>,
}

/// Une rubrique : une entrée de la barre latérale, et sa page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub icon: Icon,
    /// Une pastille d'état à côté de son titre, dans la barre latérale (ce qui est branché,
    /// activé, ou en panne) ; `None` : aucune.
    pub badge: Option<Tone>,
    /// Ses lignes, groupées en cartes, dans l'ordre.
    pub cards: Vec<Card>,
}

impl Section {
    /// Ses lignes, toutes cartes confondues, dans l'ordre.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.cards.iter().flat_map(|card| &card.rows)
    }
}

/// Un groupe de lignes qui vont ensemble, présentées ensemble (une carte). Son identifiant
/// commence par celui de sa rubrique, comme ceux des lignes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub rows: Vec<Row>,
}

impl Card {
    pub fn new(id: impl Into<String>, rows: Vec<Row>) -> Self {
        Self { id: id.into(), rows }
    }
}

/// L'icône d'une rubrique : ce qu'elle représente, que la fenêtre traduit en symbole du système.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Icon {
    /// Aucune.
    #[default]
    None,
    /// Une tête, un cerveau.
    Brain,
    /// Une onde sonore.
    Waveform,
    /// Un terminal.
    Terminal,
    /// Un œil.
    Eye,
}

/// Une couleur opaque, en sRGB 8 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Une image : RGBA 8 bits en sRGB, alpha non prémultiplié, ligne par ligne depuis le haut.
/// Toujours de la bonne taille (voir [`Pixels::new`]).
#[derive(Clone, PartialEq, Eq)]
pub struct Pixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Pixels {
    /// `None` si l'image est vide ou si `rgba` n'a pas exactement `width × height × 4` octets.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
        (width > 0 && height > 0 && rgba.len() == expected).then_some(Self { width, height, rgba })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}

/// Sa taille seulement : ses octets n'ont rien à faire dans une trace.
impl fmt::Debug for Pixels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pixels({} × {})", self.width, self.height)
    }
}

/// Une ligne : un libellé (vide s'il n'y en a pas) et ce qu'on y voit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub label: String,
    pub control: Control,
}

impl Row {
    pub fn new(id: impl Into<String>, label: impl Into<String>, control: Control) -> Self {
        Self { id: id.into(), label: label.into(), control }
    }
}

/// Ce qu'une ligne montre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    /// Un paragraphe qui passe à la ligne, sélectionnable (pour le copier).
    Text { text: String },
    /// Une note d'état : où on en est, ce qui vient de se passer.
    Note { text: String, tone: Tone },
    /// Un champ d'une ligne. `search` : un champ de recherche (avec sa loupe et sa croix).
    Field { value: String, placeholder: String, enabled: bool, search: bool },
    /// Un champ dont la frappe ne s'affiche pas. Jamais prérempli. `submit` : le bouton
    /// qu'Entrée presse.
    Secret { placeholder: String, enabled: bool, submit: Option<String> },
    /// Une liste déroulante ; `selected` désigne une des `options`.
    Choice { options: Vec<String>, selected: usize, enabled: bool },
    /// Une case à cocher.
    Check { title: String, checked: bool, enabled: bool },
    /// Des boutons côte à côte.
    Buttons(Vec<Button>),
}

impl Control {
    /// La sorte de contrôle : deux lignes de même identifiant et de même sorte sont le même
    /// contrôle, mis à jour plutôt que recréé.
    pub fn kind(&self) -> Kind {
        match self {
            Self::Text { .. } => Kind::Text,
            Self::Note { .. } => Kind::Note,
            Self::Field { search: false, .. } => Kind::Field,
            Self::Field { search: true, .. } => Kind::Search,
            Self::Secret { .. } => Kind::Secret,
            Self::Choice { .. } => Kind::Choice,
            Self::Check { .. } => Kind::Check,
            Self::Buttons(buttons) => Kind::Buttons(buttons.len()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Note,
    Field,
    Search,
    Secret,
    Choice,
    Check,
    /// Avec leur nombre.
    Buttons(usize),
}

/// Un bouton.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub id: String,
    pub title: String,
    pub enabled: bool,
    /// Le champ secret dont ce bouton emporte le contenu, s'il y en a un : la fenêtre le lit au
    /// moment de l'appui, le vide, et le joint à [`FormEvent::Pressed`].
    pub secret: Option<String>,
    /// Le bouton principal de sa carte : il prend la couleur d'accent. Rien d'autre ne change
    /// (Entrée ne le presse pas pour autant).
    pub primary: bool,
}

impl Button {
    pub fn new(id: impl Into<String>, title: impl Into<String>, enabled: bool) -> Self {
        Self { id: id.into(), title: title.into(), enabled, secret: None, primary: false }
    }

    /// Le même, bouton principal de sa carte.
    pub fn primary(self) -> Self {
        Self { primary: true, ..self }
    }
}

/// La couleur d'une note : celles du système, en clair comme en sombre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Discrète : une explication.
    Quiet,
    /// En cours.
    Busy,
    /// Tout va bien.
    Good,
    /// À lire avant de continuer.
    Warning,
    /// Ça n'a pas marché.
    Bad,
}

/// Ce que l'utilisateur vient de faire dans le formulaire.
#[derive(Debug, PartialEq, Eq)]
pub enum FormEvent {
    /// Le texte d'un champ a changé (à chaque frappe).
    Edited {
        id: String,
        value: String,
    },
    /// La saisie d'un champ est terminée : Entrée, ou le clavier est passé ailleurs.
    Committed {
        id: String,
        value: String,
    },
    /// Une autre option a été choisie dans une liste.
    Chose {
        id: String,
        index: usize,
    },
    Toggled {
        id: String,
        checked: bool,
    },
    /// Un bouton a été pressé ; `secret` : ce qu'il emporte d'un champ secret, s'il en
    /// emporte un.
    Pressed {
        id: String,
        secret: Option<Secret>,
    },
    /// La fenêtre a été fermée.
    Closed,
}

impl FormEvent {
    /// L'identifiant de la ligne ou du bouton concerné ; `None` pour la fermeture.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Edited { id, .. }
            | Self::Committed { id, .. }
            | Self::Chose { id, .. }
            | Self::Toggled { id, .. }
            | Self::Pressed { id, .. } => Some(id),
            Self::Closed => None,
        }
    }
}

/// Ce qui a été tapé dans un champ secret. Ne s'affiche jamais : pas de `Display`, un `Debug`
/// masqué, pas de `Clone` ; le seul moyen d'en lire le texte est [`Secret::reveal`].
#[derive(PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(text: String) -> Self {
        Self(text)
    }

    /// Le texte, pour le vérifier et le ranger. Rien d'autre.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(…)")
    }
}

impl Form {
    /// Toutes ses lignes, dans l'ordre.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.sections.iter().flat_map(Section::rows)
    }

    /// La ligne qui porte cet identifiant, dans n'importe quelle rubrique.
    pub fn row(&self, id: &str) -> Option<&Row> {
        self.rows().find(|row| row.id == id)
    }

    /// Le bouton qui porte cet identifiant.
    pub fn button(&self, id: &str) -> Option<&Button> {
        self.rows().find_map(|row| match &row.control {
            Control::Buttons(buttons) => buttons.iter().find(|button| button.id == id),
            _ => None,
        })
    }

    /// Les identifiants (de rubrique, de carte, de ligne, de bouton) qui reviennent deux fois :
    /// il ne doit y en avoir aucun.
    pub fn duplicate_ids(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut twice = Vec::new();
        let cards = self.sections.iter().flat_map(|section| &section.cards).map(|card| card.id.as_str());
        let ids = self.sections.iter().map(|section| section.id.as_str()).chain(cards).chain(
            self.rows().flat_map(|row| {
                let buttons: Vec<&str> = match &row.control {
                    Control::Buttons(buttons) => buttons.iter().map(|button| button.id.as_str()).collect(),
                    _ => Vec::new(),
                };
                std::iter::once(row.id.as_str()).chain(buttons)
            }),
        );
        for id in ids {
            if !seen.insert(id) {
                twice.push(id.to_owned());
            }
        }
        twice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_never_shows_itself() {
        let secret = Secret::new("sk-tres-secret-0123456789".to_owned());
        assert_eq!(format!("{secret:?}"), "Secret(…)");
        let event = FormEvent::Pressed { id: "brain.key.save".to_owned(), secret: Some(secret) };
        let shown = format!("{event:?}");
        assert!(!shown.contains("sk-tres"), "{shown}");
        assert!(shown.contains("brain.key.save") && shown.contains("Secret(…)"), "{shown}");
        if let FormEvent::Pressed { secret: Some(secret), .. } = &event {
            assert_eq!(secret.reveal(), "sk-tres-secret-0123456789");
        }
    }

    fn sample() -> Form {
        let mut save = Button::new("a.save", "Enregistrer", true);
        save.secret = Some("a.key".to_owned());
        Form {
            title: "Réglages".to_owned(),
            portrait: None,
            accent: None,
            sections: vec![
                Section {
                    id: "a".to_owned(),
                    title: "A".to_owned(),
                    icon: Icon::None,
                    badge: None,
                    cards: vec![Card::new(
                        "a.card",
                        vec![
                            Row::new(
                                "a.key",
                                "Clé",
                                Control::Secret {
                                    placeholder: String::new(),
                                    enabled: true,
                                    submit: Some("a.save".to_owned()),
                                },
                            ),
                            Row::new(
                                "a.actions",
                                "",
                                Control::Buttons(vec![
                                    save.primary(),
                                    Button::new("a.forget", "Retirer", false),
                                ]),
                            ),
                        ],
                    )],
                },
                Section {
                    id: "b".to_owned(),
                    title: "B".to_owned(),
                    icon: Icon::Terminal,
                    badge: Some(Tone::Good),
                    cards: vec![
                        Card::new(
                            "b.first",
                            vec![Row::new(
                                "b.on",
                                "",
                                Control::Check { title: "Oui".to_owned(), checked: true, enabled: true },
                            )],
                        ),
                        Card::new(
                            "b.second",
                            vec![Row::new("b.about", "", Control::Text { text: "…".to_owned() })],
                        ),
                    ],
                },
            ],
        }
    }

    #[test]
    fn rows_and_buttons_are_found_by_their_id() {
        let form = sample();
        assert_eq!(form.row("b.on").map(|row| row.control.kind()), Some(Kind::Check));
        assert_eq!(form.row("a.actions").map(|row| row.control.kind()), Some(Kind::Buttons(2)));
        assert_eq!(form.button("a.save").and_then(|button| button.secret.as_deref()), Some("a.key"));
        assert!(form.button("a.save").is_some_and(|button| button.primary));
        assert!(form.button("a.forget").is_some_and(|button| !button.enabled && !button.primary));
        assert!(form.row("a.save").is_none() && form.button("a.key").is_none());
        // les lignes de toutes les cartes, dans l'ordre
        assert_eq!(
            form.rows().map(|row| row.id.as_str()).collect::<Vec<_>>(),
            ["a.key", "a.actions", "b.on", "b.about"]
        );
        assert!(form.row("b.about").is_some(), "une ligne d'une seconde carte");
        assert!(form.duplicate_ids().is_empty());

        let mut twice = form.clone();
        twice.sections[1].cards[1].rows.push(Row::new("a.key", "", Control::Text { text: String::new() }));
        assert_eq!(twice.duplicate_ids(), ["a.key"]);
        let mut card_twice = form.clone();
        card_twice.sections[1].cards[1].id = "b.first".to_owned();
        assert_eq!(card_twice.duplicate_ids(), ["b.first"]);
    }

    #[test]
    fn pixels_are_always_of_their_size_and_never_dumped() {
        assert!(Pixels::new(2, 1, vec![0; 8]).is_some());
        assert!(Pixels::new(2, 1, vec![0; 7]).is_none());
        assert!(Pixels::new(0, 0, Vec::new()).is_none());
        assert!(Pixels::new(u32::MAX, u32::MAX, Vec::new()).is_none());
        let pixels = Pixels::new(2, 1, vec![7; 8]).expect("une image de 2 × 1");
        assert_eq!((pixels.width(), pixels.height(), pixels.rgba().len()), (2, 1, 8));
        assert_eq!(format!("{pixels:?}"), "Pixels(2 × 1)");
    }

    #[test]
    fn an_event_names_what_it_is_about() {
        assert_eq!(FormEvent::Chose { id: "a.b".to_owned(), index: 2 }.id(), Some("a.b"));
        assert_eq!(FormEvent::Closed.id(), None);
        let search =
            Control::Field { value: String::new(), placeholder: String::new(), enabled: true, search: true };
        assert_eq!(search.kind(), Kind::Search, "un champ de recherche n'est pas un champ ordinaire");
    }
}
