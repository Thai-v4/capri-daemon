//! `capri settings shots <dossier>`, en version de débogage seulement : la vraie fenêtre de
//! réglages rendue en images PNG, pour la regarder sans l'écran de personne.
//!
//! Les formulaires viennent du vrai modèle (`capri_chat::settings`), nourri de faux réglages et
//! de faux résultats, comme le font ses essais : aucun fichier lu ni écrit (hors les images
//! rendues, dans le dossier donné), aucun trousseau, aucun réseau, aucune voix. La fenêtre est
//! construite mais **jamais montrée** ; chaque rubrique est rendue par la vue elle-même
//! (`SettingsWindow::shoot`), en clair et en sombre, et défilée jusqu'en bas quand sa page dépasse.
//! Ce que ce rendu ne montre pas : la barre de titre et ses boutons, l'ombre de la fenêtre, et ce
//! que laisse voir un matériau translucide (le bureau derrière la fenêtre).
//!
//! Rien n'est écrit au journal. Rend 0 si toutes les images ont été écrites, 1 sinon.
//!
//! **Jamais dans le dépôt** : ces images montrent son portrait, tiré de ses dessins, et ses images
//! ne sont jamais commitées. Un dossier de destination dans le dépôt (son chemin résolu, liens
//! compris, sous la racine connue à la compilation ; un dossier qui n'existe pas encore est résolu
//! par son plus proche parent qui existe) est refusé avant d'écrire quoi que ce soit
//! ([`outside_repository`]), ici comme pour les images de la répétition (`CAPRI_SETTINGS_SHOTS`).
//!
//! À relancer après tout changement de ce qui se voit dans la fenêtre de réglages (sa
//! présentation, ou les lignes d'une rubrique).

use std::path::{Component, Path, PathBuf};

use capri_chat::settings::{
    Done, Environment, HookChange, HookState, Outcome, Settings, StyleFile, brain, claude, shyness, voice,
};
use capri_chat::voice::{VoiceEffect, VoiceInfo, VoiceSettings};
use capri_chat::{Brain, KeyAccount, Provider};
use capri_claude::settings::{EVENTS, Status};
use capri_claude::style::StyleState;
use capri_core::form::{Form, FormEvent, Secret};
use capri_core::roam::Shyness;
use capri_platform::SettingsWindow;

use crate::settings_look;

pub fn run_cli(args: &[String]) -> i32 {
    match args {
        [action, folder] if action == "shots" => run(Path::new(folder)),
        _ => {
            eprintln!(
                "usage : capri settings shots <dossier>   la fenêtre de réglages rendue en images, sans la montrer"
            );
            2
        }
    }
}

/// Un état de la fenêtre à rendre : son nom de fichier, sa rubrique, et le formulaire (sans son
/// portrait ni sa couleur, que `run` ajoute comme la vraie fenêtre).
struct Shot {
    name: &'static str,
    section: &'static str,
    form: Form,
}

