//! `GET /api/v1/me/progress` (F5-R01 à R07), sur les données de HAC-DATA-001.

mod common;

use axum::Router;
use axum::http::StatusCode;
use common::{ALEX, LEA, SAMIRA, pulse, send};
use pulse_api::seed;
use serde_json::{Value, json};
use sqlx::PgPool;

const PATH: &str = "/api/v1/me/progress";

async fn seeded_app(pool: &PgPool) -> Router {
    seed::reset(pool).await.unwrap();
    pulse(pool.clone()).await
}

async fn progress(app: &Router, user: &str) -> Value {
    let (status, body) = send(app, Some(user), "GET", PATH, None).await;
    assert_eq!(status, StatusCode::OK);
    body
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_prog_02_synthese_d_alex(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let body = progress(&app, ALEX).await;

    assert_eq!(
        body["period"],
        json!({ "start": "2026-02-09", "end": "2026-02-15" })
    );
    let metrics = body["metrics"].as_array().unwrap();
    let got: Vec<_> = metrics
        .iter()
        .map(|m| (m["metricType"].as_str().unwrap(), m["value"].clone()))
        .collect();
    assert_eq!(
        got,
        [
            ("WEEKLY_ACTIVE_DAYS", json!(5.0)),
            ("STREAK_DAYS", json!(4.0)),
            ("WELLBEING_CHECKINS", Value::Null),
            ("HYDRATION_DAYS", Value::Null),
        ]
    );
    // Libellé et unité fixes, même sans donnée.
    assert_eq!(metrics[2]["label"], "Check-ins bien-être complétés");
    assert_eq!(metrics[2]["unit"], "check-ins");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_prog_04_compteurs_et_details_d_alex(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let body = progress(&app, ALEX).await;

    assert_eq!(body["goals"]["active"], 2);
    assert_eq!(body["goals"]["suspended"], 0);
    assert_eq!(body["goals"]["closed"], 1);
    let goals: Vec<_> = body["goals"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["goalId"].as_str().unwrap())
        .collect();
    assert_eq!(goals, ["goal-001", "goal-002"]);
    assert!(body["goals"]["items"][0]["progressPercent"].is_number());

    // Alex : part-001 ACTIVE ; part-006 (LEFT) et part-007 (COMPLETED) n'y figurent pas.
    assert_eq!(body["challenges"]["active"], 1);
    let items = body["challenges"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["challengeId"], "chl-001");
    assert_eq!(items[0]["myParticipation"]["progressValue"], json!(7800.0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_prog_04_compteurs_calcules_pas_lus_dans_les_metriques(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let body = progress(&app, SAMIRA).await;

    // met-004 annonce 2 défis actifs, ses participations ACTIVE en donnent 3 : PULSE affiche 3.
    assert_eq!(body["challenges"]["active"], 3);
    assert_eq!(body["challenges"]["items"].as_array().unwrap().len(), 3);
    assert_eq!(body["goals"]["active"], 2);
    assert_eq!(body["goals"]["suspended"], 1);
    // CHALLENGES_ACTIVE n'est jamais affiché comme indicateur (F5-R03).
    let types: Vec<_> = body["metrics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["metricType"].as_str().unwrap())
        .collect();
    assert_eq!(
        types,
        [
            "WEEKLY_ACTIVE_DAYS",
            "STREAK_DAYS",
            "WELLBEING_CHECKINS",
            "HYDRATION_DAYS"
        ]
    );
    assert_eq!(body["metrics"][2]["value"], json!(3.0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_prog_05_sans_donnee_200_avec_null_et_listes_vides(pool: PgPool) {
    let app = seeded_app(&pool).await;
    // Un compte actif qui n'a aucune ligne en base.
    let body = progress(&app, "usr-99999").await;

    assert_eq!(body["period"], Value::Null);
    let metrics = body["metrics"].as_array().unwrap();
    assert_eq!(metrics.len(), 4);
    assert!(metrics.iter().all(|m| m["value"].is_null()));
    assert_eq!(body["goals"]["items"], json!([]));
    assert_eq!(body["goals"]["active"], 0);
    assert_eq!(body["challenges"]["items"], json!([]));
    assert_eq!(body["challenges"]["active"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_prog_03_donnees_d_autrui_et_roles(pool: PgPool) {
    let app = seeded_app(&pool).await;
    // Pas de classement, de moyenne ni de nombre de participants (F5-R06).
    let body = progress(&app, ALEX).await;
    let keys: Vec<_> = body.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys.len(), 4, "{keys:?}");
    assert!(
        !body.to_string().contains("usr-10028"),
        "aucune donnée de Samira chez Alex"
    );

    let (status, body) = send(&app, None, "GET", PATH, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "UNAUTHENTICATED");
    let (status, body) = send(&app, Some(LEA), "GET", PATH, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "FORBIDDEN");
}
