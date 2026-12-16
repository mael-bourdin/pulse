//! Défis de l'administration en base (F6-R02 à F6-R06). Les contrôles de rôle (F6-R01) et
//! les appels HTTP arrivent avec les routes `/api/v1/admin`, une fois la session F1 en place.

use pulse_api::admin;
use pulse_api::error::AppError;
use pulse_api::seed;
use pulse_domain::admin::{ChallengeInput, ValidChallenge, validate_challenge};
use serde_json::json;
use sqlx::PgPool;

fn valid(body: serde_json::Value) -> ValidChallenge {
    let input: ChallengeInput = serde_json::from_value(body).unwrap();
    validate_challenge(input).unwrap()
}

fn printemps(status: &str) -> ValidChallenge {
    valid(json!({
        "title": "Hydratation de printemps",
        "category": "HYDRATATION",
        "description": "Boire 1,5 L d'eau par jour",
        "startDate": "2026-03-01",
        "endDate": "2026-03-31",
        "targetValue": 1.5,
        "unit": "L/jour",
        "status": status
    }))
}

async fn participation_statuses(pool: &PgPool, challenge_id: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT status::text FROM participations WHERE challenge_id = $1 ORDER BY participation_id",
    )
    .bind(challenge_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_03_consulter_defis(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let challenges = admin::list(&pool).await.unwrap();
    let ids: Vec<_> = challenges.iter().map(|c| c.challenge_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "chl-001", "chl-002", "chl-003", "chl-004", "chl-005", "chl-006"
        ]
    );

    // Exactement les champs de `Challenge` : ni `createdBy`, ni rien sur les participants (F6-R07).
    let first = serde_json::to_value(&challenges[0]).unwrap();
    let mut keys: Vec<_> = first.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "category",
            "challengeId",
            "description",
            "endDate",
            "startDate",
            "status",
            "targetValue",
            "title",
            "unit"
        ]
    );
    assert!(first["targetValue"].is_number());
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_04_creer_modifier(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let created = admin::create(&pool, &printemps("UPCOMING"), "adm-10001")
        .await
        .unwrap();
    assert_eq!(created.challenge_id, "chl-007");
    assert_eq!(created.status, "UPCOMING");
    assert_eq!(created.unit, "L/jour");
    let created_by: String =
        sqlx::query_scalar("SELECT created_by FROM challenges WHERE challenge_id = 'chl-007'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(created_by, "adm-10001");

    let mut changed = printemps("OPEN");
    changed.title = "Hydratation d'avril".into();
    let updated = admin::update(&pool, "chl-007", &changed).await.unwrap();
    assert_eq!(updated.title, "Hydratation d'avril");
    assert_eq!(updated.status, "OPEN");

    let next = admin::create(&pool, &printemps("OPEN"), "adm-10001")
        .await
        .unwrap();
    assert_eq!(next.challenge_id, "chl-008");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_06_modification_visible(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let mut changed = printemps("OPEN");
    changed.title = "10 000 pas, édition de février".into();
    admin::update(&pool, "chl-001", &changed).await.unwrap();
    // Même table pour l'admin et les utilisateurs : la consultation suivante voit le changement.
    let listed = admin::list(&pool).await.unwrap();
    assert_eq!(listed[0].title, "10 000 pas, édition de février");
}

#[sqlx::test(migrations = "../../migrations")]
async fn f6_r06_defi_closed_lecture_seule(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let before = admin::list(&pool).await.unwrap();
    let error = admin::update(&pool, "chl-004", &printemps("OPEN"))
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        AppError::InvalidState("Un défi terminé ne peut plus être modifié.")
    ));
    assert_eq!(admin::list(&pool).await.unwrap(), before);

    // Passer chl-001 à CLOSED ne touche pas aux participations.
    let participations = participation_statuses(&pool, "chl-001").await;
    admin::update(&pool, "chl-001", &printemps("CLOSED"))
        .await
        .unwrap();
    assert_eq!(
        participation_statuses(&pool, "chl-001").await,
        participations
    );
    assert!(participations.iter().all(|status| status == "ACTIVE"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn f6_r05_defi_inconnu_404(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let error = admin::update(&pool, "chl-999", &printemps("OPEN"))
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::NotFound));
}

#[test]
fn acc_adm_05_controles_champs_en_details() {
    let input: ChallengeInput = serde_json::from_value(json!({
        "title": " ",
        "category": "STRESS",
        "description": "D",
        "startDate": "2026-03-10",
        "endDate": "2026-03-01",
        "targetValue": 0,
        "unit": "min/jour",
        "status": "OPEN"
    }))
    .unwrap();
    let AppError::Validation(details) =
        admin::validation_error(validate_challenge(input).unwrap_err())
    else {
        panic!("VALIDATION_ERROR attendu");
    };
    let fields: Vec<_> = details.iter().map(|d| d.field.as_str()).collect();
    assert_eq!(fields, ["title", "endDate", "targetValue"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f6_r02_ordre_de_creation_au_dela_de_999(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    sqlx::query("SELECT setval('challenge_seq', 999)")
        .execute(&pool)
        .await
        .unwrap();
    admin::create(&pool, &printemps("OPEN"), "adm-10001")
        .await
        .unwrap();
    let ids: Vec<_> = admin::list(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|c| c.challenge_id)
        .collect();
    assert_eq!(ids.last().unwrap(), "chl-1000");
}
