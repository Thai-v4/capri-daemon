//! `capri answers shots <dossier>`, en version de débogage seulement : la bulle où l'on répond à
//! Claude Code, rendue en images PNG par ses propres vues, sans jamais être montrée.
//!
//! De fausses demandes, lues par le vrai code du hook et composées comme dans l'app : aucun fichier
//! lu, aucune session, aucun canal, rien au journal. Un texte qui défile est rendu en haut
//! (« Autoriser » y est éteint) et au bout. Comme pour la fenêtre de réglages, un dossier du dépôt
//! est refusé.
//!
//! Puis des vérifications sur cette même fenêtre, avec de vrais événements : le clavier et VoiceOver
//! ([`keyboard`]), les gestes que la garde refuse ([`guarded`]), et qu'aucune commande ne se prend pour
//! une autre ([`told_apart`]). Un échec se dit, et le code de sortie n'est pas 0.
//!
//! À relancer après tout changement de ce qui se voit dans la bulle.

use std::path::Path;

use capri_claude::answer::Ask;
use capri_core::bubble::{Bubble, Reply};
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
    failed += guarded();
    failed += told_apart();
    i32::from(failed > 0)
}

/// Ce que la garde refuse, joué sur la vraie fenêtre avec de vrais événements horodatés, et ce qu'une
/// grosse demande coûte. Rend le nombre d'échecs.
fn guarded() -> usize {
    let mut failed = 0;
    let mut check = |what: &str, ok: bool| {
        println!("{} {what}", if ok { "ok    " } else { "ÉCHEC " });
        failed += usize::from(!ok);
    };
    let short = bubble_of(&bash("git push origin main"), 1, 0, None);
    let open = || BubbleWindow::for_shots(&short).expect("une bulle");
    check("un clic ordinaire autorise", open().click_in_time("Autoriser") == Some(Reply::Allow));
    for stall in [0.0, 0.5, 1.3, 5.0] {
        let answered = |late| open().click_while_frozen("Autoriser", 0.2, stall, late).is_some();
        check(
            &format!("clic 0,2 s après l'apparition, Capri figée {stall} s : rien"),
            !answered(false) && !answered(true),
        );
    }
    check(
        "clic ou touche faits 0,9 s après, traités à 1,5 s : rien",
        open().answer_late("Autoriser", 0.9, 1.5).is_none(),
    );
    check("faits à 1,2 s, ils comptent", open().answer_late("Autoriser", 1.2, 1.5) == Some(Reply::Allow));
    check("fenêtre que macOS dit cachée : ni clic ni Espace", open().answer_unseen("Autoriser").is_none());
    for (ticked, when) in [(true, "au pas suivant"), (false, "avant le pas suivant")] {
        let answered = open().answer_once_moved("Autoriser", ticked);
        check(&format!("fenêtre déplacée par macOS, geste traité {when} : rien"), answered.is_none());
    }
    check(
        "au réveil de la machine, avant le pas suivant : rien",
        open().answer_on_waking("Autoriser").is_none(),
    );
    check("Capri figée 0,8 s une fois prête : rien", open().answer_while_stalled("Autoriser", 0.8).is_none());
    check(
        "figée 0,2 s : le geste compte",
        open().answer_while_stalled("Autoriser", 0.2) == Some(Reply::Allow),
    );

    // un fichier de code presque aussi long que ce que la bulle accepte
    let code: String = (0..1900).map(|n| format!("let x{n} = {n};\n")).collect();
    let write = |content: &str| ask("Write", "carnet", json!({ "file_path": "/a/b.rs", "content": content }));
    let long = bubble_of(&write(&code), 1, 0, None);
    let started = std::time::Instant::now();
    let window = BubbleWindow::for_shots(&long).expect("une bulle");
    let took = started.elapsed().as_secs_f64();
    check(
        &format!("la plus longue demande montrée se compose en {took:.2} s"),
        long.is_showable() && took < 1.0,
    );
    check("sans place à l'écran, elle n'est pas refaite à chaque essai", !window.is_recomposed(&long));
    check("mais une autre demande l'est", window.is_recomposed(&Bubble { id: 2, ..short.clone() }));
    let endless = bubble_of(&write(&"a\n".repeat(80_000)), 1, 0, None);
    check("80 000 lignes restent dans Claude", !endless.is_showable());
    failed
}

