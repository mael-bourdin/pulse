//! F1 côté PULSE : client du service d'auth (F1-R20, F1-R22, F1-R23) et session protégée
//! (F1-R25, F1-R26, F1-R28).
//!
//! `pulse-api` ne dépend pas du simulateur (ADR-12) : ces tests lancent un faux service
//! HAC-API-001 sur un port libre, qui renvoie la réponse voulue, y compris invalide.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::Request;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::IntoResponse;
use axum::routing::get;
use http_body_util::BodyExt;
use pulse_api::auth_client::{AuthClient, Identity, Role};
use pulse_api::config::Config;
use pulse_api::error::AppError;
use pulse_api::session::{CurrentUser, require_role};
use pulse_api::{AppState, app, pool};
use serde_json::{Value, json};
use tower::ServiceExt;

const TIMEOUT: Duration = Duration::from_millis(300);

#[derive(Clone)]
struct Reply {
    status: u16,
    body: String,
    delay: Duration,
    /// En-tête `Location`, pour une redirection.
    location: Option<&'static str>,
}

fn reply(status: u16, body: Value) -> Reply {
    Reply {
        status,
        body: body.to_string(),
        delay: Duration::ZERO,
        location: None,
    }
}

fn identity_json() -> Value {
    json!({
        "userId": "usr-10027",
        "email": "alex.martin@demo.healthaicoach.fr",
        "displayName": "Alex Martin",
        "role": "USER",
        "accountStatus": "ACTIVE"
    })
}

fn login_json() -> Value {
    let mut body = identity_json();
    body["accessToken"] = json!("jeton-opaque");
    body["tokenType"] = json!("Bearer");
    body["expiresIn"] = json!(3600);
    body
}

/// Appels reçus par le faux service : chemin et en-tête `Authorization`.
type Calls = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// Lance un faux service d'auth sur un port libre ; renvoie son URL et ses appels reçus.
async fn fake_service(login: Reply, me: Reply) -> (String, Calls) {
    let calls: Calls = Arc::default();
    let recorded = calls.clone();
    let router = Router::new().fallback(move |request: Request| {
        let (calls, login, me) = (recorded.clone(), login.clone(), me.clone());
        async move {
            let path = request.uri().path().to_owned();
            let authorization = request
                .headers()
                .get(header::AUTHORIZATION)
                .map(|value| value.to_str().unwrap().to_owned());
            calls.lock().unwrap().push((path.clone(), authorization));
            let reply = match path.as_str() {
                "/api/v1/auth/login" => login,
                "/api/v1/auth/me" => me,
                _ => return StatusCode::NOT_FOUND.into_response(),
            };
            tokio::time::sleep(reply.delay).await;
            let mut response = (
                StatusCode::from_u16(reply.status).unwrap(),
                [(header::CONTENT_TYPE, "application/json")],
                reply.body,
            )
                .into_response();
            if let Some(location) = reply.location {
                response
                    .headers_mut()
                    .insert(header::LOCATION, location.parse().unwrap());
            }
            response
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (format!("http://{address}"), calls)
}

async fn client_for(login: Reply, me: Reply) -> (AuthClient, Calls) {
    let (url, calls) = fake_service(login, me).await;
    (AuthClient::new(&url, TIMEOUT).unwrap(), calls)
}

async fn login_error(login: Reply) -> AppError {
    let (client, _) = client_for(login, reply(200, identity_json())).await;
    client
        .login("alex.martin@demo.healthaicoach.fr", "x")
        .await
        .unwrap_err()
}

async fn me_error(me: Reply) -> AppError {
    let (client, _) = client_for(reply(200, login_json()), me).await;
    client.me("jeton-opaque").await.unwrap_err()
}

/// URL d'un port où plus rien n'écoute : connexion refusée.
async fn closed_port_url() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    format!("http://{address}")
}

#[tokio::test]
async fn acc_auth_11_url_configurable() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    // `AUTH_SERVICE_URL` sans préfixe, avec ou sans `/` final : le client ajoute `/api/v1/auth`.
    let client = AuthClient::new(&format!("{url}/"), TIMEOUT).unwrap();

    let login = client
        .login("alex.martin@demo.healthaicoach.fr", "DemoPassword!")
        .await
        .unwrap();
    let alex = Identity {
        user_id: "usr-10027".into(),
        email: "alex.martin@demo.healthaicoach.fr".into(),
        display_name: "Alex Martin".into(),
        role: Role::User,
    };
    assert_eq!(login.identity, alex);
    assert_eq!(login.access_token, "jeton-opaque");
    assert_eq!(login.expires_in, 3600);

    assert_eq!(client.me("jeton-opaque").await.unwrap(), alex);
    assert_eq!(
        *calls.lock().unwrap(),
        [
            ("/api/v1/auth/login".to_owned(), None),
            (
                "/api/v1/auth/me".to_owned(),
                Some("Bearer jeton-opaque".to_owned())
            ),
        ]
    );
}

/// ACC-AUTH-10 et ACC-QUAL-02 : `auth_client` est le seul module qui appelle le service.
#[test]
fn acc_auth_10_seul_auth_client_appelle_le_service() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src];
    let mut offenders = Vec::new();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
        } else if path.file_name().unwrap() != "auth_client.rs" {
            let code = std::fs::read_to_string(&path).unwrap();
            if code.contains("reqwest") || code.contains("/api/v1/auth") {
                offenders.push(path);
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "appel au service hors d'auth_client : {offenders:?}"
    );
}

