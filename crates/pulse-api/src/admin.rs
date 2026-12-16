//! Défis de l'administration fonctionnelle en base (spec/features/F6-administration.md).
//!
//! Les règles viennent de `pulse_domain::admin` ; ce module ne fait que lire et écrire la
//! table `challenges`. Il ne lit jamais `preferences`, `goals`, `participations` ni
//! `metrics` (F6-R07). Les routes `/api/v1/admin/challenges` sont protégées par le rôle
//! FUNCTIONAL_ADMIN (F6-R01) : la couche est posée sur tout `/admin` dans `lib.rs`.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use pulse_domain::admin::{
    ChallengeInput, FieldIssue, ValidChallenge, check_update, validate_challenge,
};
use pulse_domain::challenge::ChallengeStatus;
use rust_decimal::Decimal;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::{FromRow, PgPool};

use crate::AppState;
use crate::error::{ApiJson, AppError, FieldError};
use crate::session::CurrentUser;

/// Routes de `/api/v1/admin` (F6-R02 à F6-R06).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/challenges", get(list_route).post(create_route))
        .route("/challenges/{challenge_id}", put(update_route))
}

async fn list_route(State(state): State<AppState>) -> Result<Json<Vec<Challenge>>, AppError> {
    list(&state.pool).await.map(Json)
}

/// `createdBy` vient de la session, jamais du corps (F6-R03).
async fn create_route(
    State(state): State<AppState>,
    CurrentUser(admin): CurrentUser,
    ApiJson(input): ApiJson<ChallengeInput>,
) -> Result<(StatusCode, Json<Challenge>), AppError> {
    let challenge = validate_challenge(input).map_err(validation_error)?;
    let created = create(&state.pool, &challenge, &admin.user_id).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_route(
    State(state): State<AppState>,
    Path(challenge_id): Path<String>,
    ApiJson(input): ApiJson<ChallengeInput>,
) -> Result<Json<Challenge>, AppError> {
    let challenge = validate_challenge(input).map_err(validation_error)?;
    update(&state.pool, &challenge_id, &challenge)
        .await
        .map(Json)
}

/// Réponse `Challenge` de spec/api/endpoints.md : jamais `created_by`, jamais rien sur les
/// participants (F6-R07).
#[derive(Debug, Clone, PartialEq, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Challenge {
    pub challenge_id: String,
    pub title: String,
    pub category: String,
    pub description: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub target_value: Decimal,
    pub unit: String,
    pub status: String,
}

const COLUMNS: &str = "challenge_id, title, category::text AS category, description, \
     start_date, end_date, target_value, unit, status::text AS status";

/// Tous les défis, dans l'ordre de création (F6-R02) : `chl-1000` après `chl-999`.
pub async fn list(pool: &PgPool) -> Result<Vec<Challenge>, AppError> {
    let sql =
        format!("SELECT {COLUMNS} FROM challenges ORDER BY length(challenge_id), challenge_id");
    Ok(sqlx::query_as(&sql).fetch_all(pool).await?)
}

/// Crée un défi validé (F6-R03). L'identifiant suit la séquence : `chl-007` après le seed.
pub async fn create(
    pool: &PgPool,
    challenge: &ValidChallenge,
    created_by: &str,
) -> Result<Challenge, AppError> {
    let number: i64 = sqlx::query_scalar("SELECT nextval('challenge_seq')")
        .fetch_one(pool)
        .await?;
    let sql = format!(
        "INSERT INTO challenges (challenge_id, title, category, description, start_date, \
           end_date, target_value, unit, status, created_by) \
         VALUES ($1, $2, $3::category, $4, $5, $6, $7, $8, $9::challenge_status, $10) \
         RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(&sql)
        .bind(challenge_id(number))
        .bind(&challenge.title)
        .bind(label(challenge.category))
        .bind(&challenge.description)
        .bind(challenge.start_date)
        .bind(challenge.end_date)
        .bind(challenge.target_value)
        .bind(challenge.unit.as_str())
        .bind(label(challenge.status))
        .bind(created_by)
        .fetch_one(pool)
        .await?)
}

/// Modifie un défi OPEN ou UPCOMING (F6-R05). Un défi CLOSED reste tel quel : 409
/// `INVALID_STATE` (F6-R06). Les participations ne sont jamais touchées, même quand le
/// défi passe à CLOSED.
pub async fn update(
    pool: &PgPool,
    challenge_id: &str,
    challenge: &ValidChallenge,
) -> Result<Challenge, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<String> = sqlx::query_scalar(
        "SELECT status::text FROM challenges WHERE challenge_id = $1 FOR UPDATE",
    )
    .bind(challenge_id)
    .fetch_optional(&mut *tx)
    .await?;
    let current: ChallengeStatus = parse(current.ok_or(AppError::NotFound)?)?;
    check_update(current).map_err(AppError::InvalidState)?;

    let sql = format!(
        "UPDATE challenges SET title = $2, category = $3::category, description = $4, \
           start_date = $5, end_date = $6, target_value = $7, unit = $8, \
           status = $9::challenge_status \
         WHERE challenge_id = $1 RETURNING {COLUMNS}"
    );
    let updated = sqlx::query_as(&sql)
        .bind(challenge_id)
        .bind(&challenge.title)
        .bind(label(challenge.category))
        .bind(&challenge.description)
        .bind(challenge.start_date)
        .bind(challenge.end_date)
        .bind(challenge.target_value)
        .bind(challenge.unit.as_str())
        .bind(label(challenge.status))
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(updated)
}

/// Champs refusés par `validate_challenge` → 400 `VALIDATION_ERROR` avec `details` (F6-R04).
pub fn validation_error(issues: Vec<FieldIssue>) -> AppError {
    AppError::Validation(
        issues
            .into_iter()
            .map(|issue| FieldError::new(issue.field, issue.message))
            .collect(),
    )
}

/// Valeur d'énumération telle qu'en JSON et en base (`"HYDRATATION"`, `"OPEN"`).
pub(crate) fn label<T: Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text,
        other => unreachable!("énumération sérialisée en chaîne : {other:?}"),
    }
}

fn parse<T: DeserializeOwned>(text: String) -> Result<T, AppError> {
    serde_json::from_value(serde_json::Value::String(text))
        .map_err(|e| AppError::Internal(format!("valeur inattendue en base : {e}")))
}

/// `chl-007`, puis `chl-999`, `chl-1000` : au moins 3 chiffres, jamais tronqué.
fn challenge_id(number: i64) -> String {
    format!("chl-{number:03}")
}

#[cfg(test)]
mod tests {
    use super::challenge_id;

    #[test]
    fn f6_r03_identifiant_sans_troncature() {
        assert_eq!(challenge_id(7), "chl-007");
        assert_eq!(challenge_id(999), "chl-999");
        assert_eq!(challenge_id(1000), "chl-1000");
    }
}
