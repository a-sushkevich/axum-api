use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use uuid::Uuid;

use crate::error::ApiError;
use crate::services::{CreateUser, User};
use crate::state::AppState;

async fn list(State(state): State<AppState>) -> Json<Vec<User>> {
    let users = state.user_service.list();
    Json(users)
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, ApiError> {
    let user = state.user_service.get(id)?;
    Ok(Json(user))
}

async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> Result<Json<User>, ApiError> {
    if input.name.is_empty() || input.email.is_empty() {
        return Err(ApiError::BadRequest("name and email required".into()));
    }
    let user = state.user_service.create(input);
    Ok(Json(user))
}

async fn delete_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    state.user_service.delete(id)?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).delete(delete_one))
}
