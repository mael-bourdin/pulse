mod common;

use axum::Router;
use axum::http::StatusCode;
use common::{ALEX, LEA, SAMIRA, pulse, send};
use pulse_api::seed;
use serde_json::{Value, json};
use sqlx::PgPool;

const CHLOE: &str = "usr-10030";
const GOALS: &str = "/api/v1/me/goals";

async fn seeded_app(pool: &PgPool) -> Router {
    seed::reset(pool).await.unwrap();
    pulse(pool.clone()).await
}

async fn goals(app: &Router, user_id: &str) -> Vec<Value> {
    let (status, body) = send(app, Some(user_id), "GET", GOALS, None).await;
    assert_eq!(status, StatusCode::OK);
    body.as_array().unwrap().clone()
}

async fn goal(app: &Router, user_id: &str, goal_id: &str) -> Value {
    goals(app, user_id)
        .await
        .into_iter()
        .find(|goal| goal["goalId"] == goal_id)
        .unwrap()
}

async fn create(app: &Router, body: Value) -> (StatusCode, Value) {
    send(app, Some(ALEX), "POST", GOALS, Some(body)).await
}

async fn edit(app: &Router, user_id: &str, goal_id: &str, body: Value) -> (StatusCode, Value) {
    let path = format!("{GOALS}/{goal_id}");
    send(app, Some(user_id), "PATCH", &path, Some(body)).await
}

async fn progress(app: &Router, user_id: &str, goal_id: &str, value: Value) -> (StatusCode, Value) {
    let path = format!("{GOALS}/{goal_id}/progress");
    let body = json!({ "currentValue": value });
    send(app, Some(user_id), "PUT", &path, Some(body)).await
}

async fn act(app: &Router, user_id: &str, goal_id: &str, action: &str) -> (StatusCode, Value) {
    let path = format!("{GOALS}/{goal_id}/{action}");
    send(app, Some(user_id), "POST", &path, None).await
}

fn walk() -> Value {
    json!({
        "label": "  Marcher 30 minutes  ",
        "category": "ACTIVITE",
        "targetValue": 30.5,
        "unit": "min/jour",
        "endDate": "2026-03-01"
    })
}

fn with(mut body: Value, field: &str, value: Value) -> Value {
    body[field] = value;
    body
}

fn assert_validation((status, error): (StatusCode, Value), field: &str) {
    assert_eq!(status, StatusCode::BAD_REQUEST, "{field} : {error}");
    assert_eq!(error["code"], "VALIDATION_ERROR");
    assert_eq!(error["details"][0]["field"], field);
}