/// Ce dossier est-il hors du dépôt de Capri ? Sinon, la phrase qui dit pourquoi on n'y écrit pas.
pub fn outside_repository(folder: &Path) -> Result<(), String> {
    outside(folder, &Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn outside(folder: &Path, repository: &Path) -> Result<(), String> {
    // un dépôt qui n'est pas sur cette machine (le programme a été copié ailleurs) ne contient rien
    let Ok(repository) = repository.canonicalize() else { return Ok(()) };
    let resolved = resolve(folder)?;
    if resolved.starts_with(&repository) {
        return Err(format!(
            "refusé : {} est dans le dépôt de Capri ({}). Ces images montrent son portrait, tiré de ses \
             dessins, qui ne vont jamais dans le dépôt : donne un dossier ailleurs.",
            folder.display(),
            repository.display()
        ));
    }
    Ok(())
}

/// Le chemin absolu de ce dossier, liens compris : son plus proche parent qui existe, résolu par
/// le système, puis le reste du chemin (qui n'existe pas encore, donc sans lien) lu tel quel.
fn resolve(folder: &Path) -> Result<PathBuf, String> {
    let absolute = if folder.is_absolute() {
        folder.to_owned()
    } else {
        std::env::current_dir().map_err(|err| format!("le dossier courant : {err}"))?.join(folder)
    };
    let existing = absolute
        .ancestors()
        .find(|ancestor| ancestor.exists())
        .ok_or_else(|| format!("{} : aucun de ses parents n'existe", folder.display()))?;
    let mut resolved = existing.canonicalize().map_err(|err| format!("{} : {err}", existing.display()))?;
    let rest = absolute.strip_prefix(existing).map_err(|err| format!("{} : {err}", folder.display()))?;
    for component in rest.components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    Ok(resolved)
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
    // son portrait et sa couleur, comme la vraie fenêtre : ses images seulement, rien d'autre
    let portrait = settings_look::portrait();
    for shot in shots() {
        let form = settings_look::dress(shot.form, portrait.as_ref());
        let window = match SettingsWindow::for_shots(&form) {
            Ok(window) => window,
            Err(err) => {
                eprintln!("la fenêtre : {err}");
                return 1;
            }
        };
        let mut ends = vec![false];
        if window.scrolls(shot.section) {
            ends.push(true);
        }
        for end in ends {
            for dark in [false, true] {
                let name = format!(
                    "{}{}-{}.png",
                    shot.name,
                    if end { "-fin" } else { "" },
                    if dark { "sombre" } else { "clair" }
                );
                match window.shoot(shot.section, dark, end) {
                    Some(png) => match std::fs::write(folder.join(&name), png) {
                        Ok(()) => println!("{name}"),
                        Err(err) => {
                            eprintln!("{name} : {err}");
                            failed += 1;
                        }
                    },
                    None => {
                        eprintln!("{name} : rendu impossible");
                        failed += 1;
                    }
                }
            }
        }
    }
    i32::from(failed > 0)
}

/// Les réglages de la fenêtre, avec un trousseau, `https` et une voix, comme sur macOS.
fn settings() -> Settings {
    let environment =
        Environment { keychain: Some("le trousseau de session".to_owned()), tls: true, voice: true };
    let mut settings = Settings::new(&environment);
    // ce que la fenêtre relirait en s'ouvrant : rien n'est exécuté ici
    let _ = settings.open();
    settings
}

fn done(settings: &mut Settings, rubric: &'static str, outcome: Outcome) {
    let _ = settings.done(Done { rubric, outcome });
}

fn act(settings: &mut Settings, event: FormEvent) {
    let _ = settings.event(event);
}

fn brain_of(provider: Provider, model: &str) -> Brain {
    Brain::new(provider, None, model).expect("un cerveau d'exemple")
}

/// Des noms de modèles d'exemple, pour une liste reçue.
fn models(count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("exemple/modele-{n:02}")).collect()
}

fn provider_index(provider: Provider) -> usize {
    1 + Provider::ALL.iter().position(|&known| known == provider).unwrap_or_default()
}

/// Les voix françaises d'exemple (des voix du système, pas celles de cette machine).
fn voices() -> Vec<VoiceInfo> {
    let voice = |id: &str, name: &str, language: &str, quality: u8| VoiceInfo {
        id: id.to_owned(),
        name: name.to_owned(),
        language: language.to_owned(),
        quality,
        female: true,
    };
    vec![
        voice("exemple.audrey", "Audrey", "fr-FR", 3),
        voice("exemple.amelie", "Amélie", "fr-CA", 2),
        voice("exemple.thomas", "Thomas", "fr-FR", 1),
    ]
}

const SETTINGS_FILE: &str = "/Users/exemple/.claude/settings.json";
const STYLE_FILE: &str = "/Users/exemple/.claude/output-styles/capri.md";
const SHYNESS_FILE: &str = "/Users/exemple/Library/Application Support/Capri/shyness.json";

fn hook(installed: bool) -> HookState {
    let events = if installed { EVENTS.iter().map(|e| (*e).to_owned()).collect() } else { Vec::new() };
    let commands = if installed {
        vec!["/Applications/Capri.app/Contents/MacOS/capri-hook".to_owned()]
    } else {
        Vec::new()
    };
    HookState {
        file: SETTINGS_FILE.to_owned(),
        status: Status { events, commands, all_hooks_disabled: false, answers: false },
        missing_binary: false,
    }
}

fn claude_loaded(settings: &mut Settings, installed: bool, mirror: bool, style: StyleState) {
    done(
        settings,
        claude::ID,
        Outcome::ClaudeLoaded {
            hook: Ok(hook(installed)),
            mirror: Ok(mirror),
            style: Ok(StyleFile { file: STYLE_FILE.to_owned(), state: style }),
            answers: Ok(false),
        },
    );
}

fn voice_loaded(settings: &mut Settings, loaded: VoiceSettings) {
    done(settings, voice::ID, Outcome::VoiceLoaded { settings: Ok(loaded), voices: voices() });
}

/// Les états à rendre.
fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    let mut shot =
        |name, section, settings: Settings| shots.push(Shot { name, section, form: settings.form() });

    // Cerveau : aucun
    let mut s = settings();
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(None)));
    shot("cerveau-aucun", brain::ID, s);

    // Cerveau : un modèle local (Ollama), sa liste reçue d'elle-même
    let mut s = settings();
    let local = brain_of(Provider::Ollama, "exemple/modele-02");
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(Some(local.clone()))));
    let endpoint = local.endpoint().clone();
    done(
        &mut s,
        brain::ID,
        Outcome::ModelsListed {
            provider: Provider::Ollama,
            endpoint: endpoint.clone(),
            result: Ok(models(4)),
        },
    );
    shot("cerveau-ollama", brain::ID, s);

    // Cerveau : le même, essayé (« Essayer », et sa réponse)
    let mut s = settings();
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(Some(local.clone()))));
    done(
        &mut s,
        brain::ID,
        Outcome::ModelsListed { provider: Provider::Ollama, endpoint, result: Ok(models(4)) },
    );
    act(&mut s, FormEvent::Pressed { id: brain::TALK.to_owned(), secret: None });
    done(
        &mut s,
        brain::ID,
        Outcome::TalkPiece {
            brain: local.clone(),
            text: "Une réponse d'exemple, de deux phrases. Elle passe à la ligne quand elle est trop longue \
                   pour la largeur de la fenêtre."
                .to_owned(),
        },
    );
    done(&mut s, brain::ID, Outcome::Talked { brain: local, result: Ok(1.4) });
    shot("cerveau-essai", brain::ID, s);

    // Cerveau : un fournisseur à clé, la clé rangée, une longue liste (avec sa recherche)
    let mut s = settings();
    let keyed = brain_of(Provider::OpenRouter, "exemple/modele-07");
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(Some(keyed.clone()))));
    let account = KeyAccount::new(Provider::OpenRouter, keyed.endpoint());
    done(&mut s, brain::ID, Outcome::KeyChecked { account, present: Ok(true), legacy: false });
    act(&mut s, FormEvent::Pressed { id: brain::MODELS_ASK.to_owned(), secret: None });
    done(
        &mut s,
        brain::ID,
        Outcome::ModelsListed {
            provider: Provider::OpenRouter,
            endpoint: keyed.endpoint().clone(),
            result: Ok(models(48)),
        },
    );
    shot("cerveau-cle-rangee", brain::ID, s);

    // Cerveau : un fournisseur qui exige une clé, choisi dans la liste, sans clé
    let mut s = settings();
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(None)));
    act(
        &mut s,
        FormEvent::Chose { id: brain::PROVIDER.to_owned(), index: provider_index(Provider::Anthropic) },
    );
    let anthropic = brain_of(Provider::Anthropic, "exemple");
    let account = KeyAccount::new(Provider::Anthropic, anthropic.endpoint());
    done(&mut s, brain::ID, Outcome::KeyChecked { account, present: Ok(false), legacy: false });
    shot("cerveau-cle-absente", brain::ID, s);

    // Cerveau : une erreur affichée (ce qui a été collé n'est pas une clé)
    let mut s = settings();
    done(&mut s, brain::ID, Outcome::BrainLoaded(Ok(None)));
    act(
        &mut s,
        FormEvent::Chose { id: brain::PROVIDER.to_owned(), index: provider_index(Provider::Anthropic) },
    );
    let account = KeyAccount::new(Provider::Anthropic, anthropic.endpoint());
    done(&mut s, brain::ID, Outcome::KeyChecked { account, present: Ok(false), legacy: false });
    act(
        &mut s,
        FormEvent::Pressed {
            id: brain::KEY_SAVE.to_owned(),
            secret: Some(Secret::new("pas une clé".to_owned())),
        },
    );
    shot("cerveau-erreur", brain::ID, s);

    // Voix : désactivée
    let mut s = settings();
    voice_loaded(&mut s, VoiceSettings::default());
    shot("voix-desactivee", voice::ID, s);

    // Voix : activée, avec un effet, juste enregistrée
    let mut s = settings();
    let on = VoiceSettings { enabled: true, ..VoiceSettings::default() };
    voice_loaded(&mut s, on.clone());
    let effect = VoiceEffect::ALL.iter().copied().find(|&effect| effect != VoiceEffect::Natural);
    let with_effect = VoiceSettings { effect: effect.unwrap_or(VoiceEffect::Natural), ..on };
    done(&mut s, voice::ID, Outcome::VoiceSaved(Ok(with_effect)));
    shot("voix-effet", voice::ID, s);

    // Claude Code : débranché, style absent, miroir décoché
    let mut s = settings();
    claude_loaded(&mut s, false, false, StyleState::Absent);
    shot("claude-debranche", claude::ID, s);

    // Claude Code : branché à l'instant, style installé, miroir coché
    let mut s = settings();
    claude_loaded(&mut s, false, false, StyleState::Ours { current: true });
    act(&mut s, FormEvent::Pressed { id: claude::PLUG.to_owned(), secret: None });
    done(
        &mut s,
        claude::ID,
        Outcome::HookChanged {
            plug: true,
            result: Ok(HookChange {
                state: hook(true),
                changed: true,
                backup: Some(format!("{SETTINGS_FILE}.capri-sauvegarde-exemple")),
            }),
        },
    );
    act(&mut s, FormEvent::Toggled { id: claude::MIRROR.to_owned(), checked: true });
    done(&mut s, claude::ID, Outcome::MirrorSaved(Ok(true)));
    shot("claude-branche", claude::ID, s);

    // Claude Code : répondre depuis Capri, activé à l'instant
    let mut s = settings();
    claude_loaded(&mut s, true, false, StyleState::Absent);
    act(&mut s, FormEvent::Toggled { id: claude::ANSWERS.to_owned(), checked: true });
    done(
        &mut s,
        claude::ID,
        Outcome::AnswersSaved(Ok((true, HookChange { state: hook(true), changed: true, backup: None }))),
    );
    shot("claude-repondre", claude::ID, s);

    // Claude Code : répondre depuis Capri, activé, mais une autre Capri écoute déjà
    let mut s = settings();
    claude_loaded(&mut s, true, false, StyleState::Absent);
    act(&mut s, FormEvent::Toggled { id: claude::ANSWERS.to_owned(), checked: true });
    done(
        &mut s,
        claude::ID,
        Outcome::AnswersSaved(Ok((true, HookChange { state: hook(true), changed: true, backup: None }))),
    );
    done(&mut s, claude::ID, Outcome::AnswersRunning(capri_claude::answer::Running::AlreadyListening));
    shot("claude-repondre-pas-demarree", claude::ID, s);

    // Timidité : normale, telle qu'à la première ouverture
    let mut s = settings();
    done(&mut s, shyness::ID, Outcome::ShynessLoaded(Ok(Shyness::Normal)));
    shot("timidite-normale", shyness::ID, s);

    // Timidité : farouche, juste choisie
    let mut s = settings();
    done(&mut s, shyness::ID, Outcome::ShynessLoaded(Ok(Shyness::Normal)));
    act(&mut s, FormEvent::Chose { id: shyness::LEVEL.to_owned(), index: 2 });
    done(&mut s, shyness::ID, Outcome::ShynessSaved(Ok(Shyness::Wary)));
    shot("timidite-farouche", shyness::ID, s);

    // Timidité : aucune
    let mut s = settings();
    done(&mut s, shyness::ID, Outcome::ShynessLoaded(Ok(Shyness::Off)));
    shot("timidite-aucune", shyness::ID, s);

    // Timidité : son réglage illisible
    let mut s = settings();
    done(&mut s, shyness::ID, Outcome::ShynessLoaded(Err(format!("réglage illisible ({SHYNESS_FILE})"))));
    shot("timidite-illisible", shyness::ID, s);

    shots
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier d'essai à elle, vide.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("capri-shots-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("un dossier d'essai");
        dir
    }

    #[test]
    fn a_folder_inside_the_repository_is_refused_even_before_it_exists() {
        let root = scratch("refus");
        let repository = root.join("depot");
        std::fs::create_dir_all(repository.join("crates")).expect("le faux dépôt");
        for inside in [
            repository.clone(),
            repository.join("crates"),
            repository.join("pas/encore/la"),
            root.join("ailleurs/../depot/images"),
            repository.join("crates/./images"),
        ] {
            let refused =
                outside(&inside, &repository).expect_err(&format!("{} est dans le dépôt", inside.display()));
            assert!(refused.contains("refusé") && refused.contains("dépôt"), "{refused}");
            assert!(
                !inside.exists() || inside == repository || inside.ends_with("crates"),
                "rien n'est créé"
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_outside_the_repository_is_accepted() {
        let root = scratch("ailleurs");
        let repository = root.join("depot");
        std::fs::create_dir_all(&repository).expect("le faux dépôt");
        for outside_it in
            [root.join("images"), root.join("depot-voisin/images"), repository.join("x/../../images")]
        {
            assert_eq!(outside(&outside_it, &repository), Ok(()), "{}", outside_it.display());
        }
        // le vrai dépôt : le dossier temporaire du système n'en est pas
        assert_eq!(outside_repository(&root.join("rendus")), Ok(()));
        // et un dossier sous sa racine, si : `target/` en est
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/rendus-refuses");
        assert!(outside_repository(&target).is_err());
        assert!(!target.exists(), "rien n'est créé");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Un lien vers le dépôt, placé hors de lui, ne le contourne pas.
    #[cfg(unix)]
    #[test]
    fn a_link_into_the_repository_is_refused() {
        let root = scratch("lien");
        let repository = root.join("depot");
        std::fs::create_dir_all(&repository).expect("le faux dépôt");
        std::os::unix::fs::symlink(&repository, root.join("raccourci")).expect("un lien");
        assert!(outside(&root.join("raccourci/images"), &repository).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
