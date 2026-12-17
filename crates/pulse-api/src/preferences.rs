use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use pulse_domain::preferences::Preferences;
use serde_json::Value;
use sqlx::PgPool;

use crate::AppState;
use crate::error::{ApiJson, AppError};
use crate::session::CurrentUser;

pub fn routes() -> Router<AppState> {
    Router::new().route("/preferences", get(read).put(save))
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Preferences>, AppError> {
    find(&state.pool, &user.user_id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

async fn save(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(preferences): ApiJson<Preferences>,
) -> Result<Json<Preferences>, AppError> {
    upsert(&state.pool, &user.user_id, &preferences)
        .await
        .map(Json)
}

const AS_JSON: &str = "jsonb_build_object(\
    'themePrioritaire', theme_prioritaire, \
    'notifications', notifications, \
    'frequenceRappel', frequence_rappel, \
    'momentPrefere', moment_prefere, \
    'participationDefis', participation_defis)";

pub async fn find(pool: &PgPool, user_id: &str) -> Result<Option<Preferences>, AppError> {
    let row: Option<Value> = sqlx::query_scalar(&format!(
        "SELECT {AS_JSON} FROM preferences WHERE user_id = $1"
    ))
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.map(from_row).transpose()
}

pub async fn upsert(
    pool: &PgPool,
    user_id: &str,
    preferences: &Preferences,
) -> Result<Preferences, AppError> {
    let body = serde_json::to_value(preferences)
        .map_err(|error| AppError::Internal(format!("préférences : {error}")))?;
    let mut tx = pool.begin().await?;
    let updated: Option<Value> = sqlx::query_scalar(&format!(
        "UPDATE preferences SET (theme_prioritaire, notifications, frequence_rappel, \
           moment_prefere, participation_defis) = (\
             SELECT \"themePrioritaire\", x.notifications, \"frequenceRappel\", \"momentPrefere\", \
               \"participationDefis\" \
             FROM jsonb_to_record($2) AS x(\"themePrioritaire\" category, notifications boolean, \
               \"frequenceRappel\" reminder_frequency, \"momentPrefere\" preferred_moment, \
               \"participationDefis\" boolean)), \
           updated_at = now() \
         WHERE user_id = $1 \
         RETURNING {AS_JSON}"
    ))
    .bind(user_id)
    .bind(&body)
    .fetch_optional(&mut *tx)
    .await?;
    let saved = match updated {
        Some(row) => row,
        None => {
            let number: i64 = sqlx::query_scalar("SELECT nextval('preference_seq')")
                .fetch_one(&mut *tx)
                .await?;
            sqlx::query_scalar(&format!(
                "INSERT INTO preferences (preference_id, user_id, theme_prioritaire, \
                   notifications, frequence_rappel, moment_prefere, participation_defis) \
                 SELECT $3, $1, \
                   \"themePrioritaire\", notifications, \"frequenceRappel\", \"momentPrefere\", \
                   \"participationDefis\" \
                 FROM jsonb_to_record($2) AS x(\"themePrioritaire\" category, \
                   notifications boolean, \"frequenceRappel\" reminder_frequency, \
                   \"momentPrefere\" preferred_moment, \"participationDefis\" boolean) \
                 ON CONFLICT (user_id) DO UPDATE SET \
                   theme_prioritaire = EXCLUDED.theme_prioritaire, \
                   notifications = EXCLUDED.notifications, \
                   frequence_rappel = EXCLUDED.frequence_rappel, \
                   moment_prefere = EXCLUDED.moment_prefere, \
                   participation_defis = EXCLUDED.participation_defis, \
                   updated_at = now() \
                 RETURNING {AS_JSON}"
            ))
            .bind(user_id)
            .bind(&body)
            .bind(format!("pref-{number:03}"))
            .fetch_one(&mut *tx)
            .await?
        }
    };
    tx.commit().await?;
    from_row(saved)
}

fn from_row(row: Value) -> Result<Preferences, AppError> {
    serde_json::from_value(row)
        .map_err(|error| AppError::Internal(format!("préférences en base : {error}")))
}