#[tokio::test]
async fn acc_sec_06_codes_distincts() {
    let error = json!({ "code": "X", "message": "x" });
    // Connexion (F1-R22).
    for (status, code) in [
        (400, "LOGIN_INVALID_REQUEST"),
        (401, "LOGIN_INVALID_CREDENTIALS"),
        (403, "ACCOUNT_DISABLED"),
        (503, "AUTH_UNAVAILABLE"),
    ] {
        assert_eq!(login_error(reply(status, error.clone())).await.code(), code);
    }
    assert!(matches!(
        login_error(reply(403, error.clone())).await,
        AppError::AccountDisabledAtLogin
    ));
    // En cours de session (F1-R26).
    for (status, code) in [
        (401, "SESSION_EXPIRED"),
        (403, "ACCOUNT_DISABLED"),
        (503, "AUTH_UNAVAILABLE"),
    ] {
        assert_eq!(me_error(reply(status, error.clone())).await.code(), code);
    }
    assert!(matches!(
        me_error(reply(403, error)).await,
        AppError::AccountDisabled
    ));
}

#[tokio::test]
async fn acc_sec_05_reponse_invalide_503() {
    let mut cases: Vec<(&str, Reply)> = vec![
        (
            "JSON invalide",
            Reply {
                status: 200,
                body: "pas du json".into(),
                delay: Duration::ZERO,
                location: None,
            },
        ),
        ("statut non prévu", reply(500, login_json())),
        ("statut 404", reply(404, login_json())),
    ];
    for field in [
        "userId",
        "email",
        "displayName",
        "role",
        "accountStatus",
        "accessToken",
        "tokenType",
        "expiresIn",
    ] {
        let mut body = login_json();
        body.as_object_mut().unwrap().remove(field);
        cases.push((field, reply(200, body)));
    }
    for (label, field, value) in [
        ("tokenType ≠ Bearer", "tokenType", json!("Basic")),
        ("expiresIn nul", "expiresIn", json!(0)),
        ("expiresIn négatif", "expiresIn", json!(-60)),
        ("expiresIn en chaîne", "expiresIn", json!("3600")),
        ("accessToken vide", "accessToken", json!("")),
        ("role non textuel", "role", json!(1)),
    ] {
        let mut body = login_json();
        body[field] = value;
        cases.push((label, reply(200, body)));
    }
    let mut too_large = login_json();
    too_large["bourrage"] = json!("x".repeat(64 * 1024));
    cases.push(("réponse trop grande", reply(200, too_large)));
    cases.push((
        "redirection",
        Reply {
            location: Some("/api/v1/auth/login"),
            ..reply(302, login_json())
        },
    ));
    cases.push((
        "délai dépassé",
        Reply {
            delay: TIMEOUT * 3,
            ..reply(200, login_json())
        },
    ));
    for (label, login) in cases {
        let error = login_error(login).await;
        assert_eq!(error.code(), "AUTH_UNAVAILABLE", "{label}");
    }

    // Même règle sur `/me`.
    let mut body = identity_json();
    body.as_object_mut().unwrap().remove("userId");
    for (label, me) in [
        ("JSON invalide", reply(200, json!("texte"))),
        ("champ manquant", reply(200, body)),
        ("statut non prévu", reply(500, identity_json())),
    ] {
        assert_eq!(me_error(me).await.code(), "AUTH_UNAVAILABLE", "{label}");
    }

    // Redirection jamais suivie : le jeton n'est envoyé qu'une fois, au service lui-même.
    let redirect = Reply {
        location: Some("/api/v1/auth/me"),
        ..reply(307, identity_json())
    };
    let (client, calls) = client_for(reply(200, login_json()), redirect).await;
    assert_eq!(
        client.me("jeton-opaque").await.unwrap_err().code(),
        "AUTH_UNAVAILABLE"
    );
    assert_eq!(calls.lock().unwrap().len(), 1, "redirection suivie");

    // Connexion refusée.
    let client = AuthClient::new(&closed_port_url().await, TIMEOUT).unwrap();
    let error = client.login("a@b.c", "x").await.unwrap_err();
    assert_eq!(error.code(), "AUTH_UNAVAILABLE");
    assert_eq!(
        client.me("jeton").await.unwrap_err().code(),
        "AUTH_UNAVAILABLE"
    );
}

