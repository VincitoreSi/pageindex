use anyhow::Result;
use async_openai::{
    config::OpenAIConfig,
    types::{
        ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
        CreateChatCompletionRequestArgs,
    },
    Client as OpenAiClient,
};
use serde_json::json;

pub enum Provider {
    OpenAI,
    Grok,
    Gemini,
    Custom,
    Claude,
}

impl Provider {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "openai" => Provider::OpenAI,
            "grok" => Provider::Grok,
            "gemini" => Provider::Gemini,
            "claude" | "anthropic" => Provider::Claude,
            _ => Provider::Custom,
        }
    }
}

pub struct LlmClient {
    provider: Provider,
    model: String,
    openai_client: Option<OpenAiClient<OpenAIConfig>>,
    reqwest_client: Option<reqwest::Client>,
    api_key: Option<String>,
}

impl LlmClient {
    pub fn new(provider_str: &str, model: &str, api_key: Option<String>, api_base: Option<String>) -> Self {
        let provider = Provider::from_str(provider_str);
        
        let mut openai_client = None;
        let mut reqwest_client = None;
        
        match provider {
            Provider::Claude | Provider::Gemini => {
                reqwest_client = Some(reqwest::Client::new());
            }
            _ => {
                let mut config = OpenAIConfig::new();
                if let Some(key) = &api_key {
                    config = config.with_api_key(key);
                }
                
                // Set default bases for specific providers if not provided
                let base_url = match provider {
                    Provider::Grok => api_base.clone().or_else(|| Some("https://api.x.ai/v1".to_string())),
                    _ => api_base.clone(),
                };
                
                if let Some(base) = base_url {
                    config = config.with_api_base(base);
                }
                
                openai_client = Some(OpenAiClient::with_config(config));
            }
        }

        Self {
            provider,
            model: model.to_string(),
            openai_client,
            reqwest_client,
            api_key,
        }
    }

    pub async fn summarize_section(&self, title: &str, text: &str) -> Result<String> {
        let system_prompt = "You are an assistant that creates concise table-of-contents summaries for document sections.";
        let user_prompt = format!("Section Title: {}\n\nContent:\n{}", title, text);
        
        self.call_llm(system_prompt, &user_prompt).await
    }

    pub async fn answer_query(&self, query: &str, context: &str) -> Result<String> {
        let system_prompt = "You are an expert agent that analyzes provided text to accurately answer the user's query.";
        let user_prompt = format!("Context:\n{}\n\nQuery:\n{}", context, query);
        
        self.call_llm(system_prompt, &user_prompt).await
    }

    async fn call_llm(&self, system_prompt: &str, user_prompt: &str) -> Result<String> {
        match self.provider {
            Provider::Claude => {
                self.call_claude(system_prompt, user_prompt).await
            }
            Provider::Gemini => {
                self.call_gemini(system_prompt, user_prompt).await
            }
            _ => {
                self.call_openai_compat(system_prompt, user_prompt).await
            }
        }
    }

    async fn call_openai_compat(&self, system_prompt: &str, user_prompt: &str) -> Result<String> {
        let client = self.openai_client.as_ref().unwrap();
        let request = CreateChatCompletionRequestArgs::default()
            .model(&self.model)
            .messages([
                ChatCompletionRequestSystemMessageArgs::default()
                    .content(system_prompt)
                    .build()?
                    .into(),
                ChatCompletionRequestUserMessageArgs::default()
                    .content(user_prompt)
                    .build()?
                    .into(),
            ])
            .build()?;

        let response = client.chat().create(request).await?;
        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.clone())
            .unwrap_or_else(|| "No output generated.".to_string());
            
        Ok(content)
    }

    async fn call_claude(&self, system_prompt: &str, user_prompt: &str) -> Result<String> {
        let client = self.reqwest_client.as_ref().unwrap();
        let api_key = self.api_key.as_deref().unwrap_or("");
        
        let body = json!({
            "model": self.model,
            "max_tokens": 1024,
            "system": system_prompt,
            "messages": [
                {
                    "role": "user",
                    "content": user_prompt
                }
            ]
        });

        let response = client.post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !response.status().is_success() {
            anyhow::bail!("Claude API Error: {}", response.text().await?);
        }

        let resp_json: serde_json::Value = response.json().await?;
        if let Some(content) = resp_json.get("content").and_then(|c| c.as_array()) {
            if let Some(first) = content.first() {
                if let Some(text) = first.get("text").and_then(|t| t.as_str()) {
                    return Ok(text.to_string());
                }
            }
        }
        
        Ok("No output generated from Claude.".to_string())
    }

    async fn call_gemini(&self, system_prompt: &str, user_prompt: &str) -> Result<String> {
        let client = self.reqwest_client.as_ref().unwrap();
        let api_key = self.api_key.as_deref().unwrap_or("");
        
        // Use gemini-2.5-flash as the fallback model name
        let mut model_name = if self.model.starts_with("gemini") {
            self.model.as_str()
        } else {
            "gemini-2.5-flash"
        };
        
        // Ensure "models/" prefix is stripped if present in the user input
        if model_name.starts_with("models/") {
            model_name = &model_name[7..];
        }
        
        let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}", model_name, api_key);

        let body = json!({
            "system_instruction": {
                "parts": { "text": system_prompt }
            },
            "contents": [
                {
                    "role": "user",
                    "parts": [{ "text": user_prompt }]
                }
            ]
        });

        let response = client.post(&url)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await?;

        let status = response.status();
        let body_text = response.text().await?;
        if !status.is_success() {
            anyhow::bail!("Gemini API Error ({}): {}", status, body_text);
        }

        let resp_json: serde_json::Value = serde_json::from_str(&body_text)?;
        if let Some(candidates) = resp_json.get("candidates").and_then(|c| c.as_array()) {
            if let Some(first) = candidates.first() {
                if let Some(parts) = first.get("content").and_then(|c| c.get("parts")).and_then(|p| p.as_array()) {
                    if let Some(part) = parts.first() {
                        if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                            return Ok(text.to_string());
                        }
                    }
                }
            }
        }
        
        Ok("No output generated from Gemini.".to_string())
    }
}
