//! Défis vus par un utilisateur (spec/features/F4-defis.md).
//!
//! Les règles viennent de `pulse_domain::challenge` ; ce module lit et écrit la base. Chaque
//! requête sur `participations` filtre sur `user_id`, qui vient de la session : rien d'un autre
//! participant n'est lu (F4-R09). Les routes `/api/v1/me/challenges` s'appuient dessus.

use axum::extract::{Path, State};
use axum::{Json, Router, routing};
use chrono::NaiveDate;
use pulse_domain::challenge::{
    ChallengeError, ChallengeStatus, ParticipationStatus, can_join, check_join, check_leave,
    my_participation,
};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};

use crate::AppState;
use crate::error::AppError;
use crate::session::CurrentUser;

/// Réponse `Participation` de spec/api/endpoints.md : aucun identifiant.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Participation {
    pub status: String,
    pub joined_at: NaiveDate,
    pub progress_value: Decimal,
}

/// Réponse `ChallengeView` : le défi (sans `created_by`), ma participation et `canJoin`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChallengeView {
    #[serde(flatten)]
    pub challenge: Challenge,
    pub my_participation: Option<Participation>,
    pub can_join: bool,
}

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

#[derive(FromRow)]
struct ParticipationRow {
    challenge_id: String,
    status: String,
    joined_at: NaiveDate,
    progress_value: Decimal,
}

impl From<ChallengeError> for AppError {
    fn from(error: ChallengeError) -> Self {
        match error {
            ChallengeError::NotYetStarted | ChallengeError::Finished => {
                Self::ChallengeNotJoinable(error.message())
            }
            ChallengeError::AlreadyJoined => Self::AlreadyJoined,
            ChallengeError::NotJoined => Self::NotJoined,
        }
    }
}

/// Routes `/me/challenges` (F4). Le contrôle de rôle est posé par le groupe `/me` ; l'utilisateur
/// vient de la session, jamais du corps ni de l'URL (F4-R09).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/challenges", routing::get(list_challenges))
        .route("/challenges/{challenge_id}", routing::get(read_challenge))
        .route(
            "/challenges/{challenge_id}/join",
            routing::post(join_challenge),
        )
        .route(
            "/challenges/{challenge_id}/leave",
            routing::post(leave_challenge),
        )
}

async fn list_challenges(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Vec<ChallengeView>>, AppError> {
    list(&state.pool, &user.user_id).await.map(Json)
}

async fn read_challenge(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(challenge_id): Path<String>,
) -> Result<Json<ChallengeView>, AppError> {
    get(&state.pool, &user.user_id, &challenge_id)
        .await
        .map(Json)
}

async fn join_challenge(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(challenge_id): Path<String>,
) -> Result<Json<ChallengeView>, AppError> {
    join(&state.pool, &user.user_id, &challenge_id, (state.today)())
        .await
        .map(Json)
}

async fn leave_challenge(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(challenge_id): Path<String>,
) -> Result<Json<ChallengeView>, AppError> {
    leave(&state.pool, &user.user_id, &challenge_id)
        .await
        .map(Json)
}

/// Tous les défis, dans l'ordre de création (F4-R01, R02).
pub async fn list(pool: &PgPool, user_id: &str) -> Result<Vec<ChallengeView>, AppError> {
    let mut connection = pool.acquire().await?;
    views(&mut connection, user_id, None).await
}

/// Un défi ; inconnu : 404 (F4-R10).
pub async fn get(
    pool: &PgPool,
    user_id: &str,
    challenge_id: &str,
) -> Result<ChallengeView, AppError> {
    let mut connection = pool.acquire().await?;
    view(&mut connection, user_id, challenge_id).await
}

/// Rejoint un défi ouvert : nouvelle participation ACTIVE, progression 0 (F4-R04 à R07).
pub async fn join(
    pool: &PgPool,
    user_id: &str,
    challenge_id: &str,
    today: NaiveDate,
) -> Result<ChallengeView, AppError> {
    let mut tx = pool.begin().await?;
    let status = challenge_status(&mut tx, challenge_id).await?;
    let mine = my_statuses(&mut tx, user_id, challenge_id).await?;
    check_join(status, &mine)?;

    // `lpad` tronquerait au-delà de 999 : le numéro est formaté ici, sur au moins 3 chiffres.
    let number: i64 = sqlx::query_scalar("SELECT nextval('participation_seq')")
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO participations (participation_id, challenge_id, user_id, joined_at, \
           progress_value, status) \
         VALUES ($1, $2, $3, $4, 0, 'ACTIVE')",
    )
    .bind(format!("part-{number:03}"))
    .bind(challenge_id)
    .bind(user_id)
    .bind(today)
    .execute(&mut *tx)
    .await
    // Deux requêtes simultanées : l'index unique n'en laisse passer qu'une (F4-R06).
    .map_err(
        |error| match error.as_database_error().and_then(|e| e.constraint()) {
            Some("one_active_participation") => AppError::AlreadyJoined,
            _ => error.into(),
        },
    )?;

    let joined = view(&mut tx, user_id, challenge_id).await?;
    tx.commit().await?;
    Ok(joined)
}