#[tokio::test]
async fn acc_sec_05_role_ou_statut_inconnu_403() {
    let mut unknown_role = login_json();
    unknown_role["role"] = json!("SUPERVISOR");
    assert_eq!(
        login_error(reply(200, unknown_role.clone())).await.code(),
        "FORBIDDEN"
    );
    assert_eq!(me_error(reply(200, unknown_role)).await.code(), "FORBIDDEN");

    for status in ["DISABLED", "SUSPENDED"] {
        let mut body = login_json();
        body["accountStatus"] = json!(status);
        assert!(matches!(
            login_error(reply(200, body.clone())).await,
            AppError::AccountDisabledAtLogin
        ));
        assert!(matches!(
            me_error(reply(200, body)).await,
            AppError::AccountDisabled
        ));
    }
}

#[tokio::test]
async fn acc_sec_07_auth_injoignable_sans_url() {
    let url = closed_port_url().await;
    let port = url.rsplit(':').next().unwrap().to_owned();
    let client = AuthClient::new(&url, TIMEOUT).unwrap();
    let response = client
        .login("a@b.c", "x")
        .await
        .unwrap_err()
        .into_response();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap(),
        json!({
            "code": "AUTH_UNAVAILABLE",
            "message": "Le service de connexion est momentanément indisponible."
        })
    );
    for leak in ["127.0.0.1", port.as_str(), "http", "error", "/api/v1/auth"] {
        assert!(!body.contains(leak), "« {leak} » dans {body}");
    }
}

#[tokio::test]
async fn acc_sec_07_debug_sans_jeton_ni_identifiant() {
    let (client, _) = client_for(reply(200, login_json()), reply(200, identity_json())).await;
    let login = client
        .login("alex.martin@demo.healthaicoach.fr", "x")
        .await
        .unwrap();
    let written = format!("{login:?} {:?}", login.identity);
    for secret in ["jeton-opaque", "alex.martin", "usr-10027"] {
        assert!(!written.contains(secret), "{secret} dans {written}");
    }
    assert!(written.contains("Alex Martin") && written.contains("User"));
}

// --- Session protégée (F1-D) ---

fn admin_json() -> Value {
    json!({
        "userId": "adm-10001",
        "email": "lea.bernard@demo.healthaicoach.fr",
        "displayName": "Léa Bernard",
        "role": "FUNCTIONAL_ADMIN",
        "accountStatus": "ACTIVE"
    })
}

fn state(auth_service_url: &str, cookie_secure: bool) -> AppState {
    let mut config = config(auth_service_url);
    config.cookie_secure = cookie_secure;
    state_from(config)
}

