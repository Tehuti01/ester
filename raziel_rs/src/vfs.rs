use std::collections::{HashMap, HashSet};
use std::path::{PathBuf, Path};
use std::fs;
use chrono::{DateTime, Local};

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub id: String,
    pub timestamp: DateTime<Local>,
    pub changes: HashMap<PathBuf, String>,
}

/// The Holographic Virtual File System (HVFS)
/// Supports temporal multi-dimensionality (Rollbacks & Snapshots) and Reality Locking.
pub struct HolographicVfs {
    pub staging: HashMap<PathBuf, String>,
    pub history: Vec<Snapshot>,
    pub locked_files: HashSet<PathBuf>,
}

impl HolographicVfs {
    pub fn new() -> Self {
        Self { 
            staging: HashMap::new(),
            history: Vec::new(),
            locked_files: HashSet::new(),
        }
    }

    /// Stage a file change in memory. Returns false if file is locked.
    pub fn stage_change(&mut self, path: PathBuf, content: String) -> bool {
        if self.locked_files.contains(&path) {
            return false;
        }
        self.staging.insert(path, content);
        true
    }

    /// Locks a file, preventing further modifications.
    pub fn lock_file(&mut self, path: PathBuf) {
        self.locked_files.insert(path);
    }

    /// Unlocks a file.
    pub fn unlock_file(&mut self, path: &PathBuf) {
        self.locked_files.remove(path);
    }
    
    pub fn is_locked(&self, path: &PathBuf) -> bool {
        self.locked_files.contains(path)
    }

    /// Create a holographic snapshot of the current staging area.
    pub fn create_snapshot(&mut self) -> String {
        let id = format!("HVFS-{}", Local::now().format("%Y%m%d-%H%M%S"));
        let snapshot = Snapshot {
            id: id.clone(),
            timestamp: Local::now(),
            changes: self.staging.clone(),
        };
        self.history.push(snapshot);
        id
    }

    /// Commit the VFS state to the actual physical disk.
    pub fn commit_to_disk(&mut self) -> std::io::Result<()> {
        for (path, content) in &self.staging {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, content)?;
        }
        // After commit, we clear staging but keep the history
        self.staging.clear();
        Ok(())
    }

    /// Roll back to a specific snapshot ID.
    pub fn rollback(&mut self, snapshot_id: &str) -> bool {
        if let Some(snapshot) = self.history.iter().find(|s| s.id == snapshot_id) {
            self.staging = snapshot.changes.clone();
            true
        } else {
            false
        }
    }

    /// Undo the last commit (by reloading from history).
    pub fn undo(&mut self) -> bool {
        if let Some(last) = self.history.last() {
            self.staging = last.changes.clone();
            true
        } else {
            false
        }
    }
}
