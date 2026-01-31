use std::collections::HashMap;
use std::sync::RwLock;
use uuid::Uuid;

use crate::error::ApiError;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

/// In-memory user service (replace with DB-backed implementation in production).
#[derive(Default)]
pub struct UserService {
    users: RwLock<HashMap<Uuid, User>>,
}

impl UserService {
    pub fn list(&self) -> Vec<User> {
        self.users
            .read()
            .expect("lock")
            .values()
            .cloned()
            .collect()
    }

    pub fn get(&self, id: Uuid) -> Result<User, ApiError> {
        self.users
            .read()
            .expect("lock")
            .get(&id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("user {}", id)))
    }

    pub fn create(&self, input: CreateUser) -> User {
        let id = Uuid::new_v4();
        let user = User {
            id,
            name: input.name,
            email: input.email,
        };
        self.users.write().expect("lock").insert(id, user.clone());
        user
    }

    pub fn delete(&self, id: Uuid) -> Result<(), ApiError> {
        self.users
            .write()
            .expect("lock")
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| ApiError::NotFound(format!("user {}", id)))
    }
}
