//! Un texte venu d'ailleurs, rendu **tel qu'il est** : rien de ce qu'il contient ne reste
//! invisible, ni ne change le sens de ce qui l'entoure.
//!
//! Une commande qu'on autorise doit être lue comme le système la lira. Un caractère invisible, un
//! retour à la ligne perdu dans la marge ou un caractère qui inverse le sens d'écriture peuvent
//! faire lire autre chose. Ici, chacun devient une marque visible, dessinée d'une autre couleur
//! ([`Piece::mark`]) ; le reste du texte n'est ni coupé, ni réécrit.
//!
//! Deux façons de le rendre :
//! - **[`Text::code`], pour ce qu'on autorise** : une commande, un chemin, un argument. Deux textes
//!   différents ne donnent **jamais** la même image. Chaque espace est un point pâle ([`SPACE`]) : au
//!   bout d'une ligne coupée par la bulle, une espace ordinaire disparaîtrait. Tout caractère qui
//!   n'est ni de l'ASCII, ni d'une courte liste de lettres et de signes sans sosie ([`is_plain`]),
//!   porte son numéro : un « а » cyrillique, un tiret long, un accent posé à part se lisent sinon
//!   comme un « a », un « - », un « é ». Quatre signes de typographie courants s'en passent à leur
//!   place ordinaire ([`is_at_home`]) : ils restent d'une autre couleur et soulignés ([`Kind::Sign`]),
//!   donc jamais pris pour leur voisin du clavier. [`Text::numbered`] ne leur fait pas cette faveur ;
//! - **[`Text::of`], pour de la prose** : une question et ses choix. Les espaces y restent des
//!   espaces, sauf en tête, en fin et à plusieurs de suite, qui deviennent des points.
//!
//! Dans les deux, devient une marque ([`Piece::mark`]) :
//! - le retour à la ligne (`⏎`, puis le vrai retour), la tabulation (`⇥`) ;
//! - tout autre caractère de contrôle ou de format, les espaces qui ne sont pas l'espace
//!   ordinaire, les sélecteurs de variante, les caractères vides, privés ou réservés : leur numéro
//!   (`⟦U+202E⟧`) ;
//! - les lettres qui s'écrivent de droite à gauche : même sans caractère de contrôle, elles
//!   changent l'ordre d'affichage de ce qui les suit ;
//! - un signe combinant posé sur un autre, ou qui barre ce qu'il recouvre ;
//! - nos propres marques, si le texte en contient : on ne peut pas les imiter.

use std::fmt;

/// Un morceau du texte montré.
#[derive(Clone, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub kind: Kind,
}

/// Comment un morceau se dessine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Le texte, tel quel.
    Plain,
    /// Une marque, qui remplace ou suit ce qui ne se voyait pas, ou trompait.
    Mark,
    /// Un signe de typographie à sa place, sans son numéro : à montrer d'une autre couleur et
    /// souligné, et à dire avec son numéro à qui n'en voit pas la couleur ([`Text::spoken`]).
    Sign,
}

/// Une espace rendue visible. Pâle : une commande en est pleine.
pub const SPACE: char = '·';

/// Un texte à montrer. Son `Debug` ne dit que sa longueur : il peut porter une commande, ou une
/// question de Claude, que le journal ne garde jamais.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Text {
    pieces: Vec<Piece>,
    hidden: usize,
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let length: usize = self.pieces.iter().map(|piece| piece.text.chars().count()).sum();
        write!(f, "Text({length} caractères, {} marques)", self.hidden)
    }
}

impl fmt::Debug for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Piece({} caractères, {:?})", self.text.chars().count(), self.kind)
    }
}

impl Text {
    /// Ce texte, tel qu'il est, pour être lu comme de la prose.
    pub fn of(raw: &str) -> Self {
        Self::render(raw, Care::Prose)
    }

    /// Ce texte, tel qu'il est, quand le moindre caractère compte : deux textes différents ne se
    /// montrent jamais pareil.
    pub fn code(raw: &str) -> Self {
        Self::render(raw, Care::Code)
    }

    /// Comme [`Text::code`], sans aucun signe dispensé de son numéro : pour un langage qui lit « ’ »
    /// comme un guillemet et « — » comme un tiret (PowerShell).
    pub fn numbered(raw: &str) -> Self {
        Self::render(raw, Care::Numbered)
    }

