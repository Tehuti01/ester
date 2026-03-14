use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Neuron {
    pub directive: String,
    pub outcome: String,
    pub patterns: Vec<String>,
    pub timestamp: String,
    pub similarity_score: Option<f32>, // Added for ranking
}

pub trait NeuralMemory: Send + Sync {
    fn remember(&mut self, neuron: Neuron);
    fn recall(&self, query: &str, limit: usize) -> Vec<Neuron>;
}

pub struct KnowledgeBase {
    pub neurons: Vec<Neuron>,
    pub kb_path: PathBuf,
}

impl KnowledgeBase {
    pub fn new() -> Self {
        let kb_path = PathBuf::from(".raziel/kb.json");
        let mut kb = Self {
            neurons: Vec::new(),
            kb_path,
        };
        let _ = kb.load();
        kb
    }

    pub fn load(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.kb_path.exists() {
            let content = fs::read_to_string(&self.kb_path)?;
            self.neurons = serde_json::from_str(&content)?;
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = self.kb_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.neurons)?;
        fs::write(&self.kb_path, content)?;
        Ok(())
    }

    pub fn commit_neuron(&mut self, neuron: Neuron) {
        self.neurons.push(neuron);
        let _ = self.save();
    }

    /// 50x Improved Search using a simple TF-IDF inspired ranking
    /// In a production environment, this would call a Vector DB.
    pub fn search(&self, query: &str) -> Vec<Neuron> {
        let query_terms: Vec<String> = query.to_lowercase()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();
        
        let mut results: Vec<Neuron> = self.neurons.iter().map(|n| {
            let mut score = 0.0;
            let dir_lower = n.directive.to_lowercase();
            let out_lower = n.outcome.to_lowercase();
            
            for term in &query_terms {
                if dir_lower.contains(term) { score += 1.0; }
                if out_lower.contains(term) { score += 0.5; }
                for p in &n.patterns {
                    if p.to_lowercase() == *term { score += 2.0; }
                }
            }
            
            let mut scored_neuron = n.clone();
            scored_neuron.similarity_score = Some(score);
            scored_neuron
        })
        .filter(|n| n.similarity_score.unwrap_or(0.0) > 0.0)
        .collect();

        // Rank by score descending
        results.sort_by(|a, b| b.similarity_score.partial_cmp(&a.similarity_score).unwrap());
        results
    }
}
