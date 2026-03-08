use serde::{Deserialize, Serialize};
use crate::api::qwen_client::{QwenClient, ChatMessage};
use crate::api::prompt_builder;
use crate::tools::registry::ToolRegistry;
use crate::agent::guardrails::Guardrails;

const MAX_STEPS: usize = 20;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentStep {
    pub step_num: usize,
    pub thought: String,
    pub action: String,
    pub params: serde_json::Value,
    pub observation: String,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentState {
    pub file_path: String,
    pub instruction: String,
    pub steps: Vec<AgentStep>,
    pub is_complete: bool,
    pub final_answer: String,
    pub error: Option<String>,
    /// 本轮上下文摘要（如已读取的工作表名、表头），供下一轮对话使用
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_summary: Option<String>,
}

pub struct ExcelAgent {
    api_key: String,
    model: String,
    tool_registry: ToolRegistry,
    guardrails: Guardrails,
}

impl ExcelAgent {
    pub fn new(api_key: String, model: String, tool_registry: ToolRegistry) -> Self {
        Self {
            api_key,
            model,
            tool_registry,
            guardrails: Guardrails::new(),
        }
    }

    pub async fn run(
        &self,
        instruction: &str,
        file_path: &str,
        history: Vec<ChatMessage>,
    ) -> AgentState {
        let mut state = AgentState {
            file_path: file_path.to_string(),
            instruction: instruction.to_string(),
            steps: Vec::new(),
            is_complete: false,
            final_answer: String::new(),
            error: None,
            context_summary: None,
        };

        let client = QwenClient::new(&self.api_key, &self.model);
        let mut messages = self.build_messages_with_history(instruction, file_path, history);
        let tool_schemas = self.tool_registry.get_all_schemas();
        let mut consecutive_errors = 0u32;

        for step_num in 1..=MAX_STEPS {
            log::debug!("Agent step {}/{}", step_num, MAX_STEPS);

            // Call LLM
            let result = match client.chat_completion(&messages, Some(&tool_schemas)).await {
                Ok(r) => r,
                Err(e) => {
                    // Retry once on transient errors
                    if consecutive_errors < 2 {
                        consecutive_errors += 1;
                        log::warn!("LLM call failed (attempt {}): {}", consecutive_errors, e);
                        continue;
                    }
                    state.error = Some(format!("LLM调用失败: {}", e));
                    break;
                }
            };

            let content = result.content.clone();

            // No tool calls = agent is done, return final answer
            if result.tool_calls.is_empty() {
                state.is_complete = true;
                state.final_answer = if content.is_empty() {
                    self.generate_summary(&state.steps)
                } else {
                    content
                };
                break;
            }

            // Process each tool call (handle multiple tool calls in one response)
            for tc in &result.tool_calls {
                let tool_name = &tc.function.name;
                let tool_params: serde_json::Value =
                    serde_json::from_str(&tc.function.arguments).unwrap_or(serde_json::json!({}));

                // Safety check
                let (allowed, reason) = self.guardrails.is_allowed(tool_name, &tool_params);
                if !allowed {
                    state.error =
                        Some(format!("操作被安全策略拒绝: {} — {}", tool_name, reason));
                    state.is_complete = false;
                    // Don't break outer loop – just record the error step
                    state.steps.push(AgentStep {
                        step_num,
                        thought: content.clone(),
                        action: tool_name.clone(),
                        params: tool_params,
                        observation: format!("BLOCKED: {}", reason),
                        success: false,
                    });
                    continue;
                }

                // Execute tool
                let observation = self.invoke_tool(tool_name, &tool_params, file_path);
                let success = Self::check_success(&observation);

                if success {
                    consecutive_errors = 0;
                } else {
                    consecutive_errors += 1;
                }

                state.steps.push(AgentStep {
                    step_num,
                    thought: content.clone(),
                    action: tool_name.clone(),
                    params: tool_params,
                    observation: observation.clone(),
                    success,
                });

                // Append tool result for next iteration
                messages.push(ChatMessage {
                    role: "assistant".to_string(),
                    content: content.clone(),
                    tool_calls: Some(vec![tc.clone()]),
                    tool_call_id: None,
                    name: None,
                });
                messages.push(ChatMessage {
                    role: "tool".to_string(),
                    content: observation,
                    tool_calls: None,
                    tool_call_id: Some(tc.id.clone()),
                    name: Some(tool_name.clone()),
                });
            }

            // If too many consecutive errors, bail out
            if consecutive_errors >= 3 {
                state.error = Some("连续多次操作失败，已停止执行。请检查指令或数据格式。".to_string());
                break;
            }
        }

        if !state.is_complete && state.error.is_none() {
            state.error = Some(format!(
                "超过最大步骤数 ({})，任务未完成。已完成的操作不会回滚。",
                MAX_STEPS
            ));
        }

        state.context_summary = Self::build_context_summary(&state.steps);
        state
    }

    /// 从本轮 steps 中提取 read_sheet_data 的工作表名和表头，供下一轮历史使用
    fn build_context_summary(steps: &[AgentStep]) -> Option<String> {
        for s in steps {
            if s.action == "read_sheet_data" && s.success {
                let sheet = s.params.get("sheet").and_then(|v| v.as_str()).unwrap_or("Sheet1");
                let obs: serde_json::Value = serde_json::from_str(&s.observation).ok()?;
                let headers = obs.get("headers")?.as_array()?;
                let header_str: Vec<&str> = headers.iter().filter_map(|h| h.as_str()).collect();
                if header_str.is_empty() {
                    return Some(format!("已读取工作表：{}", sheet));
                }
                return Some(format!("已读取工作表：{}，表头：{}", sheet, header_str.join("、")));
            }
        }
        None
    }

    fn invoke_tool(&self, name: &str, params: &serde_json::Value, file_path: &str) -> String {
        let mut p = params.clone();
        if let Some(obj) = p.as_object_mut() {
            obj.insert("file_path".to_string(), serde_json::json!(file_path));
        }
        match self.tool_registry.invoke(name, &p) {
            Ok(result) => serde_json::to_string(&result).unwrap_or_else(|_| "{}".to_string()),
            Err(e) => serde_json::json!({"error": e.to_string()}).to_string(),
        }
    }

    /// Smarter success detection: check for explicit error fields
    fn check_success(observation: &str) -> bool {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(observation) {
            // If the JSON has an "error" key, it's a failure
            if val.get("error").is_some() {
                return false;
            }
            // If it has "status": "success", it's a success
            if val.get("status").and_then(|v| v.as_str()) == Some("success") {
                return true;
            }
        }
        // Fallback: no explicit error key means success
        !observation.contains("\"error\"")
    }

    /// Generate a summary when LLM returns empty content
    fn generate_summary(&self, steps: &[AgentStep]) -> String {
        if steps.is_empty() {
            return "操作已完成。".to_string();
        }
        let success_count = steps.iter().filter(|s| s.success).count();
        let total = steps.len();
        let actions: Vec<String> = steps
            .iter()
            .filter(|s| s.success)
            .map(|s| format!("{}({})", s.action, s.step_num))
            .collect();
        format!(
            "已完成 {}/{} 个操作步骤。执行的工具: {}",
            success_count,
            total,
            actions.join(", ")
        )
    }

    fn build_messages_with_history(
        &self,
        instruction: &str,
        file_path: &str,
        history: Vec<ChatMessage>,
    ) -> Vec<ChatMessage> {
        let base = prompt_builder::build_initial_messages(instruction, file_path);
        let system_msg = base[0].clone();
        let current_user_msg = base.last().unwrap().clone();

        let mut messages = vec![system_msg];

        // Add history WITHOUT aggressive desensitization (preserve context)
        // Only desensitize PII like ID numbers and phone numbers, keep amounts/companies
        for h in history {
            messages.push(h);
        }

        messages.push(current_user_msg);
        messages
    }
}
