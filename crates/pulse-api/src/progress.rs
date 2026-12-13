//! Synthèse de progression `GET /me/progress` (spec/features/F5-progression.md).
//!
//! Tout est lu pour l'utilisateur de la session, rien d'un autre (F5-R01) ; les règles viennent
//! de `pulse_domain::progress`. Une donnée absente donne `null` ou une liste vide, jamais une
//! erreur (F5-R07).

use axum::extract::State;
use axum::{Json, Router, routing};
use chrono::NaiveDate;
use pulse_domain::goal::GoalStatus;
use pulse_domain::progress::{goal_counts, indicators, latest_period};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use crate::AppState;
use crate::challenges::{self, ChallengeView};
use crate::error::AppError;
use crate::goals::{self, GoalView};
use crate::session::CurrentUser;

pub fn routes() -> Router<AppState> {
    Router::new().route("/progress", routing::get(read))
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<ProgressSummary>, AppError> {
    summary(&state.pool, &user.user_id).await.map(Json)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressSummary {
    pub period: Option<Period>,
    pub metrics: Vec<Metric>,
    pub goals: GoalsSummary,
    pub challenges: ChallengesSummary,
}

#[derive(Debug, Serialize)]
pub struct Period {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    pub metric_type: &'static str,
    pub label: &'static str,
    pub value: Option<Decimal>,
    pub unit: &'static str,
}

#[derive(Debug, Serialize)]
pub struct GoalsSummary {
    pub active: usize,
    pub suspended: usize,
    pub closed: usize,
    pub items: Vec<GoalView>,
}

#[derive(Debug, Serialize)]
pub struct ChallengesSummary {
    pub active: usize,
    pub items: Vec<ChallengeView>,
}

#[derive(FromRow)]
struct MetricRow {
    metric_type: String,
    value: Decimal,
    period_start: NaiveDate,
    period_end: NaiveDate,
}

pub async fn summary(pool: &PgPool, user_id: &str) -> Result<ProgressSummary, AppError> {
    let rows: Vec<MetricRow> = sqlx::query_as(
        "SELECT metric_type, value, period_start, period_end FROM metrics WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    // Seules les mesures de la période la plus récente comptent (F5-R02).
    let periods: Vec<_> = rows
        .iter()
        .map(|row| (row.period_start, row.period_end))
        .collect();
    let period = latest_period(&periods);
    let measures: Vec<(&str, Decimal)> = rows
        .iter()
        .filter(|row| Some((row.period_start, row.period_end)) == period)
        .map(|row| (row.metric_type.as_str(), row.value))
        .collect();
    let metrics = indicators(&measures)
        .into_iter()
        .map(|indicator| Metric {
            metric_type: indicator.metric_type,
            label: indicator.label,
            value: indicator.value,
            unit: indicator.unit,
        })
        .collect();

    // Les compteurs viennent des vraies lignes, jamais des métriques de DATA (F5-R04).
    let all_goals = goals::list(pool, user_id).await?;
    let statuses: Vec<GoalStatus> = all_goals.iter().map(|view| view.goal.status).collect();
    let counts = goal_counts(&statuses);
    let goal_items = all_goals
        .into_iter()
        .filter(|view| view.goal.status == GoalStatus::Active)
        .collect();

    let challenge_items: Vec<ChallengeView> = challenges::list(pool, user_id)
        .await?
        .into_iter()
        .filter(|view| {
            view.my_participation
                .as_ref()
                .is_some_and(|participation| participation.status == "ACTIVE")
        })
        .collect();

    Ok(ProgressSummary {
        period: period.map(|(start, end)| Period { start, end }),
        metrics,
        goals: GoalsSummary {
            active: counts.active,
            suspended: counts.suspended,
            closed: counts.closed,
            items: goal_items,
        },
        challenges: ChallengesSummary {
            active: challenge_items.len(),
            items: challenge_items,
        },
    })
}
