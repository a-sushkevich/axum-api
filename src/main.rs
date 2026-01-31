mod config;
mod error;
mod models;
mod repositories;
mod routes;
mod services;
mod state;

use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use std::sync::Arc;

use config::Config;
use repositories::{PgUserRepository, UserRepository};
use routes::routes;
use routes::v1::users;
use services::{CreateUser, User, UserService};
use state::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(users::list, users::get_one, users::create, users::delete_one,),
    components(schemas(User, CreateUser))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    // Load .env into env vars (optional; ok if file is missing)
    let _ = dotenvy::dotenv();

    let config = Config::from_env();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(&config.log_level))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");

    let user_repository: Arc<dyn UserRepository> = Arc::new(PgUserRepository::new(pool.clone()));
    let user_service = UserService::new(user_repository);
    let state = AppState::new(config.clone(), user_service);

    let app = axum::Router::new()
        .route("/", get(|| async { "Axum API" }))
        .merge(routes())
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );

    let addr = config.bind_addr();
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    tracing::info!(%addr, "listening");

    axum::serve(listener, app).await.expect("serve");
}
