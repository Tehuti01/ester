use crate::db::RazielDB;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub user_id: String,
    pub email: String,
    pub name: String,
    pub is_premium: bool,
    pub credits: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub provider: String,
    pub key: String,
    pub model: String,
    pub is_active: bool,
}

pub struct AuthManager {
    db: Arc<RazielDB>,
}

impl AuthManager {
    pub fn new(db: Arc<RazielDB>) -> Self {
        Self { db }
    }

    pub fn authenticate_with_google(
        &self,
        _email: &str,
        _name: &str,
    ) -> Result<UserSession, String> {
        Ok(UserSession {
            user_id: "google_user".to_string(),
            email: _email.to_string(),
            name: _name.to_string(),
            is_premium: true,
            credits: 50.0,
        })
    }

    pub fn authenticate_with_secret(&self, secret: &str) -> Result<UserSession, String> {
        if secret == "7531" {
            Ok(UserSession {
                user_id: "secret_user".to_string(),
                email: "key@access.raziel".to_string(),
                name: "Key User".to_string(),
                is_premium: true,
                credits: 100.0,
            })
        } else {
            Err("Invalid secret key".to_string())
        }
    }

    pub fn logout(&self, _session: &mut Option<UserSession>) {
        // Session cleared by caller
    }

    pub fn get_user_info(&self, session: &Option<UserSession>) -> Option<String> {
        session
            .as_ref()
            .map(|s| format!("{} <{}>", s.name, s.email))
    }
}

impl Default for AuthManager {
    fn default() -> Self {
        Self {
            db: Arc::new(RazielDB::new().unwrap()),
        }
    }
}
