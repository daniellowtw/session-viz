import { useState } from 'react'
import type { SessionSummary } from '../types'
import { formatCost, relativeTime } from '../utils'

interface Props {
  sessions: SessionSummary[]
  selectedId: string | null
  onSelect: (id: string) => void
  loading: boolean
  error: string | null
  projectName: string
  onBack: () => void
  onOpenSearch: () => void
}

export function SessionList({ sessions, selectedId, onSelect, loading, error, projectName, onBack, onOpenSearch }: Props) {
  const [query, setQuery] = useState('')

  const filtered = query.trim()
    ? sessions.filter(s =>
        s.title.toLowerCase().includes(query.toLowerCase()) ||
        s.id.toLowerCase().includes(query.toLowerCase()) ||
        (s.model ?? '').toLowerCase().includes(query.toLowerCase())
      )
    : sessions

  return (
    <div className="flex flex-col h-full border-r border-gray-200 bg-gray-50">
      {/* Header */}
      <div className="p-3 border-b border-gray-200 bg-white">
        <button
          onClick={onBack}
          className="text-xs text-blue-600 hover:text-blue-800 mb-1.5 flex items-center gap-1"
        >
          <span>←</span><span>Projects</span>
        </button>
        <h1 className="text-xs font-mono font-medium text-gray-700 mb-2 truncate" title={projectName}>{projectName}</h1>
        <input
          type="text"
          placeholder="Filter sessions by title…"
          value={query}
          onChange={e => setQuery(e.target.value)}
          className="w-full text-sm px-2 py-1.5 border border-gray-300 rounded focus:outline-none focus:ring-1 focus:ring-blue-400"
        />
        <button
          onClick={onOpenSearch}
          className="w-full mt-1.5 text-xs text-left text-blue-600 hover:text-blue-800 flex items-center gap-1"
          title="Search message content (⌘K / Ctrl+K)"
        >
          <span>🔍</span>
          <span>Search message content…</span>
          <span className="ml-auto text-gray-400 font-mono">⌘K</span>
        </button>
        {!loading && (
          <p className="text-xs text-gray-400 mt-1">{filtered.length} session{filtered.length !== 1 ? 's' : ''}</p>
        )}
      </div>

      {/* List */}
      <div className="flex-1 overflow-y-auto">
        {loading && (
          <div className="p-4 text-sm text-gray-500 text-center">Loading…</div>
        )}
        {error && (
          <div className="p-4 text-sm text-red-500">{error}</div>
        )}
        {!loading && filtered.length === 0 && (
          <div className="p-4 text-sm text-gray-400 text-center">No sessions found</div>
        )}
        {filtered.map(session => (
          <SessionItem
            key={session.id}
            session={session}
            selected={session.id === selectedId}
            onClick={() => onSelect(session.id)}
          />
        ))}
      </div>
    </div>
  )
}

function SessionItem({
  session,
  selected,
  onClick,
}: {
  session: SessionSummary
  selected: boolean
  onClick: () => void
}) {
  return (
    <button
      onClick={onClick}
      className={`w-full text-left px-3 py-2.5 border-b border-gray-100 hover:bg-blue-50 transition-colors ${
        selected ? 'bg-blue-100 border-l-2 border-l-blue-500' : ''
      }`}
    >
      <p className={`text-xs font-medium leading-snug mb-1 ${selected ? 'text-blue-800' : 'text-gray-800'}`}>
        {session.title || session.id}
      </p>
      <div className="flex items-center gap-2 flex-wrap">
        <span className="text-xs text-gray-400">{relativeTime(session.created_at)}</span>
        {session.model && (
          <span className="text-xs bg-gray-200 text-gray-600 rounded px-1 py-0.5 leading-none">
            {session.model}
          </span>
        )}
        <span className="text-xs text-gray-400">{session.message_count} msgs</span>
        {session.total_cost != null && (
          <span className="text-xs text-gray-400">{formatCost(session.total_cost)}</span>
        )}
        {session.has_thinking && (
          <span className="text-xs bg-purple-100 text-purple-600 rounded px-1 py-0.5 leading-none">💭</span>
        )}
      </div>
    </button>
  )
}
