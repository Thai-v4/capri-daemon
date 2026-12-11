//! La façade de l'installeur : une console en français (`Front`). Elle écrit les étapes, les
//! remarques, les questions (des choix numérotés), la progression et la conclusion, et lit les
//! réponses, une par ligne. Lecture et écriture sont injectables : les essais lui donnent des
//! réponses écrites d'avance et lisent ce qu'elle a dit.
//!
//! **Ctrl+C pendant une question.** La bibliothèque standard relance la lecture de la console
//! quand `ReadConsoleW` est interrompu par un Ctrl+C (lu dans `library/std/src/sys/stdio/windows.rs`
//! de Rust 1.100.1 : « ReadConsoleW returns success with ERROR_OPERATION_ABORTED for Ctrl-C or
//! Ctrl-Break. Explicitly check for that case here and try again ») : la question attendrait
//! Entrée. Les lignes sont donc lues par un fil à part (« capri-saisie »), et une question attend
//! à la fois sa ligne et le compteur des arrêts demandés (`capri_platform::setup::interruptions`) :
//! un Ctrl+C tapé **pendant** la question rend « pas de réponse » (`None`, qui vaut « Quitter » ou
//! « Non »). Un Ctrl+C tapé avant (pendant un renommage, où le cœur ne l'écoute pas) ne répond
//! pas à la question suivante à la place de la personne. Le fil reste bloqué sur sa lecture
//! jusqu'à la sortie du processus ; la ligne qu'il lira ensuite servira à la question suivante.
//!
//! **Ce qui est tapé d'avance** (une Entrée pendant un téléchargement) ne répond à rien : quand
//! l'entrée est une vraie console, les lignes déjà lues sont jetées avant chaque question et avant
//! l'attente de fermeture ([`Console::discarding_typed_ahead`]). Et aucune question n'a de réponse
//! par défaut : une ligne vide la repose (« Désinstaller » se tape).
//!
//! **La progression** n'avance qu'à la fin de chaque fichier (`capri_net::update::download` ne
//! rapporte rien en cours) : elle le dit avant le premier, pour que l'attente du plus gros (Capri
//! elle-même, une dizaine de Mo) ne passe pas pour un blocage. Limite acceptée pour cette version.

use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use capri_chat::update::setup::{Choice, Front, Outcome, Question};

/// Le temps entre deux regards sur le compteur des arrêts, pendant une question.
const POLL: Duration = Duration::from_millis(100);

/// La console.
pub struct Console<'a, W: Write> {
    out: W,
    lines: Receiver<String>,
    interruptions: &'a AtomicU32,
    /// Une ligne de progression est ouverte (sans son saut de ligne).
    progress_open: bool,
    /// Jeter ce qui a été tapé d'avance, avant une question et avant l'attente de fermeture.
    discard_ahead: bool,
}

