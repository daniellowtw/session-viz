use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A project — a top-level directory under ~/.claude/projects
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectSummary {
    /// Directory name (encoded path, e.g. "-home-user-co-foo")
    pub id: String,
    /// Decoded path (e.g. "/home/user/co/foo")
    pub name: String,
    pub session_count: usize,
    /// Most-recent session timestamp, used for sorting
    pub last_active: Option<String>,
}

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
    pub cwd: Option<String>,
    pub events: Vec<Value>,
}

/// A single match returned by cross-session search
#[derive(Debug, Serialize)]
pub struct SearchHit {
    pub project_id: String,
    pub project_name: String,
    pub session_id: String,
    pub session_title: String,
    pub event_id: String,
    pub timestamp: String,
    /// "user" | "assistant" | "thinking" | "tool:<Name>" | "toolResult"
    pub role: String,
    pub snippet: String,
}

/// Decode a ~/.claude/projects directory name back into a filesystem path.
/// Claude Code encodes paths by replacing '/' with '-', so "-home-user-co-foo" → "/home/user/co/foo".
/// We naively replace '-' with '/' — there's no inverse for paths containing real '-' chars, but
/// it's the convention Claude Code uses.
pub fn decode_project_name(dir_name: &str) -> String {
    if dir_name.starts_with('-') {
        format!("/{}", dir_name.trim_start_matches('-').replace('-', "/"))
    } else {
        dir_name.replace('-', "/")
    }
}

/// List projects in a directory (each subdir = one project)
pub fn list_projects(root: &Path) -> Result<Vec<ProjectSummary>> {
    let mut projects = Vec::new();

    if !root.exists() {
        return Ok(projects);
    }

    for entry in WalkDir::new(root)
        .max_depth(1)
        .min_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let id = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let name = decode_project_name(&id);

        // Count sessions and find newest
        let mut count = 0usize;
        let mut last_active: Option<String> = None;
        for entry in WalkDir::new(path).max_depth(1).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !fname.ends_with(".jsonl") {
                continue;
            }
            if fname.contains(".deleted.") || fname.contains(".reset.") {
                continue;
            }
            count += 1;

            // Use file mtime as a cheap "last active" proxy
            if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    let dt: chrono::DateTime<chrono::Utc> = modified.into();
                    let ts = dt.to_rfc3339();
                    if last_active.as_ref().map_or(true, |la| &ts > la) {
                        last_active = Some(ts);
                    }
                }
            }
        }

        if count == 0 {
            continue;
        }

        projects.push(ProjectSummary {
            id,
            name,
            session_count: count,
            last_active,
        });
    }

    // Sort by last_active desc (newest first), then by name
    projects.sort_by(|a, b| {
        match (b.last_active.as_ref(), a.last_active.as_ref()) {
            (Some(ba), Some(aa)) => ba.cmp(aa).then_with(|| a.name.cmp(&b.name)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.name.cmp(&b.name),
        }
    });

    Ok(projects)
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
        if fname.contains(".deleted.") || fname.contains(".reset.") {
            continue;
        }

        match parse_summary(path) {
            Ok(s) => summaries.push(s),
            Err(e) => eprintln!("Warning: skipping {}: {}", path.display(), e),
        }
    }

    summaries.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(summaries)
}

/// Extract the agent name from a directory path that follows the OpenClaw layout
/// e.g. ~/.openclaw/agents/main/sessions → "main"
fn extract_agent(path: &Path) -> Option<String> {
    let components: Vec<&str> = path
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    for i in 0..components.len().saturating_sub(2) {
        if components[i] == "agents" && components.get(i + 2) == Some(&"sessions") {
            return Some(components[i + 1].to_string());
        }
    }
    None
}

