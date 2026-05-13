import json
import datetime
from pathlib import Path
from typing import Optional

METADATA_PREFIXES = (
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
)


def decode_project_name(dir_name: str) -> str:
    trimmed = dir_name.lstrip("-")
    return "/" + trimmed.replace("-", "/") if trimmed else dir_name


def strip_metadata_prefix(text: str) -> str:
    lines = text.split("\n")
    result_lines = []
    skipping = True
    for line in lines:
        s = line.strip()
        if skipping:
            if not s:
                continue
            if s.startswith("```"):
                continue
            if any(s.startswith(p) for p in METADATA_PREFIXES):
                continue
            skipping = False
        result_lines.append(line)
    result = "\n".join(result_lines).strip()
    if len(result) > 80:
        result = result[:80] + "…"
    return result


def _normalize_content(content) -> list:
    if isinstance(content, str):
        return [{"type": "text", "text": content}]
    if not isinstance(content, list):
        return []
    out = []
    for block in content:
        if not isinstance(block, dict):
            continue
        btype = block.get("type", "")
        if btype == "tool_use":
            out.append({
                "type": "toolCall",
                "id": block.get("id", ""),
                "name": block.get("name", ""),
                "input": block.get("input", {}),
            })
        elif btype == "tool_result":
            tc = block.get("content", "")
            if isinstance(tc, list):
                text = " ".join(
                    b.get("text", "") for b in tc
                    if isinstance(b, dict) and b.get("type") == "text"
                )
            else:
                text = str(tc) if tc else ""
            out.append({
                "type": "toolResult",
                "toolCallId": block.get("tool_use_id", ""),
                "text": text,
            })
        else:
            out.append(block)
    return out


def normalize_event(event: dict) -> Optional[dict]:
    etype = event.get("type", "")
    if etype in ("queue-operation", "attachment"):
        return None

    if etype in ("user", "assistant"):
        msg = event.get("message", {})
        role = msg.get("role", etype)
        blocks = _normalize_content(msg.get("content", []))
        if blocks and all(b.get("type") == "toolResult" for b in blocks) and role == "user":
            role = "toolResult"
        return {
            "type": "message",
            "id": event.get("id") or event.get("uuid", ""),
            "timestamp": event.get("timestamp", ""),
            "message": {"role": role, "content": blocks},
        }

    if etype == "message":
        msg = event.get("message", {})
        content = msg.get("content", [])
        if isinstance(content, str):
            content = [{"type": "text", "text": content}]
        return {
            "type": "message",
            "id": event.get("id") or event.get("uuid", ""),
            "timestamp": event.get("timestamp", ""),
            "message": {"role": msg.get("role", "user"), "content": content},
        }

    return event


def _first_user_text(content) -> Optional[str]:
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        for b in content:
            if isinstance(b, dict) and b.get("type") == "text":
                return b.get("text", "")
    return None


def parse_session_summary(filepath: Path) -> Optional[dict]:
    session_id = filepath.stem
    created_at = ""
    message_count = 0
    model = None
    has_thinking = False
    total_cost = 0.0
    first_user_text = None

    try:
        with open(filepath, "r", encoding="utf-8") as f:
            for i, line in enumerate(f):
                if i >= 5000:
                    break
                line = line.strip()
                if not line:
                    continue
                try:
                    ev = json.loads(line)
                except json.JSONDecodeError:
                    continue

                if not created_at and ev.get("timestamp"):
                    created_at = ev["timestamp"]

                etype = ev.get("type", "")
                if etype not in ("user", "assistant", "message"):
                    continue

                message_count += 1
                msg = ev.get("message", {})
                role = msg.get("role", etype)
                content = msg.get("content", [])

                if ev.get("modelId"):
                    model = ev["modelId"]

                usage = msg.get("usage", {})
                cost = usage.get("cost", {})
                if isinstance(cost, dict):
                    total_cost += cost.get("total", 0.0) or 0.0

                if first_user_text is None and role == "user":
                    first_user_text = _first_user_text(content)

                if not has_thinking and isinstance(content, list):
                    for b in content:
                        if isinstance(b, dict) and b.get("type") == "thinking":
                            has_thinking = True
                            break
    except OSError:
        return None

    title = strip_metadata_prefix(first_user_text) if first_user_text else f"Session {session_id[:8]}"

    return {
        "id": session_id,
        "filename": filepath.name,
        "created_at": created_at,
        "title": title,
        "message_count": message_count,
        "model": model,
        "has_thinking": has_thinking,
        "total_cost": total_cost if total_cost > 0 else None,
    }


def load_session_detail(filepath: Path) -> Optional[dict]:
    session_id = filepath.stem
    created_at = ""
    cwd = None
    events = []

    try:
        with open(filepath, "r", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue
                try:
                    ev = json.loads(line)
                except json.JSONDecodeError:
                    continue

                if not created_at and ev.get("timestamp"):
                    created_at = ev["timestamp"]
                if not cwd and ev.get("cwd"):
                    cwd = ev["cwd"]

                normalized = normalize_event(ev)
                if normalized is not None:
                    events.append(normalized)
    except OSError:
        return None

    return {"id": session_id, "created_at": created_at, "cwd": cwd, "events": events}


def _is_valid_jsonl(f: Path) -> bool:
    return f.suffix == ".jsonl" and ".deleted." not in f.name and ".reset." not in f.name


def list_projects(projects_dir: Path) -> list:
    if not projects_dir.is_dir():
        return []
    projects = []
    for entry in projects_dir.iterdir():
        if not entry.is_dir():
            continue
        jsonl_files = [f for f in entry.iterdir() if _is_valid_jsonl(f)]
        if not jsonl_files:
            continue
        last_mtime = max(f.stat().st_mtime for f in jsonl_files)
        last_active = datetime.datetime.fromtimestamp(
            last_mtime, tz=datetime.timezone.utc
        ).isoformat()
        projects.append({
            "id": entry.name,
            "name": decode_project_name(entry.name),
            "session_count": len(jsonl_files),
            "last_active": last_active,
        })
    projects.sort(key=lambda p: p["last_active"] or "", reverse=True)
    return projects


def list_sessions(projects_dir: Path, project_id: str) -> list:
    project_dir = projects_dir / project_id
    if not project_dir.is_dir():
        return []
    sessions = []
    for f in project_dir.iterdir():
        if not _is_valid_jsonl(f):
            continue
        summary = parse_session_summary(f)
        if summary:
            sessions.append(summary)
    sessions.sort(key=lambda s: s["created_at"] or "", reverse=True)
    return sessions


def get_session(projects_dir: Path, project_id: str, session_id: str) -> Optional[dict]:
    project_dir = projects_dir / project_id
    if not project_dir.is_dir():
        return None
    for f in project_dir.iterdir():
        if f.suffix == ".jsonl" and (f.stem == session_id or f.stem.startswith(session_id)):
            return load_session_detail(f)
    return None
