use serde::{Deserialize, Serialize};

use crate::goal::Category;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReminderFrequency {
    Quotidien,
    Hebdomadaire,
    Aucun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PreferredMoment {
    Matin,
    Midi,
    Soir,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    pub theme_prioritaire: Category,
    pub notifications: bool,
    pub frequence_rappel: ReminderFrequency,
    pub moment_prefere: PreferredMoment,
    pub participation_defis: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn alex() -> Value {
        json!({
            "themePrioritaire": "ACTIVITE",
            "notifications": true,
            "frequenceRappel": "QUOTIDIEN",
            "momentPrefere": "MATIN",
            "participationDefis": true
        })
    }

    fn parse(body: Value) -> Result<Preferences, serde_json::Error> {
        serde_json::from_value(body)
    }

    #[test]
    fn f2_r03_cinq_champs_acceptes() {
        assert_eq!(
            parse(alex()).unwrap(),
            Preferences {
                theme_prioritaire: Category::Activite,
                notifications: true,
                frequence_rappel: ReminderFrequency::Quotidien,
                moment_prefere: PreferredMoment::Matin,
                participation_defis: true,
            }
        );
        assert_eq!(
            serde_json::to_value(parse(alex()).unwrap()).unwrap(),
            alex()
        );
    }

    #[test]
    fn acc_pref_05_valeur_hors_liste_refusee() {
        for (field, value) in [
            ("themePrioritaire", json!("SPORT")),
            ("frequenceRappel", json!("MENSUEL")),
            ("momentPrefere", json!("NUIT")),
            ("themePrioritaire", json!("activite")),
            ("notifications", json!("true")),
            ("participationDefis", json!(1)),
        ] {
            let mut body = alex();
            body[field] = value;
            assert!(parse(body).is_err(), "{field}");
        }
    }

    #[test]
    fn f2_r04_champ_manquant_refuse() {
        for field in [
            "themePrioritaire",
            "notifications",
            "frequenceRappel",
            "momentPrefere",
            "participationDefis",
        ] {
            let mut body = alex();
            body.as_object_mut().unwrap().remove(field);
            assert!(parse(body).is_err(), "{field}");
        }
    }

    #[test]
    fn f2_r05_cle_inconnue_refusee() {
        for field in ["userId", "preferenceId", "updatedAt"] {
            let mut body = alex();
            body[field] = json!("usr-10028");
            assert!(parse(body).is_err(), "{field}");
        }
    }
}
