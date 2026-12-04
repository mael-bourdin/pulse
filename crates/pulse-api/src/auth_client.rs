//! Client du service d'authentification HAC-API-001 : **seul** module qui l'appelle
//! (F1-R20, ADR-12, ACC-QUAL-02). Il ajoute lui-même le préfixe `/api/v1/auth` à
//! `AUTH_SERVICE_URL`, borne chaque appel par `AUTH_TIMEOUT_MS`, valide la réponse et la
//! traduit en erreur PULSE (F1-R22, F1-R23, F1-R26).

use std::time::{Duration, Instant};

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::AppError;

const LOGIN: &str = "/api/v1/auth/login";
const ME: &str = "/api/v1/auth/me";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    FunctionalAdmin,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "USER",
            Self::FunctionalAdmin => "FUNCTIONAL_ADMIN",
        }
    }
}

/// Identité renvoyée par le service, après validation. Le compte est forcément ACTIVE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub role: Role,
}

/// Connexion réussie : l'identité et le jeton à poser dans le cookie (F1-R24).
#[derive(Debug, Clone)]
pub struct Login {
    pub identity: Identity,
    pub access_token: String,
    pub expires_in: u64,
}

/// Réponse brute du service : toute clé absente ou d'un mauvais type rend la réponse invalide.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawIdentity {
    user_id: String,
    email: String,
    display_name: String,
    role: String,
    account_status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLogin {
    #[serde(flatten)]
    identity: RawIdentity,
    access_token: String,
    token_type: String,
    expires_in: i64,
}

/// Erreur selon le moment : à la connexion ou en cours de session (endpoints.md → Erreurs).
#[derive(Clone, Copy)]
enum Moment {
    Login,
    Session,
}

#[derive(Clone)]
pub struct AuthClient {
    http: reqwest::Client,
    base_url: String,
}

impl AuthClient {
    /// `base_url` : `AUTH_SERVICE_URL`, sans le préfixe `/api/v1/auth`.
    pub fn new(base_url: &str, timeout: Duration) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| format!("client HTTP du service d'auth : {e}"))?;
        Ok(Self {
            http,
            base_url: base_url.trim().trim_end_matches('/').to_owned(),
        })
    }

    /// `POST /api/v1/auth/login` : 400, 401, 403 et 503 du service deviennent
    /// `LOGIN_INVALID_REQUEST`, `LOGIN_INVALID_CREDENTIALS`, `ACCOUNT_DISABLED` et
    /// `AUTH_UNAVAILABLE` (F1-R22). Toute autre réponse est un 503 (F1-R23).
    pub async fn login(&self, email: &str, password: &str) -> Result<Login, AppError> {
        let request = self
            .http
            .post(format!("{}{LOGIN}", self.base_url))
            .json(&serde_json::json!({ "email": email, "password": password }));
        let (status, body) = self.send(LOGIN, request).await?;
        match status {
            StatusCode::OK => {}
            StatusCode::BAD_REQUEST => return Err(AppError::LoginInvalidRequest),
            StatusCode::UNAUTHORIZED => return Err(AppError::LoginInvalidCredentials),
            StatusCode::FORBIDDEN => return Err(AppError::AccountDisabledAtLogin),
            _ => return Err(unavailable(LOGIN, "statut non prévu")),
        }
        let raw: RawLogin =
            serde_json::from_slice(&body).map_err(|_| unavailable(LOGIN, "réponse invalide"))?;
        if raw.token_type != "Bearer" {
            return Err(unavailable(LOGIN, "tokenType différent de Bearer"));
        }
        if raw.access_token.is_empty() {
            return Err(unavailable(LOGIN, "accessToken vide"));
        }
        let expires_in = u64::try_from(raw.expires_in)
            .ok()
            .filter(|&seconds| seconds > 0)
            .ok_or_else(|| unavailable(LOGIN, "expiresIn non positif"))?;
        Ok(Login {
            identity: identity(raw.identity, Moment::Login)?,
            access_token: raw.access_token,
            expires_in,
        })
    }

    /// `GET /api/v1/auth/me` avec le jeton du cookie, sans cache (F1-R25) : 401 et 403 du
    /// service deviennent `SESSION_EXPIRED` et `ACCOUNT_DISABLED` ; le reste, 503 (F1-R26).
    pub async fn me(&self, token: &str) -> Result<Identity, AppError> {
        let request = self
            .http
            .get(format!("{}{ME}", self.base_url))
            .bearer_auth(token);
        let (status, body) = self.send(ME, request).await?;
        match status {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED => return Err(AppError::SessionExpired),
            StatusCode::FORBIDDEN => return Err(AppError::AccountDisabled),
            _ => return Err(unavailable(ME, "statut non prévu")),
        }
        let raw: RawIdentity =
            serde_json::from_slice(&body).map_err(|_| unavailable(ME, "réponse invalide"))?;
        identity(raw, Moment::Session)
    }

    /// Envoie la requête et journalise une ligne : endpoint, statut, durée (F1-R31).
    /// Jamais l'URL complète, le jeton, le corps ni le texte d'erreur de `reqwest`,
    /// qui contient l'URL.
    async fn send(
        &self,
        endpoint: &'static str,
        request: reqwest::RequestBuilder,
    ) -> Result<(StatusCode, Vec<u8>), AppError> {
        let start = Instant::now();
        let result = async {
            let response = request.send().await?;
            let status = response.status();
            let body = response.bytes().await?;
            Ok::<_, reqwest::Error>((status, body.to_vec()))
        }
        .await;
        let duration_ms = start.elapsed().as_millis() as u64;
        match result {
            Ok((status, body)) => {
                tracing::info!(
                    endpoint,
                    status = status.as_u16(),
                    duration_ms,
                    "appel au service d'auth"
                );
                Ok((status, body))
            }
            Err(error) => {
                let cause = if error.is_timeout() {
                    "délai dépassé"
                } else if error.is_connect() {
                    "connexion refusée"
                } else {
                    "erreur de transport"
                };
                tracing::warn!(endpoint, duration_ms, cause, "service d'auth injoignable");
                Err(AppError::AuthUnavailable)
            }
        }
    }
}

/// Réponse du service inexploitable : 503, cause journalisée sans donnée sensible (F1-R23).
fn unavailable(endpoint: &'static str, cause: &'static str) -> AppError {
    tracing::warn!(endpoint, cause, "réponse du service d'auth rejetée");
    AppError::AuthUnavailable
}

/// Un compte non ACTIVE est traité comme un 403 du service ; un rôle inconnu, comme un
/// mauvais rôle (F1-R23, Q5.7).
fn identity(raw: RawIdentity, moment: Moment) -> Result<Identity, AppError> {
    if raw.account_status != "ACTIVE" {
        return Err(match moment {
            Moment::Login => AppError::AccountDisabledAtLogin,
            Moment::Session => AppError::AccountDisabled,
        });
    }
    let role = match raw.role.as_str() {
        "USER" => Role::User,
        "FUNCTIONAL_ADMIN" => Role::FunctionalAdmin,
        _ => return Err(AppError::Forbidden),
    };
    Ok(Identity {
        user_id: raw.user_id,
        email: raw.email,
        display_name: raw.display_name,
        role,
    })
}
