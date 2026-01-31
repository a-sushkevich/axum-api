mod config;
mod error;
mod routes;
mod services;
mod state;

use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use config::Config;
use routes::routes;
use routes::v1::users;
use services::{CreateUser, User};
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

    let state = AppState::new(config.clone());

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
