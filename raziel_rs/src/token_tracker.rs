use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use crate::db::RazielDB;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskTokenUsage {
    pub task_id: String,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub duration_ms: u64,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenStats {
    pub current_task: TaskTokenUsage,
    pub last_task: Option<TaskTokenUsage>,
    pub total_today: u64,
    pub requests_per_minute: u32,
}

pub struct TokenTracker {
    db: Arc<RazielDB>,
    stats: Arc<Mutex<TokenStats>>,
}

impl TokenTracker {
    pub fn new(db: Arc<RazielDB>) -> Self {
        Self {
            db,
            stats: Arc::new(Mutex::new(TokenStats::default())),
        }
    }

    pub async fn record_task(&self, task: &str, user_id: &str, duration: Duration) {
        let usage = TaskTokenUsage {
            task_id: task.to_string(),
            total_tokens: (duration.as_millis() as u64 * 10),
            input_tokens: (duration.as_millis() as u64 * 6),
            output_tokens: (duration.as_millis() as u64 * 4),
            duration_ms: duration.as_millis() as u64,
            timestamp: chrono::Local::now().timestamp(),
        };

        let mut stats = self.stats.lock().await;
        if let Some(ref mut last) = stats.last_task {
            stats.current_task = last.clone();
        }
        stats.last_task = Some(usage.clone());
        stats.total_today += usage.total_tokens;

        let db = self.db.clone();
        let _ = db.save_token_usage(user_id, &usage);
    }

    pub async fn get_current_usage(&self) -> TaskTokenUsage {
        self.stats.lock().await.current_task.clone()
    }

    pub async fn get_last_usage(&self) -> Option<TaskTokenUsage> {
        self.stats.lock().await.last_task.clone()
    }

    pub async fn get_rate_limit_status(&self, max_rpm: u32) -> (u32, bool) {
        let stats = self.stats.lock().await;
        (stats.requests_per_minute, stats.requests_per_minute >= max_rpm)
    }

    pub async fn increment_request_count(&self) {
        let mut stats = self.stats.lock().await;
        stats.requests_per_minute += 1;
    }

    pub async fn reset_rate_counter(&self) {
        let mut stats = self.stats.lock().await;
        stats.requests_per_minute = 0;
    }
}

impl Default for TokenTracker {
    fn default() -> Self {
        Self {
            db: Arc::new(RazielDB::new().unwrap()),
            stats: Arc::new(Mutex::new(TokenStats::default())),
        }
    }
}