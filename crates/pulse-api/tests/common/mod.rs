use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use pulse_api::config::Config;
use pulse_api::{AppState, app};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub const ALEX: &str = "usr-10027";
pub const SAMIRA: &str = "usr-10028";
pub const LEA: &str = "adm-10001";

async fn me(headers: HeaderMap) -> Response {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or_default();
    let role = if token == LEA {
        "FUNCTIONAL_ADMIN"
    } else {
        "USER"
    };
    axum::Json(json!({
        "userId": token,
        "email": "demo@demo.healthaicoach.fr",
        "displayName": "Compte de démo",
        "role": role,
        "accountStatus": "ACTIVE"
    }))
    .into_response()
}

pub async fn pulse(pool: PgPool) -> Router {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth_service_url = format!("http://{}", listener.local_addr().unwrap());
    let auth = Router::new().route("/api/v1/auth/me", get(me));
    tokio::spawn(async move { axum::serve(listener, auth).await.unwrap() });
    let config = Config {
        database_url: String::new(),
        port: 0,
        web_dist_dir: "inutile".into(),
        allowed_origins: vec!["http://localhost:8080".into()],
        auth_service_url,
        auth_timeout_ms: 2000,
        login_rate_limit_per_min: 5,
        trust_proxy: false,
        cookie_secure: false,
        commit: "test".into(),
    };
    let today = || chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap();
    app(AppState::new(pool, config, today).unwrap())
}

pub async fn send(
    app: &Router,
    user_id: Option<&str>,
    method: &str,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::ORIGIN, "http://localhost:8080");
    if let Some(user_id) = user_id {
        request = request.header(header::COOKIE, format!("pulse_session={user_id}"));
    }
    let request = match body {
        Some(body) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    };
    let response = app.clone().oneshot(request.unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
