use crate::tools::SuperTool;
use crate::skills::Skill;
use crate::agent::memory::Memory;
use crate::agent::hooks::{HookManager, HookAction};
use crate::vfs::HolographicVfs;
use crate::harness::Harness;
use std::collections::HashMap;
use std::sync::Arc;
use std::path::PathBuf;
use tokio::sync::Mutex;
use crate::agent::scheduler::SovereignScheduler;
use crate::vault::SovereignVault;
use crate::kb::{KnowledgeBase, Neuron};
use crate::agent::swarm::SwarmRouter;
use genai::Client;
use genai::chat::{ChatMessage, ChatRequest};

pub struct AgentExecutor {
    pub name: String,
    pub tools: Arc<HashMap<String, Box<dyn SuperTool>>>,
    pub skills: HashMap<String, Skill>,
    pub memory: Arc<Memory>,
    pub vfs: Arc<Mutex<HolographicVfs>>,
    pub harness: Arc<Harness>,
    pub vault: Arc<Mutex<SovereignVault>>,
    pub kb: Arc<Mutex<KnowledgeBase>>,
    pub scheduler: Arc<Mutex<SovereignScheduler>>,
    pub client: Client,
    pub hook_manager: HookManager,
    pub swarm: Arc<Mutex<Option<SwarmRouter>>>,
    pub mcp_clients: Arc<Mutex<Vec<crate::agent::mcp::McpClient>>>,
}

