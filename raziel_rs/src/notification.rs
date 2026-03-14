use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;

const MAX_NOTIFICATIONS: usize = 20;

#[derive(Debug, Clone)]
pub struct Notification {
    pub message: String,
    pub notification_type: NotificationType,
    pub timestamp: chrono::DateTime<chrono::Local>,
    pub auto_dismiss: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NotificationType {
    Info,
    Success,
    Warning,
    Error,
    Divine,
    CodeComplete,
    TaskAssigned,
}

pub struct NotificationManager {
    notifications: Arc<Mutex<VecDeque<Notification>>>,
    current_notification: Arc<Mutex<Option<Notification>>>,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            notifications: Arc::new(Mutex::new(VecDeque::new())),
            current_notification: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn push(&self, message: String, notification_type: NotificationType, auto_dismiss: bool) {
        let notification = Notification {
            message,
            notification_type: notification_type.clone(),
            timestamp: chrono::Local::now(),
            auto_dismiss,
        };

        let mut queue = self.notifications.lock().await;
        queue.push_back(notification.clone());
        
        if queue.len() > MAX_NOTIFICATIONS {
            queue.pop_front();
        }

        *self.current_notification.lock().await = Some(notification);
    }

    pub async fn divine_notification(&self, message: &str) {
        self.push(message.to_string(), NotificationType::Divine, true).await;
    }

    pub async fn code_complete(&self, file: &str) {
        self.push(
            format!("✓ Code complete: {}", file),
            NotificationType::CodeComplete,
            true,
        ).await;
    }

    pub async fn task_assigned(&self, task: &str) {
        self.push(
            format!("📋 Task: {}", task),
            NotificationType::TaskAssigned,
            false,
        ).await;
    }

    pub async fn error_recovered(&self, error: &str, solution: &str) {
        self.push(
            format!("⚡ Recovered: {} → {}", error, solution),
            NotificationType::Success,
            true,
        ).await;
    }

    pub async fn get_current(&self) -> Option<Notification> {
        self.current_notification.lock().await.clone()
    }

    pub async fn dismiss(&self) {
        *self.current_notification.lock().await = None;
    }

    pub async fn get_queue(&self) -> Vec<Notification> {
        self.notifications.lock().await.iter().cloned().collect()
    }
}

impl Default for NotificationManager {
    fn default() -> Self {
        Self::new()
    }
}