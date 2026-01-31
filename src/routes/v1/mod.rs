pub mod users;

use axum::Router;

use super::super::state::AppState;

pub fn v1_routes() -> Router<AppState> {
    Router::new().nest("/users", users::user_routes())
}
