mod common;

use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use common::{ALEX, LEA, SAMIRA, pulse, send};
use pulse_api::seed;
use serde_json::{Value, json};
use sqlx::PgPool;

const PATH: &str = "/api/v1/me/preferences";

fn alex_data() -> Value {
    json!({
        "themePrioritaire": "ACTIVITE",
        "notifications": true,
        "frequenceRappel": "QUOTIDIEN",
        "momentPrefere": "MATIN",
        "participationDefis": true
    })
}

fn changed() -> Value {
    json!({
        "themePrioritaire": "SOMMEIL",
        "notifications": false,
        "frequenceRappel": "HEBDOMADAIRE",
        "momentPrefere": "SOIR",
        "participationDefis": false
    })
}

async fn seeded_app(pool: &PgPool) -> Router {
    seed::reset(pool).await.unwrap();
    pulse(pool.clone()).await
}

async fn read(app: &Router, user_id: &str) -> (StatusCode, Value) {
    send(app, Some(user_id), "GET", PATH, None).await
}

async fn save(app: &Router, user_id: &str, body: Value) -> (StatusCode, Value) {
    send(app, Some(user_id), "PUT", PATH, Some(body)).await
}

async fn preference_id(pool: &PgPool, user_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT preference_id FROM preferences WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_01_consulter_ses_preferences(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let (status, alex) = read(&app, ALEX).await;
    assert_eq!(status, StatusCode::OK);
    let (_, samira) = read(&app, SAMIRA).await;
    assert_eq!(samira["themePrioritaire"], "STRESS");
    assert_ne!(alex, samira);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_02_valeurs_initiales_data(pool: PgPool) {
    let app = seeded_app(&pool).await;

    assert_eq!(read(&app, ALEX).await, (StatusCode::OK, alex_data()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_03_modifier(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for (field, values) in [
        (
            "themePrioritaire",
            vec!["ACTIVITE", "SOMMEIL", "HYDRATATION", "STRESS", "NUTRITION"],
        ),
        (
            "frequenceRappel",
            vec!["QUOTIDIEN", "HEBDOMADAIRE", "AUCUN"],
        ),
        ("momentPrefere", vec!["MATIN", "MIDI", "SOIR"]),
    ] {
        for value in values {
            let mut body = alex_data();
            body[field] = json!(value);
            assert_eq!(
                save(&app, ALEX, body.clone()).await,
                (StatusCode::OK, body),
                "{field} = {value}"
            );
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_04_persistance(pool: PgPool) {
    let app = seeded_app(&pool).await;

    assert_eq!(
        save(&app, ALEX, changed()).await,
        (StatusCode::OK, changed())
    );

    let restarted = pulse(pool.clone()).await;
    assert_eq!(read(&restarted, ALEX).await, (StatusCode::OK, changed()));
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-001")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_05_valeur_hors_liste_refusee(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for (field, value) in [
        ("themePrioritaire", json!("SPORT")),
        ("frequenceRappel", json!("MENSUEL")),
        ("momentPrefere", json!("NUIT")),
        ("notifications", json!("true")),
        ("participationDefis", Value::Null),
    ] {
        let mut body = changed();
        body[field] = value;
        assert_refused(&app, body, field).await;

        let mut body = changed();
        body.as_object_mut().unwrap().remove(field);
        assert_refused(&app, body, field).await;
    }
}

async fn assert_refused(app: &Router, body: Value, field: &str) {
    let (status, error) = save(app, ALEX, body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{field}");
    assert_eq!(error["code"], "VALIDATION_ERROR", "{field}");
    assert_eq!(error["details"][0]["field"], field);
    assert_eq!(read(app, ALEX).await, (StatusCode::OK, alex_data()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_06_pas_d_autre_utilisateur(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (_, samira_before) = read(&app, SAMIRA).await;

    for (field, value) in [("userId", SAMIRA), ("preferenceId", "pref-002")] {
        let mut body = changed();
        body[field] = json!(value);
        assert_refused(&app, body, field).await;
    }
    save(&app, ALEX, changed()).await;

    assert_eq!(read(&app, SAMIRA).await, (StatusCode::OK, samira_before));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_sec_04_preferences_reservees_au_role_user(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for (method, body) in [("GET", None), ("PUT", Some(changed()))] {
        let (status, error) = send(&app, None, method, PATH, body.clone()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method}");
        assert_eq!(error["code"], "UNAUTHENTICATED");

        let (status, error) = send(&app, Some(LEA), method, PATH, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method}");
        assert_eq!(error["code"], "FORBIDDEN");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r07_sans_preferences(pool: PgPool) {
    let app = seeded_app(&pool).await;
    sqlx::query("DELETE FROM preferences WHERE user_id = $1")
        .bind(ALEX)
        .execute(&pool)
        .await
        .unwrap();

    let (status, error) = read(&app, ALEX).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error["code"], "NOT_FOUND");
    assert_eq!(preference_id(&pool, ALEX).await, None);

    assert_eq!(
        save(&app, ALEX, changed()).await,
        (StatusCode::OK, changed())
    );
    assert_eq!(read(&app, ALEX).await, (StatusCode::OK, changed()));
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-006")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r07_identifiant_au_dela_de_999(pool: PgPool) {
    let app = seeded_app(&pool).await;
    sqlx::query("DELETE FROM preferences WHERE user_id = $1")
        .bind(ALEX)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("SELECT setval('preference_seq', 999)")
        .execute(&pool)
        .await
        .unwrap();

    let (status, _) = save(&app, ALEX, changed()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-1000")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r07_deux_premieres_ecritures_simultanees(pool: PgPool) {
    let app = pulse(pool.clone()).await;
    let mut first = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO preferences (preference_id, user_id, theme_prioritaire, notifications, \
           frequence_rappel, moment_prefere, participation_defis) \
         VALUES ('pref-100', $1, 'ACTIVITE', true, 'QUOTIDIEN', 'MATIN', true)",
    )
    .bind(ALEX)
    .execute(&mut *first)
    .await
    .unwrap();

    let ((status, saved), ()) = tokio::join!(save(&app, ALEX, changed()), async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        first.commit().await.unwrap();
    });

    assert_eq!((status, saved), (StatusCode::OK, changed()));
    assert_eq!(read(&app, ALEX).await, (StatusCode::OK, changed()));
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-100")
    );
}