    /// Nos propres mots, écrits dans le code : tels quels.
    pub fn label(ours: &'static str) -> Self {
        let mut text = Self::default();
        text.push(ours, Kind::Plain);
        text
    }

    /// Ce texte, puis celui-ci.
    pub fn then(mut self, next: Self) -> Self {
        for piece in next.pieces {
            self.push(&piece.text, piece.kind);
        }
        self.hidden += next.hidden;
        self
    }

    fn render(raw: &str, care: Care) -> Self {
        let strict = care != Care::Prose;
        let mut text = Self::default();
        let mut previous = None;
        let mut combined = false;
        // aux bords, et après une autre : une espace de prose qui ne se verrait pas
        let mut alone = true;
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            let combining = is_combining(c);
            let next = chars.peek().copied();
            match c {
                '\n' => {
                    text.push("⏎", Kind::Mark);
                    text.push("\n", Kind::Plain);
                }
                '\t' => text.push("⇥\t", Kind::Mark),
                ' ' => {
                    let edge = alone || matches!(next, None | Some(' ' | '\n' | '\t'));
                    let dot = strict || edge;
                    text.push(if dot { SPACE } else { ' ' }.encode_utf8(&mut [0; 4]), Kind::Plain);
                }
                c if is_hidden(c) || is_ours(c) || (combining && (strict || combined || strikes(c))) => {
                    text.hidden += 1;
                    text.push(&number(c), Kind::Mark);
                }
                c if care == Care::Code && is_at_home(previous, c, next) => {
                    text.push(c.encode_utf8(&mut [0; 4]), Kind::Sign);
                }
                c => {
                    text.push(c.encode_utf8(&mut [0; 4]), Kind::Plain);
                    if strict && !is_plain(c) {
                        text.push(&number(c), Kind::Mark);
                    }
                }
            }
            combined = combining;
            previous = Some(c);
            alone = c == ' ' || c == '\n' || c == '\t';
        }
        text
    }

    fn push(&mut self, text: &str, kind: Kind) {
        match self.pieces.last_mut() {
            Some(last) if last.kind == kind => last.text.push_str(text),
            _ => self.pieces.push(Piece { text: text.to_owned(), kind }),
        }
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// Combien de caractères cachés ou trompeurs y ont été rendus visibles (les retours à la ligne
    /// et les tabulations, ordinaires dans une commande, ne comptent pas).
    pub fn hidden(&self) -> usize {
        self.hidden
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// Combien de lignes il prendra, à peu près, si chacune tient `per_line` caractères.
    pub fn lines(&self, per_line: usize) -> usize {
        let mut width = 0;
        let mut lines = 1;
        for c in self.pieces.iter().flat_map(|piece| piece.text.chars()) {
            let wide = if c == '\t' { 4 } else { 1 };
            if c == '\n' || width + wide > per_line {
                lines += 1;
                width = 0;
            }
            width += if c == '\n' { 0 } else { wide };
        }
        lines
    }

    /// Ce qui s'entend : une espace est une espace, et tout signe trompeur a son numéro, puisque sa
    /// couleur ne s'entend pas.
    pub fn spoken(&self) -> String {
        let spoken = |piece: &Piece| match piece.kind {
            Kind::Plain => piece.text.replace(SPACE, " "),
            Kind::Mark => piece.text.clone(),
            Kind::Sign => piece.text.chars().map(|c| format!("{c}{}", number(c))).collect(),
        };
        self.pieces.iter().map(spoken).collect()
    }

    /// Ce qui se lit, marques comprises, d'un seul tenant.
    pub fn shown(&self) -> String {
        self.pieces.iter().map(|piece| piece.text.as_str()).collect()
    }
}

/// Avec quel soin rendre un texte.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Care {
    Prose,
    Code,
    Numbered,
}

/// Le numéro d'un caractère, dans nos crochets : on ne peut pas l'imiter.
pub fn number(c: char) -> String {
    format!("⟦U+{:04X}⟧", u32::from(c))
}

