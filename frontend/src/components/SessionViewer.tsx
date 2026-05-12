import { useState, useEffect, useRef } from 'react'
import type { SessionDetail, SessionEvent, ContentBlock, ToolCallBlock } from '../types'
import { formatDateTime, formatDuration, formatCost } from '../utils'
import ReactMarkdown from 'react-markdown'

interface Props {
  session: SessionDetail | null
  loading: boolean
  error: string | null
  showDebug: boolean
  onToggleDebug: () => void
}

export function SessionViewer({ session, loading, error, showDebug, onToggleDebug }: Props) {
  const bottomRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    // Scroll to top when session changes
  }, [session?.id])

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full text-gray-400 text-sm">
        Loading session…
      </div>
    )
  }

  if (error) {
    return (
      <div className="flex items-center justify-center h-full text-red-400 text-sm">
        {error}
      </div>
    )
  }

  if (!session) {
    return (
      <div className="flex flex-col items-center justify-center h-full text-gray-300 gap-2">
        <span className="text-4xl">💬</span>
        <span className="text-sm">Select a session to view</span>
      </div>
    )
  }

  const meta = deriveSessionMeta(session)

  return (
    <div className="flex flex-col h-full">
      {/* Meta bar */}
      <SessionMetaBar meta={meta} showDebug={showDebug} onToggleDebug={onToggleDebug} />

      {/* Messages */}
      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-1">
        <EventList events={session.events} showDebug={showDebug} />
        <div ref={bottomRef} />
      </div>
    </div>
  )
}

// ── Meta bar ──────────────────────────────────────────────────────────────────

interface SessionMeta {
  id: string
  createdAt: string
  duration: number | null
  models: string[]
  messageCount: number
  totalCost: number
  agent: string | null
  cwd: string | null
}

function deriveSessionMeta(session: SessionDetail): SessionMeta {
  let createdAt = session.created_at
  let lastTimestamp = session.created_at
  const models: string[] = []
  let messageCount = 0
  let totalCost = 0
  let agent: string | null = null
  let cwd: string | null = null

  for (const ev of session.events) {
    if (ev.timestamp > lastTimestamp) lastTimestamp = ev.timestamp
    if (ev.type === 'session') {
      if (ev.cwd) cwd = ev.cwd
    }
    if (ev.type === 'model_change' && ev.modelId) {
      if (!models.includes(ev.modelId)) models.push(ev.modelId)
    }
    if (ev.type === 'message') {
      messageCount++
      const cost = ev.message?.usage?.cost?.total
      if (cost) totalCost += cost
    }
  }

  const duration = createdAt && lastTimestamp
    ? new Date(lastTimestamp).getTime() - new Date(createdAt).getTime()
    : null

  return { id: session.id, createdAt, duration, models, messageCount, totalCost, agent, cwd }
}

function SessionMetaBar({
  meta,
  showDebug,
  onToggleDebug,
}: {
  meta: SessionMeta
  showDebug: boolean
  onToggleDebug: () => void
}) {
  return (
    <div className="px-4 py-2 border-b border-gray-200 bg-white flex flex-wrap items-center gap-3 text-xs text-gray-500">
      <span className="font-mono text-gray-400 text-xs">{meta.id.slice(0, 8)}…</span>
      <span>{formatDateTime(meta.createdAt)}</span>
      {meta.duration != null && meta.duration > 0 && (
        <span>⏱ {formatDuration(meta.duration)}</span>
      )}
      <span>{meta.messageCount} events</span>
      {meta.models.map(m => (
        <span key={m} className="bg-indigo-100 text-indigo-700 rounded px-1.5 py-0.5">{m}</span>
      ))}
      {meta.totalCost > 0 && (
        <span className="text-green-600">{formatCost(meta.totalCost)}</span>
      )}
      {meta.cwd && (
        <span className="text-gray-400 font-mono truncate max-w-xs">{meta.cwd}</span>
      )}
      <label className="ml-auto flex items-center gap-1 cursor-pointer select-none">
        <input type="checkbox" checked={showDebug} onChange={onToggleDebug} className="w-3 h-3" />
        <span>debug events</span>
      </label>
    </div>
  )
}

// ── Event list ────────────────────────────────────────────────────────────────

function EventList({ events, showDebug }: { events: SessionEvent[]; showDebug: boolean }) {
  // Build a map of toolCall id → result text for linking
  const toolResults = buildToolResultMap(events)

  return (
    <>
      {events.map((ev, i) => (
        <EventRow
          key={ev.id ?? i}
          event={ev}
          showDebug={showDebug}
          toolResults={toolResults}
        />
      ))}
    </>
  )
}

