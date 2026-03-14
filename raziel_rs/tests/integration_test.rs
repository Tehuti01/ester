use raziel_rs::agent::AgentExecutor;
use raziel_rs::agent::swarm::NeuralSignal;
use std::sync::Arc;

#[tokio::test]
async fn test_sovereign_swarm_initialization() {
    let mut executor = AgentExecutor::new("TEST_CORE");
    
    // 1. Verify Swarm can ignite
    executor.ignite_swarm().await;
    
    let swarm_guard = executor.swarm.lock().await;
    assert!(swarm_guard.is_some(), "Swarm should be initialized");
}

#[tokio::test]
async fn test_holographic_vfs_snapshot() {
    let executor = AgentExecutor::new("TEST_CORE");
    let mut vfs = executor.vfs.lock().await;
    
    vfs.stage_change("test.txt".into(), "initial content".into());
    let id = vfs.create_snapshot();
    
    assert!(vfs.history.iter().any(|s| s.id == id), "Snapshot should exist in history");
}
