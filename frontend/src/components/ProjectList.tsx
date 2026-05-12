import { useState } from 'react'
import type { Project } from '../types'
import { relativeTime } from '../utils'

interface Props {
  projects: Project[]
  loading: boolean
  error: string | null
  onSelect: (project: Project) => void
  onOpenSearch: () => void
}

export function ProjectList({ projects, loading, error, onSelect, onOpenSearch }: Props) {
  const [query, setQuery] = useState('')

  const filtered = query.trim()
    ? projects.filter(p => p.name.toLowerCase().includes(query.toLowerCase()))
    : projects

  return (
    <div className="flex flex-col h-full bg-gray-50">
      <header className="border-b border-gray-200 bg-white px-6 py-4 flex items-start justify-between gap-4">
        <div>
          <h1 className="text-lg font-semibold text-gray-800">session-viz</h1>
          <p className="text-xs text-gray-500 mt-0.5">Browse Claude Code sessions by project</p>
        </div>
        <button
          onClick={onOpenSearch}
          className="text-xs text-blue-600 hover:text-blue-800 border border-blue-200 rounded px-2 py-1 flex items-center gap-1 whitespace-nowrap"
          title="Search across all sessions (⌘K / Ctrl+K)"
        >
          <span>🔍</span>
          <span>Search all sessions</span>
          <span className="text-gray-400 font-mono ml-1">⌘K</span>
        </button>
      </header>

      <div className="px-6 py-3 bg-white border-b border-gray-200">
        <input
          type="text"
          placeholder="Filter projects…"
          value={query}
          onChange={e => setQuery(e.target.value)}
          className="w-full max-w-md text-sm px-3 py-2 border border-gray-300 rounded focus:outline-none focus:ring-1 focus:ring-blue-400"
        />
      </div>

      <div className="flex-1 overflow-y-auto px-6 py-4">
        {loading && (
          <div className="text-sm text-gray-500">Loading projects…</div>
        )}
        {error && (
          <div className="text-sm text-red-500">{error}</div>
        )}
        {!loading && filtered.length === 0 && (
          <div className="text-sm text-gray-400">No projects found</div>
        )}
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {filtered.map(p => (
            <button
              key={p.id}
              onClick={() => onSelect(p)}
              className="text-left bg-white border border-gray-200 rounded-lg px-4 py-3 hover:border-blue-400 hover:shadow-sm transition"
            >
              <p className="text-sm font-mono font-medium text-gray-800 truncate">{p.name}</p>
              <div className="flex items-center gap-3 mt-2 text-xs text-gray-500">
                <span>{p.session_count} session{p.session_count !== 1 ? 's' : ''}</span>
                {p.last_active && <span>· {relativeTime(p.last_active)}</span>}
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  )
}