/** Map toolCall id → result text blocks */
function buildToolResultMap(events: SessionEvent[]): Map<string, string> {
  const map = new Map<string, string>()
  for (const ev of events) {
    if (ev.type !== 'message' || ev.message?.role !== 'toolResult') continue
    for (const block of ev.message.content ?? []) {
      if (block.type === 'text') {
        // Try to find the associated toolCallId from the event
        // toolResult messages have content that maps back to the tool call
        // We'll store by event id and also look for toolCallId on the block
        const tb = block as { type: 'text'; text: string; toolCallId?: string }
        if (tb.toolCallId) map.set(tb.toolCallId, tb.text)
      }
    }
    // Also store by event parentId as fallback
    if (ev.parentId) {
      const text = (ev.message.content ?? [])
        .filter(b => b.type === 'text')
        .map(b => (b as { type: 'text'; text: string }).text)
        .join('\n')
      if (!map.has(ev.parentId)) map.set(ev.parentId, text)
    }
  }
  return map
}

function EventRow({
  event,
  showDebug,
  toolResults,
}: {
  event: SessionEvent
  showDebug: boolean
  toolResults: Map<string, string>
}) {
  switch (event.type) {
    case 'session':
      return null // skip the first metadata line

    case 'message':
      return <MessageRow event={event} toolResults={toolResults} />

    case 'model_change':
      return (
        <div className="flex items-center gap-2 my-2">
          <div className="flex-1 h-px bg-gray-200" />
          <span className="text-xs text-gray-400 whitespace-nowrap">
            🔄 {event.provider}/{event.modelId}
          </span>
          <div className="flex-1 h-px bg-gray-200" />
        </div>
      )

    case 'thinking_level_change':
      return (
        <div className="flex items-center gap-2 my-1">
          <div className="flex-1 h-px bg-gray-100" />
          <span className="text-xs text-gray-300 whitespace-nowrap">
            thinking: {event.thinkingLevel}
          </span>
          <div className="flex-1 h-px bg-gray-100" />
        </div>
      )

    case 'custom':
      if (!showDebug) return null
      return (
        <div className="text-xs text-gray-300 font-mono px-2 py-0.5 bg-gray-50 rounded">
          [custom:{event.customType}] {JSON.stringify(event.data ?? {}).slice(0, 120)}
        </div>
      )

    default:
      if (!showDebug) return null
      return (
        <div className="text-xs text-gray-300 font-mono px-2 py-0.5 bg-gray-50 rounded">
          [{event.type}] {event.id}
        </div>
      )
  }
}

function MessageRow({
  event,
  toolResults,
}: {
  event: SessionEvent
  toolResults: Map<string, string>
}) {
  const msg = event.message!
  const role = msg.role

  if (role === 'toolResult') {
    // Tool results are rendered inline with their call cards — skip standalone rendering
    return null
  }

  return (
    <div className={`flex ${role === 'user' ? 'justify-end' : 'justify-start'} mb-2`}>
      <div
        className={`max-w-[85%] ${
          role === 'user'
            ? 'bg-blue-500 text-white rounded-2xl rounded-tr-sm px-4 py-2.5'
            : 'bg-white border border-gray-200 rounded-2xl rounded-tl-sm px-4 py-2.5 shadow-sm'
        }`}
      >
        {/* Role label */}
        <div className={`text-xs mb-1 font-semibold ${role === 'user' ? 'text-blue-200' : 'text-gray-400'}`}>
          {role === 'user' ? '👤 User' : '🤖 Assistant'}
        </div>

        {/* Content blocks */}
        {(msg.content ?? []).map((block, i) => (
          <ContentBlockView
            key={i}
            block={block}
            isUser={role === 'user'}
            toolResults={toolResults}
          />
        ))}

        {/* Cost */}
        {msg.usage?.cost?.total != null && (
          <div className={`text-xs mt-1 ${role === 'user' ? 'text-blue-300' : 'text-gray-300'}`}>
            {formatCost(msg.usage.cost.total)}
          </div>
        )}
      </div>
    </div>
  )
}

function ContentBlockView({
  block,
  isUser,
  toolResults,
}: {
  block: ContentBlock
  isUser: boolean
  toolResults: Map<string, string>
}) {
  switch (block.type) {
    case 'text':
      return <TextBlockView text={block.text} isUser={isUser} />

    case 'thinking':
      return <ThinkingBlockView thinking={block.thinking} />

    case 'toolCall':
      return <ToolCallView call={block} toolResults={toolResults} />

    case 'toolResult':
      // Standalone tool result blocks (shouldn't normally appear in message content)
      return null

    default:
      return (
        <pre className="text-xs text-gray-400 mt-1 overflow-x-auto">
          {JSON.stringify(block, null, 2)}
        </pre>
      )
  }
}

// ── Text block ────────────────────────────────────────────────────────────────

