use std::process::Stdio;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Serialize, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub id: u64,
    pub method: String,
    pub params: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: u64,
    pub result: Option<Value>,
    pub error: Option<Value>,
}

pub struct McpClient {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub tx: Arc<Mutex<Option<tokio::sync::mpsc::Sender<String>>>>,
}

impl McpClient {
    pub fn new(name: &str, command: &str, args: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            command: command.to_string(),
            args,
            tx: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn spawn_and_listen(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut child = Command::new(&self.command)
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;

        let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut stdin = child.stdin.take().unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(32);
        
        {
            let mut guard = self.tx.lock().await;
            *guard = Some(tx);
        }

        // Stdin writer loop
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let _ = stdin.write_all(format!("{}\n", msg).as_bytes()).await;
                let _ = stdin.flush().await;
            }
        });

        // Stdout reader loop
        tokio::spawn(async move {
            while let Ok(Some(line)) = stdout.next_line().await {
                if let Ok(response) = serde_json::from_str::<McpResponse>(&line) {
                    println!("MCP[{}]: Response ID {}", "CLIENT", response.id);
                } else {
                    println!("MCP[{}]: Non-JSON output: {}", "CLIENT", line);
                }
            }
        });

        Ok(())
    }

    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<(), Box<dyn std::error::Error>> {
        let req = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: rand::random(),
            method: format!("tools/call"),
            params: serde_json::json!({
                "name": tool,
                "arguments": arguments
            }),
        };
        
        let msg = serde_json::to_string(&req)?;
        if let Some(tx) = &*self.tx.lock().await {
            tx.send(msg).await?;
        }
        Ok(())
    }
}
