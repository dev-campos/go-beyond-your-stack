use serde_json::{json, Value};
use std::{env, time::Duration};

pub fn configured() -> bool {
    ["LLM_API_KEY", "LLM_MODEL", "LLM_CHAT_URL"]
        .iter()
        .all(|name| env::var(name).is_ok_and(|value| !value.trim().is_empty()))
}

pub fn reply(instructions: &str, context: Value) -> Option<String> {
    if !configured() {
        return None;
    }
    let key = env::var("LLM_API_KEY").ok()?;
    let model = env::var("LLM_MODEL").ok()?;
    let url = env::var("LLM_CHAT_URL").ok()?;
    let mut request = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": instructions},
            {"role": "user", "content": context.to_string()}
        ]
    });
    if context.get("response_format").is_some() {
        request["response_format"] = if matches!(
            model.as_str(),
            "openai/gpt-oss-20b" | "openai/gpt-oss-120b"
        ) {
            let (name, schema) = if context["response_format"] == "lesson packet" {
                ("lesson_packet", packet_schema())
            } else {
                (
                    "lesson_verdict",
                    json!({
                        "type": "object",
                        "properties": {"passed": {"type": "boolean"}, "feedback": {"type": "string"}},
                        "required": ["passed", "feedback"],
                        "additionalProperties": false
                    }),
                )
            };
            json!({"type": "json_schema", "json_schema": {"name": name, "strict": true, "schema": schema}})
        } else {
            json!({"type": "json_object"})
        };
    }
    let response: Value = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .redirects(0)
        .build()
        .post(&url)
        .set("Authorization", &format!("Bearer {}", key.trim()))
        .send_json(request)
        .ok()?
        .into_json()
        .ok()?;
    let reply = response["choices"][0]["message"]["content"]
        .as_str()?
        .trim();
    (!reply.is_empty()).then(|| reply.to_owned())
}

fn packet_schema() -> Value {
    json!({
        "type": "object",
        "required": ["title", "objective", "explanation", "setup", "exercise", "questions"],
        "additionalProperties": false,
        "properties": {
            "title": {"type": "string"},
            "objective": {"type": "string"},
            "explanation": {"type": "string"},
            "setup": {"type": "string"},
            "exercise": {"type": "string"},
            "questions": {"type": "array", "minItems": 4, "maxItems": 4, "items": {
                "type": "object",
                "required": ["code", "prompt", "options", "correct", "explanation"],
                "additionalProperties": false,
                "properties": {
                    "code": {"type": "string"},
                    "prompt": {"type": "string"},
                    "options": {"type": "array", "minItems": 3, "maxItems": 3, "items": {"type": "string"}},
                    "correct": {"type": "integer", "minimum": 0, "maximum": 2},
                    "explanation": {"type": "string"}
                }
            }}
        }
    })
}