function TextBlockView({ text, isUser }: { text: string; isUser: boolean }) {
  if (isUser) {
    // User messages: plain text, preserve newlines
    return (
      <div className="text-sm whitespace-pre-wrap break-words">
        {stripUserMetadata(text)}
      </div>
    )
  }

  // Assistant messages: render markdown
  return (
    <div className="prose prose-sm max-w-none text-gray-800 [&_code]:bg-gray-100 [&_code]:px-1 [&_code]:rounded [&_pre]:bg-gray-50 [&_pre]:p-2 [&_pre]:rounded [&_pre]:overflow-x-auto [&_pre]:text-xs">
      <ReactMarkdown>{text}</ReactMarkdown>
    </div>
  )
}

/** Strip the OpenClaw metadata preamble from user message text for display */
function stripUserMetadata(text: string): string {
  // Remove leading metadata blocks (JSON code fences + mention lines)
  let pos = 0
  const lines = text.split('\n')
  let i = 0
  let inFence = false

  while (i < lines.length) {
    const line = lines[i].trim()
    if (inFence) {
      if (line === '```') inFence = false
      i++
      continue
    }
    if (line.startsWith('```')) { inFence = true; i++; continue }
    if (
      line.startsWith('Conversation info') ||
      line.startsWith('Sender (') ||
      line.startsWith('Sender:') ||
      line.startsWith('Untrusted context') ||
      line.startsWith('<<<EXTERNAL_UNTRUSTED') ||
      line.startsWith('<<<END_EXTERNAL') ||
      line.match(/^<@[A-Z0-9]+>/) ||
      line === ''
    ) {
      i++
      continue
    }
    // Found actual content
    pos = i
    break
  }

  const result = lines.slice(pos).join('\n').trim()
  // Also strip leading @mention from the first line
  return result.replace(/^<@[A-Z0-9]+>\s*/, '')
}

// ── Thinking block ────────────────────────────────────────────────────────────

function ThinkingBlockView({ thinking }: { thinking: string }) {
  const [open, setOpen] = useState(false)
  const preview = thinking.slice(0, 120)

  return (
    <div className="mt-1 mb-1 border border-purple-200 rounded bg-purple-50">
      <button
        onClick={() => setOpen(o => !o)}
        className="w-full text-left px-2 py-1 flex items-center gap-1 text-xs text-purple-600 hover:bg-purple-100 rounded"
      >
        <span>{open ? '▾' : '▸'}</span>
        <span className="font-medium">Thinking</span>
        {!open && (
          <span className="text-purple-400 truncate">{preview}{thinking.length > 120 ? '…' : ''}</span>
        )}
      </button>
      {open && (
        <div className="px-2 pb-2 text-xs text-purple-700 italic whitespace-pre-wrap border-t border-purple-200 mt-0 pt-1">
          {thinking}
        </div>
      )}
    </div>
  )
}

// ── Tool call block ───────────────────────────────────────────────────────────

function ToolCallView({
  call,
  toolResults,
}: {
  call: ToolCallBlock
  toolResults: Map<string, string>
}) {
  const [inputOpen, setInputOpen] = useState(false)
  const [outputOpen, setOutputOpen] = useState(false)

  const resultText = toolResults.get(call.id)
  const inputStr = JSON.stringify(call.input, null, 2)

  return (
    <div className="mt-1 mb-1 border border-gray-200 rounded bg-gray-50 text-xs">
      {/* Tool name */}
      <div className="flex items-center gap-2 px-2 py-1.5 bg-gray-100 rounded-t">
        <span className="font-mono font-semibold text-gray-700">🔧 {call.name}</span>
        <button
          onClick={() => setInputOpen(o => !o)}
          className="text-gray-400 hover:text-gray-600 ml-auto"
        >
          {inputOpen ? 'hide input ▴' : 'input ▾'}
        </button>
      </div>

      {/* Input */}
      {inputOpen && (
        <div className="border-t border-gray-200">
          <pre className="p-2 text-xs text-gray-600 overflow-x-auto max-h-64">
            {inputStr}
          </pre>
        </div>
      )}

      {/* Result */}
      {resultText != null && (
        <>
          <div className="border-t border-gray-200 flex items-center px-2 py-1 bg-green-50">
            <span className="text-green-700 font-medium">Result</span>
            <button
              onClick={() => setOutputOpen(o => !o)}
              className="text-gray-400 hover:text-gray-600 ml-auto"
            >
              {outputOpen ? 'hide ▴' : 'show ▾'}
            </button>
          </div>
          {outputOpen && (
            <pre className="p-2 text-xs text-gray-600 overflow-x-auto max-h-64 border-t border-gray-200">
              {resultText}
            </pre>
          )}
        </>
      )}
    </div>
  )
}
