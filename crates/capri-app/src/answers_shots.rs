//! `capri answers shots <dossier>`, en version de débogage seulement : la bulle où l'on répond à
//! Claude Code, rendue en images PNG par ses propres vues, sans jamais être montrée.
//!
//! De fausses demandes, lues par le vrai code du hook et composées comme dans l'app : aucun fichier
//! lu, aucune session, aucun canal, rien au journal. Un texte qui défile est rendu en haut
//! (« Autoriser » y est éteint) et au bout. Comme pour la fenêtre de réglages, un dossier du dépôt
//! est refusé.
//!
//! À relancer après tout changement de ce qui se voit dans la bulle.

use std::path::Path;

use capri_claude::answer::Ask;
use capri_core::bubble::Reply;
use capri_platform::BubbleWindow;
use serde_json::{Value, json};

use crate::answers_view::bubble_of;
use crate::settings_shots::outside_repository;

pub fn run_cli(args: &[String]) -> i32 {
    match args {
        [action, folder] if action == "shots" => run(Path::new(folder)),
        _ => {
            eprintln!(
                "usage : capri answers shots <dossier>   la bulle de réponse rendue en images, sans la montrer"
            );
            2
        }
    }
}

fn run(folder: &Path) -> i32 {
    if let Err(refused) = outside_repository(folder) {
        eprintln!("{refused}");
        return 1;
    }
    if let Err(err) = std::fs::create_dir_all(folder) {
        eprintln!("le dossier {} : {err}", folder.display());
        return 1;
    }
    let mut failed = 0;
    for (name, ask, others) in shots() {
        let window = match BubbleWindow::for_shots(&bubble_of(&ask, 1, others, Some("/Users/exemple"))) {
            Ok(window) => window,
            Err(err) => {
                eprintln!("la bulle : {err}");
                return 1;
            }
        };
        let ends: &[bool] = if window.scrolls() { &[false, true] } else { &[false] };
        for &end in ends {
            let name = format!("{name}{}.png", if end { "-fin" } else { "" });
            let written = window.shoot(end).map(|png| std::fs::write(folder.join(&name), png));
            if matches!(written, Some(Ok(()))) {
                println!("{name}");
            } else {
                eprintln!("{name} : rendu impossible");
                failed += 1;
            }
        }
    }
    failed += keyboard();
    i32::from(failed > 0)
}

/// Le clavier, vérifié dans cette même fenêtre jamais montrée : on arrive sur le texte, chaque bouton
/// s'atteint, Entrée n'autorise rien, Espace presse le bouton choisi, et « Autoriser » ne répond pas
/// tant que le texte n'a pas été vu jusqu'au bout. Rend le nombre d'échecs.
fn keyboard() -> usize {
    let mut failed = 0;
    let mut check = |what: &str, ok: bool| {
        println!("{} {what}", if ok { "ok    " } else { "ÉCHEC " });
        failed += usize::from(!ok);
    };
    let window = |name: &str| {
        let (_, ask, others) = shots().into_iter().find(|(known, ..)| *known == name).expect("une demande");
        BubbleWindow::for_shots(&bubble_of(&ask, 1, others, None)).ok()
    };
    if let Some(short) = window("autorisation-courte") {
        let order = short.keyboard_order();
        println!("       parcours : {}", order.join(" → "));
        check("on arrive sur le texte, pas sur un bouton", order[0] == "(texte)");
        check(
            "tous les boutons s'atteignent",
            ["Autoriser", "Refuser", "Voir la session", "✕"].iter().all(|b| order.iter().any(|o| o == b)),
        );
        let _ = short.shoot(false); // le texte, court, est vu en entier
        check("Entrée sur « Autoriser » ne fait rien", short.press_key("Autoriser", "\r").is_none());
        check("Espace sur « Autoriser » autorise", short.press_key("Autoriser", " ") == Some(Reply::Allow));
        check("et une seule fois", short.press_key("Autoriser", " ").is_none());
    }
    // ce que VoiceOver trouve dans la bulle, demandé à l'accessibilité du système
    let at = |spoken: &[String], wanted: &str| spoken.iter().position(|line| line.starts_with(wanted));
    if let Some(long) = window("autorisation-longue") {
        let spoken = long.spoken();
        println!("       VoiceOver :");
        for line in &spoken {
            println!("         {}", line.replace('\n', " / ").chars().take(100).collect::<String>());
        }
        let named = |line: &String| !line.starts_with("AXButton |  |");
        check("chaque bouton a un nom", spoken.iter().all(named));
        let (deny, allow) = (at(&spoken, "AXButton | Refuser"), at(&spoken, "AXButton | Autoriser"));
        check(
            "la commande, puis « Refuser », puis « Autoriser »",
            at(&spoken, "AXTextArea") < deny && deny < allow && deny.is_some(),
        );
        let off = |spoken: &[String]| {
            at(spoken, "AXButton | Autoriser").is_some_and(|at| spoken[at].ends_with("(éteint)"))
        };
        check("« Autoriser » s'annonce éteint tant que tout n'est pas lu", off(&spoken));
        let _ = long.shoot(true);
        check("puis allumé", !off(&long.spoken()));
    }
    if let Some(asked) = window("deux-questions") {
        let spoken = asked.spoken();
        check(
            "un choix unique est un bouton radio, un choix multiple une case",
            at(&spoken, "AXRadioButton | PDF").is_some() && at(&spoken, "AXCheckBox | Tests").is_some(),
        );
        let picked = |spoken: &[String]| spoken.iter().filter(|line| line.ends_with("| 1")).count();
        let before = picked(&spoken);
        asked.press_key("PDF", " ");
        asked.press_key("Tests", " ");
        check("un choix retenu s'annonce retenu", before == 0 && picked(&asked.spoken()) == 2);
    }
    if let Some(long) = window("autorisation-longue") {
        check(
            "texte pas lu : Espace sur « Autoriser » ne fait rien",
            long.press_key("Autoriser", " ").is_none(),
        );
        let _ = long.shoot(true);
        check("lu jusqu'au bout : il autorise", long.press_key("Autoriser", " ") == Some(Reply::Allow));
    }
    failed
}

