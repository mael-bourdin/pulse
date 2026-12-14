//! Client du service d'authentification HAC-API-001 : **seul** module qui l'appelle
//! (F1-R20, ADR-12, ACC-QUAL-02). Il ajoute lui-même le préfixe `/api/v1/auth` à
//! `AUTH_SERVICE_URL`, borne chaque appel par `AUTH_TIMEOUT_MS`, valide la réponse et la
//! traduit en erreur PULSE (F1-R22, F1-R23, F1-R26).

use std::fmt;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::AppError;

const LOGIN: &str = "/api/v1/auth/login";
const ME: &str = "/api/v1/auth/me";

/// Taille maximale d'une réponse du service. Les réponses du contrat font quelques
/// centaines d'octets : au-delà, la réponse est inexploitable (503, F1-R23) et n'est pas
/// gardée en mémoire jusqu'au délai.
const MAX_RESPONSE_BYTES: usize = 16 * 1024;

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
/// `Debug` est écrit à la main : ni e-mail ni `user_id` dans un journal (F1-R31).
#[derive(Clone, PartialEq, Eq)]
pub struct Identity {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub role: Role,
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("user_id", &"***")
            .field("email", &"***")
            .field("display_name", &self.display_name)
            .field("role", &self.role)
            .finish()
    }
}

