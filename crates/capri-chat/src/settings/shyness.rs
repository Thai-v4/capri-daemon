//! La rubrique « Timidité » : combien elle est timide quand elle guette (décidé par l'utilisateur
//! le 12 décembre 2026). Trois niveaux, ceux de `capri_core::roam::Shyness` ; « Normale » par
//! défaut, le comportement d'avant le réglage. Le niveau est écrit dans `shyness.json` du dossier
//! de Capri et vaut dès le pas suivant, sans relancer.

use capri_core::form::{Card, Control, FormEvent, Icon, Row, Tone};
use capri_core::roam::Shyness;

use super::{Effect, Outcome, Rubric};

pub const ID: &str = "shyness";

pub const LEVEL: &str = "shyness.level";
pub const ABOUT: &str = "shyness.about";
pub const NOTE: &str = "shyness.note";

pub const CARD_LEVEL: &str = "shyness.card.level";

/// Le nom d'un niveau dans la liste.
pub fn name(level: Shyness) -> &'static str {
    match level {
        Shyness::Off => "Aucune",
        Shyness::Normal => "Normale",
        Shyness::Wary => "Farouche",
    }
}

/// Ce que fait un niveau, en une phrase (ses nombres sont ceux de `capri_core::roam`, vérifiés par
/// un essai).
pub fn describe(level: Shyness) -> &'static str {
    match level {
        Shyness::Off => "Elle ne se retire jamais quand la souris approche.",
        Shyness::Normal => "Elle se retire deux fois de suite, puis se laisse approcher trois minutes.",
        Shyness::Wary => "Elle se retire trois fois de suite, puis se laisse approcher une minute.",
    }
}

pub struct ShynessRubric {
    /// `None` : pas encore lu. Illisible, elle est « Normale » (comme au lancement de l'app).
    level: Option<Result<Shyness, String>>,
    /// Choisi, en train d'être enregistré.
    pending: Option<Shyness>,
    /// Le dernier enregistrement a échoué, pour cette raison.
    failed: Option<String>,
}

impl ShynessRubric {
    pub fn new() -> Self {
        Self { level: None, pending: None, failed: None }
    }

    /// Le niveau affiché : celui qu'on enregistre, sinon celui qui vaut.
    fn shown(&self) -> Shyness {
        self.pending.unwrap_or_else(|| match &self.level {
            Some(Ok(level)) => *level,
            _ => Shyness::default(),
        })
    }
}

impl Default for ShynessRubric {
    fn default() -> Self {
        Self::new()
    }
}

