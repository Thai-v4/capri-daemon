//! Le réglage « Timidité », côté fichiers.
//!
//! `shyness.json`, dans le dossier de Capri, ne dit qu'une chose : son niveau
//! (`{ "shyness": "farouche" }`, sous le nom de `capri_core::roam::Shyness::key`, qui ne change
//! jamais). Sans ce fichier, ou sans ce champ, elle est « Normale », le comportement d'avant le
//! réglage : une installation d'avant le réglage le garde, et une mise à jour ne touche pas au
//! dossier de Capri. Il ne contient rien d'autre. Il est lu au lancement sur tous les systèmes ;
//! seule la fenêtre de réglages l'écrit, et elle n'existe que sur macOS.

use std::path::Path;

use anyhow::{Context, Result, bail};
use capri_core::roam::Shyness;

use crate::brain_setup::read_text;

const SHYNESS_FILE: &str = "shyness.json";

/// Sa timidité. Sans fichier : « Normale ».
pub fn load(directory: &Path) -> Result<Shyness> {
    let file = directory.join(SHYNESS_FILE);
    let Some(text) = read_text(&file)? else { return Ok(Shyness::default()) };
    parse(&text).with_context(|| format!("réglage illisible ({})", file.display()))
}

/// Retient le niveau choisi dans la fenêtre de réglages.
#[cfg(any(target_os = "macos", windows, test))]
pub fn save(directory: &Path, shyness: Shyness) -> Result<std::path::PathBuf> {
    crate::brain_setup::write_file(
        directory,
        SHYNESS_FILE,
        &format!("{{\n  \"shyness\": \"{}\"\n}}\n", shyness.key()),
    )
}

/// Un objet JSON ; `shyness` absent vaut le défaut, un champ inconnu est ignoré, un niveau inconnu
/// est refusé (jamais deviné).
fn parse(text: &str) -> Result<Shyness> {
    let value: serde_json::Value = serde_json::from_str(text).context("ce n'est pas du JSON")?;
    let Some(object) = value.as_object() else { bail!("ce n'est pas un objet JSON") };
    match object.get("shyness") {
        None => Ok(Shyness::default()),
        Some(serde_json::Value::String(key)) => {
            Shyness::from_key(key).with_context(|| "« shyness » n'est ni aucune, ni normale, ni farouche")
        }
        Some(_) => bail!("« shyness » n'est pas un texte"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("capri-test-timidite-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        directory
    }

    #[test]
    fn she_is_normally_shy_by_default_and_the_level_chosen_is_remembered() {
        let directory = temporary("retenue");
        assert_eq!(load(&directory).expect("sans fichier"), Shyness::Normal, "par défaut");
        assert!(!directory.exists(), "lire n'écrit rien");
        for level in Shyness::ALL {
            let file = save(&directory, level).expect("écrit");
            assert_eq!(file, directory.join("shyness.json"));
            assert_eq!(
                std::fs::read_to_string(&file).expect("lu"),
                format!("{{\n  \"shyness\": \"{}\"\n}}\n", level.key())
            );
            assert_eq!(load(&directory).expect("relu"), level, "d'un lancement à l'autre");
        }
        std::fs::remove_dir_all(&directory).expect("nettoyé");
    }

    #[test]
    fn a_strange_file_is_said_not_guessed() {
        assert_eq!(parse("{}").expect("vide"), Shyness::Normal, "le défaut");
        assert_eq!(
            parse(r#"{"shyness": "aucune", "autre": 3}"#).expect("champ inconnu ignoré"),
            Shyness::Off
        );
        assert_eq!(parse(r#"{"shyness": "farouche"}"#).expect("lu"), Shyness::Wary);
        for text in [
            "",
            "\"farouche\"",
            "[]",
            r#"{"shyness": "Farouche"}"#,
            r#"{"shyness": 2}"#,
            r#"{"shyness": "timide"}"#,
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