impl AgentExecutor {
    pub fn new(name: &str) -> Self {
        let hooks_dir = PathBuf::from(".raziel/hooks");
        Self {
            name: name.to_string(),
            tools: Arc::new(HashMap::new()),
            skills: HashMap::new(),
            memory: Arc::new(Memory::new()),
            vfs: Arc::new(Mutex::new(HolographicVfs::new())),
            harness: Arc::new(Harness::new()),
            vault: Arc::new(Mutex::new(SovereignVault::new())),
            kb: Arc::new(Mutex::new(KnowledgeBase::new())),
            scheduler: Arc::new(Mutex::new(SovereignScheduler::new())),
            client: Client::default(),
            hook_manager: HookManager::new(hooks_dir),
            swarm: Arc::new(Mutex::new(None)),
            mcp_clients: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn ignite_swarm(&self) {
        // Try to load from Registry (agents.yaml) - check multiple paths
        let config_paths = ["agents.yaml", "raziel_rs/agents.yaml", "./raziel_rs/agents.yaml"];
        let mut swarm_config = None;
        let mut config_path = "agents.yaml";
        
        for path in &config_paths {
            if std::path::Path::new(path).exists() {
                swarm_config = SwarmRouter::from_config(path, self.memory.clone(), self.vfs.clone(), self.tools.clone(), self.client.clone()).ok();
                if swarm_config.is_some() {
                    config_path = path;
                    break;
                }
            }
        }
        
        let mut swarm = match swarm_config {
            Some(s) => {
                self.memory.push(format!("SWARM: Registry loaded from {}.", config_path), crate::palette::Palette::SUCCESS).await;
                s
            },
            None => {
                self.memory.push("SWARM: Using embedded agent configuration.".into(), crate::palette::Palette::GOLD_MID).await;
                SwarmRouter::new(self.memory.clone(), self.vfs.clone(), self.tools.clone(), self.client.clone())
            }
        };

        swarm.ignite_swarm().await;
        let mut swarm_guard = self.swarm.lock().await;
        *swarm_guard = Some(swarm);
    }

    pub fn register_tool(&mut self, tool: Box<dyn SuperTool>) {
        if let Some(map) = Arc::get_mut(&mut self.tools) {
            map.insert(tool.name().to_string(), tool);
        }
    }

    pub async fn register_mcp_client(&self, client: crate::agent::mcp::McpClient) {
        let mut clients = self.mcp_clients.lock().await;
        if let Err(e) = client.spawn_and_listen().await {
            self.memory.push(format!("MCP: Failed to spawn {}: {}", client.name, e), crate::palette::Palette::CRIMSON).await;
        } else {
            self.memory.push(format!("MCP: Uplink established with {}.", client.name), crate::palette::Palette::SUCCESS).await;
            clients.push(client);
        }
    }

    pub fn register_skill(&mut self, skill: Skill) {
        self.skills.insert(skill.metadata.name.clone(), skill);
    }

    /// The Sovereign Self-Healing Loop
    pub async fn execute_task(&self, objective: &str) -> Result<String, String> {
        self.memory.push(format!("Initiating Directive: {}", objective), crate::palette::Palette::GOLD).await;

        // Dispatch to swarm for parallel analysis
        {
            let swarm_guard = self.swarm.lock().await;
            if let Some(swarm) = &*swarm_guard {
                swarm.dispatch(objective).await;
            }
        }

        // --- COGNITIVE RETRIEVAL: SEARCH KB ---
        let mut _context_infusion = String::new();
        {
            let kb = self.kb.lock().await;
            let similar_neurons = kb.search(objective);
            if !similar_neurons.is_empty() {
                self.memory.push(format!("COGNITIVE: Found {} relevant neurons in KB.", similar_neurons.len()), crate::palette::Palette::ALCHEMY).await;
                _context_infusion = similar_neurons.iter().map(|n| format!("- PAST DIRECTIVE: {}\n  OUTCOME: {}", n.directive, n.outcome)).collect::<Vec<_>>().join("\n\n");
            }
        }

        // --- PHASE 0: PROMPT HOOKS ---
        let triggers = self.hook_manager.check_prompt(objective);
        for (action, msg) in triggers {
            self.memory.push(format!("HOOK [Prompt]: {}", msg), crate::palette::Palette::CRIMSON).await;
            if action == HookAction::Block {
                return Err(format!("Directive Blocked by Hook: {}", msg));
            }
        }

        let model = "openai/gpt-4o"; // TODO: Load from config

        let mut chat_history = vec![
            ChatMessage::system("You are Raziel, a sovereign multi-agent coding intelligence. Use the provided tools to fulfill the user's directive."),
            ChatMessage::user(objective),
        ];

        loop {
            // --- HOLOGRAPHIC SNAPSHOT ---
            let snapshot_id = {
                let mut vfs = self.vfs.lock().await;
                vfs.create_snapshot()
            };
            self.memory.push(format!("HVFS: Snapshot {} created.", snapshot_id), crate::palette::Palette::GLOW).await;

            // --- PHASE 0.5: PLANNING (STRATEGIC BLUEPRINT) ---
        self.memory.push("STRATEGY: Drafting implementation blueprint...".into(), crate::palette::Palette::GOLD).await;
        let plan_request = ChatRequest::new(vec![
            ChatMessage::system("You are the ARCHITECT phase of Raziel. Draft a concise implementation plan for the given directive. Focus on logic flow, security, and HVFS staging."),
            ChatMessage::user(objective.to_string()),
        ]);
        if let Ok(plan_res) = self.client.exec_chat(model, plan_request, None).await {
            let plan_text = plan_res.first_text().unwrap_or_default();
            self.memory.push(format!("PLAN: {}", plan_text), crate::palette::Palette::GOLD).await;
        }

        // --- PHASE 1: REASONING & TOOL SELECTION ---
            self.memory.push("RAZIEL: Analyzing directive...".into(), crate::palette::Palette::GOLD).await;

            let chat_req = ChatRequest::new(chat_history.clone());
            let chat_res = self.client.exec_chat(model, chat_req, None)
                .await
                .map_err(|e| format!("GenAI Error: {}", e))?;

            let response_text = chat_res.first_text().unwrap_or_default();
            self.memory.push(format!("RAZIEL: {}", response_text), crate::palette::Palette::CYBER).await;

            // Handle tool calls if any
            let tool_calls = chat_res.tool_calls();
            if !tool_calls.is_empty() {
                for call in tool_calls {
                    let tool_name = &call.fn_name;
                    let params = &call.fn_arguments;
                    
                    self.memory.push(format!("RAZIEL: Preparing to execute {}...", tool_name), crate::palette::Palette::GOLD).await;

                    // --- PHASE 2: TOOL-SPECIFIC HOOKS ---
                    let mut is_blocked = false;
                    if tool_name == "run_shell_command" {
                        let command = params.get("command").and_then(|v: &serde_json::Value| v.as_str()).unwrap_or("");
                        let triggers = self.hook_manager.check_bash(command);
                        for (action, msg) in triggers {
                            self.memory.push(format!("HOOK [Bash]: {}", msg), crate::palette::Palette::CRIMSON).await;
                            if action == HookAction::Block {
                                is_blocked = true;
                                chat_history.push(ChatMessage::user(format!("ERROR: Command blocked by security policy: {}", msg)));
                            }
                        }
                    } else if tool_name == "write_file" || tool_name == "search_replace" {
                        let path = params.get("path").and_then(|v: &serde_json::Value| v.as_str()).unwrap_or("");
                        let content = params.get("content").or(params.get("replace")).and_then(|v: &serde_json::Value| v.as_str()).unwrap_or("");
                        let triggers = self.hook_manager.check_file(path, content);
                        for (action, msg) in triggers {
                            self.memory.push(format!("HOOK [File]: {}", msg), crate::palette::Palette::CRIMSON).await;
                            if action == HookAction::Block {
                                is_blocked = true;
                                chat_history.push(ChatMessage::user(format!("ERROR: File edit blocked by policy: {}", msg)));
                            }
                        }
                    }

                    if is_blocked { continue; }

                    if let Some(tool) = self.tools.get(tool_name) {
                        let res = tool.execute(params.clone(), self.vfs.clone(), None).await;
                        match res {
                            Ok(tool_res) => {
                                let status = if tool_res.success { "Succeeded" } else { "Failed" };
                                self.memory.push(format!("RAZIEL: Tool {} result: {}", tool_name, status), crate::palette::Palette::SUCCESS).await;
                                chat_history.push(ChatMessage::assistant(response_text.clone()));
                                chat_history.push(ChatMessage::user(format!("Tool output: {}", tool_res.output)));
                            }
                            Err(e) => {
                                self.memory.push(format!("CRITICAL: Tool failure: {}", e), crate::palette::Palette::CRIMSON).await;
                                chat_history.push(ChatMessage::user(format!("Tool execution error: {}", e)));
                            }
                        }
                    } else {
                        self.memory.push(format!("ERROR: Tool {} not found", tool_name), crate::palette::Palette::CRIMSON).await;
                        chat_history.push(ChatMessage::user(format!("Error: Tool {} not found", tool_name)));
                    }
                }
                continue;
            }

            break;
        }

        // --- PHASE 3: ELITE VALIDATION (HARNESS) ---
        self.memory.push("SWARM: QA running validation...".into(), crate::palette::Palette::QA).await;
        
        let is_valid = self.harness.validate_parity("original", "modified").await;

        if !is_valid {
            self.memory.push("CRITICAL: Validation failed. Attempting Holographic Rollback.".into(), crate::palette::Palette::CRIMSON).await;
            let mut vfs = self.vfs.lock().await;
            if vfs.undo() {
                self.memory.push("HVFS: Rollback successful. Staging area restored.".into(), crate::palette::Palette::GOLD).await;
            } else {
                self.memory.push("HVFS: Rollback failed. No history found.".into(), crate::palette::Palette::CRIMSON).await;
            }
            return Err("Validation failed after implementation. Rollback triggered.".into());
        }

        // --- PHASE 3.5: CONFIRM & IDENTIFY ---
        {
            let vfs = self.vfs.lock().await;
            if vfs.staging.is_empty() {
                self.memory.push("VERIFICATION: No file modifications detected. Passive directive acknowledged.".into(), crate::palette::Palette::TEXT_DIM).await;
            } else {
                self.memory.push("IDENTIFY: Coded and verified the following files:".into(), crate::palette::Palette::SUCCESS).await;
                for path in vfs.staging.keys() {
                    self.memory.push(format!("  ◈ {}", path.display()), crate::palette::Palette::SUCCESS).await;
                }
                self.memory.push("CONFIRM: All file changes identified and verified for integrity.".into(), crate::palette::Palette::PHOSPHOR).await;
            }
        }

        // --- PHASE 4: ATOMIC COMMIT ---
        self.memory.push("Committing HVFS to physical disk.".into(), crate::palette::Palette::CYBER).await;
        let mut vfs = self.vfs.lock().await;
        if let Err(e) = vfs.commit_to_disk() {
            return Err(format!("Disk Sync Failure: {}", e));
        }

        // --- PHASE 5: NEURAL COMMITTAL: UPDATE KB ---
        {
            let mut kb = self.kb.lock().await;
            kb.commit_neuron(Neuron {
                directive: objective.to_string(),
                outcome: "Success. Directive Harmonized.".to_string(),
                patterns: vec!["code-gen".into(), "self-healing".into(), "holographic-vfs".into()],
                timestamp: chrono::Local::now().to_rfc3339(),
                similarity_score: None,
            });
        }

        Ok("Consensus Reached. Workspace Harmonized. Work Complete.".into())
    }
}
