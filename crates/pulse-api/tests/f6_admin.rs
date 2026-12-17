//! Administration des défis (F6) : accès en base, puis routes `/api/v1/admin/challenges`
//! derrière la session et le rôle FUNCTIONAL_ADMIN (F6-R01).

mod common;

use axum::http::StatusCode;
use common::{ALEX, LEA, SAMIRA, pulse, send};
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

// --- Routes /api/v1/admin/challenges ---

const CHALLENGES: &str = "/api/v1/admin/challenges";

fn body(status: &str) -> serde_json::Value {
    json!({
        "title": "Hydratation de printemps",
        "category": "HYDRATATION",
        "description": "Boire 1,5 L d'eau par jour",
        "startDate": "2026-03-01",
        "endDate": "2026-03-31",
        "targetValue": 1.5,
        "unit": "L/jour",
        "status": status
    })
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM challenges")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_01_reserve_admin(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    let (status, listed) = send(&app, Some(LEA), "GET", CHALLENGES, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed.as_array().unwrap().len(), 6);

    let (status, created) = send(&app, Some(LEA), "POST", CHALLENGES, Some(body("UPCOMING"))).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["challengeId"], "chl-007");
    assert_eq!(created["targetValue"], 1.5);
    assert!(created.get("createdBy").is_none());
    let created_by: String =
        sqlx::query_scalar("SELECT created_by FROM challenges WHERE challenge_id = 'chl-007'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(created_by, LEA);

    let path = format!("{CHALLENGES}/chl-007");
    let (status, updated) = send(&app, Some(LEA), "PUT", &path, Some(body("OPEN"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["status"], "OPEN");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_02_user_refuse(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;
    let before = admin::list(&pool).await.unwrap();
    let put = format!("{CHALLENGES}/chl-001");

    for user in [ALEX, SAMIRA] {
        for (method, path, payload) in [
            ("GET", CHALLENGES, None),
            ("POST", CHALLENGES, Some(body("OPEN"))),
            ("PUT", put.as_str(), Some(body("CLOSED"))),
        ] {
            let (status, error) = send(&app, Some(user), method, path, payload).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{user} {method} {path}");
            assert_eq!(error["code"], "FORBIDDEN");
        }
    }
    let (status, error) = send(&app, None, "GET", CHALLENGES, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error["code"], "UNAUTHENTICATED");
    assert_eq!(admin::list(&pool).await.unwrap(), before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_05_refus_http_rien_enregistre(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    let mut invalid = body("OPEN");
    invalid["endDate"] = json!("2026-02-01");
    invalid["targetValue"] = json!(0.001);
    let (status, error) = send(&app, Some(LEA), "POST", CHALLENGES, Some(invalid)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["code"], "VALIDATION_ERROR");
    let fields: Vec<_> = error["details"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["field"].as_str().unwrap())
        .collect();
    assert_eq!(fields, ["endDate", "targetValue"]);

    // `createdBy` ne se choisit pas : clé inconnue (F6-R03, F6-R04).
    let mut forged = body("OPEN");
    forged["createdBy"] = json!("usr-10027");
    let (status, error) = send(&app, Some(LEA), "POST", CHALLENGES, Some(forged)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["details"][0]["field"], "createdBy");

    let (status, _) = send(&app, Some(LEA), "POST", CHALLENGES, Some(body("ARCHIVED"))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(count(&pool).await, 6);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f6_r06_put_defi_closed_409(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    let path = format!("{CHALLENGES}/chl-004");
    let (status, error) = send(&app, Some(LEA), "PUT", &path, Some(body("OPEN"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        error,
        json!({ "code": "INVALID_STATE", "message": "Un défi terminé ne peut plus être modifié." })
    );

    let path = format!("{CHALLENGES}/chl-999");
    let (status, error) = send(&app, Some(LEA), "PUT", &path, Some(body("OPEN"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error["code"], "NOT_FOUND");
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

// --- Contenus /api/v1/admin/contents (F6-R08, SHOULD) ---

const CONTENTS: &str = "/api/v1/admin/contents";

fn content(status: &str) -> serde_json::Value {
    json!({ "title": "Marcher après le déjeuner", "type": "CONSEIL", "category": "ACTIVITE", "status": status })
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_adm_07_contenus(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    let (status, listed) = send(&app, Some(LEA), "GET", CONTENTS, None).await;
    assert_eq!(status, StatusCode::OK);
    let count = listed.as_array().unwrap().len();
    assert!(count >= 5);
    assert!(listed[0].get("authorId").is_none());

    // Création en brouillon : pas de date de publication, `updatedAt` = date du jour.
    let (status, created) = send(&app, Some(LEA), "POST", CONTENTS, Some(content("DRAFT"))).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["contentId"].as_str().unwrap().to_string();
    assert_eq!(id, format!("cnt-{:03}", count + 1));
    assert_eq!(created["type"], "CONSEIL");
    assert_eq!(created["publishedAt"], serde_json::Value::Null);
    assert_eq!(created["updatedAt"], "2026-02-15");
    let author: String = sqlx::query_scalar("SELECT author_id FROM contents WHERE content_id = $1")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(author, LEA);

    // Publication : date du jour. Repassage en brouillon : plus de date.
    let path = format!("{CONTENTS}/{id}");
    let (status, published) = send(&app, Some(LEA), "PUT", &path, Some(content("PUBLISHED"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(published["publishedAt"], "2026-02-15");
    let (_, draft) = send(&app, Some(LEA), "PUT", &path, Some(content("DRAFT"))).await;
    assert_eq!(draft["publishedAt"], serde_json::Value::Null);

    // Un contenu déjà publié garde sa date d'origine.
    let (_, kept) = send(
        &app,
        Some(LEA),
        "PUT",
        &format!("{CONTENTS}/cnt-001"),
        Some(content("PUBLISHED")),
    )
    .await;
    assert_eq!(kept["publishedAt"], "2026-01-05");
    assert_eq!(kept["updatedAt"], "2026-02-15");
}

#[sqlx::test(migrations = "../../migrations")]
async fn f6_r08_contenus_refus(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    // USER refusé en lecture comme en écriture, et rien n'est écrit (F6-R01).
    let before = pulse_api::content::list(&pool).await.unwrap();
    let put = format!("{CONTENTS}/cnt-001");
    for (method, path, payload) in [
        ("GET", CONTENTS, None),
        ("POST", CONTENTS, Some(content("PUBLISHED"))),
        ("PUT", put.as_str(), Some(content("DRAFT"))),
    ] {
        let (status, error) = send(&app, Some(ALEX), method, path, payload).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}");
        assert_eq!(error["code"], "FORBIDDEN");
    }
    assert_eq!(pulse_api::content::list(&pool).await.unwrap(), before);

    let mut empty = content("DRAFT");
    empty["title"] = json!("  ");
    let (status, error) = send(&app, Some(LEA), "POST", CONTENTS, Some(empty)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["details"][0]["field"], "title");

    let (status, _) = send(
        &app,
        Some(LEA),
        "PUT",
        &format!("{CONTENTS}/cnt-999"),
        Some(content("DRAFT")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// --- Confidentialité de l'administration (F6-R07, ACC-GEN-07) ---

/// Lignes de code d'un module, sans les commentaires (qui citent les tables interdites).
fn code_of(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Garde-fou seulement : il repère un nom de table écrit en toutes lettres dans le SQL, pas
/// une requête construite autrement. La preuve de F6-R07 est le test d'intégration
/// `acc_gen_07_admin_sans_donnees_individuelles` ci-dessous.
#[test]
fn f6_r07_admin_ne_lit_aucune_table_personnelle() {
    for (module, source) in [
        ("admin.rs", include_str!("../src/admin.rs")),
        ("content.rs", include_str!("../src/content.rs")),
    ] {
        let code = code_of(source);
        for table in ["preferences", "goals", "participations", "metrics"] {
            assert!(!code.contains(table), "{module} cite la table {table}");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_gen_07_admin_sans_donnees_individuelles(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let app = pulse(pool.clone()).await;

    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let (_, challenges) = send(&app, Some(LEA), "GET", CHALLENGES, None).await;
    for challenge in challenges.as_array().unwrap() {
        assert_eq!(
            keys(challenge),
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
    }
    let (_, contents) = send(&app, Some(LEA), "GET", CONTENTS, None).await;
    for content in contents.as_array().unwrap() {
        assert_eq!(
            keys(content),
            [
                "category",
                "contentId",
                "publishedAt",
                "status",
                "title",
                "type",
                "updatedAt"
            ]
        );
    }

    // Passer un défi à CLOSED ne touche à aucune participation (F6-R05, F6-R07).
    let before = participation_statuses(&pool, "chl-001").await;
    let (status, _) = send(
        &app,
        Some(LEA),
        "PUT",
        &format!("{CHALLENGES}/chl-001"),
        Some(body("CLOSED")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(participation_statuses(&pool, "chl-001").await, before);
}
