//! Session PULSE (F1-R25, F1-R26, F1-R28, ADR-10, ADR-27).
//!
//! Chaque groupe de routes protégées pose **en dernier** sa couche de rôle :
//!
//! ```ignore
//! Router::new()
//!     .route("/goals", get(list_goals))
//!     // … toutes les routes du groupe, puis :
//!     .route_layer(from_fn_with_state((state.clone(), Role::User), session::require_role))
//! ```
//!
//! La couche vérifie aussi l'origine des écritures (F1-R29). Axum ne protège pas une route
//! ajoutée après `route_layer`. La couche appelle `/me` une
//! seule fois et range l'utilisateur dans les extensions ; le handler le lit avec
//! l'extracteur [`CurrentUser`], qui ne rappelle jamais le service.

use axum::extract::{FromRequestParts, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower_governor::GovernorError;
use tower_governor::GovernorLayer;
use tower_governor::governor::GovernorConfigBuilder;

use crate::AppState;
use crate::auth_client::{Identity, Role};
use crate::client_ip::ClientIp;
use crate::error::{ApiJson, AppError};

/// Nom du cookie qui porte le jeton opaque du service d'auth (F1-R24).
pub const COOKIE: &str = "pulse_session";

/// Utilisateur de la requête, tel que `/me` l'a renvoyé. L'identité ne vient jamais du
/// client (constitution §4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentUser(pub Identity);

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<CurrentUser>()
            .cloned()
            .ok_or_else(|| {
                AppError::Internal("CurrentUser lu sur une route sans couche de session".into())
            })
    }
}

/// Jeton du cookie `pulse_session`, s'il est présent et non vide.
pub fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .map(|(_, token)| token.trim())
        .filter(|token| !token.is_empty())
}

/// `Set-Cookie` qui efface la session (`Max-Age=0`), avec les mêmes attributs que le cookie posé.
pub fn clear_cookie(secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{secure}"
    ))
    .expect("en-tête Set-Cookie valide")
}

/// Vérifie la session de la requête (F1-R25, F1-R26). En cas d'échec, la réponse est prête :
/// 401 sans appeler le service s'il n'y a pas de cookie ; sinon l'erreur de `/me`, avec le
/// cookie effacé si la session est terminée côté service, conservé sur un 503.
async fn authenticate(state: &AppState, headers: &HeaderMap) -> Result<Identity, Response> {
    // Sans cookie : 401 sans appeler le service, donc jamais de 503 pour une première visite.
    let Some(token) = session_token(headers) else {
        return Err(AppError::Unauthenticated.into_response());
    };
    match state.auth.me(token).await {
        Ok(identity) => {
            tracing::Span::current().record("role", identity.role.as_str());
            Ok(identity)
        }
        Err(error @ (AppError::SessionExpired | AppError::AccountDisabled)) => {
            let mut response = error.into_response();
            response
                .headers_mut()
                .insert(header::SET_COOKIE, clear_cookie(state.config.cookie_secure));
            Err(response)
        }
        Err(error) => Err(error.into_response()),
    }
}

/// Écritures (`POST`, `PUT`, `PATCH`, `DELETE`) : l'en-tête `Origin` doit être exactement
/// une des `ALLOWED_ORIGINS`, sinon 403 `ORIGIN_REJECTED` ; absent, il est refusé aussi
/// (F1-R29, ADR-11). Les lectures ne sont pas contrôlées.
fn check_origin(state: &AppState, request: &Request) -> Result<(), AppError> {
    let write = matches!(
        *request.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    if !write {
        return Ok(());
    }
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());
    match origin {
        Some(origin) if state.config.allowed_origins.iter().any(|o| o == origin) => Ok(()),
        _ => Err(AppError::OriginRejected),
    }
}

/// Contrôle d'origine seul, pour `/session` : les groupes protégés l'ont déjà dans
/// [`require_role`].
async fn require_origin(State(state): State<AppState>, request: Request, next: Next) -> Response {
    match check_origin(&state, &request) {
        Ok(()) => next.run(request).await,
        Err(error) => error.into_response(),
    }
}

/// Couche d'un groupe de routes : origine des écritures, session valide **et** rôle attendu (`RequireRole<User>` sur
/// `/me/*`, `RequireRole<Admin>` sur `/admin/*`). À poser avec `route_layer`, en dernier.
pub async fn require_role(
    State((state, role)): State<(AppState, Role)>,
    mut request: Request,
    next: Next,
) -> Response {
    // Origine d'abord : une requête forgée depuis un autre site est refusée sans appeler
    // le service d'auth (endpoints.md → Ordre des contrôles, étape 3).
    if let Err(error) = check_origin(&state, &request) {
        return error.into_response();
    }
    let identity = match authenticate(&state, request.headers()).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    if identity.role != role {
        return AppError::Forbidden.into_response();
    }
    request.extensions_mut().insert(CurrentUser(identity));
    next.run(request).await
}

