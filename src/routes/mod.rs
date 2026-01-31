mod health;
pub mod v1;

use axum::Router;

use crate::state::AppState;

/// Aggregates all routes: health check and versioned API.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", axum::routing::get(health::health))
        .nest("/api/v1", v1::v1_routes())
}
