use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Summary of a session for the list view
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionSummary {
    pub id: String,
    pub filename: String,
    pub created_at: String,
    pub title: String,
    pub message_count: usize,
    pub model: Option<String>,
    pub agent: Option<String>,
    pub has_thinking: bool,
    pub total_cost: Option<f64>,
}

/// Full session data
#[derive(Debug, Serialize)]
pub struct SessionDetail {
    pub id: String,
    pub created_at: String,
    pub events: Vec<Value>,
}

/// Scan a directory for session JSONL files and return summaries
pub fn list_sessions(sessions_dir: &Path) -> Result<Vec<SessionSummary>> {
    let mut summaries = Vec::new();

    for entry in WalkDir::new(sessions_dir)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !fname.ends_with(".jsonl") {
            continue;
        }
        // Skip deleted/reset
        if fname.contains(".deleted.") || fname.contains(".reset.") {
            continue;
        }

        match parse_summary(path) {
            Ok(s) => summaries.push(s),
            Err(e) => eprintln!("Warning: skipping {}: {}", path.display(), e),
        }
    }

    // Sort newest first
    summaries.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(summaries)
}

/// Extract the agent name from the sessions directory path
/// e.g. ~/.openclaw/agents/main/sessions → "main"
fn extract_agent(path: &Path) -> Option<String> {
    let components: Vec<&str> = path
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    // Look for pattern: agents/<agent>/sessions
    for i in 0..components.len().saturating_sub(2) {
        if components[i] == "agents" && components.get(i + 2) == Some(&"sessions") {
            return Some(components[i + 1].to_string());
        }
    }
    None
}

/// Parse only the first N lines of a session file to build a summary
fn parse_summary(path: &Path) -> Result<SessionSummary> {
    let file = File::open(path).context("open file")?;
    let reader = BufReader::new(file);

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    let agent = extract_agent(path);

    let mut session_id = String::new();
    let mut created_at = String::new();
    let mut model: Option<String> = None;
    let mut first_user_text: Option<String> = None;
    let mut message_count = 0usize;
    let mut has_thinking = false;
    let mut total_cost = 0f64;
    let mut lines_read = 0usize;

    for line in reader.lines() {
        let line = line.context("read line")?;
        if line.trim().is_empty() {
            continue;
        }
        lines_read += 1;

        let val: Value = serde_json::from_str(&line).context("parse json")?;

        match val.get("type").and_then(|t| t.as_str()) {
            Some("session") => {
                session_id = val
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                created_at = val
                    .get("timestamp")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
            }
            Some("model_change") => {
                if model.is_none() {
                    model = val
                        .get("modelId")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                }
            }
            Some("message") => {
                message_count += 1;
                let role = val
                    .pointer("/message/role")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");

                // Accumulate cost
                if let Some(cost) = val.pointer("/message/usage/cost/total").and_then(|v| v.as_f64()) {
                    total_cost += cost;
                }

                // First user text
                if role == "user" && first_user_text.is_none() {
                    if let Some(arr) = val.pointer("/message/content").and_then(|v| v.as_array()) {
                        for block in arr {
                            if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                                if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                                    first_user_text = Some(text.to_string());
                                    break;
                                }
                            }
                        }
                    }
                }

                // Check for thinking
                if !has_thinking {
                    if let Some(arr) = val.pointer("/message/content").and_then(|v| v.as_array()) {
                        if arr.iter().any(|b| b.get("type").and_then(|t| t.as_str()) == Some("thinking")) {
                            has_thinking = true;
                        }
                    }
                }
            }
            _ => {}
        }

        // After reading enough for summary, keep going for full stats
        // (we need all messages for count/cost, but stop early for huge files)
        if lines_read > 2000 {
            break;
        }
    }

    let title = derive_title(first_user_text.as_deref(), &session_id);

    Ok(SessionSummary {
        id: session_id,
        filename,
        created_at,
        title,
        message_count,
        model,
        agent,
        has_thinking,
        total_cost: if total_cost > 0.0 { Some(total_cost) } else { None },
    })
}

