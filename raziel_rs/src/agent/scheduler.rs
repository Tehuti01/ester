use serde::{Deserialize, Serialize};
use std::collections::{VecDeque, HashMap};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledTask {
    pub id: String,
    pub directive: String,
    pub priority: TaskPriority,
    pub status: String,
    pub dependencies: Vec<String>,
}

pub struct SovereignScheduler {
    pub queue: VecDeque<ScheduledTask>,
    pub active_tasks: Vec<ScheduledTask>,
    pub results: HashMap<String, String>,
}

impl SovereignScheduler {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            active_tasks: Vec::new(),
            results: HashMap::new(),
        }
    }

    pub fn schedule(&mut self, directive: &str, priority: TaskPriority, deps: Vec<String>) -> String {
        let id = format!("TASK-{}", rand::random::<u16>());
        let task = ScheduledTask {
            id: id.clone(),
            directive: directive.to_string(),
            priority,
            status: "QUEUED".into(),
            dependencies: deps,
        };
        
        // Elite Insertion: Keep queue sorted by priority (Descending)
        let pos = self.queue.iter().position(|t| t.priority < priority).unwrap_or(self.queue.len());
        self.queue.insert(pos, task);
        
        id
    }

    /// 50x Improved: Only pops tasks whose dependencies are met
    pub fn pop_next(&mut self) -> Option<ScheduledTask> {
        let mut idx = None;
        for (i, task) in self.queue.iter().enumerate() {
            let deps_met = task.dependencies.iter().all(|d| self.results.contains_key(d));
            if deps_met {
                idx = Some(i);
                break;
            }
        }

        if let Some(i) = idx {
            let mut task = self.queue.remove(i).unwrap();
            task.status = "ACTIVE".into();
            self.active_tasks.push(task.clone());
            Some(task)
        } else {
            None
        }
    }

    pub fn complete_task(&mut self, id: &str, result: String) {
        self.active_tasks.retain(|t| t.id != id);
        self.results.insert(id.to_string(), result);
    }
}
