//! La console de Windows, pour l'app à fenêtre : s'en détacher quand elle n'est qu'à elle.
//!
//! `capri.exe` est à la fois l'app à fenêtre et une ligne de commande (`capri chat …`,
//! `capri hook …`, `capri voice …`, `capri update check`) dont la sortie doit se lire dans le
//! terminal, et dont une commande lit une clé au clavier, écho coupé (`terminal`). Deux façons
//! de faire, d'après la documentation de Microsoft :
//!
//! - **le sous-système fenêtre** (`/SUBSYSTEM:WINDOWS`, `#![windows_subsystem = "windows"]`),
//!   puis `AttachConsole(ATTACH_PARENT_PROCESS)` pour les commandes. Aucune console ne s'ouvre au
//!   lancement par l'Explorateur, mais « Console Allocation Policy » dit qu'un tel programme ne
//!   bloque pas le shell qui le lance : l'invite revient avant sa sortie, le code de sortie est
//!   perdu, et le shell et la commande lisent alors **la même console** (« Creation of a
//!   Console » : « there is no guarantee that input is received by the process for which it was
//!   intended ») : la clé tapée pour `capri chat key` irait en partie au shell. Écarté ;
//! - **le sous-système console** (celui de Rust par défaut, gardé) : lancée depuis un terminal,
//!   elle en partage la console, le shell attend sa fin, tout marche comme sous macOS ; lancée
//!   par l'Explorateur ou un raccourci, Windows lui crée une console à elle, qu'elle quitte dès
//!   le début de l'app à fenêtre ([`detach_if_alone`]) : `GetConsoleProcessList` dit combien de
//!   processus la partagent, et `FreeConsole` dit qu'« a console is closed when the last process
//!   attached to it terminates or calls FreeConsole ». Le prix : la fenêtre de console apparaît
//!   un instant au lancement. Une console partagée est gardée : la fermer arrête alors Capri,
//!   comme toute commande lancée de là.
//!
//! **Limite, et contrainte pour le futur installeur.** Le nombre de processus n'est lu qu'une
//! fois, au lancement. Lancée par un programme console qui partage sa console sans attendre sa
//! fin (`start /b`, `Start-Process -NoNewWindow`, un lanceur console qui la lance sans option),
//! elle la garde ; ce programme fini, la console n'a plus qu'elle, et la fermer l'arrête encore.
//! Un lanceur doit donc la lancer **sans console** : `DETACHED_PROCESS` (« Process Creation
//! Flags » : « for console processes, the new process does not inherit its parent's
//! console » ; « Creation of a Console » : un processus console créé ainsi n'est attaché à
//! aucune console), qui n'ouvre aucune fenêtre. `GetConsoleProcessList` échoue alors (aucune
//! console : la page dit qu'un retour à zéro est un échec, « every console has at least one
//! process ») et elle n'a rien à quitter ([`Detach::NoConsole`]). `CREATE_NEW_CONSOLE`
//! conviendrait aussi (une console à elle seule, qu'elle quitte : [`Detach::Left`]), mais sa
//! fenêtre apparaîtrait un instant, comme au double-clic : `DETACHED_PROCESS` est préférable.
//! Les deux ne se combinent pas (même page). Rien de cela n'est exécuté ici.
//!
//! Plus tard, si l'exe porte un manifeste (l'installeur), `consoleAllocationPolicy` à `detached`
//! (Windows 11 24H2 et suivants, d'après « Console Allocation Policy ») empêcherait même cet
//! instant, en gardant le sous-système console : pas fait ici, rien ne l'essaierait.
//!
//! Avant de quitter la console, ses poignées standard qui désignent la console sont remplacées
//! par `NULL` (`SetStdHandle`, que « GetStdHandle » dit sans validation) : Rust relit la case à
//! chaque écriture et traite alors la sortie d'erreur comme `NUL`, et `FreeConsole` n'y trouve
//! plus rien (sa page ne dit pas ce qu'il advient de ces poignées). Les anciennes poignées sont
//! **laissées ouvertes, exprès**. C'est une prudence de notre part, pas une règle documentée :
//! d'autres bibliothèques du processus (le runtime C d'une DLL du système, le pilote de la carte
//! graphique, une DLL injectée) ont pu en garder une copie avant notre `main` ; fermées, leurs
//! numéros seraient rendus à la table du processus et pourraient désigner ensuite autre chose à
//! nous (le fichier du journal, le tube du hook, une connexion), où une telle copie écrirait.
//! Ouvertes, ces numéros ne sont jamais réutilisés, et une écriture par eux va vers une console
//! quittée. Le coût : trois poignées au plus, gardées jusqu'à la fin du processus. Une sortie
//! redirigée vers un fichier ou un tube n'est pas une console : elle est gardée telle quelle.
//!
//! Hors de Windows, rien à faire ([`Detach::NotHere`]).

/// Ce que [`detach_if_alone`] a fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detach {
    /// La console n'était qu'à elle (lancée par l'Explorateur ou un raccourci) : elle l'a
    /// quittée, et sa fenêtre se ferme.
    Left,
    /// D'autres processus la partagent (un terminal, ou le programme qui l'a lancée) : elle la
    /// garde.
    Shared,
    /// Elle n'avait pas de console.
    NoConsole,
    /// Le système a refusé ; son code d'erreur. Elle garde sa console.
    Failed(u32),
    /// Pas de console de Windows sur ce système : rien à faire.
    NotHere,
}

