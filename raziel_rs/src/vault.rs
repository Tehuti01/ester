use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use crate::palette::Palette;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultEntry {
    pub key: String,
    pub description: String,
    pub created_at: String,
}

pub struct SovereignVault {
    pub entries: HashMap<String, String>,
    pub vault_path: PathBuf,
}

impl SovereignVault {
    pub fn new() -> Self {
        let vault_path = PathBuf::from(".raziel/vault.json");
        let mut vault = Self {
            entries: HashMap::new(),
            vault_path,
        };
        let _ = vault.load();
        vault
    }

    pub fn load(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.vault_path.exists() {
            let content = fs::read_to_string(&self.vault_path)?;
            self.entries = serde_json::from_str(&content)?;
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = self.vault_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.entries)?;
        fs::write(&self.vault_path, content)?;
        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.entries.insert(key.to_string(), value.to_string());
        let _ = self.save();
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.entries.get(key)
    }

    pub fn list_keys(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }
}
