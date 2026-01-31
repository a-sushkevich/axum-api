use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

/// Health check for load balancers and readiness probes.
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}
