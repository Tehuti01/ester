#![allow(non_snake_case)]
use dioxus::prelude::*;
use lucide_dioxus::LucideCpu as Cpu;
use lucide_dioxus::LucideTerminal as Terminal;
use lucide_dioxus::LucideZap as Zap;
use lucide_dioxus::LucideActivity as Activity;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut input_text = use_signal(|| String::new());
    
    rsx! {
        style { {include_str!("./style.css")} }
        div { class: "app-container",
            header { class: "header",
                div {
                    h1 { class: "headline", "Raziel Sovereign" }
                    p { class: "subheadline", "NEURAL MESH SYNCHRONIZATION // STAGE 5 COMPLETION" }
                }
                div { class: "status-tag",
                    Activity { size: 14 }
                    "SWARM_HEALTH: CRYSTALLINE"
                }
            }

            main { class: "bento-grid",
                section { class: "glass-card card-hero",
                    div { class: "card-header",
                        h4 { "Neural Core" }
                        Zap { size: 20, color: "#d4af37" }
                    }
                    div { class: "neural-orb-container",
                        div { class: "orb-shield",
                            div { class: "orb-core" }
                        }
                        div { class: "neural-branding",
                            h3 { style: "text-align: center; letter-spacing: 0.5em; font-weight: 300;", "KAIVALYA" }
                            p { style: "text-align: center; color: var(--text-dim); font-size: 0.7rem; margin-top: 0.5rem;", "DIRECT_SOVEREIGN_LINK_ACTIVE" }
                        }
                    }
                }

                section { class: "glass-card card-stats",
                    div { class: "card-header",
                        h4 { "Swarm Metrics" }
                        Cpu { size: 18, color: "#00f3ff" }
                    }
                    div { class: "agent-list",
                        AgentMetric { name: "ARCHITECT".to_string(), status: "MAPPING".to_string(), load: "12%".to_string(), color: "#d4af37".to_string() }
                        AgentMetric { name: "SERAPHIM".to_string(), status: "MUTATING".to_string(), load: "94%".to_string(), color: "#ff4d00".to_string() }
                        AgentMetric { name: "ALCHEMY".to_string(), status: "INDEXING".to_string(), load: "67%".to_string(), color: "#00f3ff".to_string() }
                        AgentMetric { name: "QA_CORE".to_string(), status: "VALIDATING".to_string(), load: "100%".to_string(), color: "#96ff96".to_string() }
                    }
                }

                section { class: "glass-card card-wide",
                    div { class: "card-header",
                        h4 { "Cognitive Logstream" }
                        Terminal { size: 18, color: "var(--text-dim)" }
                    }
                    div { class: "log-content",
                        LogEntry { time: "02:40:12".into(), text: "RAZIEL: Initializing high-concurrency neural mesh...".into(), type_: "normal".into() }
                        LogEntry { time: "02:40:14".into(), text: "COGNITIVE: Found 4 relevant neurons in Knowledge Base.".into(), type_: "warning".into() }
                        LogEntry { time: "02:40:18".into(), text: "SWARM: Seraphim dispatched for surgical commit.".into(), type_: "normal".into() }
                        LogEntry { time: "02:40:22".into(), text: "SWARM: Global consensus reached. Workspace harmonized.".into(), type_: "success".into() }
                        p { class: "cursor", style: "color: var(--accent-cyber); font-size: 1.2rem;", "_" }
                    }
                }

                section { class: "glass-card card-vfs",
                    div { class: "card-header",
                        h4 { "Staging VFS" }
                        Activity { size: 18, color: "var(--accent-gold)" }
                    }
                    div { class: "vfs-grid",
                        div { class: "vfs-node staged", "📂 raziel_rs/src/kb.rs" }
                        div { class: "vfs-node staged", "📂 raziel_rs/src/agent/executor.rs" }
                        div { class: "vfs-node", "📄 Cargo.toml" }
                    }
                }
            }

            footer { class: "footer",
                div { class: "directive-container",
                    input {
                        r#type: "text",
                        placeholder: "ENTER SOVEREIGN DIRECTIVE // SHIFT+ENTER TO DISPATCH...",
                        class: "directive-input",
                        value: "{input_text}",
                        oninput: move |evt| input_text.set(evt.value())
                    }
                }
                button { class: "send-btn", "DISPATCH" }
            }
        }
    }
}

#[component]
fn LogEntry(time: String, text: String, type_: String) -> Element {
    let cls = format!("log-entry {}", type_);
    rsx! {
        div { class: "{cls}",
            span { "{time}" }
            span { "{text}" }
        }
    }
}

#[component]
fn AgentMetric(name: String, status: String, load: String, color: String) -> Element {
    rsx! {
        div { class: "agent-metric",
            div { class: "agent-info",
                span { "{name}" }
                span { style: "color: {color}", "{status}" }
            }
            div { class: "progress-container",
                div { class: "progress-fill", style: "width: {load}; background: {color}; box-shadow: 0 0 10px {color}44" }
            }
        }
    }
}