fn assert_invalid_state((status, error): (StatusCode, Value), message: &str) {
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "INVALID_STATE");
    assert_eq!(error["message"], message);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_01_lister_ses_objectifs(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let goals = goals(&app, ALEX).await;

    let ids: Vec<_> = goals.iter().map(|goal| goal["goalId"].clone()).collect();
    assert_eq!(ids, ["goal-001", "goal-002", "goal-009"]);
    assert_eq!(
        goals[1],
        json!({
            "goalId": "goal-002",
            "label": "Dormir au moins 7 h 30 par nuit",
            "category": "SOMMEIL",
            "targetValue": 7.5,
            "currentValue": 7.1,
            "unit": "h/nuit",
            "status": "ACTIVE",
            "startDate": "2026-01-10",
            "endDate": "2026-03-15",
            "progressPercent": 95
        })
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_02_creer(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let (status, created) = create(&app, walk()).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        created,
        json!({
            "goalId": "goal-011",
            "label": "Marcher 30 minutes",
            "category": "ACTIVITE",
            "targetValue": 30.5,
            "currentValue": 0.0,
            "unit": "min/jour",
            "status": "ACTIVE",
            "startDate": "2026-02-15",
            "endDate": "2026-03-01",
            "progressPercent": 0
        })
    );
    assert_eq!(goal(&app, ALEX, "goal-011").await, created);

    for body in [
        with(walk(), "endDate", Value::Null),
        with(walk(), "endDate", json!("2026-02-15")),
    ] {
        assert_eq!(create(&app, body).await.0, StatusCode::CREATED);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn f3_r03_identifiant_au_dela_de_999(pool: PgPool) {
    let app = seeded_app(&pool).await;
    sqlx::query("SELECT setval('goal_seq', 998)")
        .execute(&pool)
        .await
        .unwrap();

    for goal_id in ["goal-999", "goal-1000"] {
        let (status, created) = create(&app, walk()).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(created["goalId"], goal_id);
    }

    let listed = goals(&app, ALEX).await;
    assert_eq!(listed.last().unwrap()["goalId"], "goal-1000");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_02_unite_hors_liste_refusee(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for unit in ["km", "PAS/JOUR", "", " pas/jour"] {
        let body = with(walk(), "unit", json!(unit));
        assert_validation(create(&app, body).await, "unit");
        let body = json!({ "unit": unit });
        assert_validation(edit(&app, ALEX, "goal-001", body).await, "unit");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_03_rattache_a_la_session(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for field in ["userId", "status", "currentValue"] {
        let body = with(walk(), field, json!(SAMIRA));
        assert_validation(create(&app, body).await, field);
    }
    create(&app, walk()).await;

    let owner: String = sqlx::query_scalar("SELECT user_id FROM goals WHERE goal_id = 'goal-011'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(owner, ALEX);
    assert_eq!(goals(&app, SAMIRA).await.len(), 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_04_cible_non_positive_refusee(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for value in [
        json!(0),
        json!(-5),
        json!(""),
        json!("abc"),
        json!("12"),
        Value::Null,
        json!(1_000_001),
        json!(1.234),
    ] {
        let body = with(walk(), "targetValue", value);
        assert_validation(create(&app, body).await, "targetValue");
    }
    assert_eq!(goals(&app, ALEX).await.len(), 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f3_r02_toutes_les_erreurs_de_saisie(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let body = json!({
        "label": " ",
        "category": "ACTIVITE",
        "targetValue": 0,
        "unit": "km",
        "endDate": "2026-02-14"
    });

    let (status, error) = create(&app, body).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let fields: Vec<_> = error["details"]
        .as_array()
        .unwrap()
        .iter()
        .map(|detail| detail["field"].clone())
        .collect();
    assert_eq!(fields, ["label", "targetValue", "unit", "endDate"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_05_modifier_si_actif(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let body = json!({
        "label": "Marcher davantage",
        "category": "STRESS",
        "targetValue": 10000,
        "unit": "min/semaine"
    });

    let (status, edited) = edit(&app, ALEX, "goal-001", body.clone()).await;

    assert_eq!(status, StatusCode::OK);
    for (field, value) in body.as_object().unwrap() {
        let expected = if field == "targetValue" {
            &json!(10000.0)
        } else {
            value
        };
        assert_eq!(&edited[field], expected, "{field}");
    }
    assert_eq!(edited["currentValue"], 6250.0);
    assert_eq!(edited["progressPercent"], 63);
    assert_eq!(goal(&app, ALEX, "goal-001").await, edited);

    let refused = "Seul un objectif actif peut être modifié.";
    assert_invalid_state(edit(&app, SAMIRA, "goal-004", body.clone()).await, refused);
    assert_invalid_state(edit(&app, CHLOE, "goal-006", body).await, refused);

    let (status, error) = edit(&app, ALEX, "goal-001", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["code"], "VALIDATION_ERROR");
    assert_validation(
        edit(&app, ALEX, "goal-001", json!({ "label": null })).await,
        "label",
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_05_date_de_fin_passee_inchangee(pool: PgPool) {
    let app = seeded_app(&pool).await;
    sqlx::query("UPDATE goals SET end_date = '2026-02-01' WHERE goal_id = 'goal-001'")
        .execute(&pool)
        .await
        .unwrap();

    let same = json!({ "label": "Marcher", "endDate": "2026-02-01" });
    let (status, kept) = edit(&app, ALEX, "goal-001", same).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(kept["endDate"], "2026-02-01");

    let past = json!({ "endDate": "2026-02-02" });
    assert_validation(edit(&app, ALEX, "goal-001", past).await, "endDate");

    let (_, untouched) = edit(&app, ALEX, "goal-001", json!({ "label": "Courir" })).await;
    assert_eq!(untouched["endDate"], "2026-02-01");

    let (status, cleared) = edit(&app, ALEX, "goal-001", json!({ "endDate": null })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cleared["endDate"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_06_suspendre(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let (status, suspended) = act(&app, ALEX, "goal-001", "suspend").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(suspended["status"], "SUSPENDED");
    assert_invalid_state(
        act(&app, ALEX, "goal-001", "suspend").await,
        "Seul un objectif actif peut être suspendu.",
    );

    let (status, reactivated) = act(&app, SAMIRA, "goal-004", "reactivate").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reactivated["status"], "ACTIVE");
    assert_invalid_state(
        act(&app, SAMIRA, "goal-004", "reactivate").await,
        "Seul un objectif suspendu peut être réactivé.",
    );

    for action in ["suspend", "reactivate"] {
        assert_invalid_state(
            act(&app, CHLOE, "goal-006", action).await,
            "Cet objectif est déjà clôturé.",
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_07_cloturer(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let (status, closed) = act(&app, SAMIRA, "goal-004", "close").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(closed["status"], "CLOSED");
    assert_eq!(closed["endDate"], "2026-02-28");

    edit(&app, ALEX, "goal-001", json!({ "endDate": null })).await;
    let (_, closed) = act(&app, ALEX, "goal-001", "close").await;
    assert_eq!(closed["endDate"], "2026-02-15");
    assert_eq!(goal(&app, ALEX, "goal-001").await, closed);

    assert_invalid_state(
        act(&app, CHLOE, "goal-006", "close").await,
        "Cet objectif est déjà clôturé.",
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_08_progression(pool: PgPool) {
    let app = seeded_app(&pool).await;

    let (status, updated) = progress(&app, ALEX, "goal-001", json!(8000.5)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["currentValue"], 8000.5);
    assert_eq!(updated["progressPercent"], 100);
    assert_eq!(goal(&app, ALEX, "goal-001").await, updated);

    let refused = "La progression d'un objectif suspendu ou clôturé ne peut pas être modifiée.";
    assert_invalid_state(progress(&app, SAMIRA, "goal-004", json!(3)).await, refused);
    assert_invalid_state(progress(&app, CHLOE, "goal-006", json!(170)).await, refused);

    for value in [
        json!(-1),
        json!(10_000_000_000_i64),
        json!(1.234),
        json!("12"),
    ] {
        assert_validation(
            progress(&app, ALEX, "goal-001", value).await,
            "currentValue",
        );
    }
    assert_validation(
        progress(&app, SAMIRA, "goal-004", json!(-1)).await,
        "currentValue",
    );
    assert_eq!(goal(&app, ALEX, "goal-001").await, updated);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_goal_09_objectif_d_autrui_404(pool: PgPool) {
    let app = seeded_app(&pool).await;
    let before = goals(&app, SAMIRA).await;

    for goal_id in ["goal-003", "goal-999"] {
        let mut answers = vec![
            edit(&app, ALEX, goal_id, json!({ "label": "Pris" })).await,
            progress(&app, ALEX, goal_id, json!(1)).await,
        ];
        for action in ["suspend", "reactivate", "close"] {
            answers.push(act(&app, ALEX, goal_id, action).await);
        }
        for (status, error) in answers {
            assert_eq!(status, StatusCode::NOT_FOUND, "{goal_id}");
            assert_eq!(error["code"], "NOT_FOUND");
        }
    }
    assert_eq!(goals(&app, SAMIRA).await, before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_sec_04_objectifs_reserves_au_role_user(pool: PgPool) {
    let app = seeded_app(&pool).await;

    for (method, path) in [
        ("GET", GOALS.to_owned()),
        ("POST", GOALS.to_owned()),
        ("PATCH", format!("{GOALS}/goal-001")),
        ("PUT", format!("{GOALS}/goal-001/progress")),
        ("POST", format!("{GOALS}/goal-001/suspend")),
        ("POST", format!("{GOALS}/goal-001/reactivate")),
        ("POST", format!("{GOALS}/goal-001/close")),
    ] {
        let (status, _) = send(&app, None, method, &path, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}");
        let (status, _) = send(&app, Some(LEA), method, &path, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}");
    }
}