/// Connexion réussie : l'identité et le jeton à poser dans le cookie (F1-R24).
/// `Debug` est écrit à la main : jamais le jeton dans un journal (F1-R31).
#[derive(Clone)]
pub struct Login {
    pub identity: Identity,
    pub access_token: String,
    pub expires_in: u64,
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("identity", &self.identity)
            .field("access_token", &"***")
            .field("expires_in", &self.expires_in)
            .finish()
    }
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
        // Aucune redirection suivie : un 3xx est un statut non prévu (503, F1-R23), et
        // `/me` ne doit envoyer le jeton qu'au service lui-même.
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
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
        let response = self.send(LOGIN, request).await?;
        finish(LOGIN, response, parse_login)
    }

    /// `GET /api/v1/auth/me` avec le jeton du cookie, sans cache (F1-R25) : 401 et 403 du
    /// service deviennent `SESSION_EXPIRED` et `ACCOUNT_DISABLED` ; le reste, 503 (F1-R26).
    pub async fn me(&self, token: &str) -> Result<Identity, AppError> {
        let request = self
            .http
            .get(format!("{}{ME}", self.base_url))
            .bearer_auth(token);
        let response = self.send(ME, request).await?;
        finish(ME, response, parse_me)
    }

    /// Envoie la requête et lit le corps, borné à `MAX_RESPONSE_BYTES` (`None` au-delà).
    /// Si le service est injoignable, journalise la cause, sans l'URL ni le texte d'erreur
    /// de `reqwest`, qui contient l'URL ; sinon, `finish` écrit la ligne de l'appel.
    async fn send(
        &self,
        endpoint: &'static str,
        request: reqwest::RequestBuilder,
    ) -> Result<Response, AppError> {
        let start = Instant::now();
        let result = async {
            let mut response = request.send().await?;
            let status = response.status();
            let mut body = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                    return Ok((status, None));
                }
                body.extend_from_slice(&chunk);
            }
            Ok::<_, reqwest::Error>((status, Some(body)))
        }
        .await;
        let duration_ms = start.elapsed().as_millis() as u64;
        match result {
            Ok((status, body)) => Ok(Response {
                status,
                body,
                duration_ms,
            }),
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

/// Réponse reçue du service ; `body` vaut `None` si elle dépasse `MAX_RESPONSE_BYTES`.
struct Response {
    status: StatusCode,
    body: Option<Vec<u8>>,
    duration_ms: u64,
}

/// Réponse refusée : l'erreur PULSE et, si la réponse est anormale, sa cause (F1-R23).
struct Rejected {
    error: AppError,
    cause: Option<&'static str>,
}

impl Rejected {
    /// Refus prévu par le contrat (400, 401, 403) : rien d'anormal.
    fn refused(error: AppError) -> Self {
        Self { error, cause: None }
    }

    /// Réponse inexploitable : 503.
    fn invalid(cause: &'static str) -> Self {
        Self {
            error: AppError::AuthUnavailable,
            cause: Some(cause),
        }
    }
}

/// Interprète la réponse et écrit **une** ligne de journal pour l'appel : endpoint,
/// statut, durée, et la cause si la réponse est rejetée (F1-R31). Jamais le corps.
fn finish<T>(
    endpoint: &'static str,
    response: Response,
    parse: fn(StatusCode, &[u8]) -> Result<T, Rejected>,
) -> Result<T, AppError> {
    let status = response.status;
    let parsed = match &response.body {
        Some(body) => parse(status, body),
        None => Err(Rejected::invalid("réponse trop grande")),
    };
    let (status, duration_ms) = (status.as_u16(), response.duration_ms);
    match &parsed {
        Err(Rejected {
            cause: Some(cause), ..
        }) => tracing::warn!(
            endpoint,
            status,
            duration_ms,
            cause,
            "réponse du service d'auth rejetée"
        ),
        _ => tracing::info!(endpoint, status, duration_ms, "appel au service d'auth"),
    }
    parsed.map_err(|rejected| rejected.error)
}

fn parse_login(status: StatusCode, body: &[u8]) -> Result<Login, Rejected> {
    match status {
        StatusCode::OK => {}
        StatusCode::BAD_REQUEST => return Err(Rejected::refused(AppError::LoginInvalidRequest)),
        StatusCode::UNAUTHORIZED => {
            return Err(Rejected::refused(AppError::LoginInvalidCredentials));
        }
        StatusCode::FORBIDDEN => return Err(Rejected::refused(AppError::AccountDisabledAtLogin)),
        _ => return Err(Rejected::invalid("statut non prévu")),
    }
    let raw: RawLogin =
        serde_json::from_slice(body).map_err(|_| Rejected::invalid("réponse invalide"))?;
    if raw.token_type != "Bearer" {
        return Err(Rejected::invalid("tokenType différent de Bearer"));
    }
    if raw.access_token.is_empty() {
        return Err(Rejected::invalid("accessToken vide"));
    }
    let expires_in = u64::try_from(raw.expires_in)
        .ok()
        .filter(|&seconds| seconds > 0)
        .ok_or_else(|| Rejected::invalid("expiresIn non positif"))?;
    Ok(Login {
        identity: identity(raw.identity, Moment::Login)?,
        access_token: raw.access_token,
        expires_in,
    })
}

fn parse_me(status: StatusCode, body: &[u8]) -> Result<Identity, Rejected> {
    match status {
        StatusCode::OK => {}
        StatusCode::UNAUTHORIZED => return Err(Rejected::refused(AppError::SessionExpired)),
        StatusCode::FORBIDDEN => return Err(Rejected::refused(AppError::AccountDisabled)),
        _ => return Err(Rejected::invalid("statut non prévu")),
    }
    let raw: RawIdentity =
        serde_json::from_slice(body).map_err(|_| Rejected::invalid("réponse invalide"))?;
    identity(raw, Moment::Session)
}

/// Un compte non ACTIVE est traité comme un 403 du service ; un rôle inconnu, comme un
/// mauvais rôle (F1-R23, Q5.7).
fn identity(raw: RawIdentity, moment: Moment) -> Result<Identity, Rejected> {
    if raw.account_status != "ACTIVE" {
        return Err(Rejected::refused(match moment {
            Moment::Login => AppError::AccountDisabledAtLogin,
            Moment::Session => AppError::AccountDisabled,
        }));
    }
    let role = match raw.role.as_str() {
        "USER" => Role::User,
        "FUNCTIONAL_ADMIN" => Role::FunctionalAdmin,
        _ => {
            return Err(Rejected {
                error: AppError::Forbidden,
                cause: Some("rôle inconnu"),
            });
        }
    };
    Ok(Identity {
        user_id: raw.user_id,
        email: raw.email,
        display_name: raw.display_name,
        role,
    })
}