impl<'a, W: Write> Console<'a, W> {
    /// Une console qui lit `input` (sur son propre fil) et écrit dans `out` ; `interruptions` :
    /// le compteur des arrêts demandés.
    pub fn new(input: impl BufRead + Send + 'static, out: W, interruptions: &'a AtomicU32) -> Self {
        let (sender, lines) = channel();
        let spawned = std::thread::Builder::new().name("capri-saisie".to_owned()).spawn(move || {
            for line in input.lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        // sans fil (le système refuse) : aucune réponse ne viendra, chaque question vaut « pas de
        // réponse »
        drop(spawned);
        Self { out, lines, interruptions, progress_open: false, discard_ahead: false }
    }

    /// Jeter ce qui a été tapé d'avance (une Entrée pendant un téléchargement), avant chaque
    /// question et avant l'attente de fermeture : seulement quand l'entrée est une vraie console
    /// (`std::io::IsTerminal`). Les essais, eux, donnent leurs réponses d'avance par un tube.
    pub fn discarding_typed_ahead(mut self, discard: bool) -> Self {
        self.discard_ahead = discard;
        self
    }

    /// Les lignes déjà lues et pas encore servies : jetées, si c'est demandé. (Une ligne tapée
    /// sans Entrée reste dans la console, et commencera la réponse suivante.)
    fn forget_typed_ahead(&mut self) {
        if self.discard_ahead {
            while self.lines.try_recv().is_ok() {}
        }
    }

    /// La ligne suivante ; `None` à la fin de l'entrée, ou si un arrêt est demandé pendant
    /// l'attente.
    fn next_line(&mut self) -> Option<String> {
        let since = self.interruptions.load(Ordering::SeqCst);
        loop {
            if self.interruptions.load(Ordering::SeqCst) != since {
                return None;
            }
            match self.lines.recv_timeout(POLL) {
                Ok(line) => return Some(line),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    /// Avant d'écrire une ligne : ferme la ligne de progression.
    fn close_progress(&mut self) {
        if self.progress_open {
            let _ = writeln!(self.out);
            self.progress_open = false;
        }
    }

    /// Pour une fenêtre qui se fermerait avec l'installeur (lancé par un double-clic) : attend
    /// Entrée (ou la fin de l'entrée, ou un Ctrl+C) avant de la laisser se fermer.
    pub fn wait_to_close(&mut self) {
        self.close_progress();
        self.forget_typed_ahead();
        let _ = write!(self.out, "\nAppuie sur Entrée pour fermer cette fenêtre.");
        let _ = self.out.flush();
        let _ = self.next_line();
        let _ = writeln!(self.out);
    }

    /// Une phrase seule (un refus avant le début).
    pub fn say(&mut self, text: &str) {
        self.close_progress();
        let _ = writeln!(self.out, "{text}");
        let _ = self.out.flush();
    }

    /// Ce qui a été écrit (pour les essais).
    pub fn into_inner(self) -> W {
        self.out
    }
}

impl<W: Write> Front for Console<'_, W> {
    fn step(&mut self, text: &str) {
        self.close_progress();
        let _ = writeln!(self.out, "\n{text}");
        let _ = self.out.flush();
    }

    fn note(&mut self, text: &str) {
        self.close_progress();
        let _ = writeln!(self.out, "  Remarque : {text}");
        let _ = self.out.flush();
    }

    /// Aucune réponse par défaut : une ligne vide repose la question (« Désinstaller » se tape).
    fn ask(&mut self, question: &Question) -> Option<Choice> {
        self.close_progress();
        self.forget_typed_ahead();
        let count = question.choices.len();
        let _ = writeln!(self.out, "\n{}", question.text);
        for (number, choice) in question.choices.iter().enumerate() {
            let _ = writeln!(self.out, "  {}. {}", number + 1, choice.label());
        }
        loop {
            let _ = write!(self.out, "Ton choix (de 1 à {count}) : ");
            let _ = self.out.flush();
            let Some(line) = self.next_line() else {
                let _ = writeln!(self.out);
                return None;
            };
            match line.trim().parse::<usize>() {
                Ok(number) if (1..=count).contains(&number) => return Some(question.choices[number - 1]),
                _ => {
                    let _ = writeln!(self.out, "Réponds par un numéro, de 1 à {count}.");
                }
            }
        }
    }

    fn progress(&mut self, done: u64, total: u64) {
        if done == 0 {
            self.close_progress();
            let _ = writeln!(
                self.out,
                "  {} à télécharger. Le compteur n'avance qu'à la fin de chaque fichier : le plus gros peut \
                 prendre une minute ou deux sans que rien ne bouge.",
                size(total)
            );
        }
        let percent = done.saturating_mul(100).checked_div(total).unwrap_or(100);
        let _ = write!(self.out, "\r  Reçu : {} sur {} ({percent} %)   ", size(done), size(total));
        self.progress_open = true;
        if done >= total {
            self.close_progress();
        }
        let _ = self.out.flush();
    }

    fn conclude(&mut self, outcome: &Outcome) {
        self.close_progress();
        let _ = writeln!(self.out, "\n{}", outcome.say());
        let _ = self.out.flush();
    }
}

/// Une taille, en français : `12,3 Mo`, `480 Ko`, `12 octets` (des puissances de 1000, comme
/// l'Explorateur de Windows ne le fait pas : c'est une indication, pas une mesure).
pub fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} octets"),
        1_000..1_000_000 => format!("{} Ko", bytes / 1_000),
        _ => {
            let tenths = bytes / 100_000;
            format!("{},{} Mo", tenths / 10, tenths % 10)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::sync::Arc;

    use capri_chat::update::Version;
    use capri_chat::update::setup::{How, Tidied};

    use super::*;

    fn console<'a>(input: &str, stops: &'a AtomicU32) -> Console<'a, Vec<u8>> {
        Console::new(Cursor::new(input.as_bytes().to_vec()), Vec::new(), stops)
    }

    fn said(console: Console<'_, Vec<u8>>) -> String {
        String::from_utf8(console.into_inner()).unwrap()
    }

    #[test]
    fn a_question_is_answered_by_its_number_and_asked_again_otherwise() {
        let stops = AtomicU32::new(0);
        let mut front = console("3\nInstaller\n\n1\n", &stops);
        assert_eq!(front.ask(&Question::fresh()), Some(Choice::Install));
        let text = said(front);
        assert!(text.contains("  1. Installer\n  2. Quitter\n"), "{text}");
        assert_eq!(text.matches("Réponds par un numéro, de 1 à 2.").count(), 3, "{text}");
    }

    #[test]
    fn an_empty_line_never_chooses_and_nothing_removes_by_default() {
        let stops = AtomicU32::new(0);
        let installed = Question::installed(capri_chat::update::Version::new(0, 4, 0));
        let mut front = console("\n\n \n", &stops);
        assert_eq!(front.ask(&installed), None, "des lignes vides, puis la fin : aucun choix");
        let text = said(front);
        assert_eq!(text.matches("Réponds par un numéro").count(), 3, "{text}");
    }

    #[test]
    fn lines_typed_ahead_are_dropped_only_from_a_real_console() {
        let stops = AtomicU32::new(0);
        // par un tube (les essais) : gardées, elles répondent dans l'ordre
        let (input, read) = Drained::new("1\n2\n");
        let mut piped = Console::new(input, Vec::new(), &stops);
        read.recv_timeout(Duration::from_secs(30)).expect("tout lu");
        assert_eq!(piped.ask(&Question::fresh()), Some(Choice::Install));
        // tapées d'avance dans une console : jetées avant la question. Le fil de saisie a lu
        // jusqu'à la fin, donc déjà poussé la ligne : aucune course avec la question.
        let (input, read) = Drained::new("1\n");
        let mut typed = Console::new(input, Vec::new(), &stops).discarding_typed_ahead(true);
        read.recv_timeout(Duration::from_secs(30)).expect("tout lu");
        assert_eq!(typed.ask(&Question::fresh()), None, "l'Entrée d'avance ne répond pas");
    }

    /// Une entrée qui dit quand elle a été lue jusqu'au bout : le fil de saisie pousse chaque ligne
    /// avant de relire, donc toutes les lignes sont poussées quand la fin est atteinte.
    struct Drained {
        bytes: Cursor<Vec<u8>>,
        done: std::sync::mpsc::Sender<()>,
    }

    impl Drained {
        fn new(text: &str) -> (Self, std::sync::mpsc::Receiver<()>) {
            let (done, read) = std::sync::mpsc::channel();
            (Self { bytes: Cursor::new(text.as_bytes().to_vec()), done }, read)
        }
    }

    impl std::io::Read for Drained {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let read = self.bytes.read(buffer)?;
            if read == 0 {
                let _ = self.done.send(());
            }
            Ok(read)
        }
    }

