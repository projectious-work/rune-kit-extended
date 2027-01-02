//! The messages: JSON-RPC 2.0 with the tools of MCP.

use serde_json::{Map, Value, json};

use super::{ANSWER_BYTES, CommandAnswer, CommandEffect, CommandReach, MESSAGE_BYTES, Offer};
use crate::model::base::Id;
use crate::model::form::{
    ActionField, ActionFieldKind, ActionRefusal, ActionSpec, ProposedAction, ProposedValue,
};

/// The versions of MCP that the desk speaks, the newest first.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// The codes of JSON-RPC.
const NO_JSON: i64 = -32_700;
const NO_REQUEST: i64 = -32_600;
const NO_METHOD: i64 = -32_601;
const WRONG_VALUES: i64 = -32_602;
/// The code of the desk for an access that is off or full.
const CLOSED: i64 = -32_000;

/// The number or text with which a program names its request.
pub(super) type Name = Value;

pub(super) enum Message {
    /// A request with its parameters.
    Request(Name, String, Value),
    /// A note that wants no answer.
    Note(String, Value),
    /// The answer to something that is no message.
    Wrong(String),
}

fn error(name: &Name, code: i64, words: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": name, "error": { "code": code, "message": words } }).to_string()
}

fn result(name: &Name, value: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": name, "result": value }).to_string()
}

/// Reads a line.
pub(super) fn read(line: &str) -> Message {
    let wrong = |code, words| Message::Wrong(error(&Value::Null, code, words));
    if line.len() > MESSAGE_BYTES {
        return wrong(NO_REQUEST, "the message is too long");
    }
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return wrong(NO_JSON, "this is no JSON");
    };
    let Value::Object(mut message) = value else {
        return wrong(NO_REQUEST, "send one message on each line");
    };
    if message.get("jsonrpc") != Some(&json!("2.0")) {
        return wrong(NO_REQUEST, "this is no message of JSON-RPC 2.0");
    }
    let values = message.remove("params").unwrap_or_else(|| json!({}));
    let name = message.remove("id");
    let Some(Value::String(method)) = message.remove("method") else {
        return wrong(NO_REQUEST, "the message names no method");
    };
    match name {
        None => Message::Note(method, values),
        // A long name would come back with every answer.
        Some(name @ Value::Number(_)) => Message::Request(name, method, values),
        Some(Value::String(name)) if name.len() <= 200 => {
            Message::Request(Value::String(name), method, values)
        }
        Some(_) => wrong(
            NO_REQUEST,
            "a request needs a number or a short text as its id",
        ),
    }
}

pub(super) fn unknown(name: &Name) -> String {
    error(name, NO_METHOD, "there is no such method")
}

pub(super) fn closed(name: &Name, words: &str) -> String {
    error(name, CLOSED, words)
}

pub(super) fn repeated(name: &Name) -> String {
    error(
        name,
        NO_REQUEST,
        "a request with this id is not answered yet",
    )
}

pub(super) fn pong(name: &Name) -> String {
    result(name, &json!({}))
}

/// What the program calls itself.
pub(super) fn introduced(values: &Value) -> &str {
    values["clientInfo"]["name"].as_str().unwrap_or("")
}

pub(super) fn welcome(name: &Name, values: &Value, [title, version]: [&str; 2]) -> String {
    let wanted = values["protocolVersion"].as_str().unwrap_or("");
    let spoken = VERSIONS.iter().find(|v| **v == wanted);
    let spoken = spoken.unwrap_or(&VERSIONS[0]);
    result(
        name,
        &json!({
            "protocolVersion": spoken,
            "capabilities": { "tools": { "listChanged": true } },
            "serverInfo": { "name": title, "version": version },
        }),
    )
}

/// The note that other commands are open now.
pub(super) fn changed() -> String {
    json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" }).to_string()
}

fn field(field: &ActionField) -> Value {
    let mut out = match &field.kind {
        ActionFieldKind::Text { max } => json!({ "type": "string", "maxLength": max }),
        ActionFieldKind::Whole { min, max } => {
            json!({ "type": "integer", "minimum": min, "maximum": max })
        }
        ActionFieldKind::Flag => json!({ "type": "boolean" }),
        ActionFieldKind::Choice(options) => {
            let all = options.iter();
            let all = all.map(|o| json!({ "const": o.id.as_str(), "title": o.label }));
            json!({ "type": "string", "oneOf": all.collect::<Vec<_>>() })
        }
    };
    out["title"] = json!(field.label);
    out
}

