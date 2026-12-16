//! F1-R10 : aucun mot de passe, haché ni jeton dans les journaux, même au niveau `trace`.
//!
//! Binaire de test à part : `tracing` garde en cache, pour tout le processus, l'intérêt de
//! chaque point de journal. Des tests sans subscriber lancés en parallèle feraient taire
//! la capture.

use std::time::Duration;

use auth_simulator::{AppState, Config, app, load_users, log_filter};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const ALEX: (&str, &str) = ("alex.martin@demo.healthaicoach.fr", "DemoPassword!");

async fn login(app: &Router, body: Value) -> (StatusCode, String) {
    let request = Request::post("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Journal en mémoire, pour vérifier ce que le simulateur écrit (F1-R10).
#[derive(Clone, Default)]
struct Capture(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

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

#[tokio::test]
async fn acc_auth_09_journaux_sans_secret() {
    let capture = Capture::default();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(log_filter(tracing_subscriber::EnvFilter::new("trace")))
        .with_writer(capture.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let config = Config {
        port: 0,
        token_ttl: Duration::from_secs(3600),
        unavailable: false,
        control_token: None,
    };
    let app = app(AppState::new(load_users().unwrap(), &config).unwrap());
    let (status, body) = login(&app, json!({ "email": ALEX.0, "password": ALEX.1 })).await;
    assert_eq!(status, StatusCode::OK);
    let body: Value = serde_json::from_str(&body).unwrap();
    let token = body["accessToken"].as_str().unwrap().to_owned();
    let (status, _) = login(&app, json!({ "email": ALEX.0, "password": "Mauvais!" })).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // Mot de passe envoyé en nombre : Axum le recopierait dans son journal de rejet.
    // Mot de passe d'un mauvais type : ni le journal ni la réponse ne doivent le recopier.
    for password in [json!(12345678), json!(true)] {
        let (status, body) = login(&app, json!({ "email": ALEX.0, "password": password })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!body.contains("12345678"), "valeur renvoyée : {body}");
        assert!(body.contains("AUTH_BAD_REQUEST"), "{body}");
    }

    let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("requête"), "rien n'a été capturé : {logs}");
    for secret in [ALEX.1, "Mauvais!", "12345678", "argon2", token.as_str()] {
        assert!(
            !logs.contains(secret),
            "« {secret} » dans le journal :\n{logs}"
        );
    }
}
