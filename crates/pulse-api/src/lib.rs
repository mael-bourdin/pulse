//! Serveur PULSE : API `/api/v1` et site React compilé, sur la même origine (spec/architecture.md).

pub mod admin;
pub mod auth_client;
pub mod challenges;
pub mod client_ip;
pub mod admin;
pub mod config;
pub mod content;
pub mod error;
pub mod goals;
pub mod preferences;
pub mod progress;
pub mod seed;
pub mod session;
pub mod today;

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, MatchedPath, Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use tower::util::MapRequestLayer;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use tracing::Span;

use crate::auth_client::{AuthClient, Role};
use crate::config::Config;
use crate::error::{AppError, ErrorCode};
use crate::session::require_role;

/// Taille maximale d'un corps de requête (spec/security.md → Entrées malveillantes).
pub const BODY_LIMIT: usize = 16 * 1024;

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");
const CSP: &str =
    "default-src 'self'; img-src 'self' data:; style-src 'self'; frame-ancestors 'none'";

/// État partagé par les routes.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Date du jour, en `Europe/Paris` en production ; date fixe dans les tests
    /// (spec/architecture.md → Dates). Les routes la passent au domaine.
    pub today: fn() -> NaiveDate,
    /// Seul accès au service d'auth (F1-R20).
    pub auth: AuthClient,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config, today: fn() -> NaiveDate) -> Result<Self, String> {
        let auth = AuthClient::new(
            &config.auth_service_url,
            Duration::from_millis(config.auth_timeout_ms),
        )?;
        Ok(Self {
            pool,
            config: Arc::new(config),
            today,
            auth,
        })
    }
}

/// Pool sqlx : aucune connexion gardée au repos, pour que Railway et Neon puissent
/// se mettre en veille (spec/architecture.md → Configuration). La connexion est
/// paresseuse : le serveur démarre même si la base ne répond pas encore.
pub fn pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .min_connections(0)
        .max_connections(5)
        .idle_timeout(Duration::from_secs(60))
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(database_url)
}

/// Application complète : `/health`, `/api/v1`, puis le site React pour les autres chemins.
pub fn app(state: AppState) -> Router {
    let site = ServeDir::new(&state.config.web_dist_dir)
        .fallback(ServeFile::new(state.config.web_dist_dir.join("index.html")));
    let cookie_secure = state.config.cookie_secure;
    let routes = Router::new()
        .route("/health", get(health))
        .nest("/api/v1", api(&state))
        .method_not_allowed_fallback(|| async { AppError::MethodNotAllowed })
        .fallback(move |request: Request| site_or_api_not_found(site.clone(), request))
        .with_state(state);
    with_layers(routes, cookie_secure)
}

/// Couches communes à toutes les réponses : limite de corps, panique → 500 générique,
/// en-têtes de sécurité, journaux et identifiant de requête. Publique pour que les tests
/// les posent sur leurs propres routes.
pub fn with_layers(routes: Router, cookie_secure: bool) -> Router {
    let hsts = cookie_secure.then(|| {
        SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        )
    });
    routes
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(CatchPanicLayer::custom(|_| {
            AppError::Internal("panique dans un handler".into()).into_response()
        }))
        .layer(tower::util::option_layer(hsts))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CSP),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("same-origin"),
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_request(())
                .on_response(log_response),
        )
        .layer(PropagateRequestIdLayer::new(REQUEST_ID))
        .layer(SetRequestIdLayer::new(REQUEST_ID, MakeRequestUuid))
        // L'identifiant vient toujours du serveur : un client ne peut rien écrire
        // dans les journaux par cet en-tête (spec/security.md → Journaux).
        .layer(MapRequestLayer::new(|mut request: Request| {
            request.headers_mut().remove(REQUEST_ID);
            request
        }))
}

async fn site_or_api_not_found(site: ServeDir<ServeFile>, request: Request) -> Response {
    if request.uri().path().starts_with("/api/") {
        return AppError::NotFound.into_response();
    }
    match site.oneshot(request).await {
        Ok(response) => response.into_response(),
        Err(never) => match never {},
    }
}

/// Routes `/api/v1`. Les fonctionnalités F1 à F6 s'y ajoutent.
fn api(state: &AppState) -> Router<AppState> {
    Router::new()
        .nest("/me", me(state))
        .merge(session::routes(state))
        .nest("/admin", admin(state))
        .method_not_allowed_fallback(|| async { AppError::MethodNotAllowed })
        .fallback(|| async { AppError::NotFound })
}

fn me(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(challenges::routes())
        .merge(preferences::routes())
        .merge(progress::routes())
        .merge(goals::routes())
        .route_layer(from_fn_with_state(
            (state.clone(), Role::User),
            require_role,
        ))
/// `/admin/*` : FUNCTIONAL_ADMIN seulement, un USER reçoit 403 (F6-R01). La couche est
/// posée après toutes les routes du groupe (voir `session`).
fn admin(state: &AppState) -> Router<AppState> {
    admin::routes()
        .merge(content::routes())
        .route_layer(from_fn_with_state(
            (state.clone(), Role::FunctionalAdmin),
            session::require_role,
        ))
}

/// `GET /health` : vérifie la base, n'appelle jamais le service d'auth (spec/hosting.md).
async fn health(State(state): State<AppState>) -> Response {
    let database_ok = match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, "base injoignable depuis /health");
            false
        }
    };
    let status = if database_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    let body = json!({
        "status": if database_ok { "ok" } else { "unavailable" },
        "version": env!("CARGO_PKG_VERSION"),
        "commit": state.config.commit,
    });
    (status, Json(body)).into_response()
}

/// Journal d'une requête : identifiant, méthode, route, statut, durée, code d'erreur.
/// Jamais de corps, de cookie, d'en-tête `Authorization`, d'e-mail ni de `user_id`
/// (spec/security.md → Journaux). Le champ `role` est rempli par la session (F1).
fn request_span(request: &Request) -> Span {
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str)
        .unwrap_or(if request.uri().path().starts_with("/api/") {
            "(api)"
        } else {
            "(site)"
        });
    let request_id = request
        .headers()
        .get(REQUEST_ID)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    tracing::info_span!(
        "request",
        request_id,
        method = %request.method(),
        route,
        role = tracing::field::Empty,
    )
}

fn log_response(response: &Response, latency: Duration, _span: &Span) {
    let code = response.extensions().get::<ErrorCode>().map(|code| code.0);
    tracing::info!(
        status = response.status().as_u16(),
        duration_ms = latency.as_millis() as u64,
        code,
        "réponse"
    );
}
