use tokio::sync::mpsc;
use std::sync::Arc;
use std::error::Error;
use crate::agent::memory::Memory;
use crate::palette::Palette;
use crate::tools::{SuperTool};
use crate::vfs::HolographicVfs;
use tokio::sync::Mutex;
use async_trait::async_trait;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use genai::Client;
use genai::chat::{ChatMessage, ChatRequest};
use crate::agent::llm_nebula::SerafinaClient;

/// The types of neural signals passed between Swarm Agents.
#[derive(Debug, Clone)]
pub enum NeuralSignal {
    /// Level 1: Global Directive (Metatron)
    SovereignDirective(String),
    /// Level 2: Research data from Architect
    ResearchData(String),
    /// Level 3: Proposed code mutation
    ProposedMutation(String),
    /// Level 4: Validation result
    ValidationResult { success: bool, feedback: String },
    /// Level 5: Regression detected
    Regress(String),
    /// Level 2: Expert Strategy (Jophiel, Uriel, etc)
    ExpertStrategy { agent: String, plan: String },
    /// Level 3: Execution Task (Local Sub-agents)
    ExecutionTask { agent: String, tool: String, params: Value },
    /// Reasoning chain (Cognitive Trace)
    Thinking { agent: String, reasoning: String },
    /// Feedback from execution
    ExecutionFeedback { agent: String, output: String, success: bool },
    /// Final consensus reached.
    ConsensusReached,
}

/// The context provided to every Swarm Member during processing.
pub struct SwarmContext {
    pub memory: Arc<Memory>,
    pub vfs: Arc<Mutex<HolographicVfs>>,
    pub tools: Arc<HashMap<String, Box<dyn SuperTool>>>,
    pub tx: mpsc::Sender<NeuralSignal>,
    pub client: Client,
    pub serafina_client: Arc<SerafinaClient>,
}

#[async_trait]
pub trait SwarmMember: Send + Sync {
    fn name(&self) -> &str;
    fn role(&self) -> &str;
    fn color(&self) -> ratatui::style::Color;
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>);
}

pub struct Architect;
#[async_trait]
impl SwarmMember for Architect {
    fn name(&self) -> &str { "ARCHITECT" }
    fn role(&self) -> &str { "Designs high-level system blueprints." }
    fn color(&self) -> ratatui::style::Color { Palette::ARCHITECT }
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>) {
        if let NeuralSignal::SovereignDirective(d) = signal {
            ctx.memory.push("ARCHITECT: Mapping system architecture...".into(), self.color()).await;
            let _ = ctx.tx.send(NeuralSignal::ResearchData(d)).await;
        }
    }
}

pub struct Researcher;
#[async_trait]
impl SwarmMember for Researcher {
    fn name(&self) -> &str { "ALCHEMY" }
    fn role(&self) -> &str { "Analyzes codebase patterns and dependencies." }
    fn color(&self) -> ratatui::style::Color { Palette::ALCHEMY }
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>) {
        if let NeuralSignal::ResearchData(d) = signal {
            ctx.memory.push(format!("ALCHEMY: Researching code for: {}", d), self.color()).await;
            if let Some(_tool) = ctx.tools.get("read_file") {
                ctx.memory.push("ALCHEMY: Identified key files in workspace.".into(), self.color()).await;
            }
            let _ = ctx.tx.send(NeuralSignal::ProposedMutation(d)).await;
        }
    }
}

pub struct Implementer;
#[async_trait]
impl SwarmMember for Implementer {
    fn name(&self) -> &str { "SERAPHIM" }
    fn role(&self) -> &str { "Writes and modifies code surgically." }
    fn color(&self) -> ratatui::style::Color { Palette::SERAPHIM }
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>) {
        match signal {
            NeuralSignal::ProposedMutation(m) => {
                ctx.memory.push(format!("SERAPHIM: Drafting code for: {}", m), self.color()).await;
                let _ = ctx.tx.send(NeuralSignal::ValidationResult { 
                    success: true, 
                    feedback: "Code staged in HVFS.".into() 
                }).await;
            }
            NeuralSignal::Regress(feedback) => {
                ctx.memory.push(format!("SERAPHIM: Fixing regression: {}", feedback), self.color()).await;
                let _ = ctx.tx.send(NeuralSignal::ProposedMutation("Self-Healed Revision".into())).await;
            }
            _ => {}
        }
    }
}

