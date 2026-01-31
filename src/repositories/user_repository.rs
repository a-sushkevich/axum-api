use async_trait::async_trait;
use sqlx::FromRow;
use uuid::Uuid;

use crate::error::ApiError;
use crate::models::{CreateUser, User};

/// Data access for users. Implementations are async and use the shared pool.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<User>, ApiError>;
    async fn get_by_id(&self, id: Uuid) -> Result<User, ApiError>;
    async fn create(&self, input: CreateUser) -> Result<User, ApiError>;
    async fn delete(&self, id: Uuid) -> Result<(), ApiError>;
}

/// PostgreSQL implementation of UserRepository.
pub struct PgUserRepository {
    pool: sqlx::PgPool,
}

impl PgUserRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    name: String,
    email: String,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            name: row.name,
            email: row.email,
        }
    }
}

fn map_db_error(e: sqlx::Error) -> ApiError {
    match &e {
        sqlx::Error::RowNotFound => ApiError::NotFound("user not found".into()),
        sqlx::Error::Database(d) if d.code().as_deref() == Some("23505") => {
            ApiError::BadRequest("email already in use".into())
        }
        _ => ApiError::Internal(anyhow::anyhow!("{}", e)),
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn list(&self) -> Result<Vec<User>, ApiError> {
        let rows =
            sqlx::query_as::<_, UserRow>("SELECT id, name, email FROM users ORDER BY created_at")
                .fetch_all(&self.pool)
                .await
                .map_err(map_db_error)?;
        Ok(rows.into_iter().map(User::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<User, ApiError> {
        let row = sqlx::query_as::<_, UserRow>("SELECT id, name, email FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?
            .ok_or_else(|| ApiError::NotFound(format!("user {}", id)))?;
        Ok(row.into())
    }

    async fn create(&self, input: CreateUser) -> Result<User, ApiError> {
        let id = Uuid::new_v4();
        let row = sqlx::query_as::<_, UserRow>(
            "INSERT INTO users (id, name, email) VALUES ($1, $2, $3) RETURNING id, name, email",
        )
        .bind(id)
        .bind(&input.name)
        .bind(&input.email)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.into())
    }

    async fn delete(&self, id: Uuid) -> Result<(), ApiError> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(ApiError::NotFound(format!("user {}", id)));
        }
        Ok(())
    }
}