fn ask(tool: &str, project: &str, input: Value, agent: Option<&str>) -> Ask {
    let mut entry = json!({
        "session_id": "exemple", "cwd": format!("/Users/exemple/dev/{project}"),
        "hook_event_name": "PermissionRequest", "tool_name": tool, "tool_input": input,
    });
    if let Some(agent) = agent {
        entry["agent_id"] = json!("a1");
        entry["agent_type"] = json!(agent);
    }
    Ask::from_hook(&entry.to_string(), 0, None).expect("une demande d'exemple")
}

/// Une commande longue, faite de lignes ordinaires, dont la fin n'est pas à l'écran.
fn long_command() -> String {
    let mut lines = vec!["set -euo pipefail".to_owned(), "mkdir -p build/rapports".to_owned()];
    lines.extend((1..=14).map(|n| {
        format!("cargo test -p module-{n:02} --no-fail-fast 2>&1 | tee build/rapports/module-{n:02}.txt")
    }));
    lines.push("rm -rf build/cache".to_owned());
    lines.join("\n")
}

/// Les demandes à rendre : leur nom de fichier, la demande, et combien d'autres attendent.
fn shots() -> Vec<(&'static str, Ask, usize)> {
    let bash = |command: &str, description: &str| json!({ "command": command, "description": description });
    let choice = |label: &str, description: &str| json!({ "label": label, "description": description });
    let format_question = json!({
        "question": "Dans quel format veux-tu exporter le rapport ?", "header": "Format", "multiSelect": false,
        "options": [
            choice("PDF", "Prêt à envoyer, mise en page figée"),
            choice("Markdown", "Facile à relire et à modifier dans le dépôt"),
            choice("Les deux", "Un peu plus long à produire"),
        ],
    });
    let checks_question = json!({
        "question": "Quelles vérifications lancer avant de publier ?", "header": "Contrôles", "multiSelect": true,
        "options": [
            choice("Tests", "Toute la suite, environ quatre minutes"),
            choice("Clippy", "Sur les trois systèmes"),
            choice("Accessibilité", "Contrastes et ordre de lecture"),
        ],
    });
    let one = |question: &Value| json!({ "questions": [question] });
    vec![
        (
            "autorisation-courte",
            ask("Bash", "carnet", bash("git push origin main", "Pousser la branche principale"), None),
            0,
        ),
        (
            "autorisation-longue",
            ask("Bash", "carnet", bash(&long_command(), "Tester chaque module et ranger les rapports"), None),
            0,
        ),
        (
            "autorisation-piegee",
            ask(
                "Bash",
                "carnet",
                bash(
                    "echo \"bonjour\"\u{200B} # \u{202E}fr mr\u{202C}\nrm\u{A0}-rf ~/Documents",
                    "Dire bonjour",
                ),
                None,
            ),
            0,
        ),
        (
            "autorisation-fichier",
            ask(
                "Edit",
                "carnet",
                json!({
                    "file_path": "/Users/exemple/dev/carnet/src/main.rs",
                    "old_string": "    let port = 3000;", "new_string": "    let port = 8080;", "replace_all": false,
                }),
                Some("Explore"),
            ),
            0,
        ),
        ("question-simple", ask("AskUserQuestion", "carnet", one(&format_question), None), 0),
        ("question-multiple", ask("AskUserQuestion", "carnet", one(&checks_question), None), 0),
        (
            "deux-questions",
            ask(
                "AskUserQuestion",
                "carnet",
                json!({ "questions": [format_question, checks_question] }),
                None,
            ),
            0,
        ),
        (
            "plusieurs-demandes",
            ask("Bash", "boutique-en-ligne", bash("npm run migrate", "Appliquer les migrations"), None),
            2,
        ),
    ]
}
