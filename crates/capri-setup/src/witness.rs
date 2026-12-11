//! Le programme témoin des répétitions (seule la version de débogage s'y prête : `main` ne le
//! reconnaît pas ailleurs) : `capri-setup temoin
//! <journal> <programme> <arguments…>` ajoute au fichier `<journal>` une ligne, le nom du
//! programme qu'il remplace suivi de ses arguments, et sort par le code 0. Pendant une répétition,
//! l'installeur le lance **à la place** du programme installé (le hook de Claude Code, « Lancer
//! Capri ») : aucun essai n'exécute jamais une vraie Capri, ni ne touche au vrai
//! `~/.claude/settings.json`.

use std::ffi::OsString;
use std::io::Write;

/// Le premier argument qui le désigne.
pub const ARG: &str = "temoin";

/// Ce qu'il fait ; rend le code de sortie.
pub fn run(args: &[OsString]) -> i32 {
    let Some((journal, said)) = args.split_first() else { return 2 };
    let line: Vec<String> = said.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(journal)
        .and_then(|mut file| writeln!(file, "{}", line.join(" ")));
    if written.is_ok() { 0 } else { 1 }
}