fn config(auth_service_url: &str) -> Config {
    Config {
        database_url: String::new(),
        port: 0,
        web_dist_dir: "inutile".into(),
        allowed_origins: vec![ORIGIN.into()],
        auth_service_url: auth_service_url.to_owned(),
        auth_timeout_ms: TIMEOUT.as_millis() as u64,
        login_rate_limit_per_min: 5,
        trust_proxy: false,
        cookie_secure: false,
        commit: "test".into(),
    }
}

fn state_from(config: Config) -> AppState {
    // Pool paresseux : ces tests n'ouvrent aucune connexion.
    let pool = pool("postgres://localhost/inutilisee").unwrap();
    AppState::new(pool, config, || {
        chrono::NaiveDate::from_ymd_opt(2026, 2, 15).unwrap()
    })
    .unwrap()
}

/// Lit deux fois `CurrentUser` : la couche ne doit pourtant appeler `/me` qu'une fois.
async fn whoami(CurrentUser(first): CurrentUser, CurrentUser(second): CurrentUser) -> String {
    assert_eq!(first, second);
    first.display_name
}

/// Un groupe `/me` et un groupe `/admin`, protégés comme le seront ceux de F2 à F6, plus
/// une route sans couche.
fn protected_app(state: AppState) -> Router {
    let me = Router::new()
        .route("/essai", get(whoami).post(whoami))
        .route_layer(from_fn_with_state(
            (state.clone(), Role::User),
            require_role,
        ));
    let admin = Router::new()
        .route("/essai", get(whoami))
        .route_layer(from_fn_with_state(
            (state, Role::FunctionalAdmin),
            require_role,
        ));
    Router::new()
        .nest("/api/v1/me", me)
        .nest("/api/v1/admin", admin)
        .route("/api/v1/sans-couche", get(whoami))
}

struct Got {
    status: StatusCode,
    set_cookie: Option<String>,
    body: String,
}