/// Un signe de typographie à la place que lui donne une phrase : « ’ » entre deux lettres, « — » entre
/// deux espaces ordinaires, « … » et « → » partout. Une liste fermée : « – » a exactement le dessin de
/// « — » dans la police de la bulle, et « − » celui du « - » du clavier.
fn is_at_home(previous: Option<char>, c: char, next: Option<char>) -> bool {
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_alphabetic() && is_plain(c));
    match c {
        '’' => letter(previous) && letter(next),
        '—' => previous == Some(' ') && next == Some(' '),
        '…' | '→' => true,
        _ => false,
    }
}

/// Les signes dont se servent nos marques.
fn is_ours(c: char) -> bool {
    matches!(c, '⏎' | '⇥' | '⟦' | '⟧' | SPACE)
}

/// Un caractère qu'on ne peut prendre pour aucun autre : l'ASCII visible, les lettres accentuées du
/// français et de ses voisins (composées), et quelques signes. Une liste courte, exprès : ce qui n'y
/// est pas est montré avec son numéro, jamais caché.
fn is_plain(c: char) -> bool {
    c.is_ascii_graphic() || "àâäáãåæçéèêëíìîïñóòôöõøœúùûüÿÀÂÄÁÃÅÆÇÉÈÊËÍÌÎÏÑÓÒÔÖÕØŒÚÙÛÜŸ«»€£§".contains(c)
}

fn is_hidden(c: char) -> bool {
    let n = u32::from(c);
    c.is_control()
        // toute espace autre que l'espace ordinaire, séparateurs de ligne et de paragraphe compris
        || (c.is_whitespace() && c != ' ')
        || matches!(n,
            // format et direction (catégorie Cf), et ce qu'Unicode demande d'ignorer à l'affichage
            0x00AD | 0x034F | 0x061C | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F
            | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0x3164 | 0xFE00..=0xFE0F
            | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFF | 0x110BD | 0x110CD | 0x13430..=0x1345F
            | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF
            // le braille vide, qui a l'air d'une espace
            | 0x2800
            // à usage privé, et réservés : leur dessin ne veut rien dire
            | 0xE000..=0xF8FF | 0xFDD0..=0xFDEF | 0xF0000..=0x10FFFF)
        || n & 0xFFFE == 0xFFFE
        || is_right_to_left(n)
}

/// Les blocs des écritures de droite à gauche (hébreu, arabe, syriaque, thâna, n'ko et suivantes).
fn is_right_to_left(n: u32) -> bool {
    matches!(n, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFE | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF)
}