fn schema(spec: &ActionSpec) -> Value {
    let all = spec.fields().iter();
    let fields: Map<String, Value> = all
        .clone()
        .map(|f| (f.id.as_str().to_owned(), field(f)))
        .collect();
    let needed: Vec<&str> = all.filter(|f| f.required).map(|f| f.id.as_str()).collect();
    json!({
        "type": "object",
        "properties": fields,
        "required": needed,
        "additionalProperties": false,
    })
}

/// The commands within this reach.
pub(super) fn list(name: &Name, offer: &Offer, reach: CommandReach) -> String {
    let open = offer.commands.iter().filter(|c| reach.allows(c.effect));
    let tools: Vec<Value> = open
        .map(|c| {
            let asks = c.effect == CommandEffect::Asks;
            let mut about = c.about.clone();
            if asks {
                about.push_str(if about.is_empty() { "" } else { " " });
                about.push_str("A person has to approve it, so the answer can take long.");
            }
            json!({
                "name": c.spec.id().as_str(),
                "title": c.spec.title(),
                "description": about,
                "inputSchema": schema(&c.spec),
                "annotations": {
                    "readOnlyHint": c.effect == CommandEffect::Reads,
                    "destructiveHint": asks,
                },
            })
        })
        .collect();
    result(name, &json!({ "tools": tools }))
}

/// The command of a call and its values as the program gave them, under the identity `id`.
pub(super) fn call(name: &Name, values: &Value, id: String) -> Result<ProposedAction, String> {
    let wrong = |words| error(name, WRONG_VALUES, words);
    let Some(command) = values["name"].as_str() else {
        return Err(wrong("the call names no command"));
    };
    let empty = Map::new();
    let given = match &values["arguments"] {
        Value::Null => &empty,
        Value::Object(given) => given,
        _ => return Err(wrong("the arguments are no object")),
    };
    let mut action = ProposedAction::new(id, command);
    for (name, value) in given {
        let value = match value {
            Value::String(text) => ProposedValue::Text(text.clone()),
            Value::Bool(set) => ProposedValue::Flag(*set),
            Value::Number(number) => number
                .as_i64()
                .map_or(ProposedValue::Other, ProposedValue::Whole),
            _ => ProposedValue::Other,
        };
        action = action.argument(name.clone(), value);
    }
    Ok(action)
}

/// A call that the program got wrong: an answer that an agent reads, not an error of the protocol.
fn failed(name: &Name, code: &str, field: Option<&Id>, words: &str) -> String {
    let mut values = json!({ "code": code });
    if let Some(field) = field {
        values["field"] = json!(field.as_str());
    }
    result(
        name,
        &json!({
            "content": [{ "type": "text", "text": words }],
            "structuredContent": values,
            "isError": true,
        }),
    )
}

pub(super) fn refused(name: &Name, refusal: &ActionRefusal) -> String {
    let words = refusal.to_string();
    failed(name, refusal.code(), refusal.field.as_ref(), &words)
}

pub(super) fn not_open(name: &Name) -> String {
    let words = "The person at the computer has not opened this command.";
    failed(name, "not_open", None, words)
}

pub(super) fn rejected(name: &Name) -> String {
    failed(
        name,
        "rejected",
        None,
        "The person at the computer said no.",
    )
}

pub(super) fn withdrawn(name: &Name) -> String {
    let words = "The access was turned off or narrowed before the command began.";
    failed(name, "withdrawn", None, words)
}

/// The answer of the application.
pub(super) fn answer(name: &Name, answer: &Result<CommandAnswer, String>) -> String {
    let answer = match answer {
        Ok(answer) => answer,
        Err(words) if words.len() <= ANSWER_BYTES => return failed(name, "failed", None, words),
        Err(_) => return too_long(name),
    };
    let values: Map<String, Value> = answer
        .values
        .iter()
        .filter_map(|(name, value)| {
            let value = match value {
                ProposedValue::Text(text) => json!(text),
                ProposedValue::Whole(number) => json!(number),
                ProposedValue::Flag(set) => json!(set),
                ProposedValue::Other => return None,
            };
            Some((name.clone(), value))
        })
        .collect();
    let sizes = answer.values.iter().map(|(name, value)| {
        name.len()
            + match value {
                ProposedValue::Text(text) => text.len(),
                _ => 0,
            }
    });
    if sizes.sum::<usize>().saturating_add(answer.text.len()) > ANSWER_BYTES {
        return too_long(name);
    }
    let mut out = json!({ "content": [{ "type": "text", "text": answer.text }] });
    if !values.is_empty() {
        out["structuredContent"] = Value::Object(values);
    }
    result(name, &out)
}

fn too_long(name: &Name) -> String {
    let words = "It was done, but the answer is too long to send.";
    failed(name, "answer_too_long", None, words)
}