/// Parse only the first N lines of a session file to build a summary.
/// Handles both OpenClaw and Claude Code formats.
fn parse_summary(path: &Path) -> Result<SessionSummary> {
    let file = File::open(path).context("open file")?;
    let reader = BufReader::new(file);

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    // Session id from filename (Claude Code) — strip .jsonl
    let id_from_filename = filename.trim_end_matches(".jsonl").to_string();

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

        let val: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let ev_type = val.get("type").and_then(|t| t.as_str()).unwrap_or("");

        // Session id / timestamp (Claude Code: any event; OpenClaw: "session" event)
        if session_id.is_empty() {
            if let Some(sid) = val.get("sessionId").and_then(|v| v.as_str()) {
                session_id = sid.to_string();
            } else if ev_type == "session" {
                if let Some(sid) = val.get("id").and_then(|v| v.as_str()) {
                    session_id = sid.to_string();
                }
            }
        }
        if created_at.is_empty() {
            if let Some(ts) = val.get("timestamp").and_then(|v| v.as_str()) {
                created_at = ts.to_string();
            }
        }

        match ev_type {
            // OpenClaw model change
            "model_change" => {
                if model.is_none() {
                    model = val
                        .get("modelId")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                }
            }
            // OpenClaw message
            "message" => {
                message_count += 1;
                let role = val
                    .pointer("/message/role")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");

                if let Some(cost) =
                    val.pointer("/message/usage/cost/total").and_then(|v| v.as_f64())
                {
                    total_cost += cost;
                }

                if role == "user" && first_user_text.is_none() {
                    first_user_text = extract_first_user_text(&val);
                }

                if !has_thinking {
                    if let Some(arr) =
                        val.pointer("/message/content").and_then(|v| v.as_array())
                    {
                        if arr
                            .iter()
                            .any(|b| b.get("type").and_then(|t| t.as_str()) == Some("thinking"))
                        {
                            has_thinking = true;
                        }
                    }
                }
            }
            // Claude Code message (user)
            "user" => {
                // Skip messages whose content is only tool results (those are not new user turns)
                if is_pure_tool_result_user(&val) {
                    // Count it as a message? Not in OpenClaw terms — skip.
                } else {
                    message_count += 1;
                    if first_user_text.is_none() {
                        first_user_text = extract_first_user_text(&val);
                    }
                }
            }
            // Claude Code message (assistant)
            "assistant" => {
                message_count += 1;
                if model.is_none() {
                    model = val
                        .pointer("/message/model")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                }
                if !has_thinking {
                    if let Some(arr) =
                        val.pointer("/message/content").and_then(|v| v.as_array())
                    {
                        if arr
                            .iter()
                            .any(|b| b.get("type").and_then(|t| t.as_str()) == Some("thinking"))
                        {
                            has_thinking = true;
                        }
                    }
                }
            }
            _ => {}
        }

        if lines_read > 5000 {
            break;
        }
    }

    if session_id.is_empty() {
        session_id = id_from_filename;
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

/// Pull the first user-visible text from a message event.
/// Handles both:
///   message.content = "string"  (Claude Code)
///   message.content = [{type:"text",text:"..."}, ...]  (both)
fn extract_first_user_text(val: &Value) -> Option<String> {
    let content = val.pointer("/message/content")?;

    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }

    if let Some(arr) = content.as_array() {
        for block in arr {
            if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                    return Some(text.to_string());
                }
            }
        }
    }
    None
}

/// True when a Claude Code "user" event's content is only tool_result blocks
fn is_pure_tool_result_user(val: &Value) -> bool {
    let arr = match val.pointer("/message/content").and_then(|v| v.as_array()) {
        Some(a) => a,
        None => return false,
    };
    if arr.is_empty() {
        return false;
    }
    arr.iter()
        .all(|b| b.get("type").and_then(|t| t.as_str()) == Some("tool_result"))
}