    impl BufRead for Drained {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            if self.bytes.fill_buf()?.is_empty() {
                let _ = self.done.send(());
            }
            self.bytes.fill_buf()
        }

        fn consume(&mut self, amount: usize) {
            self.bytes.consume(amount);
        }
    }

    #[test]
    fn no_answer_at_the_end_of_input() {
        let stops = AtomicU32::new(0);
        let mut front = console("", &stops);
        assert_eq!(front.ask(&Question::launch()), None);
        let mut front = console("2\n", &stops);
        assert_eq!(front.ask(&Question::launch()), Some(Choice::NotNow));
        assert_eq!(front.ask(&Question::launch()), None, "plus rien à lire");
    }

    /// Une entrée qui ne répond jamais (une console où personne ne tape).
    struct Silent;

    impl std::io::Read for Silent {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(Duration::from_secs(3600));
            Ok(0)
        }
    }

    impl BufRead for Silent {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            std::thread::sleep(Duration::from_secs(3600));
            Ok(&[])
        }

        fn consume(&mut self, _: usize) {}
    }

    #[test]
    fn ctrl_c_during_a_question_is_no_answer_but_one_before_it_is_not() {
        let stops = Arc::new(AtomicU32::new(0));
        // un Ctrl+C d'avant la question ne lui répond pas
        stops.fetch_add(1, Ordering::SeqCst);
        let mut front = Console::new(Cursor::new(b"1\n".to_vec()), Vec::new(), &stops);
        assert_eq!(front.ask(&Question::launch()), Some(Choice::Launch));
        // pendant : « pas de réponse », sans attendre Entrée
        let mut front = Console::new(Silent, Vec::new(), &stops);
        let raiser = Arc::clone(&stops);
        let late = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            raiser.fetch_add(1, Ordering::SeqCst);
        });
        let started = std::time::Instant::now();
        assert_eq!(front.ask(&Question::fresh()), None);
        assert!(started.elapsed() < Duration::from_secs(5));
        late.join().unwrap();
    }

    #[test]
    fn progress_says_it_moves_file_by_file_and_ends_its_line() {
        let stops = AtomicU32::new(0);
        let mut front = console("", &stops);
        front.step("Je télécharge Capri 0.4.0…");
        front.progress(0, 26_000_000);
        front.progress(13_400_000, 26_000_000);
        front.progress(26_000_000, 26_000_000);
        front.note("une remarque");
        front.conclude(&Outcome::Installed {
            version: Version::new(0, 4, 0),
            how: How::Fresh,
            shortcut: true,
            launched: false,
        });
        let text = said(front);
        assert!(text.contains("26,0 Mo à télécharger"), "{text}");
        assert!(text.contains("le plus gros peut prendre une minute ou deux"), "{text}");
        assert!(text.contains("\r  Reçu : 13,4 Mo sur 26,0 Mo (51 %)"), "{text}");
        assert!(text.contains("(100 %)   \n  Remarque : une remarque\n"), "{text}");
        assert!(text.ends_with("Tu la trouveras dans le menu Démarrer.\n"), "{text}");
        let stops = AtomicU32::new(0);
        let mut front = console("", &stops);
        front.conclude(&Outcome::Quit { tidied: Tidied::default() });
        assert!(said(front).contains("je n'ai rien changé"));
    }

    #[test]
    fn sizes_read_plainly() {
        assert_eq!(size(12), "12 octets");
        assert_eq!(size(480_512), "480 Ko");
        assert_eq!(size(13_412_345), "13,4 Mo");
        assert_eq!(size(1_000_000), "1,0 Mo");
    }

    #[test]
    fn closing_waits_for_enter_or_the_end_of_input() {
        let stops = AtomicU32::new(0);
        let mut front = console("\n", &stops);
        front.wait_to_close();
        assert!(said(front).contains("Appuie sur Entrée pour fermer cette fenêtre."));
        let mut front = console("", &stops);
        front.wait_to_close();
    }
}