fn is_combining(c: char) -> bool {
    matches!(u32::from(c), 0x0300..=0x036F | 0x0483..=0x0489 | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF
        | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// Un signe combinant qui traverse ou entoure ce qu'il recouvre : il peut en changer la lecture.
fn strikes(c: char) -> bool {
    matches!(u32::from(c), 0x0332..=0x0338 | 0x0488..=0x0489 | 0x20D0..=0x20FF)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(raw: &str) -> String {
        Text::of(raw).shown()
    }

    /// Le texte d'origine, retrouvé depuis ce qui est montré : si c'est toujours possible, deux textes
    /// différents ne se montrent jamais pareil.
    fn undone(text: &Text) -> String {
        let mut raw = String::new();
        let mut pieces = text.pieces().iter().peekable();
        while let Some(piece) = pieces.next() {
            if piece.kind != Kind::Mark {
                raw.extend(piece.text.chars().map(|c| if c == SPACE { ' ' } else { c }));
                continue;
            }
            let mut rest = piece.text.as_str();
            while let Some(c) = rest.chars().next() {
                rest = &rest[c.len_utf8()..];
                match c {
                    '⏎' => assert!(
                        !rest.is_empty() || pieces.peek().is_some_and(|next| next.text.starts_with('\n'))
                    ),
                    '⇥' => {}
                    '\t' => raw.push('\t'),
                    '⟦' => {
                        let (code, after) = rest.split_once('⟧').expect("une marque entière");
                        rest = after;
                        let n = u32::from_str_radix(code.strip_prefix("U+").unwrap(), 16).unwrap();
                        let c = char::from_u32(n).unwrap();
                        // un caractère montré avec son numéro est déjà là
                        if !raw.ends_with(c) || is_hidden(c) || is_ours(c) || is_combining(c) {
                            raw.push(c);
                        }
                    }
                    other => panic!("une marque inconnue : {other:?}"),
                }
            }
        }
        raw
    }

    #[test]
    fn two_different_commands_never_look_the_same() {
        // la paire du relecteur : l'espace tombait au bout d'une ligne coupée par la bulle
        let start = format!("rm -rf ~/{}", "d".repeat(40));
        let pairs = [
            (format!("{start}/vieux"), format!("{start} /vieux")),
            ("ls ; rm x".to_owned(), format!("ls{}; rm x", " ".repeat(2000))),
            ("echo a ".to_owned(), "echo a".to_owned()),
            ("a · b".to_owned(), "a   b".to_owned()),
            ("cat pass".to_owned(), "cat p\u{430}ss".to_owned()), // « а » cyrillique
            ("rm -rf".to_owned(), "rm \u{2013}rf".to_owned()),    // tiret demi-cadratin
            ("\u{e9}t\u{e9}".to_owned(), "e\u{301}te\u{301}".to_owned()), // composé, décomposé
            ("a\nb".to_owned(), "a b".to_owned()),
            ("a\tb".to_owned(), "a    b".to_owned()),
            ("\u{391}".to_owned(), "\u{410}".to_owned()), // « Α » grec, « А » cyrillique
            ("⟦U+0430⟧".to_owned(), "\u{430}".to_owned()),
        ];
        for (one, two) in &pairs {
            let (a, b) = (Text::code(one), Text::code(two));
            assert!(a != b && a.shown() != b.shown(), "{one:?} et {two:?}");
        }
        // et en général : tout ce qui est montré permet de retrouver le texte exact
        let mut seed = 7u64;
        let pool: Vec<char> = " \t\n·⏎⟦⟧-–—…→−aаeé\u{301}\u{200B}\u{202E}\u{A0}日'’`xΑ".chars().collect();
        for _ in 0..20_000 {
            let mut raw = String::new();
            for _ in 0..12 {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                raw.push(pool[(seed >> 33) as usize % pool.len()]);
            }
            assert_eq!(undone(&Text::numbered(&raw)), raw);
            let text = Text::code(&raw);
            assert!(!text.pieces().iter().any(|piece| piece.kind != Kind::Mark && piece.text.contains(' ')));
            assert_eq!(undone(&text), raw, "{:?}", text.shown());
        }
    }

    #[test]
    fn a_typographic_sign_at_its_place_needs_no_number() {
        let kinds = |raw: &str| {
            let text = Text::code(raw);
            let marks = text.pieces().iter().filter(|piece| piece.kind == Kind::Mark).count();
            let signs: String =
                text.pieces().iter().filter(|p| p.kind == Kind::Sign).map(|p| p.text.as_str()).collect();
            (signs, marks)
        };
        let message = "Corriger l’affichage — l’app s’ouvre…";
        assert_eq!(kinds(message), ("’—’’…".to_owned(), 0));
        assert_eq!(kinds("a → b"), ("→".to_owned(), 0));
        // ailleurs, il garde son numéro : là où il se prendrait pour un guillemet ou une option
        for raw in ["echo ’a’", "’", "a’", "’a", "3’4", "l’ a", "rm —force", "a—b", " —\u{A0}x", "а’a"]
        {
            assert!(kinds(raw).0.is_empty(), "{raw:?} : {:?}", Text::code(raw).shown());
        }
        // et tous les autres signes, partout
        for sign in ["–", "‘", "“", "”", "−", "‐", "′", "⇒"] {
            assert_eq!(kinds(&format!("a {sign} b")), (String::new(), 1), "{sign}");
            assert_eq!(kinds(&format!("a{sign}b")), (String::new(), 1), "{sign}");
        }
        // PowerShell lit « ’ » comme un guillemet et « — » comme un tiret : aucune dispense
        let numbered = Text::numbered(message);
        assert!(numbered.pieces().iter().all(|piece| piece.kind != Kind::Sign));
        assert_eq!(numbered.shown().matches('⟦').count(), 5);
        // qui n'en voit pas la couleur l'entend
        assert_eq!(Text::code("l’app — x").spoken(), "l’⟦U+2019⟧app —⟦U+2014⟧ x");
        assert_eq!(Text::code("l’app").shown(), "l’app");
    }

    #[test]
    fn prose_shows_the_spaces_that_would_not_be_seen() {
        assert_eq!(shown("Oui, bien sûr"), "Oui, bien sûr");
        assert_eq!(shown("Oui   mais"), "Oui···mais");
        assert_eq!(shown(" a \nb "), "·a·⏎\nb·");
        assert_eq!(shown(&format!("Oui{}non", " ".repeat(400))).matches(SPACE).count(), 400);
    }

    #[test]
    fn an_ordinary_command_is_untouched() {
        for raw in
            ["git status", "echo \"déjà vu\" | sed 's/é/e/g' && ls -la ~/日本 🎉", "e\u{301}te\u{301}", ""]
        {
            let text = Text::of(raw);
            assert_eq!(text.shown(), raw);
            assert_eq!(text.hidden(), 0);
            assert!(text.pieces().iter().all(|piece| piece.kind != Kind::Mark));
        }
    }

    #[test]
    fn line_breaks_and_tabs_are_seen_and_kept() {
        assert_eq!(shown("ls\nrm -rf x"), "ls⏎\nrm -rf x");
        assert_eq!(shown("a\tb"), "a⇥\tb");
        // un retour chariot seul ramènerait au début de la ligne : il se voit
        assert_eq!(shown("rm x\recho"), "rm x⟦U+000D⟧echo");
        assert_eq!(Text::of("a\nb\tc").hidden(), 0);
    }

    #[test]
    fn nothing_hides_and_nothing_turns_the_text_around() {
        for (raw, code) in [
            ("\u{202E}", "202E"), // droite à gauche forcé
            ("\u{2066}", "2066"), // isolat
            ("\u{200B}", "200B"), // espace sans chasse
            ("\u{200D}", "200D"),
            ("\u{FEFF}", "FEFF"),
            ("\u{00A0}", "00A0"), // espace insécable : un autre mot pour le shell
            ("\u{2003}", "2003"),
            ("\u{2028}", "2028"),
            ("\u{3164}", "3164"), // une lettre vide
            ("\u{2800}", "2800"),
            ("\u{1b}", "001B"), // échappement de terminal
            ("\u{0}", "0000"),
            ("\u{7f}", "007F"),
            ("\u{9b}", "009B"),
            ("\u{E0041}", "E0041"), // étiquette invisible
            ("\u{FE0F}", "FE0F"),
            ("\u{E000}", "E000"),
            ("\u{5D0}", "05D0"), // une lettre hébraïque suffit à inverser ce qui la suit
            ("\u{627}", "0627"),
            ("\u{1FFFE}", "1FFFE"),
        ] {
            let text = Text::of(&format!("a{raw}b"));
            assert_eq!(text.shown(), format!("a⟦U+{code}⟧b"));
            assert_eq!(text.hidden(), 1);
            assert!(text.pieces()[1].kind == Kind::Mark);
        }
    }

    #[test]
    fn piled_up_or_striking_signs_are_seen() {
        assert_eq!(shown("a\u{301}\u{301}"), "a\u{301}⟦U+0301⟧");
        assert_eq!(shown("a\u{338}"), "a⟦U+0338⟧");
    }

    #[test]
    fn our_own_marks_cannot_be_imitated() {
        let text = Text::of("⟦U+202E⟧⏎");
        assert_eq!(text.hidden(), 3);
        assert_eq!(text.shown(), "⟦U+27E6⟧U+202E⟦U+27E7⟧⟦U+23CE⟧");
        assert!(text.pieces()[0].kind == Kind::Mark && text.pieces()[1].kind != Kind::Mark);
    }

    #[test]
    fn every_character_of_the_original_is_accounted_for() {
        // tout caractère est soit montré tel quel, soit remplacé par une marque qui le nomme
        for n in (0..=0x10FFFFu32).step_by(7).chain(0..0x3000) {
            let Some(c) = char::from_u32(n) else { continue };
            let text = Text::of(&format!("x{c}y"));
            let all = text.shown();
            assert!(all.starts_with('x') && all.ends_with('y') && all.chars().count() >= 3, "{n:04X}");
        }
    }

    #[test]
    fn debug_never_shows_the_text() {
        let text = Text::of("curl secret.example\u{202E}");
        let debug = format!("{text:?} {:?}", text.pieces());
        assert!(!debug.contains("secret") && !debug.contains("curl"), "{debug}");
    }
}