/// Deux commandes différentes ne donnent jamais la même image, où que la bulle coupe leurs lignes.
/// Rend le nombre d'échecs.
fn told_apart() -> usize {
    let image = |command: &str| {
        let window = BubbleWindow::for_shots(&bubble_of(&bash(command), 1, 0, None)).expect("une bulle");
        window.shoot(false).expect("un rendu")
    };
    // une espace à chaque place d'une ligne, dont celle où la bulle la coupe
    let mut pairs: Vec<(String, String)> = (30..75)
        .map(|n| {
            let start = format!("rm -rf ~/{}", "d".repeat(n - 9));
            (format!("{start}/vieux"), format!("{start} /vieux"))
        })
        .collect();
    let edge = "x".repeat(46);
    pairs.extend(
        [
            ("ls ; rm x".to_owned(), format!("ls{}; rm x", " ".repeat(2000))),
            (format!("{edge} "), edge.clone()),
            (format!("{edge}  y"), format!("{edge} y")),
            (format!("{edge}\ny"), format!("{edge}y")),
            ("echo a".to_owned(), "echo\ta".to_owned()),
            ("echo a".to_owned(), "echo·a".to_owned()),
            ("echo a".to_owned(), "echo\u{A0}a".to_owned()),
            ("cat pass".to_owned(), "cat p\u{430}ss".to_owned()),
            ("rm -rf x".to_owned(), "rm \u{2010}rf x".to_owned()),
            ("caf\u{e9}".to_owned(), "cafe\u{301}".to_owned()),
            ("↪ x".to_owned(), "  x".to_owned()),
        ]
        .map(|(one, two)| (one, two)),
    );
    let breaks = |command: &str| {
        BubbleWindow::for_shots(&bubble_of(&bash(command), 1, 0, None)).expect("une bulle").marked_breaks()
    };
    // les signes de typographie, avec ou sans numéro, et leurs voisins du clavier, à chaque place
    // autour de la coupure : aucun ne se prend pour un autre
    let middles = [
        "",
        " ",
        "-",
        "–",
        "—",
        "−",
        "'",
        "’",
        "‘",
        "...",
        "…",
        "->",
        "→",
        "a’a",
        "a'a",
        "a‘a",
        " — ",
        " - ",
        " – ",
        " … ",
        " ... ",
        " → ",
        " -> ",
        "\u{A0}—\u{A0}",
    ];
    let mut same = 0;
    let mut neighbours = 0;
    let mut alike = 0;
    for n in 43..49 {
        let start = "d".repeat(n);
        let images: Vec<_> = middles.iter().map(|middle| image(&format!("{start}{middle}/v"))).collect();
        for at in 0..images.len() {
            neighbours += at;
            alike += images[..at].iter().filter(|other| **other == images[at]).count();
        }
    }
    if (breaks("ls -la\nrm x"), breaks(&"x".repeat(120)), breaks(&" ".repeat(120))) == (0, 2, 2) {
        println!("ok     chaque ligne coupée par la bulle est signalée, pas celles de Claude");
    } else {
        println!("ÉCHEC  des coupures ne sont pas signalées");
        same += 1;
    }
    for (one, two) in &pairs {
        if image(one) == image(two) {
            println!("ÉCHEC  la même image pour {one:?} et {two:?}");
            same += 1;
        }
    }
    if alike == 0 {
        println!("ok     {neighbours} paires de signes de typographie et de clavier : jamais la même image");
    } else {
        println!("ÉCHEC  {alike} paires de signes de typographie ont la même image");
        same += 1;
    }
    if same == 0 {
        println!("ok     {} paires de commandes voisines : jamais la même image", pairs.len());
    }
    same
}

fn bash(command: &str) -> Ask {
    ask("Bash", "carnet", json!({ "command": command }))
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
    if let Some(typed) = window("autorisation-typographie") {
        let spoken = typed.spoken();
        let command = spoken.iter().find(|line| line.starts_with("AXTextArea")).cloned().unwrap_or_default();
        check(
            "VoiceOver dit le numéro d'un signe que seule sa couleur distingue, et les espaces",
            command.contains("Corriger l’⟦U+2019⟧affichage —⟦U+2014⟧ l’⟦U+2019⟧app")
                && !command.contains("⟦U+2019⟧⟦U+2019⟧"),
        );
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

fn ask(tool: &str, project: &str, input: Value) -> Ask {
    let entry = json!({
        "session_id": "exemple", "cwd": format!("/Users/exemple/dev/{project}"),
        "hook_event_name": "PermissionRequest", "tool_name": tool, "tool_input": input,
    });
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
            ask("Bash", "carnet", bash("git push origin main", "Pousser la branche principale")),
            0,
        ),
        (
            "autorisation-longue",
            ask("Bash", "carnet", bash(&long_command(), "Tester chaque module et ranger les rapports")),
            0,
        ),
        (
            "autorisation-typographie",
            ask(
                "Bash",
                "carnet",
                bash(
                    "git commit -m \"Corriger l’affichage — l’app s’ouvre… (‘cité’, 3–4)\"",
                    "Enregistrer la correction",
                ),
            ),
            0,
        ),
        (
            "autorisation-piegee",
            ask(
                "Bash",
                "carnet",
                bash(
                    "echo \"bonjour\"\u{200B}  # \u{202E}fr mr\u{202C}\nrm\u{A0}-rf ~/Documents",
                    "Dire bonjour",
                ),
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
            ),
            0,
        ),
        ("question-simple", ask("AskUserQuestion", "carnet", one(&format_question)), 0),
        ("question-multiple", ask("AskUserQuestion", "carnet", one(&checks_question)), 0),
        (
            "deux-questions",
            ask("AskUserQuestion", "carnet", json!({ "questions": [format_question, checks_question] })),
            0,
        ),
        (
            "plusieurs-demandes",
            ask("Bash", "boutique-en-ligne", bash("npm run migrate", "Appliquer les migrations")),
            2,
        ),
    ]
}
