//! F1-R31, ACC-SEC-07 : journaux sans donnée personnelle, une ligne par appel au service
//! d'auth.
//!
//! Binaire de test à part : `tracing` garde en cache, pour tout le processus, l'intérêt de
//! chaque point de journal. Des tests sans subscriber lancés en parallèle feraient taire
//! la capture.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use pulse_api::config::Config;
use pulse_api::{AppState, app, pool};
use serde_json::json;
use tower::ServiceExt;

const EMAIL: &str = "alex.martin@demo.healthaicoach.fr";
const PASSWORD: &str = "DemoPassword!";
const TOKEN: &str = "jeton-opaque-4f9bf7d9";
const ORIGIN: &str = "http://localhost:8080";

/// Faux service d'auth : `/login` et `/me` réussissent pour Alex.
async fn fake_service() -> String {
    let identity = json!({
        "userId": "usr-10027",
        "email": EMAIL,
        "displayName": "Alex Martin",
        "role": "USER",
        "accountStatus": "ACTIVE"
    });
    let router = Router::new().fallback(move |request: Request| {
        let mut body = identity.clone();
        async move {
            if request.uri().path() == "/api/v1/auth/login" {
                body["accessToken"] = json!(TOKEN);
                body["tokenType"] = json!("Bearer");
                body["expiresIn"] = json!(3600);
            }
            (
                [(header::CONTENT_TYPE, "application/json")],
                body.to_string(),
            )
                .into_response()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{address}")
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Capture {
    type Writer = Capture;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

async fn send(app: &Router, request: axum::http::Request<Body>) -> StatusCode {
    app.clone().oneshot(request).await.unwrap().status()
}

fn post_session(body: String) -> axum::http::Request<Body> {
    axum::http::Request::post("/api/v1/session")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, ORIGIN)
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn acc_sec_07_journaux_sans_donnee_personnelle() {
    let capture = Capture::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_env_filter(tracing_subscriber::EnvFilter::new("trace"))
        .with_writer(capture.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let config = Config {
        database_url: String::new(),
        port: 0,
        web_dist_dir: "inutile".into(),
        allowed_origins: vec![ORIGIN.into()],
        auth_service_url: fake_service().await,
        auth_timeout_ms: 1000,
        login_rate_limit_per_min: 100,
        trust_proxy: false,
        cookie_secure: false,
        commit: "test".into(),
    };
    let state = AppState::new(
        pool("postgres://localhost/inutilisee").unwrap(),
        config,
        || chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
    )
    .unwrap();
    let app = app(state).layer(MockConnectInfo(SocketAddr::from(([10, 0, 0, 1], 40000))));

    // Connexion réussie, session rétablie par le cookie, corps invalide, déconnexion.
    let login = json!({ "email": EMAIL, "password": PASSWORD }).to_string();
    assert_eq!(send(&app, post_session(login)).await, StatusCode::OK);
    let me = axum::http::Request::get("/api/v1/session")
        .header(header::COOKIE, format!("pulse_session={TOKEN}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, me).await, StatusCode::OK);
    let invalid = json!({ "email": EMAIL, "password": 12345678 }).to_string();
    assert_eq!(
        send(&app, post_session(invalid)).await,
        StatusCode::BAD_REQUEST
    );
    let logout = axum::http::Request::delete("/api/v1/session")
        .header(header::ORIGIN, ORIGIN)
        .header(header::COOKIE, format!("pulse_session={TOKEN}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, logout).await, StatusCode::NO_CONTENT);

    let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    // Jamais : mot de passe, jeton, cookie, corps, e-mail, user_id (security.md → Journaux).
    for secret in [
        PASSWORD,
        "12345678",
        TOKEN,
        "pulse_session",
        "Bearer",
        EMAIL,
        "usr-10027",
    ] {
        assert!(
            !logs.contains(secret),
            "« {secret} » dans le journal :\n{logs}"
        );
    }
    // Une ligne par appel au service : /login puis /me, avec endpoint, statut et durée.
    let calls: Vec<serde_json::Value> = logs
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &serde_json::Value| line["fields"]["message"] == "appel au service d'auth")
        .collect();
    let endpoints: Vec<&str> = calls
        .iter()
        .map(|line| line["fields"]["endpoint"].as_str().unwrap())
        .collect();
    assert_eq!(endpoints, ["/api/v1/auth/login", "/api/v1/auth/me"]);
    assert!(
        calls.iter().all(|line| {
            line["fields"]["status"] == 200 && line["fields"]["duration_ms"].is_u64()
        })
    );
    // Chaque réponse : identifiant de requête, méthode, route, statut, durée ; rôle si connu.
    let responses: Vec<serde_json::Value> = logs
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &serde_json::Value| line["fields"]["message"] == "réponse")
        .collect();
    assert_eq!(responses.len(), 4);
    for line in &responses {
        assert!(line["span"]["request_id"].is_string());
        assert_eq!(line["span"]["route"], "/api/v1/session");
        assert!(line["fields"]["status"].is_u64() && line["fields"]["duration_ms"].is_u64());
    }
    assert_eq!(responses[0]["span"]["role"], "USER");
    assert_eq!(responses[2]["fields"]["code"], "LOGIN_INVALID_REQUEST");
}