/// Derive a human-readable title from the first user message
fn derive_title(text: Option<&str>, fallback: &str) -> String {
    let text = match text {
        Some(t) => t,
        None => return fallback.chars().take(40).collect(),
    };

    let stripped = strip_metadata_prefix(text);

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

fn strip_metadata_prefix(text: &str) -> &str {
    let mut pos = 0;
    let bytes = text.as_bytes();
    let len = text.len();

    while pos < len && (bytes[pos] == b' ' || bytes[pos] == b'\n' || bytes[pos] == b'\r') {
        pos += 1;
    }

    loop {
        let start = pos;
        while pos < len && (bytes[pos] == b' ' || bytes[pos] == b'\n' || bytes[pos] == b'\r') {
            pos += 1;
        }

        if pos + 2 < len && &text[pos..pos + 3] == "```" {
            if let Some(close) = text[pos + 3..].find("\n```") {
                pos = pos + 3 + close + 4;
                continue;
            }
        }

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

/// Load full session events from a file by its ID.
/// Returns events normalized into the OpenClaw-shaped representation the
/// frontend already understands.
pub fn load_session(sessions_dir: &Path, id: &str) -> Result<SessionDetail> {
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
    let mut cwd: Option<String> = None;

    for line in reader.lines() {
        let line = line.context("read line")?;
        if line.trim().is_empty() {
            continue;
        }
        let val: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        if created_at.is_empty() {
            if let Some(ts) = val.get("timestamp").and_then(|v| v.as_str()) {
                created_at = ts.to_string();
            }
        }
        if cwd.is_none() {
            if let Some(c) = val.get("cwd").and_then(|v| v.as_str()) {
                cwd = Some(c.to_string());
            }
        }

        if let Some(normalized) = normalize_event(val) {
            events.push(normalized);
        }
    }

    Ok(SessionDetail {
        id: id.to_string(),
        created_at,
        cwd,
        events,
    })
}

/// Normalize a raw event into a shape the frontend understands.
/// - Claude Code "user"/"assistant" → {type: "message", id, parentId, timestamp, message: {...}}
/// - Claude Code content blocks tool_use/tool_result → toolCall/toolResult
/// - OpenClaw events pass through unchanged
/// Returns None to drop noisy events (queue-operation, attachment).
fn normalize_event(val: Value) -> Option<Value> {
    let ev_type = val
        .get("type")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();

    match ev_type.as_str() {
        // Drop Claude Code internal events
        "queue-operation" | "attachment" => None,

        // Claude Code user/assistant → normalize to "message"
        "user" | "assistant" => Some(normalize_message_event(val, &ev_type)),

        // OpenClaw or unknown — pass through
        _ => Some(val),
    }
}

fn normalize_message_event(val: Value, ev_type: &str) -> Value {
    let id = val
        .get("uuid")
        .or_else(|| val.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let parent_id = val
        .get("parentUuid")
        .or_else(|| val.get("parentId"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let timestamp = val
        .get("timestamp")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // Pull the original message payload
    let mut message = val.get("message").cloned().unwrap_or(Value::Null);

    // Normalize content: string → [{type:"text",text:...}]; array → translate block types
    if let Some(msg_obj) = message.as_object_mut() {
        let role = msg_obj
            .get("role")
            .and_then(|v| v.as_str())
            .unwrap_or(ev_type)
            .to_string();

        let new_content: Vec<Value> = match msg_obj.get("content").cloned() {
            Some(Value::String(s)) => vec![json!({"type": "text", "text": s})],
            Some(Value::Array(blocks)) => blocks.into_iter().map(translate_content_block).collect(),
            _ => Vec::new(),
        };

        // Detect "tool result" user messages: role becomes "toolResult" for the viewer
        let effective_role = if role == "user"
            && new_content.iter().all(|b| {
                b.get("type").and_then(|t| t.as_str()) == Some("toolResult")
            })
            && !new_content.is_empty()
        {
            "toolResult".to_string()
        } else {
            role
        };

        msg_obj.insert("role".to_string(), Value::String(effective_role));
        msg_obj.insert("content".to_string(), Value::Array(new_content));
    }

    let mut out = json!({
        "type": "message",
        "id": id,
        "timestamp": timestamp,
        "message": message,
    });
    if let Some(p) = parent_id {
        out["parentId"] = Value::String(p);
    }
    out
}

/// Search across sessions for the given query (case-insensitive substring).
///
/// - `root`: projects dir
/// - `project_filter`: if Some, restrict to that single project dir; else all projects
/// - `max_results`: hard cap (results are truncated, not ranked)
///
/// Returns hits in file-walk order; the frontend can sort if it wants.
pub fn search(
    root: &Path,
    query: &str,
    project_filter: Option<&str>,
    max_results: usize,
) -> Result<Vec<SearchHit>> {
    let mut hits: Vec<SearchHit> = Vec::new();
    let q_lower = query.to_lowercase();
    if q_lower.is_empty() {
        return Ok(hits);
    }

    if !root.exists() {
        return Ok(hits);
    }

    let project_dirs: Vec<PathBuf> = if let Some(p) = project_filter {
        let d = root.join(p);
        if d.is_dir() { vec![d] } else { vec![] }
    } else {
        WalkDir::new(root)
            .max_depth(1)
            .min_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path().to_path_buf())
            .collect()
    };

    'outer: for project_path in project_dirs {
        let project_id = match project_path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let project_name = decode_project_name(&project_id);

        for entry in WalkDir::new(&project_path)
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

            match search_file(path, &q_lower, &project_id, &project_name) {
                Ok(mut file_hits) => {
                    hits.append(&mut file_hits);
                    if hits.len() >= max_results {
                        hits.truncate(max_results);
                        break 'outer;
                    }
                }
                Err(e) => eprintln!("Warning: search skipping {}: {}", path.display(), e),
            }
        }
    }

    Ok(hits)
}

/// Per-file scan: derive title from first user text, collect matches.
fn search_file(
    path: &Path,
    q_lower: &str,
    project_id: &str,
    project_name: &str,
) -> Result<Vec<SearchHit>> {
    const MAX_HITS_PER_SESSION: usize = 20;

    let file = File::open(path).context("open file")?;
    let reader = BufReader::new(file);

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    let id_from_filename = filename.trim_end_matches(".jsonl").to_string();

    // Deferred matches — we don't know the title until we've seen the first user text.
    struct Pending {
        event_id: String,
        timestamp: String,
        role: String,
        snippet: String,
    }
    let mut pending: Vec<Pending> = Vec::new();
    let mut session_id = String::new();
    let mut first_user_text: Option<String> = None;

    for line in reader.lines() {
        let line = line.context("read line")?;
        if line.trim().is_empty() {
            continue;
        }
        let val: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        if session_id.is_empty() {
            if let Some(sid) = val.get("sessionId").and_then(|v| v.as_str()) {
                session_id = sid.to_string();
            }
        }

        let ev_type = val.get("type").and_then(|t| t.as_str()).unwrap_or("");
        let timestamp = val
            .get("timestamp")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let event_id = val
            .get("uuid")
            .or_else(|| val.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let role = val
            .pointer("/message/role")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if role == "user" && first_user_text.is_none() && !is_pure_tool_result_user(&val) {
            first_user_text = extract_first_user_text(&val);
        }

        if pending.len() >= MAX_HITS_PER_SESSION {
            continue;
        }

        // Pull text fragments by category, attempt match on each
        collect_matches_from_event(
            &val,
            ev_type,
            role,
            q_lower,
            &event_id,
            &timestamp,
            &mut |role, snippet| {
                if pending.len() < MAX_HITS_PER_SESSION {
                    pending.push(Pending {
                        event_id: event_id.clone(),
                        timestamp: timestamp.clone(),
                        role,
                        snippet,
                    });
                }
            },
        );
    }

    if session_id.is_empty() {
        session_id = id_from_filename;
    }
    let title = derive_title(first_user_text.as_deref(), &session_id);

    Ok(pending
        .into_iter()
        .map(|p| SearchHit {
            project_id: project_id.to_string(),
            project_name: project_name.to_string(),
            session_id: session_id.clone(),
            session_title: title.clone(),
            event_id: p.event_id,
            timestamp: p.timestamp,
            role: p.role,
            snippet: p.snippet,
        })
        .collect())
}

/// Inspect every relevant text fragment inside an event and emit a (role, snippet)
/// for each one that contains the query. Multiple matches per event are possible
/// (e.g. a tool call with both input and a separate text block).
fn collect_matches_from_event(
    val: &Value,
    ev_type: &str,
    role: &str,
    q_lower: &str,
    _event_id: &str,
    _timestamp: &str,
    push: &mut impl FnMut(String, String),
) {
    // OpenClaw or Claude Code message events
    let is_message = ev_type == "message" || ev_type == "user" || ev_type == "assistant";
    if !is_message {
        return;
    }

    let content = match val.pointer("/message/content") {
        Some(c) => c,
        None => return,
    };

    let primary_role = if !role.is_empty() {
        role.to_string()
    } else {
        ev_type.to_string()
    };

    if let Some(s) = content.as_str() {
        if let Some(snip) = snippet_if_match(s, q_lower) {
            push(primary_role.clone(), snip);
        }
        return;
    }

    if let Some(arr) = content.as_array() {
        for block in arr {
            let bt = block.get("type").and_then(|t| t.as_str()).unwrap_or("");
            match bt {
                "text" => {
                    if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                        if let Some(snip) = snippet_if_match(t, q_lower) {
                            push(primary_role.clone(), snip);
                        }
                    }
                }
                "thinking" => {
                    if let Some(t) = block.get("thinking").and_then(|v| v.as_str()) {
                        if let Some(snip) = snippet_if_match(t, q_lower) {
                            push("thinking".to_string(), snip);
                        }
                    }
                }
                "tool_use" => {
                    let name = block
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("tool");
                    let input_str =
                        serde_json::to_string(block.get("input").unwrap_or(&Value::Null))
                            .unwrap_or_default();
                    if let Some(snip) = snippet_if_match(&input_str, q_lower) {
                        push(format!("tool:{}", name), snip);
                    }
                }
                "tool_result" => {
                    let text = match block.get("content") {
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Array(arr)) => arr
                            .iter()
                            .filter_map(|b| {
                                if b.get("type").and_then(|t| t.as_str()) == Some("text") {
                                    b.get("text").and_then(|v| v.as_str()).map(|s| s.to_string())
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n"),
                        _ => String::new(),
                    };
                    if let Some(snip) = snippet_if_match(&text, q_lower) {
                        push("toolResult".to_string(), snip);
                    }
                }
                _ => {}
            }
        }
    }
}

/// If `text` contains `q_lower` (case-insensitive), return a snippet showing
/// ~60 chars of context on each side of the first match. Otherwise None.
fn snippet_if_match(text: &str, q_lower: &str) -> Option<String> {
    // Cheap case-insensitive substring search by lowercasing both sides.
    // For typical session sizes this is fine; if it ever shows up in profiles,
    // swap in a SIMD or memchr-based searcher.
    let hay = text.to_lowercase();
    let byte_idx = hay.find(q_lower)?;

    // byte_idx is a valid char boundary in `hay`, but `text` may have different
    // byte offsets (lowercase can change char width for some scripts). Walk
    // character by character on `text` to find the equivalent byte offset.
    // Approximation: lowercase mapping is mostly 1:1 for ASCII / Latin / CJK,
    // so we just use the same byte_idx — and clamp to char boundaries.
    let start = clamp_to_char_boundary(text, byte_idx.saturating_sub(60));
    let end = clamp_to_char_boundary(text, (byte_idx + q_lower.len() + 100).min(text.len()));
    let mut snip = String::new();
    if start > 0 {
        snip.push('…');
    }
    snip.push_str(&text[start..end].replace('\n', " "));
    if end < text.len() {
        snip.push('…');
    }
    Some(snip)
}

fn clamp_to_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn translate_content_block(block: Value) -> Value {
    let t = block.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
    match t.as_str() {
        "tool_use" => {
            json!({
                "type": "toolCall",
                "id": block.get("id").cloned().unwrap_or(Value::Null),
                "name": block.get("name").cloned().unwrap_or(Value::Null),
                "input": block.get("input").cloned().unwrap_or(Value::Null),
            })
        }
        "tool_result" => {
            // tool_result content can be a string or an array of {type:"text",text}
            let tool_use_id = block
                .get("tool_use_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let text = match block.get("content") {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(|b| {
                        if b.get("type").and_then(|t| t.as_str()) == Some("text") {
                            b.get("text").and_then(|v| v.as_str()).map(|s| s.to_string())
                        } else {
                            // tool_reference and unknown blocks — serialize as JSON
                            Some(serde_json::to_string(b).unwrap_or_default())
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                _ => String::new(),
            };
            let mut out = json!({
                "type": "toolResult",
                "text": text,
            });
            if let Some(id) = tool_use_id {
                out["toolCallId"] = Value::String(id);
            }
            out
        }
        _ => block,
    }
}