impl Rubric for ShynessRubric {
    fn id(&self) -> &'static str {
        ID
    }

    fn title(&self) -> &'static str {
        "Timidité"
    }

    fn icon(&self) -> Icon {
        Icon::Eye
    }

    /// Son réglage illisible ou pas enregistré (mauvais) ; sinon aucune.
    fn badge(&self) -> Option<Tone> {
        (matches!(self.level, Some(Err(_))) || self.failed.is_some()).then_some(Tone::Bad)
    }

    fn cards(&self) -> Vec<Card> {
        let shown = self.shown();
        let options = Shyness::ALL.iter().map(|&level| name(level).to_owned()).collect();
        let selected = Shyness::ALL.iter().position(|&level| level == shown).unwrap_or_default();
        let mut rows = vec![
            Row::new(LEVEL, "Niveau", Control::Choice { options, selected, enabled: self.level.is_some() }),
            Row::new(ABOUT, "", Control::Note { text: describe(shown).to_owned(), tone: Tone::Quiet }),
        ];
        let note = match (&self.level, &self.failed) {
            (None, _) => Some((Tone::Busy, "Lecture de son réglage…".to_owned())),
            (_, Some(problem)) => Some((Tone::Bad, format!("Pas enregistré : {problem}"))),
            (Some(Err(problem)), None) => Some((Tone::Bad, format!("{problem} ; elle est « Normale »."))),
            (Some(Ok(_)), None) => None,
        };
        if let Some((tone, text)) = note {
            rows.push(Row::new(NOTE, "", Control::Note { text, tone }));
        }
        vec![Card::new(CARD_LEVEL, rows)]
    }

    fn open(&mut self) -> Vec<Effect> {
        vec![Effect::LoadShyness]
    }

    fn event(&mut self, event: FormEvent) -> Vec<Effect> {
        let FormEvent::Chose { id, index } = event else { return Vec::new() };
        if id != LEVEL || self.level.is_none() {
            return Vec::new();
        }
        let Some(&level) = Shyness::ALL.get(index) else { return Vec::new() };
        // déjà ce niveau, et lisible : rien à écrire
        if self.pending.is_none() && matches!(self.level, Some(Ok(current)) if current == level) {
            return Vec::new();
        }
        self.pending = Some(level);
        vec![Effect::SaveShyness(level)]
    }

    fn done(&mut self, outcome: Outcome) -> Vec<Effect> {
        match outcome {
            Outcome::ShynessLoaded(level) => {
                self.level = Some(level);
                self.pending = None;
                self.failed = None;
            }
            Outcome::ShynessSaved(Ok(level)) => {
                self.level = Some(Ok(level));
                self.pending = None;
                self.failed = None;
            }
            Outcome::ShynessSaved(Err(problem)) => {
                self.pending = None;
                self.failed = Some(problem);
            }
            _ => {}
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use capri_core::roam::{DODGES, TAME, WARY_DODGES, WARY_TAME};

    use super::*;
    use crate::settings::{Done, Settings};

    fn choice(rubric: &ShynessRubric) -> (Vec<String>, usize, bool) {
        let rows = rubric.rows();
        match &rows.iter().find(|row| row.id == LEVEL).expect("la liste").control {
            Control::Choice { options, selected, enabled } => (options.clone(), *selected, *enabled),
            other => panic!("{other:?}"),
        }
    }

    fn note(rubric: &ShynessRubric, id: &str) -> Option<(String, Tone)> {
        rubric.rows().into_iter().find(|row| row.id == id).map(|row| match row.control {
            Control::Note { text, tone } => (text, tone),
            other => panic!("{other:?}"),
        })
    }

    fn chose(index: usize) -> FormEvent {
        FormEvent::Chose { id: LEVEL.to_owned(), index }
    }

    #[test]
    fn its_sentences_say_the_numbers_of_her_rule() {
        // si une de ces valeurs change, la phrase de son niveau doit changer avec elle
        assert_eq!((DODGES, TAME), (2, 180.0));
        assert_eq!((WARY_DODGES, WARY_TAME), (3, 60.0));
        assert!(
            describe(Shyness::Normal).contains("deux fois")
                && describe(Shyness::Normal).contains("trois minutes")
        );
        assert!(
            describe(Shyness::Wary).contains("trois fois") && describe(Shyness::Wary).contains("une minute")
        );
        assert_eq!(Shyness::ALL.map(name), ["Aucune", "Normale", "Farouche"]);
    }

    #[test]
    fn it_reads_her_level_shows_it_and_writes_the_one_chosen() {
        let mut rubric = ShynessRubric::new();
        assert!(matches!(rubric.open()[..], [Effect::LoadShyness]));
        // pas encore lu : la liste attend, on le dit
        assert!(!choice(&rubric).2);
        assert_eq!(note(&rubric, NOTE).map(|(_, tone)| tone), Some(Tone::Busy));
        assert!(rubric.event(chose(2)).is_empty(), "rien d'écrit avant de l'avoir lu");

        rubric.done(Outcome::ShynessLoaded(Ok(Shyness::Normal)));
        assert_eq!(choice(&rubric), (vec!["Aucune".into(), "Normale".into(), "Farouche".into()], 1, true));
        assert_eq!(note(&rubric, ABOUT), Some((describe(Shyness::Normal).to_owned(), Tone::Quiet)));
        assert_eq!(note(&rubric, NOTE), None, "rien à dire de plus");
        assert_eq!(rubric.badge(), None);

        // le même : rien ; un autre : il est écrit, et montré tout de suite
        assert!(rubric.event(chose(1)).is_empty());
        assert!(rubric.event(FormEvent::Chose { id: "shyness.autre".to_owned(), index: 0 }).is_empty());
        assert!(rubric.event(chose(7)).is_empty(), "hors de la liste");
        assert!(matches!(rubric.event(chose(2))[..], [Effect::SaveShyness(Shyness::Wary)]));
        assert_eq!(choice(&rubric).1, 2);
        rubric.done(Outcome::ShynessSaved(Ok(Shyness::Wary)));
        assert_eq!(choice(&rubric).1, 2);
        assert_eq!(note(&rubric, ABOUT).map(|(text, _)| text), Some(describe(Shyness::Wary).to_owned()));
        assert!(matches!(rubric.event(chose(0))[..], [Effect::SaveShyness(Shyness::Off)]));
        rubric.done(Outcome::ShynessSaved(Ok(Shyness::Off)));
        assert_eq!(note(&rubric, ABOUT).map(|(text, _)| text), Some(describe(Shyness::Off).to_owned()));
    }

    #[test]
    fn a_level_not_written_is_said_and_the_one_in_force_comes_back() {
        let mut rubric = ShynessRubric::new();
        rubric.done(Outcome::ShynessLoaded(Ok(Shyness::Off)));
        assert!(matches!(rubric.event(chose(2))[..], [Effect::SaveShyness(Shyness::Wary)]));
        rubric.done(Outcome::ShynessSaved(Err("disque plein".to_owned())));
        assert_eq!(choice(&rubric).1, 0, "celle qui vaut");
        assert_eq!(note(&rubric, NOTE), Some(("Pas enregistré : disque plein".to_owned(), Tone::Bad)));
        assert_eq!(rubric.badge(), Some(Tone::Bad));
        // réessayé : écrit, la panne oubliée
        assert!(matches!(rubric.event(chose(2))[..], [Effect::SaveShyness(Shyness::Wary)]));
        rubric.done(Outcome::ShynessSaved(Ok(Shyness::Wary)));
        assert_eq!((note(&rubric, NOTE), rubric.badge()), (None, None));
    }

    #[test]
    fn an_unreadable_setting_counts_as_normal_and_can_be_written_over() {
        let mut rubric = ShynessRubric::new();
        rubric.done(Outcome::ShynessLoaded(Err("réglage illisible (shyness.json)".to_owned())));
        assert_eq!(choice(&rubric).1, 1, "« Normale », comme au lancement");
        assert!(choice(&rubric).2, "on peut en choisir un autre");
        let (text, tone) = note(&rubric, NOTE).expect("dit");
        assert_eq!(tone, Tone::Bad);
        assert!(text.contains("illisible") && text.contains("Normale"), "{text}");
        assert_eq!(rubric.badge(), Some(Tone::Bad));
        // même « Normale » : réécrite, pour remplacer le fichier illisible
        assert!(matches!(rubric.event(chose(1))[..], [Effect::SaveShyness(Shyness::Normal)]));
        rubric.done(Outcome::ShynessSaved(Ok(Shyness::Normal)));
        assert_eq!(rubric.badge(), None);
    }

    #[test]
    fn it_is_a_rubric_of_the_real_window() {
        let environment = crate::settings::Environment { keychain: None, tls: true, voice: true };
        let mut settings = Settings::new(&environment);
        assert!(
            settings
                .open()
                .iter()
                .any(|task| task.rubric == ID && matches!(task.effect, Effect::LoadShyness))
        );
        settings.done(Done { rubric: ID, outcome: Outcome::ShynessLoaded(Ok(Shyness::Wary)) });
        let tasks = settings.event(chose(0));
        assert!(matches!(
            tasks[..],
            [crate::settings::Task { rubric: ID, effect: Effect::SaveShyness(Shyness::Off) }]
        ));
        let form = settings.form();
        let section = form.sections.iter().find(|section| section.id == ID).expect("sa rubrique");
        assert_eq!((section.title.as_str(), section.icon), ("Timidité", Icon::Eye));
    }
}
