//! Contenus de l'administration fonctionnelle en base (F6-R08, SHOULD).
//!
//! Les règles viennent de `pulse_domain::content` ; ce module ne lit et n'écrit que la table
//! `contents` (F6-R07). Les routes sont montées sous `/admin`, derrière le rôle
//! FUNCTIONAL_ADMIN (F6-R01, voir `lib.rs`).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use pulse_domain::content::{ContentInput, ValidContent, published_at, validate_content};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use crate::AppState;
use crate::admin::{label, validation_error};
use crate::error::{ApiJson, AppError};
use crate::session::CurrentUser;

/// Routes `/contents` de `/api/v1/admin` (F6-R08).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/contents", get(list_route).post(create_route))
        .route("/contents/{content_id}", put(update_route))
}

async fn list_route(State(state): State<AppState>) -> Result<Json<Vec<Content>>, AppError> {
    list(&state.pool).await.map(Json)
}

/// `authorId` vient de la session, jamais du corps.
async fn create_route(
    State(state): State<AppState>,
    CurrentUser(admin): CurrentUser,
    ApiJson(input): ApiJson<ContentInput>,
) -> Result<(StatusCode, Json<Content>), AppError> {
    let content = validate_content(input).map_err(validation_error)?;
    let created = create(&state.pool, &content, &admin.user_id, (state.today)()).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_route(
    State(state): State<AppState>,
    Path(content_id): Path<String>,
    ApiJson(input): ApiJson<ContentInput>,
) -> Result<Json<Content>, AppError> {
    let content = validate_content(input).map_err(validation_error)?;
    update(&state.pool, &content_id, &content, (state.today)())
        .await
        .map(Json)
}

/// Réponse `Content` de spec/api/endpoints.md : jamais `authorId`.
#[derive(Debug, Clone, PartialEq, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Content {
    pub content_id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub content_type: String,
    pub category: String,
    pub status: String,
    pub published_at: Option<NaiveDate>,
    pub updated_at: NaiveDate,
}

const COLUMNS: &str = "content_id, title, type::text AS content_type, \
     category::text AS category, status::text AS status, published_at, updated_at";

/// Tous les contenus, dans l'ordre de création : `cnt-1000` après `cnt-999`.
pub async fn list(pool: &PgPool) -> Result<Vec<Content>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM contents ORDER BY length(content_id), content_id");
    Ok(sqlx::query_as(&sql).fetch_all(pool).await?)
}

/// Crée un contenu : `cnt-006` après le seed, `updatedAt` à la date du jour.
pub async fn create(
    pool: &PgPool,
    content: &ValidContent,
    author_id: &str,
    today: NaiveDate,
) -> Result<Content, AppError> {
    let number: i64 = sqlx::query_scalar("SELECT nextval('content_seq')")
        .fetch_one(pool)
        .await?;
    let sql = format!(
        "INSERT INTO contents (content_id, title, type, category, status, published_at, \
           updated_at, author_id) \
         VALUES ($1, $2, $3::content_type, $4::category, $5::content_status, $6, $7, $8) \
         RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(&sql)
        .bind(format!("cnt-{number:03}"))
        .bind(&content.title)
        .bind(label(content.content_type))
        .bind(label(content.category))
        .bind(label(content.status))
        .bind(published_at(content.status, None, today))
        .bind(today)
        .bind(author_id)
        .fetch_one(pool)
        .await?)
}

/// Modifie un contenu (F6-R08) : `publishedAt` suit le statut, `updatedAt` passe à la date
/// du jour. L'auteur d'origine reste.
pub async fn update(
    pool: &PgPool,
    content_id: &str,
    content: &ValidContent,
    today: NaiveDate,
) -> Result<Content, AppError> {
    let mut tx = pool.begin().await?;
    let previous: Option<Option<NaiveDate>> =
        sqlx::query_scalar("SELECT published_at FROM contents WHERE content_id = $1 FOR UPDATE")
            .bind(content_id)
            .fetch_optional(&mut *tx)
            .await?;
    let previous = previous.ok_or(AppError::NotFound)?;

    let sql = format!(
        "UPDATE contents SET title = $2, type = $3::content_type, category = $4::category, \
           status = $5::content_status, published_at = $6, updated_at = $7 \
         WHERE content_id = $1 RETURNING {COLUMNS}"
    );
    let updated = sqlx::query_as(&sql)
        .bind(content_id)
        .bind(&content.title)
        .bind(label(content.content_type))
        .bind(label(content.category))
        .bind(label(content.status))
        .bind(published_at(content.status, previous, today))
        .bind(today)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(updated)
}
