//! Contenus éditoriaux gérés par l'administration fonctionnelle (F6-R08, SHOULD).
//!
//! Comme pour les défis, les clés inconnues et les valeurs hors énumération sont refusées au
//! décodage JSON (F6-R04). Ce module vérifie le titre et calcule les dates de publication.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::admin::FieldIssue;
use crate::goal::Category;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContentType {
    Article,
    Fiche,
    Conseil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContentStatus {
    Draft,
    Published,
}

/// Corps de `POST /admin/contents` et `PUT /admin/contents/{id}` (F6-R08).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentInput {
    pub title: String,
    #[serde(rename = "type")]
    pub content_type: ContentType,
    pub category: Category,
    pub status: ContentStatus,
}

/// Contenu prêt à être enregistré : titre sans espaces superflus.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidContent {
    pub title: String,
    pub content_type: ContentType,
    pub category: Category,
    pub status: ContentStatus,
}

/// Vérifie un contenu à créer ou à modifier : `title` de 1 à 160 caractères (F6-R08).
pub fn validate_content(input: ContentInput) -> Result<ValidContent, Vec<FieldIssue>> {
    let title = input.title.trim().to_string();
    if !(1..=160).contains(&title.chars().count()) {
        return Err(vec![FieldIssue {
            field: "title",
            message: "Le titre doit contenir entre 1 et 160 caractères.",
        }]);
    }
    Ok(ValidContent {
        title,
        content_type: input.content_type,
        category: input.category,
        status: input.status,
    })
}

/// `publishedAt` après enregistrement (F6-R08, RG-ADM-05) : passer à PUBLISHED renseigne la
/// date du jour si elle était vide, repasser à DRAFT la remet à `null`.
pub fn published_at(
    status: ContentStatus,
    previous: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<NaiveDate> {
    match status {
        ContentStatus::Draft => None,
        ContentStatus::Published => Some(previous.unwrap_or(today)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 2, d).unwrap()
    }

    fn input(title: &str) -> ContentInput {
        serde_json::from_value(json!({
            "title": title, "type": "FICHE", "category": "STRESS", "status": "DRAFT"
        }))
        .unwrap()
    }

    #[test]
    fn f6_r08_titre_de_1_a_160_caracteres() {
        assert_eq!(
            validate_content(input("  Respirer  ")).unwrap().title,
            "Respirer"
        );
        assert!(validate_content(input(&"é".repeat(160))).is_ok());
        for title in ["   ", &"é".repeat(161)] {
            let issues = validate_content(input(title)).unwrap_err();
            assert_eq!(issues[0].field, "title");
        }
    }

    #[test]
    fn f6_r08_cles_et_valeurs_inconnues_refusees() {
        let extra = json!({
            "title": "T", "type": "FICHE", "category": "STRESS", "status": "DRAFT", "authorId": "x"
        });
        assert!(serde_json::from_value::<ContentInput>(extra).is_err());
        let video =
            json!({ "title": "T", "type": "VIDEO", "category": "STRESS", "status": "DRAFT" });
        assert!(serde_json::from_value::<ContentInput>(video).is_err());
    }

    #[test]
    fn f6_r08_date_de_publication() {
        // Brouillon publié : date du jour.
        assert_eq!(
            published_at(ContentStatus::Published, None, day(15)),
            Some(day(15))
        );
        // Déjà publié : la date d'origine reste.
        assert_eq!(
            published_at(ContentStatus::Published, Some(day(1)), day(15)),
            Some(day(1))
        );
        // Repassé en brouillon : plus de date.
        assert_eq!(
            published_at(ContentStatus::Draft, Some(day(1)), day(15)),
            None
        );
    }
}
