use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use pulse_domain::goal::{
    self, Category, GoalStatus, StateError, Transition, Unit, apply_transition, check_editable,
    check_progress_allowed, progress_percent, validate_end_date_change, validate_label,
    validate_new_end_date, validate_progress, validate_target,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sqlx::PgPool;

use crate::AppState;
use crate::error::{ApiJson, AppError, FieldError};
use crate::session::CurrentUser;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    pub goal_id: String,
    pub label: String,
    pub category: Category,
    pub target_value: Decimal,
    pub current_value: Decimal,
    pub unit: Unit,
    pub status: GoalStatus,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalView {
    #[serde(flatten)]
    pub goal: Goal,
    pub progress_percent: u8,
}

impl From<Goal> for GoalView {
    fn from(goal: Goal) -> Self {
        Self {
            progress_percent: progress_percent(goal.current_value, goal.target_value),
            goal,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewGoal {
    label: String,
    category: Category,
    target_value: Decimal,
    unit: String,
    end_date: Option<NaiveDate>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GoalChanges {
    #[serde(default, deserialize_with = "present")]
    label: Option<String>,
    #[serde(default, deserialize_with = "present")]
    category: Option<Category>,
    #[serde(default, deserialize_with = "present")]
    target_value: Option<Decimal>,
    #[serde(default, deserialize_with = "present")]
    unit: Option<String>,
    #[serde(default, deserialize_with = "present")]
    end_date: Option<Option<NaiveDate>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewProgress {
    current_value: Decimal,
}

fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    value: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(value).map(Some)
}

impl From<goal::FieldError> for AppError {
    fn from(error: goal::FieldError) -> Self {
        Self::Validation(vec![FieldError::new(error.field(), &error.to_string())])
    }
}

impl From<StateError> for AppError {
    fn from(error: StateError) -> Self {
        Self::InvalidState(error.message())
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/goals", get(read_all).post(create))
        .route("/goals/{goal_id}", patch(edit))
        .route("/goals/{goal_id}/progress", put(set_progress))
        .route(
            "/goals/{goal_id}/suspend",
            post(|state, user, id| transition(state, user, id, Transition::Suspend)),
        )
        .route(
            "/goals/{goal_id}/reactivate",
            post(|state, user, id| transition(state, user, id, Transition::Reactivate)),
        )
        .route(
            "/goals/{goal_id}/close",
            post(|state, user, id| transition(state, user, id, Transition::Close)),
        )
}

async fn read_all(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Vec<GoalView>>, AppError> {
    list(&state.pool, &user.user_id).await.map(Json)
}

async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(body): ApiJson<NewGoal>,
) -> Result<(StatusCode, Json<GoalView>), AppError> {
    let today = (state.today)();
    let mut errors = Vec::new();
    let label = keep(validate_label(&body.label), &mut errors);
    let target_value = keep(validate_target(body.target_value), &mut errors);
    let unit = keep(body.unit.parse::<Unit>(), &mut errors);
    let end_date = keep(validate_new_end_date(body.end_date, today), &mut errors);
    let (Some(label), Some(target_value), Some(unit), Some(end_date)) =
        (label, target_value, unit, end_date)
    else {
        return Err(AppError::Validation(errors));
    };

    let goal_id: String =
        sqlx::query_scalar("SELECT 'goal-' || lpad(nextval('goal_seq')::text, 3, '0')")
            .fetch_one(&state.pool)
            .await?;
    let goal = Goal {
        goal_id,
        label,
        category: body.category,
        target_value,
        current_value: Decimal::ZERO,
        unit,
        status: GoalStatus::Active,
        start_date: today,
        end_date,
    };
    sqlx::query(
        "INSERT INTO goals (goal_id, user_id, label, category, target_value, current_value, \
           unit, status, start_date, end_date) \
         SELECT \"goalId\", $1, label, category, \"targetValue\", \"currentValue\", unit, status, \
           \"startDate\", \"endDate\" \
         FROM jsonb_to_record($2) AS x(\"goalId\" text, label text, category category, \
           \"targetValue\" numeric, \"currentValue\" numeric, unit text, status goal_status, \
           \"startDate\" date, \"endDate\" date)",
    )
    .bind(&user.user_id)
    .bind(to_json(&goal)?)
    .execute(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(goal.into())))
}

async fn edit(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(body): ApiJson<GoalChanges>,
) -> Result<Json<GoalView>, AppError> {
    let GoalChanges {
        label,
        category,
        target_value,
        unit,
        end_date,
    } = body;
    if label.is_none()
        && category.is_none()
        && target_value.is_none()
        && unit.is_none()
        && end_date.is_none()
    {
        return Err(AppError::Validation(Vec::new()));
    }
    let mut errors = Vec::new();
    let label = label.and_then(|label| keep(validate_label(&label), &mut errors));
    let target_value = target_value.and_then(|value| keep(validate_target(value), &mut errors));
    let unit = unit.and_then(|unit| keep(unit.parse::<Unit>(), &mut errors));
    if !errors.is_empty() {
        return Err(AppError::Validation(errors));
    }

    let today = (state.today)();
    update(&state.pool, &user.user_id, &goal_id, |goal| {
        let end_date = match end_date {
            Some(requested) => validate_end_date_change(goal.end_date, requested, today)?,
            None => goal.end_date,
        };
        check_editable(goal.status)?;
        goal.label = label.unwrap_or_else(|| goal.label.clone());
        goal.category = category.unwrap_or(goal.category);
        goal.target_value = target_value.unwrap_or(goal.target_value);
        goal.unit = unit.unwrap_or(goal.unit);
        goal.end_date = end_date;
        Ok(())
    })
    .await
    .map(Json)
}

async fn set_progress(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(goal_id): Path<String>,
    ApiJson(body): ApiJson<NewProgress>,
) -> Result<Json<GoalView>, AppError> {
    let current_value = validate_progress(body.current_value)?;
    update(&state.pool, &user.user_id, &goal_id, |goal| {
        check_progress_allowed(goal.status)?;
        goal.current_value = current_value;
        Ok(())
    })
    .await
    .map(Json)
}

async fn transition(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(goal_id): Path<String>,
    transition: Transition,
) -> Result<Json<GoalView>, AppError> {
    let today = (state.today)();
    update(&state.pool, &user.user_id, &goal_id, |goal| {
        (goal.status, goal.end_date) =
            apply_transition(goal.status, transition, goal.end_date, today)?;
        Ok(())
    })
    .await
    .map(Json)
}

fn keep<T>(result: Result<T, goal::FieldError>, errors: &mut Vec<FieldError>) -> Option<T> {
    result
        .map_err(|error| errors.push(FieldError::new(error.field(), &error.to_string())))
        .ok()
}

const AS_JSON: &str = "jsonb_build_object(\
    'goalId', goal_id, 'label', label, 'category', category, 'targetValue', target_value, \
    'currentValue', current_value, 'unit', unit, 'status', status, 'startDate', start_date, \
    'endDate', end_date)";

pub async fn list(pool: &PgPool, user_id: &str) -> Result<Vec<GoalView>, AppError> {
    let rows: Vec<Value> = sqlx::query_scalar(&format!(
        "SELECT {AS_JSON} FROM goals WHERE user_id = $1 ORDER BY goal_id"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| from_json(row).map(GoalView::from))
        .collect()
}

async fn update(
    pool: &PgPool,
    user_id: &str,
    goal_id: &str,
    change: impl FnOnce(&mut Goal) -> Result<(), AppError>,
) -> Result<GoalView, AppError> {
    let mut tx = pool.begin().await?;
    let row: Value = sqlx::query_scalar(&format!(
        "SELECT {AS_JSON} FROM goals WHERE goal_id = $1 AND user_id = $2 FOR UPDATE"
    ))
    .bind(goal_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound)?;
    let mut goal = from_json(row)?;
    change(&mut goal)?;
    sqlx::query(
        "UPDATE goals SET (label, category, target_value, current_value, unit, status, end_date) = (\
           SELECT x.label, x.category, \"targetValue\", \"currentValue\", x.unit, x.status, \"endDate\" \
           FROM jsonb_to_record($3) AS x(label text, category category, \"targetValue\" numeric, \
             \"currentValue\" numeric, unit text, status goal_status, \"endDate\" date)) \
         WHERE goal_id = $1 AND user_id = $2",
    )
    .bind(goal_id)
    .bind(user_id)
    .bind(to_json(&goal)?)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(goal.into())
}

fn to_json(goal: &Goal) -> Result<Value, AppError> {
    serde_json::to_value(goal).map_err(|error| AppError::Internal(format!("objectif : {error}")))
}

fn from_json(row: Value) -> Result<Goal, AppError> {
    serde_json::from_value(row)
        .map_err(|error| AppError::Internal(format!("objectif en base : {error}")))
}