// --- Connexion, session et déconnexion (F1-R21, F1-R24, F1-R27, F1-R30) ---

/// `user` de `POST /session` et `GET /session` (endpoints.md → `SessionUser`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionUser<'a> {
    user_id: &'a str,
    display_name: &'a str,
    email: &'a str,
    role: &'static str,
}

fn session_body(identity: &Identity) -> Json<Value> {
    Json(json!({
        "user": SessionUser {
            user_id: &identity.user_id,
            display_name: &identity.display_name,
            email: &identity.email,
            role: identity.role.as_str(),
        }
    }))
}

/// Cookie de session (F1-R24, ADR-10). `None` si le jeton ne peut pas figurer tel quel
/// dans un cookie : la réponse du service est alors traitée comme invalide.
fn session_cookie(token: &str, max_age: u64, secure: bool) -> Option<HeaderValue> {
    let cookie_safe = |b: u8| b.is_ascii_graphic() && !matches!(b, b';' | b',' | b'"' | b'\\');
    if !token.bytes().all(cookie_safe) {
        return None;
    }
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}{secure}"
    ))
    .ok()
}

/// Routes `/session`. La limite de débit ne compte que `POST` (F1-R30) : 5 essais par
/// minute et par IP par défaut, jamais par adresse e-mail.
pub fn routes(state: &AppState) -> Router<AppState> {
    let per_minute = state.config.login_rate_limit_per_min.max(1);
    let limit = GovernorConfigBuilder::default()
        .key_extractor(ClientIp {
            trust_proxy: state.config.trust_proxy,
        })
        .per_millisecond(60_000 / u64::from(per_minute))
        .burst_size(per_minute)
        .methods(vec![Method::POST])
        .finish()
        .expect("limite de connexion non nulle");
    let limit = GovernorLayer::new(limit).error_handler(|error| match error {
        GovernorError::TooManyRequests { .. } => AppError::TooManyAttempts.into_response(),
        _ => AppError::Internal("IP du client introuvable pour la limite de connexion".into())
            .into_response(),
    });
    Router::new()
        .route("/session", post(login).get(current).delete(logout))
        // Le dernier `route_layer` est le plus extérieur : la limite (429) passe avant
        // l'origine (403), comme dans l'ordre des contrôles.
        .route_layer(from_fn_with_state(state.clone(), require_origin))
        .route_layer(limit)
}

#[derive(Deserialize)]
struct LoginBody {
    email: String,
    password: String,
}

/// `POST /api/v1/session`. Le service n'est appelé qu'une fois le corps validé (F1-R21) ;
/// les clés supplémentaires sont tolérées, comme dans le contrat d'auth.
async fn login(
    State(state): State<AppState>,
    body: Result<ApiJson<LoginBody>, AppError>,
) -> Result<Response, AppError> {
    let ApiJson(body) = body.map_err(|error| match error {
        // 413 et 415 restent tels quels ; une erreur de décodage devient LOGIN_INVALID_REQUEST.
        AppError::Validation(_) => AppError::LoginInvalidRequest,
        other => other,
    })?;
    let email = body.email.trim();
    let password_length = body.password.trim().chars().count();
    if !(1..=254).contains(&email.chars().count()) || !(1..=200).contains(&password_length) {
        return Err(AppError::LoginInvalidRequest);
    }
    let login = state.auth.login(email, &body.password).await?;
    let cookie = session_cookie(
        &login.access_token,
        login.expires_in,
        state.config.cookie_secure,
    )
    .ok_or_else(|| {
        tracing::warn!("jeton du service d'auth inutilisable dans un cookie");
        AppError::AuthUnavailable
    })?;
    tracing::Span::current().record("role", login.identity.role.as_str());
    let mut response = session_body(&login.identity).into_response();
    response.headers_mut().insert(header::SET_COOKIE, cookie);
    Ok(response)
}

/// `GET /api/v1/session` : rétablit la session au chargement de l'interface (F1-R42).
async fn current(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match authenticate(&state, &headers).await {
        Ok(identity) => session_body(&identity).into_response(),
        Err(response) => response,
    }
}

/// `DELETE /api/v1/session` : 204 et cookie effacé. Le contrat ne prévoit pas de révocation :
/// le jeton expire de lui-même (F1-R27).
async fn logout(State(state): State<AppState>) -> Response {
    (
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, clear_cookie(state.config.cookie_secure))],
    )
        .into_response()
}
