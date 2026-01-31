use std::sync::Arc;
use uuid::Uuid;

use crate::error::ApiError;
use crate::models::{CreateUser, User};
use crate::repositories::UserRepository;

/// User business logic; delegates persistence to a UserRepository.
pub struct UserService {
    repository: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<User>, ApiError> {
        self.repository.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<User, ApiError> {
        self.repository.get_by_id(id).await
    }

    pub async fn create(&self, input: CreateUser) -> Result<User, ApiError> {
        self.repository.create(input).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), ApiError> {
        self.repository.delete(id).await
    }
}
