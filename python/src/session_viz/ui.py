HTML_PAGE = r"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>session-viz</title>
<style>
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;background:#1a1b1e;color:#c1c2c5;height:100vh;overflow:hidden}
a{color:#4dabf7}
button{cursor:pointer}
::-webkit-scrollbar{width:6px;height:6px}
::-webkit-scrollbar-track{background:#1a1b1e}
::-webkit-scrollbar-thumb{background:#373a40;border-radius:3px}

/* Layout */
#app{display:flex;height:100vh}
#sidebar{width:280px;min-width:280px;border-right:1px solid #373a40;display:flex;flex-direction:column;overflow:hidden}
#sidebar-header{padding:10px 14px;border-bottom:1px solid #373a40;background:#25262b;display:flex;align-items:center;gap:8px;min-height:44px}
#sidebar-header h1{font-size:14px;font-weight:600;color:#e9ecef;flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.btn-back{background:none;border:none;color:#5c5f66;font-size:16px;padding:2px 4px;line-height:1}
.btn-back:hover{color:#c1c2c5}
.btn-search{background:#25262b;border:1px solid #373a40;color:#5c5f66;font-size:11px;padding:3px 8px;border-radius:4px;white-space:nowrap}
.btn-search:hover{color:#c1c2c5;border-color:#5c5f66}
#sidebar-filter{padding:6px 8px;border-bottom:1px solid #373a40}
#sidebar-filter input{width:100%;background:#2c2e33;border:1px solid #373a40;color:#c1c2c5;padding:5px 8px;border-radius:4px;font-size:12px;outline:none}
#sidebar-filter input:focus{border-color:#4dabf7}
#sidebar-list{flex:1;overflow-y:auto}

/* Main */
#main{flex:1;display:flex;flex-direction:column;overflow:hidden;min-width:0}
#session-meta{padding:10px 16px;border-bottom:1px solid #373a40;background:#25262b;font-size:12px;color:#5c5f66;display:flex;gap:14px;flex-wrap:wrap;align-items:center}
#session-meta .meta-val{color:#868e96}
#main-content{flex:1;overflow-y:auto;padding:16px}
.empty-state{display:flex;align-items:center;justify-content:center;height:100%;color:#373a40;font-size:18px;flex-direction:column;gap:8px}
.empty-state small{font-size:13px;color:#2c2e33}

/* Project cards */
.project-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:10px;padding:2px}
.project-card{background:#25262b;border:1px solid #373a40;border-radius:8px;padding:14px;cursor:pointer;transition:border-color .15s}
.project-card:hover{border-color:#4dabf7}
.project-name{font-size:13px;color:#e9ecef;font-weight:500;word-break:break-all;margin-bottom:6px;line-height:1.4}
.project-meta{font-size:11px;color:#5c5f66;display:flex;gap:10px}
.project-header{display:flex;justify-content:space-between;align-items:center;margin-bottom:14px}
.project-header h2{font-size:14px;color:#868e96;font-weight:400}

/* Session list */
.session-item{padding:10px 14px;cursor:pointer;border-bottom:1px solid #2c2e33}
.session-item:hover{background:#25262b}
.session-item.active{background:#1864ab}
.session-item.active .s-title{color:#fff}
.session-item.active .s-meta{color:rgba(255,255,255,.6)}
.s-title{font-size:13px;color:#c1c2c5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-bottom:4px}
.s-meta{font-size:11px;color:#5c5f66;display:flex;gap:6px;flex-wrap:wrap;align-items:center}
.badge{padding:1px 5px;border-radius:3px;font-family:monospace;font-size:10px}
.badge-model{background:#2c2e33;color:#9775fa}
.badge-thinking{background:#2a1f42;color:#9775fa}
.badge-cost{background:#1a2a1a;color:#69db7c}

/* Events */
.event-divider{text-align:center;margin:12px 0;position:relative}
.event-divider::before{content:'';position:absolute;left:0;right:0;top:50%;border-top:1px solid #2c2e33}
.event-divider span{position:relative;background:#1a1b1e;padding:0 10px;font-size:11px;color:#5c5f66}

/* Messages */
.msg{margin:10px 0;display:flex}
.msg-user{justify-content:flex-end}
.msg-assistant{justify-content:flex-start}
.bubble{padding:10px 14px;border-radius:12px;max-width:82%;word-break:break-word;font-size:14px;line-height:1.5}
.bubble-user{background:#1864ab;color:#fff;border-radius:12px 12px 4px 12px;white-space:pre-wrap}
.bubble-assistant{background:#25262b;border:1px solid #373a40;color:#c1c2c5;border-radius:12px 12px 12px 4px;max-width:88%}

/* Markdown inside assistant bubbles */
.md p{margin:6px 0}
.md p:first-child{margin-top:0}
.md p:last-child{margin-bottom:0}
.md h1,.md h2,.md h3,.md h4{color:#e9ecef;margin:12px 0 4px;font-size:1em;font-weight:600}
.md h1{font-size:1.1em}
.md ul,.md ol{padding-left:18px;margin:6px 0}
.md li{margin:2px 0}
.md pre{background:#141517;border:1px solid #2c2e33;border-radius:6px;padding:10px 12px;overflow-x:auto;margin:8px 0}
.md code{font-family:'Fira Code','Cascadia Code',monospace;font-size:12.5px}
.md pre code{display:block}
.md :not(pre)>code{background:#2c2e33;padding:1px 4px;border-radius:3px;font-size:12.5px}
.md strong{color:#e9ecef}
.md blockquote{border-left:3px solid #373a40;padding-left:10px;color:#868e96;margin:6px 0}
.md table{border-collapse:collapse;margin:8px 0;font-size:13px;width:100%}
.md th,.md td{border:1px solid #373a40;padding:5px 10px;text-align:left}
.md th{background:#2c2e33;color:#e9ecef}
.md hr{border:none;border-top:1px solid #373a40;margin:10px 0}
.md a{color:#4dabf7}

/* Thinking block */
.thinking-block{background:#1e1a2e;border:1px solid #4c3a8a;border-radius:6px;margin:6px 0;overflow:hidden}
.thinking-toggle{width:100%;background:none;border:none;color:#9775fa;font-size:12px;padding:7px 10px;text-align:left;display:flex;align-items:center;gap:6px}
.thinking-toggle:hover{background:#2a1f42}
.thinking-body{padding:10px 12px;border-top:1px solid #4c3a8a;white-space:pre-wrap;font-family:monospace;font-size:12px;color:#b197fc;line-height:1.5;display:none}

/* Tool call */
.tool-call{background:#1e2028;border:1px solid #373a40;border-radius:6px;margin:6px 0;overflow:hidden}
.tool-header{padding:7px 12px;cursor:pointer;display:flex;align-items:center;gap:8px;user-select:none}
.tool-header:hover{background:#25262b}
.tool-name{font-family:monospace;font-size:12px;color:#ffd43b}
.tool-arrow{font-size:10px;color:#5c5f66;transition:transform .15s}
.tool-arrow.open{transform:rotate(90deg)}
.tool-body{border-top:1px solid #373a40;display:none}
.tool-input-label,.tool-result-label{font-size:10px;color:#5c5f66;padding:4px 12px 2px;text-transform:uppercase;letter-spacing:.05em}
.tool-input-code{padding:6px 12px 10px;font-family:monospace;font-size:12px;color:#69db7c;white-space:pre-wrap;word-break:break-all;background:#151617;overflow-x:auto;max-height:300px;overflow-y:auto}
.tool-result-code{padding:6px 12px 10px;font-family:monospace;font-size:12px;color:#a9e34b;white-space:pre-wrap;word-break:break-all;background:#111211;overflow-x:auto;max-height:300px;overflow-y:auto;border-top:1px solid #2c2e33}

/* Search */
#search-overlay{position:fixed;inset:0;background:rgba(0,0,0,.72);display:none;align-items:flex-start;justify-content:center;padding-top:10vh;z-index:100}
#search-overlay.open{display:flex}
#search-modal{background:#25262b;border:1px solid #4c4f55;border-radius:10px;width:660px;max-width:95vw;max-height:72vh;display:flex;flex-direction:column;overflow:hidden;box-shadow:0 20px 60px rgba(0,0,0,.5)}
#search-top{padding:14px 16px;border-bottom:1px solid #373a40;display:flex;gap:10px;align-items:center}
#search-input{flex:1;background:none;border:none;color:#e9ecef;font-size:15px;outline:none}
#search-input::placeholder{color:#5c5f66}
#search-scope{font-size:11px;color:#5c5f66;white-space:nowrap;padding:3px 8px;border-radius:4px;border:1px solid #373a40;background:#2c2e33;cursor:pointer}
#search-scope:hover{color:#c1c2c5}
#search-results{overflow-y:auto;flex:1}
#search-hint{padding:20px;text-align:center;color:#5c5f66;font-size:13px}
.s-hit{padding:10px 16px;border-bottom:1px solid #2c2e33;cursor:pointer}
.s-hit:hover{background:#2c2e33}
.s-hit-top{display:flex;gap:8px;align-items:baseline;margin-bottom:4px;flex-wrap:wrap}
.s-hit-title{font-size:13px;color:#e9ecef;font-weight:500}
.s-hit-proj{font-size:11px;color:#5c5f66}
.s-hit-role{font-size:10px;background:#2c2e33;color:#4dabf7;padding:1px 5px;border-radius:3px;font-family:monospace}
.s-hit-snippet{font-size:12px;color:#868e96;font-family:monospace;white-space:pre-wrap;word-break:break-all;line-height:1.5}
.s-hit-snippet mark{background:#c9a227;color:#1a1b1e;border-radius:2px;padding:0 1px}
</style>
</head>
<body>
<div id="app">
  <div id="sidebar">
    <div id="sidebar-header">
      <h1 id="sidebar-title">session-viz</h1>
      <button class="btn-search" id="btn-search-global" onclick="openSearch(false)">⌘K search</button>
    </div>
    <div id="sidebar-filter" style="display:none">
      <input type="text" id="filter-input" placeholder="Filter sessions…" oninput="filterSessions(this.value)">
    </div>
    <div id="sidebar-list"></div>
  </div>
  <div id="main">
    <div id="session-meta" style="display:none"></div>
    <div id="main-content">
      <div class="empty-state" id="empty-state">
        <span>session-viz</span>
        <small>select a project to begin</small>
      </div>
    </div>
  </div>
</div>

<div id="search-overlay" onclick="onOverlayClick(event)">
  <div id="search-modal">
    <div id="search-top">
      <input id="search-input" type="text" placeholder="Search sessions…" oninput="onSearchInput(this.value)" autocomplete="off">
      <button id="search-scope" onclick="toggleSearchScope()">all projects</button>
      <button style="background:none;border:none;color:#5c5f66;font-size:18px;line-height:1" onclick="closeSearch()">×</button>
    </div>
    <div id="search-results"><div id="search-hint">type to search…</div></div>
  </div>
</div>

<script>
'use strict';

// ── State ────────────────────────────────────────────────────────────────────
const S = {
  projects: [],
  project: null,       // {id, name}
  sessions: [],
  filteredSessions: [],
  filterQuery: '',
  session: null,       // summary
  detail: null,        // full detail with events
  searchOpen: false,
  searchScoped: false, // true = search current project only
  searchQuery: '',
  searchResults: [],
  searchTimer: null,
};

// ── Helpers ──────────────────────────────────────────────────────────────────
function esc(s) {
  return String(s ?? '')
    .replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

let _uid = 0;
function uid() { return 'u' + (++_uid); }

function fmt_dt(iso) {
  if (!iso) return '';
  const d = new Date(iso);
  return d.toLocaleDateString('en-GB',{day:'2-digit',month:'short',year:'numeric'}) + ', ' +
         d.toLocaleTimeString('en-GB',{hour:'2-digit',minute:'2-digit'});
}

function fmt_rel(iso) {
  if (!iso) return '';
  const s = (Date.now() - new Date(iso)) / 1000;
  if (s < 60) return 'just now';
  if (s < 3600) return Math.floor(s/60) + 'm ago';
  if (s < 86400) return Math.floor(s/3600) + 'h ago';
  return Math.floor(s/86400) + 'd ago';
}

function fmt_cost(c) {
  if (!c) return null;
  if (c < 0.001) return '<$0.001';
  return '$' + c.toFixed(3);
}

function fmt_dur(start_iso, end_iso) {
  if (!start_iso || !end_iso) return null;
  const ms = new Date(end_iso) - new Date(start_iso);
  if (ms < 0) return null;
  const s = Math.floor(ms / 1000);
  if (s < 60) return s + 's';
  if (s < 3600) return Math.floor(s/60) + 'm ' + (s%60) + 's';
  return Math.floor(s/3600) + 'h ' + Math.floor((s%3600)/60) + 'm';
}

async function api(path) {
  const r = await fetch(path);
  if (!r.ok) throw new Error('HTTP ' + r.status);
  return r.json();
}

// ── Markdown renderer ────────────────────────────────────────────────────────
function renderMd(text) {
  if (!text) return '';
  const lines = text.split('\n');
  let html = '';
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];

    // Fenced code block
    if (/^```/.test(line)) {
      const lang = esc(line.slice(3).trim());
      let code = '';
      i++;
      while (i < lines.length && !/^```/.test(lines[i])) {
        code += lines[i] + '\n';
        i++;
      }
      i++; // closing fence
      html += `<pre><code class="lang-${lang}">${esc(code.trimEnd())}</code></pre>`;
      continue;
    }

    // Horizontal rule
    if (/^---+$|^\*\*\*+$/.test(line.trim())) {
      html += '<hr>'; i++; continue;
    }

    // Heading
    const hm = line.match(/^(#{1,4})\s+(.*)/);
    if (hm) {
      html += `<h${hm[1].length}>${inlineMd(hm[2])}</h${hm[1].length}>`;
      i++; continue;
    }

    // Blockquote
    if (/^>/.test(line)) {
      let content = '';
      while (i < lines.length && /^>/.test(lines[i])) {
        content += lines[i].replace(/^>\s?/, '') + '\n';
        i++;
      }
      html += `<blockquote>${renderMd(content.trim())}</blockquote>`;
      continue;
    }

    // Unordered list
    if (/^[-*+]\s/.test(line)) {
      html += '<ul>';
      while (i < lines.length && /^[-*+]\s/.test(lines[i])) {
        html += `<li>${inlineMd(lines[i].replace(/^[-*+]\s+/, ''))}</li>`;
        i++;
      }
      html += '</ul>'; continue;
    }

    // Ordered list
    if (/^\d+\.\s/.test(line)) {
      html += '<ol>';
      while (i < lines.length && /^\d+\.\s/.test(lines[i])) {
        html += `<li>${inlineMd(lines[i].replace(/^\d+\.\s+/, ''))}</li>`;
        i++;
      }
      html += '</ol>'; continue;
    }

    // Table (simple)
    if (/\|/.test(line) && i + 1 < lines.length && /^\|?[-:| ]+\|?$/.test(lines[i+1])) {
      const rows = [];
      while (i < lines.length && /\|/.test(lines[i])) {
        rows.push(lines[i]); i++;
      }
      if (rows.length >= 2) {
        const cols = rows[0].split('|').filter((_,j,a) => j>0 && j<a.length-1 || a.length===1).map(c=>c.trim());
        html += '<table><thead><tr>' + cols.map(c=>`<th>${inlineMd(c)}</th>`).join('') + '</tr></thead><tbody>';
        for (let r = 2; r < rows.length; r++) {
          const cells = rows[r].split('|').filter((_,j,a) => j>0 && j<a.length-1 || a.length===1).map(c=>c.trim());
          html += '<tr>' + cells.map(c=>`<td>${inlineMd(c)}</td>`).join('') + '</tr>';
        }
        html += '</tbody></table>';
      }
      continue;
    }

    // Empty line
    if (!line.trim()) { i++; continue; }

    // Paragraph
    let para = '';
    while (i < lines.length && lines[i].trim() !== '' && !/^[#>```\-*+\d]/.test(lines[i])) {
      if (para) para += '<br>';
      para += inlineMd(lines[i]);
      i++;
    }
    if (para) html += `<p>${para}</p>`;
  }
  return html;
}

function inlineMd(text) {
  // inline code first (protect from further processing)
  const parts = text.split(/(`[^`]+`)/);
  return parts.map((p, idx) => {
    if (idx % 2 === 1) return `<code>${esc(p.slice(1,-1))}</code>`;
    let t = esc(p);
    t = t.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    t = t.replace(/__([^_]+)__/g, '<strong>$1</strong>');
    t = t.replace(/\*([^*]+)\*/g, '<em>$1</em>');
    t = t.replace(/~~([^~]+)~~/g, '<del>$1</del>');
    t = t.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>');
    return t;
  }).join('');
}

// ── Rendering ────────────────────────────────────────────────────────────────
function renderProjects() {
  const list = document.getElementById('sidebar-list');
  list.innerHTML = '';

  const main = document.getElementById('main-content');
  const grid = S.projects.map(p => `
    <div class="project-card" onclick="selectProject(${JSON.stringify(p.id)},${JSON.stringify(p.name)})">
      <div class="project-name">${esc(p.name)}</div>
      <div class="project-meta">
        <span>${p.session_count} session${p.session_count!==1?'s':''}</span>
        <span>${fmt_rel(p.last_active)}</span>
      </div>
    </div>`).join('');

  main.innerHTML = `
    <div class="project-header">
      <h2>${S.projects.length} project${S.projects.length!==1?'s':''}</h2>
    </div>
    <div class="project-grid">${grid || '<p style="color:#5c5f66">No projects found.</p>'}</div>`;
}

function renderSessionList() {
  const list = document.getElementById('sidebar-list');
  const items = S.filteredSessions.map(s => {
    const active = S.session && S.session.id === s.id ? ' active' : '';
    const cost = fmt_cost(s.total_cost);
    const model = s.model ? s.model.replace(/^claude-/,'').split('-').slice(0,3).join('-') : null;
    return `<div class="session-item${active}" onclick="selectSession(${JSON.stringify(s.id)})">
      <div class="s-title" title="${esc(s.title)}">${esc(s.title) || '(no title)'}</div>
      <div class="s-meta">
        <span>${fmt_rel(s.created_at)}</span>
        <span>${s.message_count} msg</span>
        ${model ? `<span class="badge badge-model">${esc(model)}</span>` : ''}
        ${s.has_thinking ? '<span class="badge badge-thinking">💭</span>' : ''}
        ${cost ? `<span class="badge badge-cost">${esc(cost)}</span>` : ''}
      </div>
    </div>`;
  }).join('');
  list.innerHTML = items || '<div style="padding:20px;text-align:center;color:#5c5f66;font-size:13px">No sessions</div>';
}

function renderSessionMeta() {
  const meta = document.getElementById('session-meta');
  if (!S.detail) { meta.style.display = 'none'; return; }
  meta.style.display = 'flex';
  const d = S.detail;
  const evts = d.events || [];
  const timestamps = evts.map(e=>e.timestamp).filter(Boolean);
  const dur = timestamps.length >= 2 ? fmt_dur(timestamps[0], timestamps[timestamps.length-1]) : null;
  const models = [...new Set(evts.filter(e=>e.modelId).map(e=>e.modelId))];
  const cost = S.session ? fmt_cost(S.session.total_cost) : null;
  const parts = [
    `<span>🕐 <span class="meta-val">${fmt_dt(d.created_at)}</span></span>`,
    dur ? `<span>⏱ <span class="meta-val">${dur}</span></span>` : '',
    `<span>📨 <span class="meta-val">${evts.filter(e=>e.type==='message').length} events</span></span>`,
    models.length ? `<span>🤖 <span class="meta-val">${esc(models[models.length-1])}</span></span>` : '',
    cost ? `<span>💰 <span class="meta-val">${esc(cost)}</span></span>` : '',
    d.cwd ? `<span title="${esc(d.cwd)}">📁 <span class="meta-val">${esc(d.cwd.split('/').slice(-2).join('/'))}</span></span>` : '',
  ];
  meta.innerHTML = parts.filter(Boolean).join('');
}

function renderSessionDetail() {
  const main = document.getElementById('main-content');
  if (!S.detail) {
    main.innerHTML = '<div class="empty-state"><span>Select a session</span></div>';
    return;
  }

  const events = S.detail.events || [];

  // Build tool-result lookup map keyed by toolCallId
  const toolResults = {};
  for (const ev of events) {
    if (ev.type !== 'message') continue;
    const {role, content} = ev.message || {};
    if (role === 'toolResult' && Array.isArray(content)) {
      for (const b of content) {
        if (b.type === 'toolResult' && b.toolCallId) {
          toolResults[b.toolCallId] = b.text || '';
        }
      }
    }
  }

  const html = events.map(ev => renderEvent(ev, toolResults)).join('');
  main.innerHTML = html || '<div class="empty-state"><span>No events</span></div>';
}

function renderEvent(ev, toolResults) {
  if (ev.type === 'message') return renderMessage(ev, toolResults);
  if (ev.type === 'model_change') {
    return `<div class="event-divider"><span>model → ${esc(ev.modelId || '')}</span></div>`;
  }
  if (ev.type === 'thinking_level_change') {
    return `<div class="event-divider"><span>thinking ${esc(ev.thinkingLevel || '')}</span></div>`;
  }
  return '';
}

function renderMessage(ev, toolResults) {
  const {role, content} = ev.message || {};
  if (role === 'toolResult') return ''; // shown inline with toolCalls
  const isUser = role === 'user';

  if (isUser) {
    // Plain text user message — find first text block
    const textBlock = Array.isArray(content)
      ? content.find(b => b.type === 'text')
      : null;
    const txt = textBlock ? textBlock.text : (typeof content === 'string' ? content : '');
    return `<div class="msg msg-user"><div class="bubble bubble-user">${esc(txt)}</div></div>`;
  }

  // Assistant message — markdown, with thinking/tool blocks
  if (!Array.isArray(content)) {
    return `<div class="msg msg-assistant"><div class="bubble bubble-assistant md">${renderMd(String(content||''))}</div></div>`;
  }

  const inner = content.map(b => renderBlock(b, toolResults)).join('');
  return `<div class="msg msg-assistant"><div class="bubble bubble-assistant">${inner}</div></div>`;
}

function renderBlock(block, toolResults) {
  if (block.type === 'text') {
    return `<div class="md">${renderMd(block.text || '')}</div>`;
  }
  if (block.type === 'thinking') {
    const id = uid();
    return `<div class="thinking-block">
      <button class="thinking-toggle" onclick="toggleThinking('${id}',this)">▶ Thinking…</button>
      <div class="thinking-body" id="${id}">${esc(block.thinking || '')}</div>
    </div>`;
  }
  if (block.type === 'toolCall') {
    const id = uid();
    const inputStr = JSON.stringify(block.input, null, 2);
    const result = toolResults[block.id];
    return `<div class="tool-call">
      <div class="tool-header" onclick="toggleTool('${id}',this)">
        <span class="tool-arrow" id="arr-${id}">▶</span>
        <span class="tool-name">${esc(block.name || 'tool')}</span>
      </div>
      <div class="tool-body" id="${id}">
        <div class="tool-input-label">input</div>
        <div class="tool-input-code">${esc(inputStr)}</div>
        ${result !== undefined ? `<div class="tool-result-label">result</div><div class="tool-result-code">${esc(result)}</div>` : ''}
      </div>
    </div>`;
  }
  return '';
}

function toggleThinking(id, btn) {
  const el = document.getElementById(id);
  if (!el) return;
  const open = el.style.display !== 'none' && el.style.display !== '';
  el.style.display = open ? 'none' : 'block';
  btn.textContent = (open ? '▶' : '▼') + ' Thinking…';
}

function toggleTool(id, header) {
  const el = document.getElementById(id);
  const arr = document.getElementById('arr-' + id);
  if (!el) return;
  const open = el.style.display === 'block';
  el.style.display = open ? 'none' : 'block';
  if (arr) { arr.textContent = open ? '▶' : '▼'; arr.classList.toggle('open', !open); }
}

// ── Actions ──────────────────────────────────────────────────────────────────
async function init() {
  S.projects = await api('/api/projects').catch(() => []);
  renderProjects();
}

async function selectProject(id, name) {
  S.project = {id, name};
  S.session = null;
  S.detail = null;
  S.filterQuery = '';

  document.getElementById('sidebar-title').textContent = name.split('/').pop() || name;
  document.getElementById('sidebar-filter').style.display = '';
  document.getElementById('filter-input').value = '';

  const hdr = document.getElementById('sidebar-header');
  if (!document.getElementById('btn-back')) {
    const btn = document.createElement('button');
    btn.className = 'btn-back'; btn.id = 'btn-back'; btn.title = 'Back to projects';
    btn.textContent = '←'; btn.onclick = backToProjects;
    hdr.insertBefore(btn, hdr.firstChild);
  }
  document.getElementById('btn-search-global').textContent = '⌘K search';

  document.getElementById('session-meta').style.display = 'none';
  document.getElementById('main-content').innerHTML =
    '<div class="empty-state"><span>loading…</span></div>';

  S.sessions = await api(`/api/projects/${encodeURIComponent(id)}/sessions`).catch(() => []);
  S.filteredSessions = S.sessions;
  renderSessionList();
  document.getElementById('main-content').innerHTML =
    '<div class="empty-state"><span>Select a session</span></div>';
}

function filterSessions(q) {
  S.filterQuery = q.toLowerCase();
  S.filteredSessions = q
    ? S.sessions.filter(s =>
        s.title.toLowerCase().includes(S.filterQuery) ||
        s.id.toLowerCase().includes(S.filterQuery) ||
        (s.model||'').toLowerCase().includes(S.filterQuery)
      )
    : S.sessions;
  renderSessionList();
}

async function selectSession(id) {
  S.session = S.sessions.find(s => s.id === id) || null;
  S.detail = null;
  renderSessionList();
  document.getElementById('session-meta').style.display = 'none';
  document.getElementById('main-content').innerHTML =
    '<div class="empty-state"><span>loading…</span></div>';
  S.detail = await api(
    `/api/projects/${encodeURIComponent(S.project.id)}/sessions/${encodeURIComponent(id)}`
  ).catch(() => null);
  renderSessionMeta();
  renderSessionDetail();
}

function backToProjects() {
  S.project = null; S.sessions = []; S.filteredSessions = [];
  S.session = null; S.detail = null; S.filterQuery = '';
  document.getElementById('sidebar-title').textContent = 'session-viz';
  document.getElementById('sidebar-filter').style.display = 'none';
  document.getElementById('session-meta').style.display = 'none';
  const back = document.getElementById('btn-back');
  if (back) back.remove();
  document.getElementById('btn-search-global').textContent = '⌘K search';
  renderProjects();
}

// ── Search ───────────────────────────────────────────────────────────────────
function openSearch(scoped) {
  S.searchOpen = true;
  S.searchScoped = scoped && !!S.project;
  S.searchQuery = '';
  S.searchResults = [];
  document.getElementById('search-scope').textContent =
    S.searchScoped ? 'this project' : 'all projects';
  document.getElementById('search-input').value = '';
  document.getElementById('search-results').innerHTML =
    '<div id="search-hint">type at least 2 characters…</div>';
  document.getElementById('search-overlay').classList.add('open');
  setTimeout(() => document.getElementById('search-input').focus(), 50);
}

function closeSearch() {
  S.searchOpen = false;
  document.getElementById('search-overlay').classList.remove('open');
}

function onOverlayClick(e) {
  if (e.target === document.getElementById('search-overlay')) closeSearch();
}

function toggleSearchScope() {
  S.searchScoped = !S.searchScoped && !!S.project;
  document.getElementById('search-scope').textContent =
    S.searchScoped ? 'this project' : 'all projects';
  if (S.searchQuery.length >= 2) runSearch(S.searchQuery);
}

function onSearchInput(val) {
  S.searchQuery = val;
  clearTimeout(S.searchTimer);
  if (val.length < 2) {
    document.getElementById('search-results').innerHTML =
      '<div id="search-hint">type at least 2 characters…</div>';
    return;
  }
  S.searchTimer = setTimeout(() => runSearch(val), 250);
}

async function runSearch(q) {
  const project = S.searchScoped && S.project ? `&project=${encodeURIComponent(S.project.id)}` : '';
  const hits = await api(`/api/search?q=${encodeURIComponent(q)}${project}`).catch(() => []);
  S.searchResults = hits;
  renderSearchResults(q);
}

function renderSearchResults(q) {
  const el = document.getElementById('search-results');
  if (!S.searchResults.length) {
    el.innerHTML = '<div id="search-hint">no results</div>';
    return;
  }
  const qEsc = esc(q).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  el.innerHTML = S.searchResults.map(h => {
    const snippet = esc(h.snippet).replace(
      new RegExp(qEsc, 'gi'), m => `<mark>${m}</mark>`
    );
    return `<div class="s-hit" onclick="jumpToHit(${JSON.stringify(h.project_id)},${JSON.stringify(h.session_id)})">
      <div class="s-hit-top">
        <span class="s-hit-title">${esc(h.session_title || h.session_id.slice(0,8))}</span>
        <span class="s-hit-role">${esc(h.role)}</span>
        ${h.project_name ? `<span class="s-hit-proj">${esc(h.project_name)}</span>` : ''}
      </div>
      <div class="s-hit-snippet">${snippet}</div>
    </div>`;
  }).join('');
}

async function jumpToHit(projectId, sessionId) {
  closeSearch();
  const project = S.projects.find(p => p.id === projectId);
  if (!project) return;
  if (!S.project || S.project.id !== projectId) {
    await selectProject(projectId, project.name);
  }
  await selectSession(sessionId);
}

// ── Keyboard ─────────────────────────────────────────────────────────────────
document.addEventListener('keydown', e => {
  if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
    e.preventDefault();
    if (S.searchOpen) closeSearch(); else openSearch(false);
  }
  if (e.key === 'Escape' && S.searchOpen) closeSearch();
});

// ── Boot ─────────────────────────────────────────────────────────────────────
init();
</script>
</body>
</html>"""
