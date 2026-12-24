use std::io::{self, BufRead, Write};

use serde_json::{json, Value};
use spike_core::health;

fn success(id: Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn failure(id: Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

fn handle_message(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let request: Value = match serde_json::from_str(trimmed) {
        Ok(value) => value,
        Err(_) => return Some(failure(Value::Null, -32700, "Parse error")),
    };
    let id = request.get("id").cloned();
    if id.is_none() {
        return None;
    }
    let id = id.expect("id checked as present");
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");

    match method {
        "initialize" => Some(success(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "player-notes-p0-spike",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
        )),
        "ping" => Some(success(id, json!({}))),
        "tools/list" => Some(success(
            id,
            json!({
                "tools": [{
                    "name": "health",
                    "description": "Read-only Player Notes health probe. No writes or approvals.",
                    "inputSchema": {
                        "type": "object",
                        "additionalProperties": false,
                        "properties": {}
                    },
                    "annotations": {
                        "readOnlyHint": true,
                        "destructiveHint": false,
                        "idempotentHint": true,
                        "openWorldHint": false
                    }
                }]
            }),
        )),
        "tools/call" => {
            let name = request
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            if name != "health" {
                return Some(failure(
                    id,
                    -32602,
                    "Unknown tool: this P0 spike exposes only the read-only health tool",
                ));
            }
            let result = health();
            let is_error = !result.ok;
            let text =
                serde_json::to_string(&result).unwrap_or_else(|_| "{\"ok\":false}".to_string());
            Some(success(
                id,
                json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": is_error
                }),
            ))
        }
        _ => Some(failure(id, -32601, "Method not found")),
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if let Some(response) = handle_message(&line) {
            if writeln!(out, "{response}").is_err() {
                break;
            }
            let _ = out.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rpc(line: &str) -> Value {
        let raw = handle_message(line).expect("expected a response");
        serde_json::from_str(&raw).expect("response must be JSON")
    }

    #[test]
    fn initialize_returns_protocol_and_server_info() {
        let response = rpc(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
        assert_eq!(response["id"], 1);
        assert_eq!(response["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(
            response["result"]["serverInfo"]["name"],
            "player-notes-p0-spike"
        );
    }

    #[test]
    fn tools_list_exposes_only_read_only_health() {
        let response = rpc(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        let tools = response["result"]["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "health");
        assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
    }

    #[test]
    fn tools_call_health_returns_successful_probe_text() {
        let response = rpc(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"health","arguments":{}}}"#,
        );
        assert_eq!(response["result"]["isError"], false);
        let text = response["result"]["content"][0]["text"]
            .as_str()
            .expect("text content");
        let payload: spike_core::Health = serde_json::from_str(text).expect("health json");
        assert!(payload.ok);
        assert_eq!(payload.app, "Player Notes");
    }

    #[test]
    fn write_or_approval_tool_is_rejected() {
        let response = rpc(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"write_note","arguments":{}}}"#,
        );
        assert_eq!(response["error"]["code"], -32602);
    }

    #[test]
    fn unknown_method_returns_method_not_found() {
        let response = rpc(r#"{"jsonrpc":"2.0","id":5,"method":"resources/write"}"#);
        assert_eq!(response["error"]["code"], -32601);
    }

    #[test]
    fn notifications_are_ignored() {
        assert!(
            handle_message(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none()
        );
    }

    #[test]
    fn invalid_json_returns_parse_error() {
        let response = rpc("not-json");
        assert_eq!(response["id"], Value::Null);
        assert_eq!(response["error"]["code"], -32700);
    }
}
