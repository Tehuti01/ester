use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use ratatui::style::Color;

#[derive(Debug, Serialize, Deserialize, Clone, Eq, Hash, PartialEq)]
pub enum ContextLayer {
    Global,
    Extension,
    Project,
    Transient,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NeuralEntry {
    pub content: String,
    #[serde(skip)]
    pub color: Color,
    pub layer: ContextLayer,
    #[serde(skip)]
    pub timestamp: Option<chrono::DateTime<chrono::Local>>,
}

pub struct Memory {
    pub logs: Arc<Mutex<Vec<(String, Color)>>>,
    pub layers: Arc<Mutex<HashMap<ContextLayer, Vec<NeuralEntry>>>>,
    pub user_preferences: Arc<Mutex<HashMap<String, String>>>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            logs: Arc::new(Mutex::new(Vec::new())),
            layers: Arc::new(Mutex::new(HashMap::new())),
            user_preferences: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn push(&self, msg: String, color: Color) {
        let mut l = self.logs.lock().await;
        l.push((msg.clone(), color));
        if l.len() > 200 { l.remove(0); }
        
        // Also push to Transient layer by default
        self.push_to_layer(msg, color, ContextLayer::Transient).await;
    }

    pub async fn push_to_layer(&self, content: String, color: Color, layer: ContextLayer) {
        let mut layers = self.layers.lock().await;
        let entries = layers.entry(layer.clone()).or_insert(Vec::new());
        entries.push(NeuralEntry {
            content,
            color,
            layer,
            timestamp: Some(chrono::Local::now()),
        });
    }

    pub async fn get_context_summary(&self) -> String {
        let layers = self.layers.lock().await;
        let mut summary = String::new();
        
        for layer in &[ContextLayer::Global, ContextLayer::Extension, ContextLayer::Project] {
            if let Some(entries) = layers.get(layer) {
                summary.push_str(&format!("<{:?}_context>\n", layer));
                for entry in entries.iter().rev().take(5) {
                    summary.push_str(&format!("- {}\n", entry.content));
                }
                summary.push_str(&format!("</{:?}_context>\n", layer));
            }
        }
        summary
    }

    pub async fn set_preference(&self, key: &str, value: &str) {
        let mut prefs = self.user_preferences.lock().await;
        prefs.insert(key.to_string(), value.to_string());
    }
}
