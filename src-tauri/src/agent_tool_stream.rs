use crate::db::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Default)]
struct Fragment {
    id: String,
    name: String,
    arguments: String,
}

pub struct Call {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

impl Call {
    pub fn message(&self, ollama: bool, index: usize) -> Value {
        if ollama {
            json!({"type":"function","function":{"index":index,"name":self.name,"arguments":self.arguments}})
        } else {
            json!({"id":self.id,"type":"function","function":{"name":self.name,"arguments":self.arguments.to_string()}})
        }
    }
}

#[derive(Default)]
pub struct ToolStream {
    pending: Vec<u8>,
    calls: BTreeMap<usize, Fragment>,
    done: bool,
}

impl ToolStream {
    pub fn push(&mut self, chunk: &[u8], ollama: bool) -> Result<bool> {
        if self.pending.len().saturating_add(chunk.len()) > 256 * 1024 {
            return Err("Native tool frame exceeded the size limit.".into());
        }
        self.pending.extend_from_slice(chunk);
        let mut offset = 0;
        while let Some(end) = self.pending[offset..]
            .iter()
            .position(|byte| *byte == b'\n')
        {
            let end = offset + end;
            let line = std::str::from_utf8(&self.pending[offset..end])
                .map_err(|_| "Invalid native tool frame.")?
                .trim();
            offset = end + 1;
            let payload = if ollama {
                line
            } else {
                line.strip_prefix("data:").unwrap_or("").trim()
            };
            if payload.is_empty() {
                continue;
            }
            if !ollama && payload == "[DONE]" {
                self.done = true;
                break;
            }
            let json: Value =
                serde_json::from_str(payload).map_err(|_| "Invalid native tool frame.")?;
            if json.get("error").is_some_and(|error| !error.is_null()) {
                return Err("Provider rejected native tool planning.".into());
            }
            let container = if ollama {
                &json["message"]["tool_calls"]
            } else {
                &json["choices"][0]["delta"]["tool_calls"]
            };
            if let Some(items) = container.as_array() {
                for item in items {
                    let function = item
                        .get("function")
                        .ok_or("Missing native tool function.")?;
                    let index = if ollama {
                        self.calls.len()
                    } else {
                        item["index"]
                            .as_u64()
                            .filter(|index| *index < 4)
                            .ok_or("Invalid tool call index.")? as usize
                    };
                    if index >= 4 {
                        return Err("Native tool call limit exceeded.".into());
                    }
                    let call = self.calls.entry(index).or_default();
                    if ollama {
                        call.name = function["name"].as_str().unwrap_or_default().into();
                        if !function["arguments"].is_object() {
                            return Err("Invalid Ollama tool arguments.".into());
                        }
                        call.arguments = function["arguments"].to_string();
                    } else {
                        if let Some(id) = item["id"].as_str() {
                            if !call.id.is_empty() && call.id != id {
                                return Err("Native tool call ID changed.".into());
                            }
                            call.id = id.into();
                        }
                        if let Some(name) = function["name"].as_str() {
                            if !call.name.is_empty() && call.name != name {
                                return Err("Native tool name changed.".into());
                            }
                            call.name = name.into();
                        }
                        if let Some(part) = function["arguments"].as_str() {
                            call.arguments.push_str(part);
                        }
                    }
                    if call.name.len() > 64 || call.id.len() > 128 || call.arguments.len() > 4096 {
                        return Err("Native tool call exceeded limits.".into());
                    }
                }
            } else if !container.is_null() {
                return Err("Invalid native tool call list.".into());
            }
            if ollama && json["done"] == true {
                self.done = true;
                break;
            }
        }
        self.pending.drain(..offset);
        Ok(self.done)
    }

    pub fn finish(self, ollama: bool) -> Result<Vec<Call>> {
        if !self.done {
            return Err("Provider ended before completing native tool calls.".into());
        }
        self.calls
            .into_values()
            .map(|call| {
                let arguments: Value = serde_json::from_str(&call.arguments)
                    .map_err(|_| "Malformed native tool arguments.")?;
                if call.name.is_empty() || (!ollama && call.id.is_empty()) || !arguments.is_object()
                {
                    return Err("Incomplete native tool call.".into());
                }
                Ok(Call {
                    id: call.id,
                    name: call.name,
                    arguments,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_fragmented_sse_calls_and_ndjson() {
        let mut decoder = ToolStream::default();
        let start = b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\"}}]}}]}\n";
        assert!(!decoder.push(&start[..20], false).unwrap());
        assert!(!decoder.push(&start[20..], false).unwrap());
        assert!(decoder.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"main.rs\\\"}\"}},{\"index\":1,\"id\":\"call_2\",\"function\":{\"name\":\"get_git_status\",\"arguments\":\"{}\"}}]}}]}\ndata: [DONE]\n", false).unwrap());
        let calls = decoder.finish(false).unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].arguments["path"], "main.rs");
        assert_eq!(calls[1].message(false, 1)["id"], "call_2");

        let mut decoder = ToolStream::default();
        assert!(decoder.push(b"{\"message\":{\"tool_calls\":[{\"function\":{\"name\":\"list_directory\",\"arguments\":{\"path\":\".\"}}}]},\"done\":false}\n{\"done\":true}\n", true).unwrap());
        assert_eq!(decoder.finish(true).unwrap()[0].name, "list_directory");

        let mut decoder = ToolStream::default();
        assert!(decoder.push(b"{\"message\":{\"tool_calls\":[{\"function\":{\"name\":\"broken\",\"arguments\":\"x\"}}]}}\n", true).is_err());
        assert!(ToolStream::default().finish(false).is_err());
    }
}
