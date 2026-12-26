//! Un texte venu d'ailleurs, rendu **tel qu'il est** : rien de ce qu'il contient ne reste
//! invisible, ni ne change le sens de ce qui l'entoure.
//!
//! Une commande qu'on autorise doit être lue comme le système la lira. Un caractère invisible, un
//! retour à la ligne perdu dans la marge ou un caractère qui inverse le sens d'écriture peuvent
//! faire lire autre chose. Ici, chacun devient une marque visible, dessinée d'une autre couleur
//! ([`Piece::mark`]) ; le reste du texte n'est ni coupé, ni réécrit.
//!
//! Devient une marque :
//! - le retour à la ligne (`⏎`, puis le vrai retour), la tabulation (`⇥`) ;
//! - tout autre caractère de contrôle ou de format, les espaces qui ne sont pas l'espace
//!   ordinaire, les sélecteurs de variante, les caractères vides, privés ou réservés : leur numéro
//!   (`⟦U+202E⟧`) ;
//! - les lettres qui s'écrivent de droite à gauche : même sans caractère de contrôle, elles
//!   changent l'ordre d'affichage de ce qui les suit ;
//! - un signe combinant posé sur un autre, ou qui barre ce qu'il recouvre ;
//! - nos propres marques, si le texte en contient : on ne peut pas les imiter.
//!
//! **Ce que cela ne montre pas** : deux lettres différentes de même dessin (un « а » cyrillique et
//! un « a » latin).

use std::fmt;

/// Un morceau du texte montré.
#[derive(Clone, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    /// Ce morceau est une marque, qui remplace ou précède ce qui ne se voyait pas.
    pub mark: bool,
}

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
        write!(f, "Piece({} caractères, marque : {})", self.text.chars().count(), self.mark)
    }
}

impl Text {
    /// Ce texte, tel qu'il est.
    pub fn of(raw: &str) -> Self {
        let mut text = Self::default();
        let mut combined = false;
        for c in raw.chars() {
            let combining = is_combining(c);
            match c {
                '\n' => {
                    text.push("⏎", true);
                    text.push("\n", false);
                }
                '\t' => text.push("⇥\t", true),
                c if is_hidden(c) || is_ours(c) || (combining && (combined || strikes(c))) => {
                    text.hidden += 1;
                    text.push(&format!("⟦U+{:04X}⟧", u32::from(c)), true);
                }
                c => text.push(c.encode_utf8(&mut [0; 4]), false),
            }
            combined = combining;
        }
        text
    }

    fn push(&mut self, text: &str, mark: bool) {
        match self.pieces.last_mut() {
            Some(last) if last.mark == mark => last.text.push_str(text),
            _ => self.pieces.push(Piece { text: text.to_owned(), mark }),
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

    /// Ce qui se lit, marques comprises, d'un seul tenant (pour VoiceOver, et les titres).
    pub fn shown(&self) -> String {
        self.pieces.iter().map(|piece| piece.text.as_str()).collect()
    }
}

/// Les signes dont se servent nos marques.
fn is_ours(c: char) -> bool {
    matches!(c, '⏎' | '⇥' | '⟦' | '⟧')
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

    #[test]
    fn an_ordinary_command_is_untouched() {
        for raw in
            ["git status", "echo \"déjà vu\" | sed 's/é/e/g' && ls -la ~/日本 🎉", "e\u{301}te\u{301}", ""]
        {
            let text = Text::of(raw);
            assert_eq!(text.shown(), raw);
            assert_eq!(text.hidden(), 0);
            assert!(text.pieces().iter().all(|piece| !piece.mark));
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
            assert!(text.pieces()[1].mark);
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
        assert!(text.pieces()[0].mark && !text.pieces()[1].mark);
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