async fn call(app: &Router, path: &str, cookie: Option<&str>) -> Got {
    let mut request = axum::http::Request::get(path);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = app
        .clone()
        .oneshot(request.body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let set_cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Got {
        status,
        set_cookie,
        body: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

fn code(got: &Got) -> String {
    let body: Value = serde_json::from_str(&got.body).unwrap();
    body["code"].as_str().unwrap().to_owned()
}

async fn app_with_me(me: Reply) -> (Router, Calls) {
    let (url, calls) = fake_service(reply(200, login_json()), me).await;
    (protected_app(state(&url, false)), calls)
}

/// Origine de PULSE, acceptée sur les écritures (ALLOWED_ORIGINS).
const ORIGIN: &str = "http://localhost:8080";

const ALEX_COOKIE: &str = "theme=sombre; pulse_session=jeton-opaque";

#[tokio::test]
async fn acc_auth_16_sans_cookie_unauthenticated() {
    // Même service indisponible : un visiteur sans cookie voit 401, jamais 503.
    let (app, calls) = app_with_me(reply(
        503,
        json!({ "code": "AUTH_SERVICE_UNAVAILABLE", "message": "x" }),
    ))
    .await;
    for cookie in [
        None,
        Some("theme=sombre"),
        Some("pulse_session="),
        Some("pulse_session=  "),
    ] {
        let got = call(&app, "/api/v1/me/essai", cookie).await;
        assert_eq!(got.status, StatusCode::UNAUTHORIZED, "{cookie:?}");
        assert_eq!(code(&got), "UNAUTHENTICATED");
        assert_eq!(got.set_cookie, None);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "/me ne doit pas être appelé"
    );
}

#[tokio::test]
async fn acc_auth_16_jeton_inconnu_session_expiree() {
    let error = json!({ "code": "AUTH_INVALID_TOKEN", "message": "x" });
    let (app, _) = app_with_me(reply(401, error)).await;
    let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::UNAUTHORIZED);
    assert_eq!(code(&got), "SESSION_EXPIRED");
    assert_eq!(
        got.set_cookie.as_deref(),
        Some("pulse_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0")
    );
}

#[tokio::test]
async fn acc_auth_16_erreurs_maitrisees() {
    let error = json!({ "code": "X", "message": "x" });
    // Compte désactivé en cours de session : 403 et cookie effacé.
    let (app, _) = app_with_me(reply(403, error.clone())).await;
    let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::FORBIDDEN);
    assert_eq!(code(&got), "ACCOUNT_DISABLED");
    let body: Value = serde_json::from_str(&got.body).unwrap();
    assert_eq!(
        body["message"],
        "Votre compte n'est plus autorisé à accéder à PULSE."
    );
    assert!(got.set_cookie.unwrap().contains("Max-Age=0"));

    // Service indisponible ou réponse invalide : 503, cookie conservé.
    for me in [reply_503(), reply(200, json!({ "userId": "usr-10027" }))] {
        let (app, _) = app_with_me(me).await;
        let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
        assert_eq!(got.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(code(&got), "AUTH_UNAVAILABLE");
        assert_eq!(got.set_cookie, None);
    }

    // En ligne, le cookie effacé garde l'attribut Secure.
    let (url, _) = fake_service(reply(200, login_json()), reply(401, error)).await;
    let app = protected_app(state(&url, true));
    let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert!(got.set_cookie.unwrap().ends_with("; Max-Age=0; Secure"));
}

fn reply_503() -> Reply {
    reply(
        503,
        json!({ "code": "AUTH_SERVICE_UNAVAILABLE", "message": "x" }),
    )
}

#[tokio::test]
async fn acc_auth_12_un_seul_appel_me_par_requete() {
    let (app, calls) = app_with_me(reply(200, identity_json())).await;
    let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.body, "Alex Martin");
    // Une requête, deux lectures de CurrentUser, un seul appel à /me, avec le jeton du cookie.
    assert_eq!(
        *calls.lock().unwrap(),
        [(
            "/api/v1/auth/me".to_owned(),
            Some("Bearer jeton-opaque".to_owned())
        )]
    );
    // Sans cache : une seconde requête rappelle /me.
    call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(calls.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn acc_auth_13_user_refuse_admin() {
    let (app, _) = app_with_me(reply(200, identity_json())).await;
    let got = call(&app, "/api/v1/admin/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::FORBIDDEN);
    assert_eq!(code(&got), "FORBIDDEN");
    assert_eq!(got.set_cookie, None, "un mauvais rôle ne déconnecte pas");
}

#[tokio::test]
async fn acc_auth_14_admin_accede() {
    let (app, _) = app_with_me(reply(200, admin_json())).await;
    let got = call(&app, "/api/v1/admin/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.body, "Léa Bernard");
}

#[tokio::test]
async fn acc_sec_04_admin_refuse_espace_personnel() {
    let (app, _) = app_with_me(reply(200, admin_json())).await;
    let got = call(&app, "/api/v1/me/essai", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::FORBIDDEN);
    assert_eq!(code(&got), "FORBIDDEN");
}

#[tokio::test]
async fn acc_sec_04_role_inconnu_refuse() {
    let mut body = identity_json();
    body["role"] = json!("SUPERVISOR");
    let (app, _) = app_with_me(reply(200, body)).await;
    for path in ["/api/v1/me/essai", "/api/v1/admin/essai"] {
        let got = call(&app, path, Some(ALEX_COOKIE)).await;
        assert_eq!(got.status, StatusCode::FORBIDDEN, "{path}");
        assert_eq!(code(&got), "FORBIDDEN");
    }
}

#[tokio::test]
async fn acc_sec_04_current_user_sans_couche_500() {
    // Un handler qui lit CurrentUser sans couche de session ne doit jamais répondre 200.
    let (app, calls) = app_with_me(reply(200, identity_json())).await;
    let got = call(&app, "/api/v1/sans-couche", Some(ALEX_COOKIE)).await;
    assert_eq!(got.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(code(&got), "INTERNAL_ERROR");
    assert!(calls.lock().unwrap().is_empty());
}

// --- Connexion, session et déconnexion (F1-E) ---

const ALEX_LOGIN: &str =
    r#"{"email":"alex.martin@demo.healthaicoach.fr","password":"DemoPassword!"}"#;

/// Application complète, connexion TCP simulée depuis 10.0.0.1.
fn full_app(config: Config) -> Router {
    app(state_from(config)).layer(MockConnectInfo(std::net::SocketAddr::from((
        [10, 0, 0, 1],
        40000,
    ))))
}

async fn send(app: &Router, request: axum::http::Request<axum::body::Body>) -> Got {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let set_cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Got {
        status,
        set_cookie,
        body: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

fn post_session() -> axum::http::request::Builder {
    axum::http::Request::post("/api/v1/session")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, ORIGIN)
}

async fn login(app: &Router, body: &str) -> Got {
    let request = post_session()
        .body(axum::body::Body::from(body.to_owned()))
        .unwrap();
    send(app, request).await
}

#[tokio::test]
async fn acc_auth_12_contexte_utilisateur() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let app = full_app(config(&url));
    let expected = json!({
        "user": {
            "userId": "usr-10027",
            "displayName": "Alex Martin",
            "email": "alex.martin@demo.healthaicoach.fr",
            "role": "USER"
        }
    });

    let got = login(&app, ALEX_LOGIN).await;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&got.body).unwrap(), expected);
    // Le jeton n'est que dans le cookie httpOnly, jamais dans le corps (F1-R24).
    assert!(!got.body.contains("jeton-opaque"));
    assert_eq!(
        got.set_cookie.as_deref(),
        Some("pulse_session=jeton-opaque; HttpOnly; SameSite=Strict; Path=/; Max-Age=3600")
    );

    // Au rechargement, GET /session rétablit la session à partir du cookie (F1-R25, F1-R42).
    let got = call(&app, "/api/v1/session", Some("pulse_session=jeton-opaque")).await;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&got.body).unwrap(), expected);
    assert_eq!(
        *calls.lock().unwrap(),
        [
            ("/api/v1/auth/login".to_owned(), None),
            (
                "/api/v1/auth/me".to_owned(),
                Some("Bearer jeton-opaque".to_owned())
            ),
        ]
    );
}

#[tokio::test]
async fn acc_auth_12_cookie_secure_en_ligne() {
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let mut config = config(&url);
    config.cookie_secure = true;
    let got = login(&full_app(config), ALEX_LOGIN).await;
    assert!(got.set_cookie.unwrap().ends_with("; Max-Age=3600; Secure"));
}

#[tokio::test]
async fn acc_auth_16_get_session_sans_cookie() {
    let (url, calls) = fake_service(reply(200, login_json()), reply_503()).await;
    let app = full_app(config(&url));
    let got = call(&app, "/api/v1/session", None).await;
    assert_eq!(got.status, StatusCode::UNAUTHORIZED);
    assert_eq!(code(&got), "UNAUTHENTICATED");
    let got = call(&app, "/api/v1/session", Some("pulse_session=jeton-opaque")).await;
    assert_eq!(code(&got), "AUTH_UNAVAILABLE");
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "un seul appel, celui avec cookie"
    );
}

#[tokio::test]
async fn acc_sec_03_connexion_invalide_400() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    // Limite relevée : ce test enchaîne plus de 5 essais depuis la même IP.
    let mut config = config(&url);
    config.login_rate_limit_per_min = 100;
    let app = full_app(config);
    let email = "alex.martin@demo.healthaicoach.fr";
    let long_email = format!("{}@demo.fr", "a".repeat(247)); // 255 caractères
    let cases = [
        "{}".to_owned(),
        "pas du json".to_owned(),
        "[1, 2]".to_owned(),
        json!({ "email": email }).to_string(),
        json!({ "password": "x" }).to_string(),
        json!({ "email": "", "password": "x" }).to_string(),
        json!({ "email": "   ", "password": "x" }).to_string(),
        json!({ "email": email, "password": "   " }).to_string(),
        json!({ "email": 42, "password": "x" }).to_string(),
        json!({ "email": long_email, "password": "x" }).to_string(),
        json!({ "email": email, "password": "é".repeat(201) }).to_string(),
    ];
    for body in cases {
        let got = login(&app, &body).await;
        assert_eq!(got.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(
            serde_json::from_str::<Value>(&got.body).unwrap(),
            json!({
                "code": "LOGIN_INVALID_REQUEST",
                "message": "Veuillez renseigner votre adresse e-mail et votre mot de passe."
            }),
            "{body}"
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "service appelé sur un corps invalide"
    );

    // Bornes incluses (comptées en caractères) et clé supplémentaire tolérée.
    let at_limit = json!({
        "email": format!("{}@demo.fr", "a".repeat(246)), // 254 caractères
        "password": "é".repeat(200),
        "remember": true
    });
    assert_eq!(
        login(&app, &at_limit.to_string()).await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn acc_sec_03_connexion_415_413() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let app = full_app(config(&url));
    let request = axum::http::Request::post("/api/v1/session")
        .header(header::ORIGIN, ORIGIN)
        .header(header::CONTENT_TYPE, "text/plain")
        .body(axum::body::Body::from(ALEX_LOGIN))
        .unwrap();
    let got = send(&app, request).await;
    assert_eq!(got.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(code(&got), "UNSUPPORTED_MEDIA_TYPE");

    let big = json!({ "email": "a@b.c", "password": "x".repeat(20_000) }).to_string();
    let got = login(&app, &big).await;
    assert_eq!(got.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(code(&got), "PAYLOAD_TOO_LARGE");
    assert!(calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn acc_sec_06_connexion_codes_distincts() {
    let error = json!({ "code": "X", "message": "x" });
    for (status, code_attendu, message) in [
        (
            400,
            "LOGIN_INVALID_REQUEST",
            "Veuillez renseigner votre adresse e-mail et votre mot de passe.",
        ),
        (
            401,
            "LOGIN_INVALID_CREDENTIALS",
            "Adresse e-mail ou mot de passe incorrect.",
        ),
        (
            403,
            "ACCOUNT_DISABLED",
            "Ce compte n'est pas autorisé à accéder à PULSE. Contactez votre référent HealthAI Coach.",
        ),
        (
            503,
            "AUTH_UNAVAILABLE",
            "Le service de connexion est momentanément indisponible.",
        ),
    ] {
        let (url, _) =
            fake_service(reply(status, error.clone()), reply(200, identity_json())).await;
        let got = login(&full_app(config(&url)), ALEX_LOGIN).await;
        assert_eq!(got.status.as_u16(), status);
        assert_eq!(
            serde_json::from_str::<Value>(&got.body).unwrap(),
            json!({ "code": code_attendu, "message": message })
        );
        assert_eq!(got.set_cookie, None, "aucun cookie sur un échec");
    }
}

#[tokio::test]
async fn f1_r27_deconnexion() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let app = full_app(config(&url));
    // Écriture sans corps : ni Content-Type exigé ni 415 (F1-R29).
    let request = axum::http::Request::delete("/api/v1/session")
        .header(header::ORIGIN, ORIGIN)
        .header(header::COOKIE, "pulse_session=jeton-opaque")
        .body(axum::body::Body::empty())
        .unwrap();
    let got = send(&app, request).await;
    assert_eq!(got.status, StatusCode::NO_CONTENT);
    assert_eq!(
        got.set_cookie.as_deref(),
        Some("pulse_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0")
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "pas de révocation dans le contrat"
    );
}

fn login_from(real_ip: &str, forwarded_for: &str) -> axum::http::Request<axum::body::Body> {
    post_session()
        .header("x-real-ip", real_ip)
        .header("x-forwarded-for", forwarded_for)
        .body(axum::body::Body::from(ALEX_LOGIN))
        .unwrap()
}

#[tokio::test]
async fn acc_auth_05_limite_ip_non_contournable() {
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let mut config = config(&url);
    config.trust_proxy = true;
    config.login_rate_limit_per_min = 1;
    let app = full_app(config);
    // Même client derrière le proxy (même X-Real-IP), X-Forwarded-For inventé et changé.
    assert_eq!(
        send(&app, login_from("203.0.113.7", "1.1.1.1"))
            .await
            .status,
        StatusCode::OK
    );
    let got = send(&app, login_from("203.0.113.7", "2.2.2.2")).await;
    assert_eq!(got.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(code(&got), "TOO_MANY_ATTEMPTS");
    // Un autre client n'est pas bloqué.
    assert_eq!(
        send(&app, login_from("198.51.100.9", "1.1.1.1"))
            .await
            .status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn acc_auth_05_x_real_ip_ignore_sans_proxy() {
    // TRUST_PROXY=false : seule l'IP de la connexion compte, les en-têtes sont ignorés.
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let mut config = config(&url);
    config.login_rate_limit_per_min = 1;
    let app = full_app(config);
    assert_eq!(
        send(&app, login_from("203.0.113.7", "1.1.1.1"))
            .await
            .status,
        StatusCode::OK
    );
    let got = send(&app, login_from("198.51.100.9", "2.2.2.2")).await;
    assert_eq!(got.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn acc_gen_06_limite_429_json() {
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let mut config = config(&url);
    config.login_rate_limit_per_min = 1;
    let app = full_app(config);
    login(&app, ALEX_LOGIN).await;
    let got = login(&app, ALEX_LOGIN).await;
    assert_eq!(got.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        serde_json::from_str::<Value>(&got.body).unwrap(),
        json!({ "code": "TOO_MANY_ATTEMPTS", "message": "Trop de tentatives. Réessayez dans une minute." })
    );
    // Seul POST est limité : GET /session répond toujours.
    for _ in 0..3 {
        let got = call(&app, "/api/v1/session", None).await;
        assert_eq!(code(&got), "UNAUTHENTICATED");
    }
}

// --- Origine des écritures (F1-F, F1-R29, ADR-11) ---

fn write(method: &str, path: &str, origin: Option<&str>) -> axum::http::Request<axum::body::Body> {
    let mut request = axum::http::Request::builder()
        .method(method)
        .uri(path)
        .header(header::COOKIE, ALEX_COOKIE)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    request.body(axum::body::Body::from(ALEX_LOGIN)).unwrap()
}

#[tokio::test]
async fn adr_11_origine_refusee_403() {
    let (url, calls) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let app = full_app(config(&url));
    let protected = protected_app(state(&url, false));
    for origin in [
        None,
        Some("https://pirate.example"),
        Some("http://localhost:8080.pirate.example"),
    ] {
        for (router, method, path) in [
            (&app, "POST", "/api/v1/session"),
            (&app, "DELETE", "/api/v1/session"),
            (&protected, "POST", "/api/v1/me/essai"),
        ] {
            let got = send(router, write(method, path, origin)).await;
            assert_eq!(
                got.status,
                StatusCode::FORBIDDEN,
                "{method} {path} {origin:?}"
            );
            assert_eq!(code(&got), "ORIGIN_REJECTED");
            assert_eq!(got.set_cookie, None, "{method} {path} : cookie touché");
        }
    }
    // Refusé avant la session : le service d'auth n'a jamais été appelé.
    assert!(calls.lock().unwrap().is_empty());

    // Bonne origine : l'écriture passe ; une lecture n'a pas besoin d'Origin.
    let got = send(&protected, write("POST", "/api/v1/me/essai", Some(ORIGIN))).await;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(
        call(&protected, "/api/v1/me/essai", Some(ALEX_COOKIE))
            .await
            .status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn adr_11_limite_avant_origine() {
    // Ordre des contrôles : 429 (étape 2) avant l'origine (étape 3).
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let mut config = config(&url);
    config.login_rate_limit_per_min = 1;
    let app = full_app(config);
    assert_eq!(login(&app, ALEX_LOGIN).await.status, StatusCode::OK);
    let got = send(&app, write("POST", "/api/v1/session", None)).await;
    assert_eq!(got.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn adr_11_methode_405_avant_origine() {
    // Étape 1 : une méthode non prévue donne 405, même sans Origin.
    let (url, _) = fake_service(reply(200, login_json()), reply(200, identity_json())).await;
    let app = full_app(config(&url));
    let got = send(&app, write("PUT", "/api/v1/session", None)).await;
    assert_eq!(got.status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(code(&got), "METHOD_NOT_ALLOWED");
}
