import { useEffect, useRef, useState } from 'react'
import type { SearchHit } from '../types'
import { searchSessions } from '../api'
import { relativeTime } from '../utils'

interface Props {
  /** When present, default scope is this project (toggleable) */
  scopedProjectId: string | null
  scopedProjectName: string | null
  onJump: (projectId: string, sessionId: string) => void
  onClose: () => void
}

export function SearchPanel({ scopedProjectId, scopedProjectName, onJump, onClose }: Props) {
  const [query, setQuery] = useState('')
  const [allProjects, setAllProjects] = useState(scopedProjectId == null)
  const [results, setResults] = useState<SearchHit[]>([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const inputRef = useRef<HTMLInputElement>(null)

  // Focus on mount
  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  // Debounced search whenever query or scope changes
  useEffect(() => {
    const q = query.trim()
    if (q.length < 2) {
      setResults([])
      setError(null)
      setLoading(false)
      return
    }
    setLoading(true)
    const handle = setTimeout(() => {
      const scope = allProjects ? undefined : scopedProjectId ?? undefined
      searchSessions(q, scope)
        .then(hits => {
          setResults(hits)
          setError(null)
        })
        .catch(e => setError(e.message))
        .finally(() => setLoading(false))
    }, 250)
    return () => clearTimeout(handle)
  }, [query, allProjects, scopedProjectId])

  // Close on Escape
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [onClose])

  return (
    <div className="fixed inset-0 z-50 bg-black/30 flex items-start justify-center pt-16 px-4">
      <div className="bg-white w-full max-w-3xl rounded-lg shadow-xl flex flex-col max-h-[80vh]">
        <div className="p-3 border-b border-gray-200">
          <div className="flex items-center gap-2">
            <input
              ref={inputRef}
              type="text"
              placeholder="Search message text, tool inputs, results…"
              value={query}
              onChange={e => setQuery(e.target.value)}
              className="flex-1 text-sm px-3 py-2 border border-gray-300 rounded focus:outline-none focus:ring-1 focus:ring-blue-400"
            />
            <button
              onClick={onClose}
              className="text-sm text-gray-500 hover:text-gray-800 px-2 py-1"
              title="Close (Esc)"
            >
              ✕
            </button>
          </div>
          <div className="flex items-center justify-between mt-2 text-xs text-gray-500">
            <label className="flex items-center gap-1.5 cursor-pointer select-none">
              <input
                type="checkbox"
                checked={allProjects}
                onChange={e => setAllProjects(e.target.checked)}
                disabled={scopedProjectId == null}
                className="w-3 h-3"
              />
              <span>
                {scopedProjectId == null || allProjects
                  ? 'All projects'
                  : `Within ${scopedProjectName ?? 'project'}`}
              </span>
            </label>
            <span>
              {loading
                ? 'Searching…'
                : query.trim().length < 2
                  ? 'Type at least 2 characters'
                  : `${results.length} match${results.length === 1 ? '' : 'es'}`}
            </span>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto">
          {error && <div className="p-4 text-sm text-red-500">{error}</div>}
          {!loading && !error && query.trim().length >= 2 && results.length === 0 && (
            <div className="p-4 text-sm text-gray-400 text-center">No matches</div>
          )}
          {results.map((hit, i) => (
            <HitRow
              key={`${hit.session_id}-${hit.event_id}-${i}`}
              hit={hit}
              query={query.trim()}
              onClick={() => onJump(hit.project_id, hit.session_id)}
            />
          ))}
        </div>
      </div>
    </div>
  )
}

function HitRow({ hit, query, onClick }: { hit: SearchHit; query: string; onClick: () => void }) {
  return (
    <button
      onClick={onClick}
      className="w-full text-left px-3 py-2.5 border-b border-gray-100 hover:bg-blue-50 transition-colors block"
    >
      <div className="flex items-baseline gap-2 mb-1 flex-wrap">
        <span className="text-xs font-medium text-gray-800 truncate">{hit.session_title}</span>
        <RoleBadge role={hit.role} />
        <span className="text-xs text-gray-400 ml-auto">{relativeTime(hit.timestamp)}</span>
      </div>
      <div className="text-xs text-gray-600 font-mono leading-snug">
        {highlight(hit.snippet, query)}
      </div>
      <div className="text-xs text-gray-400 font-mono mt-0.5 truncate" title={hit.project_name}>
        {hit.project_name}
      </div>
    </button>
  )
}

function RoleBadge({ role }: { role: string }) {
  let cls = 'bg-gray-200 text-gray-600'
  if (role === 'user') cls = 'bg-blue-100 text-blue-700'
  else if (role === 'assistant') cls = 'bg-green-100 text-green-700'
  else if (role === 'thinking') cls = 'bg-purple-100 text-purple-700'
  else if (role.startsWith('tool:')) cls = 'bg-amber-100 text-amber-700'
  else if (role === 'toolResult') cls = 'bg-emerald-100 text-emerald-700'
  return (
    <span className={`text-xs ${cls} rounded px-1.5 py-0.5 leading-none whitespace-nowrap`}>
      {role}
    </span>
  )
}

/** Highlight case-insensitive occurrences of `query` in `text`. */
function highlight(text: string, query: string) {
  if (!query) return text
  const q = query.toLowerCase()
  const lower = text.toLowerCase()
  const parts: React.ReactNode[] = []
  let i = 0
  while (i < text.length) {
    const idx = lower.indexOf(q, i)
    if (idx === -1) {
      parts.push(text.slice(i))
      break
    }
    if (idx > i) parts.push(text.slice(i, idx))
    parts.push(
      <mark key={idx} className="bg-yellow-200 text-gray-900 rounded px-0.5">
        {text.slice(idx, idx + q.length)}
      </mark>,
    )
    i = idx + q.length
  }
  return <>{parts}</>
}
