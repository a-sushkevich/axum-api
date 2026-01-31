use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use uuid::Uuid;

use crate::error::ApiError;
use crate::services::{CreateUser, User};
use crate::state::AppState;

/// List all users
#[utoipa::path(
    get,
    path = "/api/v1/users",
    responses((status = 200, body = Vec<User>, description = "List of users"))
)]
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    let users = state.user_service.list().await?;
    Ok(Json(users))
}

/// Get a user by ID
#[utoipa::path(
    get,
    path = "/api/v1/users/{id}",
    params(("id" = Uuid, Path, description = "User ID")),
    responses(
        (status = 200, body = User, description = "User found"),
        (status = 404, description = "User not found")
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, ApiError> {
    let user = state.user_service.get(id).await?;
    Ok(Json(user))
}

/// Create a new user
#[utoipa::path(
    post,
    path = "/api/v1/users",
    request_body = CreateUser,
    responses(
        (status = 200, body = User, description = "User created"),
        (status = 400, description = "Bad request - name and email required")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> Result<Json<User>, ApiError> {
    if input.name.is_empty() || input.email.is_empty() {
        return Err(ApiError::BadRequest("name and email required".into()));
    }
    let user = state.user_service.create(input).await?;
    Ok(Json(user))
}

/// Delete a user by ID
#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}",
    params(("id" = Uuid, Path, description = "User ID")),
    responses(
        (status = 204, description = "User deleted"),
        (status = 404, description = "User not found")
    )
)]
pub async fn delete_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    state.user_service.delete(id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).delete(delete_one))
}