impl Detach {
    /// Ce qu'en dit son journal, ou `None` s'il n'y a rien à en dire.
    pub fn for_log(self) -> Option<String> {
        match self {
            Self::Left => Some("console : elle n'était qu'à elle, elle l'a quittée".to_owned()),
            Self::Shared => Some("console : partagée avec un autre programme, elle la garde".to_owned()),
            Self::NoConsole => Some("console : aucune".to_owned()),
            Self::Failed(code) => Some(format!("console : impossible de la quitter (erreur {code})")),
            Self::NotHere => None,
        }
    }
}

/// D'après le nombre de processus attachés à sa console (`GetConsoleProcessList`) : faut-il la
/// quitter ? Zéro est un échec de l'appel (« every console has at least one process associated
/// with it ») : rien n'est fait. Un nombre plus grand que la place offerte est le nombre réel :
/// d'autres la partagent.
pub fn alone(attached: u32) -> Option<bool> {
    match attached {
        0 => None,
        1 => Some(true),
        _ => Some(false),
    }
}

/// Pour l'app à fenêtre seulement, au tout début, avant son journal : quitte sa console si elle
/// n'est qu'à elle. Jamais pour une commande de terminal.
pub fn detach_if_alone() -> Detach {
    imp::detach_if_alone()
}

/// La console de ce processus n'est-elle qu'à lui (`Some(true)`), partagée (`Some(false)`), ou
/// n'en a-t-il aucune, ou ailleurs que sous Windows (`None`) ? Ne change rien. Pour l'installeur,
/// lancé par un double-clic : sa fenêtre se fermerait avec lui, sa conclusion avec elle, et il
/// attend alors qu'on la ferme. Lu au moment de l'appel (voir la limite du haut du module).
pub fn is_alone() -> Option<bool> {
    imp::is_alone()
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{GetLastError, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Console::{
        CONSOLE_MODE, FreeConsole, GetConsoleMode, GetConsoleProcessList, GetStdHandle, STD_ERROR_HANDLE,
        STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };

    use super::{Detach, alone};

    /// `GetConsoleProcessList`, comme [`detach_if_alone`] ; rien d'autre.
    pub fn is_alone() -> Option<bool> {
        let mut attached = [0u32; 2];
        // SAFETY: le tableau nous appartient, vit le temps de l'appel et a `attached.len()` places,
        // le nombre passé ; la fonction n'y écrit pas au-delà et ne garde aucun pointeur.
        alone(unsafe { GetConsoleProcessList(attached.as_mut_ptr(), attached.len() as u32) })
    }

    pub fn detach_if_alone() -> Detach {
        // deux places : assez pour savoir s'il y a quelqu'un d'autre ; plus, la fonction rend le
        // nombre réel sans rien écrire
        let mut attached = [0u32; 2];
        // SAFETY: le tableau nous appartient, vit le temps de l'appel et a `attached.len()` places,
        // le nombre passé ; la fonction n'y écrit pas au-delà et ne garde aucun pointeur.
        let count = unsafe { GetConsoleProcessList(attached.as_mut_ptr(), attached.len() as u32) };
        match alone(count) {
            None => Detach::NoConsole,
            Some(false) => Detach::Shared,
            Some(true) => {
                // les anciennes poignées restent ouvertes, exprès (voir la doc du module)
                for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                    forget_if_console(which);
                }
                // SAFETY: aucune condition ; elle détache le processus de sa console.
                if unsafe { FreeConsole() } != 0 {
                    Detach::Left
                } else {
                    // SAFETY: aucune condition ; lit le code d'erreur du dernier appel de ce thread.
                    Detach::Failed(unsafe { GetLastError() })
                }
            }
        }
    }

    /// Remplace la poignée standard `which` par `NULL` si elle désigne la console (une poignée de
    /// console accepte `GetConsoleMode` ; un fichier ou un tube, non : ils sont gardés). L'ancienne
    /// n'est pas fermée ; si `SetStdHandle` refuse, la case reste telle quelle.
    fn forget_if_console(which: STD_HANDLE) {
        // SAFETY: aucune condition ; rend une copie de la poignée de la table du processus.
        let handle = unsafe { GetStdHandle(which) };
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return;
        }
        let mut mode: CONSOLE_MODE = 0;
        // SAFETY: `mode` est un entier vivant que la fonction remplit ; elle échoue sans rien
        // changer si la poignée n'est pas une console.
        if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
            return;
        }
        // SAFETY: `which` est l'une des trois constantes ; `NULL` est rangé tel quel (« no
        // validation of the values stored as handles », dit GetStdHandle). Un refus laisse la
        // case telle quelle, ce qui ne demande rien de plus.
        unsafe { SetStdHandle(which, std::ptr::null_mut()) };
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Detach;

    pub fn detach_if_alone() -> Detach {
        Detach::NotHere
    }

    pub fn is_alone() -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn she_leaves_only_a_console_that_is_hers_alone() {
        assert_eq!(alone(0), None, "l'appel a échoué : rien n'est fait");
        assert_eq!(alone(1), Some(true));
        assert_eq!(alone(2), Some(false), "un terminal la partage");
        assert_eq!(alone(7), Some(false), "plus que la place offerte : le nombre réel");
    }

    #[test]
    fn the_journal_says_what_she_did_but_nothing_off_windows() {
        assert_eq!(Detach::NotHere.for_log(), None);
        for done in [Detach::Left, Detach::Shared, Detach::NoConsole, Detach::Failed(5)] {
            let line = done.for_log().expect("une ligne");
            assert!(line.starts_with("console : "), "{line}");
        }
        assert!(Detach::Failed(5).for_log().unwrap().contains("erreur 5"));
    }

    #[cfg(not(windows))]
    #[test]
    fn off_windows_there_is_nothing_to_do() {
        assert_eq!(is_alone(), None);
        assert_eq!(detach_if_alone(), Detach::NotHere);
    }
}
