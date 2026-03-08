use serde::{Deserialize, Serialize};
use crate::security::desensitizer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct QwenRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<serde_json::Value>>,
    max_tokens: u32,
    temperature: f32,
    result_format: String,
}

pub struct QwenClient {
    api_key: String,
    model: String,
    max_tokens: u32,
    temperature: f32,
    client: reqwest::Client,
}

#[derive(Debug, Serialize)]
pub struct CompletionResult {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

impl QwenClient {
    pub fn new(api_key: &str, model: &str) -> Self {
        Self {
            api_key: api_key.to_string(),
            model: model.to_string(),
            max_tokens: 4096,
            temperature: 0.1,
            client: reqwest::Client::new(),
        }
    }

    /// Light desensitization: only mask PII, preserve financial context
    fn desensitize_messages(&self, messages: &[ChatMessage]) -> Vec<ChatMessage> {
        messages.iter().map(|m| {
            let mut nm = m.clone();
            // Only desensitize user-facing content, not tool results
            if m.role == "user" || m.role == "system" {
                nm.content = desensitizer::desensitize(&m.content);
            }
            nm
        }).collect()
    }

    pub async fn chat_completion(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[serde_json::Value]>,
    ) -> Result<CompletionResult, String> {
        let safe_messages = self.desensitize_messages(messages);

        let body = QwenRequest {
            model: self.model.clone(),
            messages: safe_messages,
            tools: tools.map(|t| t.to_vec()),
            max_tokens: self.max_tokens,
            temperature: self.temperature,
            result_format: "message".to_string(),
        };

        let resp = self.client
            .post("https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("API请求失败: {}", e))?;

        let status = resp.status();
        if status == 429 {
            return Err("API速率限制，请稍后重试".to_string());
        }
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("API错误 {}: {}", status, text));
        }

        let data: serde_json::Value = resp.json().await
            .map_err(|e| format!("解析响应失败: {}", e))?;

        let choices = data["choices"].as_array()
            .ok_or("响应格式错误: 缺少choices")?;
        let choice = choices.first().ok_or("响应为空")?;
        let message = &choice["message"];

        let content = message["content"].as_str().unwrap_or("").to_string();
        let finish_reason = choice["finish_reason"].as_str().unwrap_or("stop").to_string();

        let tool_calls: Vec<ToolCall> = if let Some(tcs) = message["tool_calls"].as_array() {
            tcs.iter().filter_map(|tc| serde_json::from_value(tc.clone()).ok()).collect()
        } else {
            vec![]
        };

        let input_tokens = data["usage"]["prompt_tokens"].as_u64().unwrap_or(0) as u32;
        let output_tokens = data["usage"]["completion_tokens"].as_u64().unwrap_or(0) as u32;

        Ok(CompletionResult {
            content,
            tool_calls,
            finish_reason,
            input_tokens,
            output_tokens,
        })
    }
}
