use uuid::Uuid;

/// User entity used across API and persistence.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

/// Input for creating a user.
#[derive(Clone, Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}
