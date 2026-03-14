use serde::{Deserialize, Serialize};
use reqwest::{Client, header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE}};
use std::env;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NebulaMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Debug)]
pub struct NebulaRequest {
    pub model: String,
    pub messages: Vec<NebulaMessage>,
    pub temperature: f32,
    pub top_p: f32,
    pub max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_body: Option<serde_json::Value>,
    pub stream: bool,
}

#[derive(Deserialize, Debug)]
pub struct NebulaResponseChunk {
    pub choices: Vec<NebulaChoice>,
}

#[derive(Deserialize, Debug)]
pub struct NebulaChoice {
    pub delta: NebulaDelta,
}

#[derive(Deserialize, Debug)]
pub struct NebulaDelta {
    pub content: Option<String>,
    pub reasoning_content: Option<String>,
}

pub struct SerafinaClient {
    client: Client,
    nvidia_key: String,
    nebius_key: String,
}

impl SerafinaClient {
    pub fn new() -> Self {
        let nvidia_key = env::var("NVIDIA_API_KEY").unwrap_or_default();
        let nebius_key = env::var("NEBIUS_API_KEY").unwrap_or_default();
        Self {
            client: Client::new(),
            nvidia_key,
            nebius_key,
        }
    }

    pub async fn chat(&self, model: &str, system_prompt: &str, user_content: &str) -> Result<String, String> {
        let base_url = if model.contains("gemma") {
            env::var("NEBIUS_BASE_URL").unwrap_or("https://api.tokenfactory.nebius.com/v1/".into())
        } else {
            env::var("NVIDIA_BASE_URL").unwrap_or("https://integrate.api.nvidia.com/v1".into())
        };

        let api_key = if model.contains("gemma") {
            &self.nebius_key
        } else {
            &self.nvidia_key
        };

        let mut messages = vec![
            NebulaMessage { role: "system".into(), content: system_prompt.into() },
            NebulaMessage { role: "user".into(), content: user_content.into() },
        ];

        let mut extra_body = None;
        if model.contains("glm5") || model.contains("deepseek") {
             extra_body = Some(serde_json::json!({
                "chat_template_kwargs": {
                    "enable_thinking": true,
                    "thinking": true
                }
             }));
        }

        let payload = NebulaRequest {
            model: model.into(),
            messages,
            temperature: 0.7,
            top_p: 0.95,
            max_tokens: 16384,
            extra_body,
            stream: false, // Standard chat for now, can be upgraded to stream
        };

        let res = self.client.post(format!("{}/chat/completions", base_url))
            .header(AUTHORIZATION, format!("Bearer {}", api_key))
            .header(CONTENT_TYPE, "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !res.status().is_success() {
            let err_text = res.text().await.unwrap_or_default();
            return Err(format!("API Error ({}): {}", model, err_text));
        }

        let json: serde_json::Value = res.json().await.map_err(|e| format!("JSON parse error: {}", e))?;
        
        // Extract reasoning if available
        if let Some(reasoning) = json["choices"][0]["message"]["reasoning_content"].as_str() {
             println!("🧠 THINKING [{}]: {}", model, reasoning);
        }

        let content = json["choices"][0]["message"]["content"].as_str()
            .ok_or_else(|| format!("No content in response: {:?}", json))?;

        Ok(content.to_string())
    }
}
