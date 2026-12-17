//! Routes `/api/v1/me/challenges` (F4-R01 à R11) : session, rôle, codes et messages d'erreur.
//! Les règles elles-mêmes sont testées dans `f4_challenges.rs`.

mod common;

use axum::Router;
use axum::http::StatusCode;
use common::{ALEX, LEA, SAMIRA, pulse, send};
use pulse_api::seed;
use serde_json::{Value, json};
use sqlx::PgPool;

const PATH: &str = "/api/v1/me/challenges";

async fn seeded_app(pool: &PgPool) -> Router {
    seed::reset(pool).await.unwrap();
    pulse(pool.clone()).await
}

async fn call(app: &Router, user: &str, method: &str, suffix: &str) -> (StatusCode, Value) {
    send(app, Some(user), method, &format!("{PATH}{suffix}"), None).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_01_liste_des_6_defis(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = call(&app, ALEX, "GET", "").await;
    assert_eq!(status, StatusCode::OK);
    let list = body.as_array().unwrap();
    assert_eq!(list.len(), 6);
    assert_eq!(list[0]["challengeId"], "chl-001");
    assert_eq!(list[0]["canJoin"], false);
    assert_eq!(list[0]["myParticipation"]["status"], "ACTIVE");
    assert_eq!(list[0]["targetValue"], json!(10000.0));
    // Aucun identifiant de participation ni d'utilisateur dans la réponse (F4-R09).
    assert!(list[0]["myParticipation"].get("participationId").is_none());
    assert!(list[0].get("createdBy").is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_02_statuts_distingues(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = call(&app, ALEX, "GET", "").await;
    assert_eq!(status, StatusCode::OK);
    let statuses: Vec<_> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["challengeId"].as_str().unwrap(),
                c["status"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        statuses,
        [
            ("chl-001", "OPEN"),
            ("chl-002", "OPEN"),
            ("chl-003", "UPCOMING"),
            ("chl-004", "CLOSED"),
            ("chl-005", "OPEN"),
            ("chl-006", "UPCOMING"),
        ]
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_gen_07_defis_sans_session_ni_role(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = send(&app, None, "GET", PATH, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "UNAUTHENTICATED");

    // Un administrateur n'a pas d'espace personnel : 403 sur chaque route (F1-R28).
    for (method, suffix) in [
        ("GET", ""),
        ("GET", "/chl-001"),
        ("POST", "/chl-005/join"),
        ("POST", "/chl-001/leave"),
    ] {
        let (status, body) = call(&app, LEA, method, suffix).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {suffix}");
        assert_eq!(body["code"], "FORBIDDEN");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_03_rejoindre_puis_deja_inscrit(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = call(&app, ALEX, "POST", "/chl-005/join").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["challengeId"], "chl-005");
    assert_eq!(body["canJoin"], false);
    assert_eq!(body["myParticipation"]["status"], "ACTIVE");
    assert_eq!(body["myParticipation"]["progressValue"], json!(0.0));
    assert_eq!(body["myParticipation"]["joinedAt"], "2026-02-15");

    let (status, body) = call(&app, ALEX, "POST", "/chl-005/join").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "ALREADY_JOINED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_06_closed_et_upcoming_refuses_avec_leur_message(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = call(&app, ALEX, "POST", "/chl-004/join").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "CHALLENGE_NOT_JOINABLE");
    assert_eq!(
        body["message"],
        "Ce défi est terminé : il n'est plus possible de le rejoindre."
    );

    let (status, body) = call(&app, ALEX, "POST", "/chl-003/join").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "CHALLENGE_NOT_JOINABLE");
    assert_eq!(body["message"], "Ce défi n'a pas encore commencé.");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_07_quitter_puis_pas_inscrit(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (status, body) = call(&app, ALEX, "POST", "/chl-001/leave").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["myParticipation"]["status"], "LEFT");
    assert_eq!(body["canJoin"], true);

    let (status, body) = call(&app, ALEX, "POST", "/chl-001/leave").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "NOT_JOINED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_08_la_participation_d_un_autre_reste_invisible(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let (_, alex) = call(&app, ALEX, "GET", "/chl-001").await;
    let (status, samira) = call(&app, SAMIRA, "GET", "/chl-001").await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(alex["myParticipation"], samira["myParticipation"]);
    // Quitter chez Alex ne change rien chez Samira.
    call(&app, ALEX, "POST", "/chl-001/leave").await;
    let (_, after) = call(&app, SAMIRA, "GET", "/chl-001").await;
    assert_eq!(after["myParticipation"], samira["myParticipation"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r10_defi_inconnu_sur_les_trois_routes(pool: PgPool) {
    let app = seeded_app(&pool).await;
    for (method, suffix) in [
        ("GET", "/chl-999"),
        ("POST", "/chl-999/join"),
        ("POST", "/chl-999/leave"),
    ] {
        let (status, body) = call(&app, ALEX, method, suffix).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {suffix}");
        assert_eq!(body["code"], "NOT_FOUND");
    }
}
