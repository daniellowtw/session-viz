# session-viz — Exec Plan

Visualise OpenClaw/Claude chat sessions in a browser UI backed by a Rust server.

---

## Architecture Overview

```
session-viz <path/to/sessions>
      │
      ├── Rust backend (Axum)
      │     ├── REST API  /api/sessions, /api/sessions/:id
      │     └── Static file serving (embedded via rust-embed)
      │
      └── React + TypeScript frontend (Vite build, embedded in binary)
```

The binary is fully self-contained — no Node.js required at runtime.

---

## Session File Format

OpenClaw stores sessions as JSONL files, one JSON object per line.

### Event types

| `type`                  | Description                                                        |
| ----------------------- | ------------------------------------------------------------------ |
| `session`               | First line — session metadata (id, timestamp, cwd, version)        |
| `message`               | Chat turn — `message.role` is `user`, `assistant`, or `toolResult` |
| `custom`                | Runtime events (model-snapshot, cache-ttl, etc.)                   |
| `model_change`          | Model switched mid-session                                         |
| `thinking_level_change` | Thinking level changed                                             |

### Message content block types

| `type`     | Meaning                        |
| ---------- | ------------------------------ |
| `text`     | Plain text content             |
| `thinking` | Internal reasoning block       |
| `toolCall` | Tool invocation (name + input) |

Tool results arrive as separate `toolResult` role messages with `text` blocks referencing the call by id.

### Deriving session title

Use the first `user` message's `text` content, trimmed to ~80 chars, stripping any metadata prefix block (everything up to and including the closing ``` of the first code fence). If no user message exists, fall back to the session id.

---

## Phase 1 — Backend (Rust/Axum)

### Dependencies

```toml
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rust-embed = "8"           # embed compiled frontend assets
mime_guess = "2"
clap = { version = "4", features = ["derive"] }
walkdir = "2"
anyhow = "1"
```

### CLI

```
session-viz [--sessions-dir <path>] [--port <port>]
```

- `--sessions-dir`: path to the JSONL session directory (defaults to `~/.openclaw/agents/main/sessions`)
- `--port`: HTTP port (default 3000)

### API Endpoints

#### `GET /api/sessions`

Returns array of session summary objects, sorted newest-first:

```json
[
  {
    "id": "02d4534d-...",
    "filename": "02d4534d-....jsonl",
    "created_at": "2026-03-06T00:05:30Z",
    "title": "In dpda I want a new page that mimics...",
    "message_count": 42,
    "model": "claude-sonnet-4-6",
    "agent": "main",
    "has_thinking": true
  }
]
```

Parsing: read only first ~10 lines per file (for speed — session header, model events, and first user message are all near the top).

Exclude files ending in `.deleted.*` or `.reset.*`.

#### `GET /api/sessions/:id`

Returns full parsed session:

```json
{
  "id": "...",
  "created_at": "...",
  "events": [...]
}
```

Events are the raw parsed JSONL objects, re-serialised as JSON array.

### Static file serving

Use `rust-embed` to embed the compiled `frontend/dist/` directory. Serve from `/`, fall through to `index.html` for SPA routing.

---

## Phase 2 — Frontend (React + TypeScript)

### Tech stack

- Vite + React 18 + TypeScript
- Tailwind CSS (or CSS modules for zero-build-dep simplicity — Tailwind preferred)
- No heavy component library needed

### Layout

```
┌──────────────┬────────────────────────────────────────┐
│ Session List │          Session Viewer                 │
│              │                                         │
│ [search box] │  [session title + meta bar]             │
│              │  ─────────────────────────────          │
│ > Session A  │   👤 User message                       │
│   Session B  │   🤖 Assistant (with thinking toggle)   │
│   Session C  │      🔧 Tool: exec [expand]             │
│              │         Tool result [expand]             │
│              │   👤 Next user message                  │
└──────────────┴────────────────────────────────────────┘
```

### Session list panel

- Sorted newest-first
- Each item shows: title (truncated), date, message count, model badge
- Search/filter by title text
- Active session highlighted

### Session viewer

**User messages** — right-aligned bubble (or distinct left-rail colour), full text  
**Assistant messages** — left-aligned, full text, Markdown rendered  
**Thinking blocks** — collapsed by default, toggle to expand, styled in muted/italics  
**Tool calls** — inline card showing:

- Tool name (bold)
- Collapsible input JSON (syntax highlighted)
- Linked tool result (collapsible output)
  **Tool results** — shown inline immediately after their call card  
  **Model change events** — thin horizontal divider: `─── Model: claude-sonnet-4-6 ───`  
  **Custom events** — shown as small metadata pills (e.g. `cache-ttl`, `model-snapshot`) — hidden by default, toggleable via "Show debug events" switch

### Metadata bar (top of viewer)

- Session date/time
- Duration (last message - first message)
- Total messages
- Model(s) used
- Agent name / cwd

---

## Phase 3 — Build integration

### Frontend build

```
frontend/
├── package.json
├── vite.config.ts
├── index.html
└── src/
```

Vite output goes to `frontend/dist/`.

### Cargo integration

`build.rs` runs `npm run build` inside `frontend/` before the Rust compile step, so a single `cargo build --release` produces the complete self-contained binary.

(For dev: `cargo run` can proxy to a Vite dev server if `VITE_DEV_PROXY=true` is set, avoiding a full rebuild on every UI change.)

---

## Phase 4 — Justfile

- Add a `justfile` with:
  - `just build` — full build (frontend + backend)
  - `just dev-backend` — run Rust backend only (assumes frontend already built)
  - `just dev-frontend` — run Vite dev server
  - `just run` — run with default sessions dir

---

## Milestones

| #   | Task                                        | Notes                       |
| --- | ------------------------------------------- | --------------------------- |
| 1   | Rust project scaffolding + Clap CLI         | ✅ repo created             |
| 2   | Session parser — list endpoint              | Read JSONL, extract summary |
| 3   | Session parser — full endpoint              | Return full event array     |
| 4   | React project scaffolding                   | Vite + Tailwind             |
| 5   | Session list UI                             | Fetch + display             |
| 6   | Session viewer — user/assistant bubbles     | Basic layout                |
| 7   | Thinking block toggle                       | Collapsible                 |
| 8   | Tool call + result cards                    | Expand/collapse             |
| 9   | Model change dividers + debug events toggle |                             |
| 10  | rust-embed integration + build.rs           | Self-contained binary       |
| 11  | justfile                                    |                             |

---

## Open Questions / Decisions

- **Title generation**: Extract first user text, strip metadata prefix (code fences containing JSON). Should produce something like "In dpda I want a new page..."
- **Multi-agent support**: `--sessions-dir` can point to any agent dir. Could later add `--all-agents` to scan all `~/.openclaw/agents/*/sessions/` dirs.
- **Streaming / live sessions**: Out of scope for v1. Could watch dir with `notify` crate later.
- **Cost display**: `message.usage.cost.total` present on some messages — surface as total session cost in metadata bar.