/// Quitte un défi : la participation active passe à LEFT, l'historique reste (F4-R08).
pub async fn leave(
    pool: &PgPool,
    user_id: &str,
    challenge_id: &str,
) -> Result<ChallengeView, AppError> {
    let mut tx = pool.begin().await?;
    challenge_status(&mut tx, challenge_id).await?;
    check_leave(&my_statuses(&mut tx, user_id, challenge_id).await?)?;

    let updated = sqlx::query(
        "UPDATE participations SET status = 'LEFT' \
         WHERE challenge_id = $1 AND user_id = $2 AND status = 'ACTIVE'",
    )
    .bind(challenge_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        // Une requête simultanée l'a déjà quitté.
        return Err(AppError::NotJoined);
    }

    let left = view(&mut tx, user_id, challenge_id).await?;
    tx.commit().await?;
    Ok(left)
}

async fn view(
    connection: &mut PgConnection,
    user_id: &str,
    challenge_id: &str,
) -> Result<ChallengeView, AppError> {
    views(connection, user_id, Some(challenge_id))
        .await?
        .pop()
        .ok_or(AppError::NotFound)
}

async fn views(
    connection: &mut PgConnection,
    user_id: &str,
    only: Option<&str>,
) -> Result<Vec<ChallengeView>, AppError> {
    let challenges: Vec<Challenge> = sqlx::query_as(
        "SELECT challenge_id, title, category::text AS category, description, start_date, \
           end_date, target_value, unit, status::text AS status \
         FROM challenges WHERE $1::text IS NULL OR challenge_id = $1 ORDER BY length(challenge_id), challenge_id",
    )
    .bind(only)
    .fetch_all(&mut *connection)
    .await?;
    let rows: Vec<ParticipationRow> = sqlx::query_as(
        "SELECT challenge_id, status::text AS status, joined_at, progress_value \
         FROM participations WHERE user_id = $1 ORDER BY length(participation_id), participation_id",
    )
    .bind(user_id)
    .fetch_all(&mut *connection)
    .await?;

    challenges
        .into_iter()
        .map(|challenge| {
            let mine: Vec<&ParticipationRow> = rows
                .iter()
                .filter(|row| row.challenge_id == challenge.challenge_id)
                .collect();
            let history = mine
                .iter()
                .map(|row| Ok((participation_status(&row.status)?, row.joined_at)))
                .collect::<Result<Vec<_>, AppError>>()?;
            let statuses: Vec<_> = history.iter().map(|(status, _)| *status).collect();
            Ok(ChallengeView {
                can_join: can_join(parse_challenge_status(&challenge.status)?, &statuses),
                my_participation: my_participation(&history).map(|position| Participation {
                    status: mine[position].status.clone(),
                    joined_at: mine[position].joined_at,
                    progress_value: mine[position].progress_value,
                }),
                challenge,
            })
        })
        .collect()
}

/// Statut du défi, verrouillé en lecture le temps de la transaction ; inconnu : 404.
async fn challenge_status(
    connection: &mut PgConnection,
    challenge_id: &str,
) -> Result<ChallengeStatus, AppError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status::text FROM challenges WHERE challenge_id = $1 FOR SHARE")
            .bind(challenge_id)
            .fetch_optional(connection)
            .await?;
    parse_challenge_status(&status.ok_or(AppError::NotFound)?)
}

async fn my_statuses(
    connection: &mut PgConnection,
    user_id: &str,
    challenge_id: &str,
) -> Result<Vec<ParticipationStatus>, AppError> {
    let statuses: Vec<String> = sqlx::query_scalar(
        "SELECT status::text FROM participations WHERE challenge_id = $1 AND user_id = $2",
    )
    .bind(challenge_id)
    .bind(user_id)
    .fetch_all(connection)
    .await?;
    statuses.iter().map(|s| participation_status(s)).collect()
}

fn parse_challenge_status(text: &str) -> Result<ChallengeStatus, AppError> {
    match text {
        "OPEN" => Ok(ChallengeStatus::Open),
        "UPCOMING" => Ok(ChallengeStatus::Upcoming),
        "CLOSED" => Ok(ChallengeStatus::Closed),
        other => Err(AppError::Internal(format!(
            "statut de défi inconnu : {other}"
        ))),
    }
}

fn participation_status(text: &str) -> Result<ParticipationStatus, AppError> {
    match text {
        "ACTIVE" => Ok(ParticipationStatus::Active),
        "LEFT" => Ok(ParticipationStatus::Left),
        "COMPLETED" => Ok(ParticipationStatus::Completed),
        other => Err(AppError::Internal(format!(
            "participation inconnue : {other}"
        ))),
    }
}
