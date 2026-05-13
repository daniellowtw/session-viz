import json
from pathlib import Path
from typing import Optional

from .session import decode_project_name, strip_metadata_prefix, _is_valid_jsonl


def _text_fragments(event: dict):
    """Yield (role, text) pairs from a raw event."""
    etype = event.get("type", "")
    if etype not in ("user", "assistant", "message"):
        return
    msg = event.get("message", {})
    role = msg.get("role", etype)
    content = msg.get("content", [])
    if isinstance(content, str):
        yield role, content
        return
    if not isinstance(content, list):
        return
    for block in content:
        if not isinstance(block, dict):
            continue
        btype = block.get("type", "")
        if btype == "text":
            yield role, block.get("text", "")
        elif btype == "thinking":
            yield "thinking", block.get("thinking", "")
        elif btype == "tool_use":
            yield f"tool:{block.get('name', 'tool')}", json.dumps(block.get("input", {}))
        elif btype == "tool_result":
            tc = block.get("content", "")
            if isinstance(tc, str):
                yield "toolResult", tc
            elif isinstance(tc, list):
                for sub in tc:
                    if isinstance(sub, dict) and sub.get("type") == "text":
                        yield "toolResult", sub.get("text", "")


def _snippet(text: str, query: str, before: int = 60, after: int = 100) -> str:
    idx = text.lower().find(query.lower())
    if idx < 0:
        return text[:160]
    start = max(0, idx - before)
    end = min(len(text), idx + len(query) + after)
    s = ("…" if start > 0 else "") + text[start:end] + ("…" if end < len(text) else "")
    return s


def search_sessions(
    projects_dir: Path,
    query: str,
    project_filter: Optional[str] = None,
    limit: int = 500,
) -> list:
    if not projects_dir.is_dir() or not query:
        return []

    results = []
    q_lower = query.lower()

    for project_dir in sorted(projects_dir.iterdir()):
        if not project_dir.is_dir():
            continue
        if project_filter and project_dir.name != project_filter:
            continue

        project_id = project_dir.name
        project_name = decode_project_name(project_id)

        for session_file in sorted(project_dir.iterdir()):
            if not _is_valid_jsonl(session_file):
                continue

            session_id = session_file.stem
            hits: list = []
            first_user_text = None

            try:
                with open(session_file, "r", encoding="utf-8") as f:
                    for line in f:
                        line = line.strip()
                        if not line:
                            continue
                        try:
                            ev = json.loads(line)
                        except json.JSONDecodeError:
                            continue

                        if first_user_text is None:
                            msg = ev.get("message", {})
                            role = msg.get("role") or ev.get("type", "")
                            if role == "user":
                                content = msg.get("content", "")
                                if isinstance(content, str):
                                    first_user_text = content
                                elif isinstance(content, list):
                                    for b in content:
                                        if isinstance(b, dict) and b.get("type") == "text":
                                            first_user_text = b.get("text", "")
                                            break

                        if len(hits) < 20:
                            event_id = ev.get("id") or ev.get("uuid", "")
                            timestamp = ev.get("timestamp", "")
                            for role, text in _text_fragments(ev):
                                if q_lower in text.lower():
                                    hits.append({
                                        "project_id": project_id,
                                        "project_name": project_name,
                                        "session_id": session_id,
                                        "session_title": "",
                                        "event_id": event_id,
                                        "timestamp": timestamp,
                                        "role": role,
                                        "snippet": _snippet(text, query),
                                    })
            except OSError:
                continue

            title = strip_metadata_prefix(first_user_text) if first_user_text else session_id[:8]
            for h in hits:
                h["session_title"] = title

            results.extend(hits)
            if len(results) >= limit:
                return results

    return results
