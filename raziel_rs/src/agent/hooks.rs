use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use regex::Regex;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HookEvent {
    Bash,
    File,
    Stop,
    Prompt,
    All,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HookAction {
    Warn,
    Block,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HookCondition {
    pub field: String,
    pub operator: String,
    pub pattern: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HookMetadata {
    pub name: String,
    pub enabled: bool,
    pub event: HookEvent,
    pub action: HookAction,
    pub pattern: Option<String>,
    pub conditions: Option<Vec<HookCondition>>,
}

#[derive(Clone)]
pub struct Hook {
    pub metadata: HookMetadata,
    pub message: String,
    pub path: PathBuf,
    pub re: Option<Regex>,
}

pub struct HookManager {
    pub hooks: Vec<Hook>,
    pub hooks_dir: PathBuf,
}

impl HookManager {
    pub fn new(hooks_dir: PathBuf) -> Self {
        let mut manager = Self {
            hooks: Vec::new(),
            hooks_dir,
        };
        let _ = manager.reload();
        manager
    }

    pub fn reload(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.hooks.clear();
        if !self.hooks_dir.exists() {
            fs::create_dir_all(&self.hooks_dir)?;
        }

        for entry in fs::read_dir(&self.hooks_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("md") {
                if let Ok(hook) = self.load_hook(&path) {
                    if hook.metadata.enabled {
                        self.hooks.push(hook);
                    }
                }
            }
        }
        Ok(())
    }

    fn load_hook(&self, path: &Path) -> Result<Hook, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let parts: Vec<&str> = content.split("---").collect();
        if parts.len() < 3 {
            return Err("Invalid Hook format".into());
        }

        let metadata: HookMetadata = serde_yaml::from_str(parts[1])?;
        let message = parts[2..].join("---").trim().to_string();

        let re = if let Some(pattern) = &metadata.pattern {
            Some(Regex::new(pattern)?)
        } else {
            None
        };

        Ok(Hook {
            metadata,
            message,
            path: path.to_path_buf(),
            re,
        })
    }

    pub fn check_bash(&self, command: &str) -> Vec<(HookAction, String)> {
        self.check_event(HookEvent::Bash, &[("command", command)])
    }

    pub fn check_file(&self, path: &str, content: &str) -> Vec<(HookAction, String)> {
        self.check_event(HookEvent::File, &[("file_path", path), ("content", content)])
    }

    pub fn check_prompt(&self, prompt: &str) -> Vec<(HookAction, String)> {
        self.check_event(HookEvent::Prompt, &[("user_prompt", prompt)])
    }

    pub fn check_stop(&self, transcript: &str) -> Vec<(HookAction, String)> {
        self.check_event(HookEvent::Stop, &[("transcript", transcript)])
    }

    fn check_event(&self, event: HookEvent, fields: &[(&str, &str)]) -> Vec<(HookAction, String)> {
        let mut triggers = Vec::new();
        for hook in &self.hooks {
            if hook.metadata.event != event && hook.metadata.event != HookEvent::All {
                continue;
            }

            let mut matched = false;

            // Simple pattern matching
            if let Some(re) = &hook.re {
                for (_, value) in fields {
                    if re.is_match(value) {
                        matched = true;
                        break;
                    }
                }
            }

            // Advanced conditions
            if let Some(conditions) = &hook.metadata.conditions {
                let mut all_matched = true;
                for cond in conditions {
                    let field_value = fields.iter().find(|(f, _)| f == &cond.field).map(|(_, v)| *v).unwrap_or("");
                    let cond_matched = match cond.operator.as_str() {
                        "regex_match" => Regex::new(&cond.pattern).map(|re| re.is_match(field_value)).unwrap_or(false),
                        "contains" => field_value.contains(&cond.pattern),
                        "equals" => field_value == cond.pattern,
                        "not_contains" => !field_value.contains(&cond.pattern),
                        "starts_with" => field_value.starts_with(&cond.pattern),
                        "ends_with" => field_value.ends_with(&cond.pattern),
                        _ => false,
                    };
                    if !cond_matched {
                        all_matched = false;
                        break;
                    }
                }
                if all_matched && !conditions.is_empty() {
                    matched = true;
                }
            }

            if matched {
                triggers.push((hook.metadata.action.clone(), hook.message.clone()));
            }
        }
        triggers
    }
}
