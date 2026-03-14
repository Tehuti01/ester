use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SkillMetadata {
    pub name: String,
    pub description: String,
}

#[derive(Clone)]
pub struct Skill {
    pub metadata: SkillMetadata,
    pub instructions: String,
    pub path: PathBuf,
    pub references: Vec<PathBuf>,
    pub scripts: Vec<PathBuf>,
}

impl Skill {
    /// Loads a Claude-style skill from a directory.
    /// Implements Progressive Disclosure: Only metadata is loaded initially.
    pub fn load(path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let skill_md_path = path.join("SKILL.md");
        let content = fs::read_to_string(&skill_md_path)?;
        
        let parts: Vec<&str> = content.split("---").collect();
        if parts.len() < 3 {
            return Err(format!("Invalid SKILL.md format at {:?}", skill_md_path).into());
        }

        let metadata: SkillMetadata = serde_yaml::from_str(parts[1])?;
        let instructions = parts[2].to_string();

        // Discover resources (Progressive Disclosure)
        let mut references = Vec::new();
        let ref_path = path.join("references");
        if ref_path.exists() {
            for entry in fs::read_dir(ref_path)? {
                references.push(entry?.path());
            }
        }

        let mut scripts = Vec::new();
        let script_path = path.join("scripts");
        if script_path.exists() {
            for entry in fs::read_dir(script_path)? {
                scripts.push(entry?.path());
            }
        }

        Ok(Skill {
            metadata,
            instructions,
            path,
            references,
            scripts,
        })
    }

    /// Read a specific reference file ONLY when needed.
    pub fn get_reference(&self, name: &str) -> Option<String> {
        let path = self.path.join("references").join(name);
        fs::read_to_string(path).ok()
    }
}