/// Derive a human-readable title from the first user message
fn derive_title(text: Option<&str>, fallback: &str) -> String {
    let text = match text {
        Some(t) => t,
        None => return fallback.chars().take(40).collect(),
    };

    // Strip leading metadata block: everything up to and including closing ```
    // The pattern is: there's a JSON code fence block near the start
    let stripped = strip_metadata_prefix(text);

    // Clean up whitespace and truncate
    let clean: String = stripped
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    if clean.len() > 80 {
        format!("{}…", &clean[..77])
    } else if clean.is_empty() {
        fallback.chars().take(40).collect()
    } else {
        clean
    }
}

/// Strip the OpenClaw metadata prefix from user messages.
/// User messages often start with:
///   Conversation info (untrusted metadata):
///   ```json
///   { ... }
///   ```
///   Sender (...):
///   ```json
///   { ... }
///   ```
///   <@mention> actual text here
fn strip_metadata_prefix(text: &str) -> &str {
    // Find the position after the last closing ``` that is part of metadata preamble.
    // Strategy: skip past code fence blocks and mentions at the start.
    let mut pos = 0;
    let bytes = text.as_bytes();
    let len = text.len();

    // Skip leading whitespace
    while pos < len && (bytes[pos] == b' ' || bytes[pos] == b'\n' || bytes[pos] == b'\r') {
        pos += 1;
    }

    // Repeatedly consume code fence blocks (``` ... ```) and lines starting with
    // known metadata keywords or @mentions
    loop {
        // Skip blank lines
        let start = pos;
        while pos < len && (bytes[pos] == b' ' || bytes[pos] == b'\n' || bytes[pos] == b'\r') {
            pos += 1;
        }

        // Check for opening ```
        if pos + 2 < len && &text[pos..pos + 3] == "```" {
            // Consume to closing ```
            if let Some(close) = text[pos + 3..].find("\n```") {
                pos = pos + 3 + close + 4; // skip past closing ``` and newline
                continue;
            }
        }

        // Check for known metadata prefixes
        let rest = &text[pos..];
        let metadata_prefixes = [
            "Conversation info",
            "Sender (",
            "Sender:",
            "Untrusted context",
            "<<<EXTERNAL_UNTRUSTED",
            "<<<END_EXTERNAL",
            "Source: Channel metadata",
            "UNTRUSTED channel metadata",
            "Slack channel",
            "<@",
        ];

        let mut found_prefix = false;
        for prefix in &metadata_prefixes {
            if rest.starts_with(prefix) {
                // Consume this line
                if let Some(nl) = rest.find('\n') {
                    pos += nl + 1;
                } else {
                    pos = len;
                }
                found_prefix = true;
                break;
            }
        }

        if found_prefix {
            continue;
        }

        // Nothing matched — we're at the actual content
        if pos == start {
            break;
        }
    }

    if pos < len {
        text[pos..].trim_start()
    } else {
        text
    }
}

/// Load full session events from a file by its ID
pub fn load_session(sessions_dir: &Path, id: &str) -> Result<SessionDetail> {
    // Find the file — could have extra suffix like -topic-...
    let mut found: Option<PathBuf> = None;
    for entry in WalkDir::new(sessions_dir)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !fname.ends_with(".jsonl") {
            continue;
        }
        if fname.contains(".deleted.") || fname.contains(".reset.") {
            continue;
        }
        if fname.starts_with(id) {
            found = Some(path.to_path_buf());
            break;
        }
    }

    let path = found.context(format!("session file not found for id: {}", id))?;
    let file = File::open(&path).context("open file")?;
    let reader = BufReader::new(file);

    let mut events: Vec<Value> = Vec::new();
    let mut created_at = String::new();

    for line in reader.lines() {
        let line = line.context("read line")?;
        if line.trim().is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(&line).context("parse json")?;
        if created_at.is_empty() {
            created_at = val
                .get("timestamp")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
        }
        events.push(val);
    }

    Ok(SessionDetail {
        id: id.to_string(),
        created_at,
        events,
    })
}