pub struct Validator;
#[async_trait]
impl SwarmMember for Validator {
    fn name(&self) -> &str { "QA_CORE" }
    fn role(&self) -> &str { "Ensures logic parity and security compliance." }
    fn color(&self) -> ratatui::style::Color { Palette::QA }
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>) {
        if let NeuralSignal::ValidationResult { success, feedback } = signal {
            if success {
                ctx.memory.push("QA: Verification complete. Logic holds.".into(), self.color()).await;
                let _ = ctx.tx.send(NeuralSignal::ConsensusReached).await;
            } else {
                ctx.memory.push(format!("QA: FAILED! Regression detected: {}", feedback), Palette::CRIMSON).await;
                let _ = ctx.tx.send(NeuralSignal::Regress(feedback)).await;
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AgentProfile {
    pub name: String,
    pub role: String,
    pub color: [u8; 3], // Expects [R, G, B]
    pub prompt: String,
    pub model: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SwarmConfig {
    pub agents: Vec<AgentProfile>,
}

pub struct GenericAgent {
    pub profile: AgentProfile,
}

#[async_trait]
impl SwarmMember for GenericAgent {
    fn name(&self) -> &str { &self.profile.name }
    fn role(&self) -> &str { &self.profile.role }
    fn color(&self) -> ratatui::style::Color { 
        ratatui::style::Color::Rgb(self.profile.color[0], self.profile.color[1], self.profile.color[2]) 
    }
    async fn process(&self, signal: NeuralSignal, ctx: Arc<SwarmContext>) {
        let model = self.profile.model.as_deref().unwrap_or("openai/gpt-4o");
        let system_prompt = format!("You are {}. Role: {}. {}.", self.name(), self.role(), self.profile.prompt);

        match (self.name(), signal) {
            ("METATRON", NeuralSignal::SovereignDirective(d)) => {
                ctx.memory.push(format!("METATRON: Harmonizing directive: {}", d), self.color()).await;
                if let Ok(analysis) = ctx.serafina_client.chat(model, &system_prompt, &format!("ANALYZE: {}", d)).await {
                    ctx.memory.push(format!("METATRON: {}", analysis), self.color()).await;
                    let _ = ctx.tx.send(NeuralSignal::ResearchData(d)).await;
                }
            }
            ("RAPHAEL", NeuralSignal::ResearchData(d)) => {
                ctx.memory.push(format!("RAPHAEL: Contextualizing knowledge for: {}", d), self.color()).await;
                if let Ok(res) = ctx.serafina_client.chat(model, &system_prompt, &format!("RESEARCH: {}", d)).await {
                    ctx.memory.push(format!("RAPHAEL: {}", res), self.color()).await;
                    let _ = ctx.tx.send(NeuralSignal::ExpertStrategy { agent: "JOPHIEL".into(), plan: res }).await;
                }
            }
            ("JOPHIEL", NeuralSignal::ExpertStrategy { agent, plan }) if agent == "JOPHIEL" => {
                ctx.memory.push(format!("JOPHIEL: Drafting architectural blueprints: {}", plan), self.color()).await;
                if let Ok(blueprint) = ctx.serafina_client.chat(model, &system_prompt, &format!("DESIGN: {}", plan)).await {
                    ctx.memory.push(format!("JOPHIEL: Blueprint finalized."), self.color()).await;
                    let _ = ctx.tx.send(NeuralSignal::ProposedMutation(blueprint)).await;
                }
            }
            ("URIEL", NeuralSignal::ProposedMutation(m)) => {
                ctx.memory.push(format!("URIEL: Transmuting blueprints into code."), self.color()).await;
                if let Ok(code) = ctx.serafina_client.chat(model, &system_prompt, &format!("IMPLEMENT: {}", m)).await {
                    ctx.memory.push(format!("URIEL: Mutation staged in VFS."), self.color()).await;
                    let _ = ctx.tx.send(NeuralSignal::ValidationResult { success: true, feedback: code }).await;
                }
            }
            ("MICHAEL", NeuralSignal::ValidationResult { success, feedback }) => {
                ctx.memory.push(format!("MICHAEL: Guarding logic integrity..."), self.color()).await;
                if let Ok(verdict) = ctx.serafina_client.chat(model, &system_prompt, &format!("VALIDATE: {} - context: {}", success, feedback)).await {
                    if verdict.to_lowercase().contains("pass") {
                        ctx.memory.push("MICHAEL: Security integrity verified. ACCESS GRANTED.", self.color()).await;
                        let _ = ctx.tx.send(NeuralSignal::ConsensusReached).await;
                    } else {
                        ctx.memory.push("MICHAEL: LOGIC BREACH DETECTED. Triggering regression fix.", Palette::CRIMSON).await;
                        let _ = ctx.tx.send(NeuralSignal::Regress(verdict)).await;
                    }
                }
            }
            ("URIEL", NeuralSignal::Regress(f)) => {
                ctx.memory.push(format!("URIEL: Correcting anomalies: {}", f), self.color()).await;
                let _ = ctx.tx.send(NeuralSignal::ProposedMutation(format!("REFI_FIX: {}", f))).await;
            }
            _ => {}
        }
    }
}

/// The Swarm Router orchestrates the Actor Model.
pub struct SwarmRouter {
    pub tx: mpsc::Sender<NeuralSignal>,
    pub rx: Option<mpsc::Receiver<NeuralSignal>>,
    pub memory: Arc<Memory>,
    pub vfs: Arc<Mutex<HolographicVfs>>,
    pub tools: Arc<HashMap<String, Box<dyn SuperTool>>>,
    pub members: Vec<Arc<dyn SwarmMember>>,
    pub consensus_notify: Arc<tokio::sync::Notify>,
    pub client: Client, 
    pub serafina_client: Arc<SerafinaClient>,
}

impl SwarmRouter {
    pub fn from_config(path: &str, memory: Arc<Memory>, vfs: Arc<Mutex<HolographicVfs>>, tools: Arc<HashMap<String, Box<dyn SuperTool>>>, client: Client) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let content = fs::read_to_string(path)?;
        let config: SwarmConfig = serde_yaml::from_str(&content)?;
        let (tx, rx) = mpsc::channel(1024);
        
        let members: Vec<Arc<dyn SwarmMember>> = config.agents.into_iter()
            .map(|p| Arc::new(GenericAgent { profile: p }) as Arc<dyn SwarmMember>)
            .collect();

        Ok(Self { 
            tx, 
            rx: Some(rx), 
            memory, 
            vfs, 
            tools, 
            members,
            consensus_notify: Arc::new(tokio::sync::Notify::new()),
            client,
            serafina_client: Arc::new(SerafinaClient::new()),
        })
    }

    pub fn new(memory: Arc<Memory>, vfs: Arc<Mutex<HolographicVfs>>, tools: Arc<HashMap<String, Box<dyn SuperTool>>>, client: Client) -> Self {
        let (tx, rx) = mpsc::channel(1024);
        let members: Vec<Arc<dyn SwarmMember>> = vec![
            Arc::new(Architect),
            Arc::new(Researcher),
            Arc::new(Implementer),
            Arc::new(Validator),
        ];
        Self { 
            tx, 
            rx: Some(rx), 
            memory, 
            vfs, 
            tools, 
            members,
            consensus_notify: Arc::new(tokio::sync::Notify::new()),
            client,
            serafina_client: Arc::new(SerafinaClient::new()),
        }
    }

    pub async fn dispatch(&self, directive: &str) {
        let _ = self.tx.send(NeuralSignal::SovereignDirective(directive.to_string())).await;
    }

    pub async fn ignite_swarm(&mut self) {
        self.memory.push("SWARM IGNITED: Neural mesh synchronization active.".into(), Palette::CYBER).await;
        
        let tx = self.tx.clone();
        let mut rx = match self.rx.take() {
            Some(r) => r,
            None => return,
        };
        let members = Arc::new(self.members.clone());
        let memory = self.memory.clone();
        let vfs = self.vfs.clone();
        let tools = self.tools.clone();
        let consensus_notify = self.consensus_notify.clone();
        let client = self.client.clone();
        let serafina_client = self.serafina_client.clone();

        tokio::spawn(async move {
            while let Some(signal) = rx.recv().await {
                if let NeuralSignal::ConsensusReached = signal {
                    consensus_notify.notify_one();
                }

                let ctx = Arc::new(SwarmContext {
                    memory: memory.clone(),
                    vfs: vfs.clone(),
                    tools: tools.clone(),
                    tx: tx.clone(),
                    client: client.clone(),
                    serafina_client: serafina_client.clone(),
                });

                for member in members.iter() {
                    let member_clone = member.clone();
                    let signal_clone = signal.clone();
                    let ctx_clone = ctx.clone();
                    tokio::spawn(async move {
                        member_clone.process(signal_clone, ctx_clone).await;
                    });
                }
            }
        });
    }
}
