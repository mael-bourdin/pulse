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
//! Axum ne protège pas une route ajoutée après `route_layer`. La couche appelle `/me` une
//! seule fois et range l'utilisateur dans les extensions ; le handler le lit avec
//! l'extracteur [`CurrentUser`], qui ne rappelle jamais le service.

use axum::extract::{FromRequestParts, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::AppState;
use crate::auth_client::{Identity, Role};
use crate::error::AppError;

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

/// Couche d'un groupe de routes : session valide **et** rôle attendu (`RequireRole<User>` sur
/// `/me/*`, `RequireRole<Admin>` sur `/admin/*`). À poser avec `route_layer`, en dernier.
pub async fn require_role(
    State((state, role)): State<(AppState, Role)>,
    mut request: Request,
    next: Next,
) -> Response {
    // Sans cookie : 401 sans appeler le service, donc jamais de 503 pour une première visite.
    let Some(token) = session_token(request.headers()) else {
        return AppError::Unauthenticated.into_response();
    };
    let identity = match state.auth.me(token).await {
        Ok(identity) => identity,
        Err(error @ (AppError::SessionExpired | AppError::AccountDisabled)) => {
            // Session terminée côté service : le cookie est effacé. Sur un 503, il est gardé.
            let mut response = error.into_response();
            response
                .headers_mut()
                .insert(header::SET_COOKIE, clear_cookie(state.config.cookie_secure));
            return response;
        }
        Err(error) => return error.into_response(),
    };
    tracing::Span::current().record("role", identity.role.as_str());
    if identity.role != role {
        return AppError::Forbidden.into_response();
    }
    request.extensions_mut().insert(CurrentUser(identity));
    next.run(request).await
}
