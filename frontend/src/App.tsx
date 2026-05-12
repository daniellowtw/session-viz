import { useState, useEffect } from 'react'
import { fetchSessions, fetchSession } from './api'
import type { SessionSummary, SessionDetail } from './types'
import { SessionList } from './components/SessionList'
import { SessionViewer } from './components/SessionViewer'

export default function App() {
  const [sessions, setSessions] = useState<SessionSummary[]>([])
  const [sessionsLoading, setSessionsLoading] = useState(true)
  const [sessionsError, setSessionsError] = useState<string | null>(null)

  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [session, setSession] = useState<SessionDetail | null>(null)
  const [sessionLoading, setSessionLoading] = useState(false)
  const [sessionError, setSessionError] = useState<string | null>(null)

  const [showDebug, setShowDebug] = useState(false)

  // Load session list on mount
  useEffect(() => {
    setSessionsLoading(true)
    fetchSessions()
      .then(data => {
        setSessions(data)
        setSessionsError(null)
      })
      .catch(e => setSessionsError(e.message))
      .finally(() => setSessionsLoading(false))
  }, [])

  // Load session when selected
  useEffect(() => {
    if (!selectedId) return
    setSessionLoading(true)
    setSession(null)
    setSessionError(null)
    fetchSession(selectedId)
      .then(data => {
        setSession(data)
      })
      .catch(e => setSessionError(e.message))
      .finally(() => setSessionLoading(false))
  }, [selectedId])

  return (
    <div className="flex h-screen bg-gray-50 font-sans">
      {/* Left panel: session list */}
      <div className="w-72 flex-shrink-0 flex flex-col h-full overflow-hidden">
        <SessionList
          sessions={sessions}
          selectedId={selectedId}
          onSelect={setSelectedId}
          loading={sessionsLoading}
          error={sessionsError}
        />
      </div>

      {/* Right panel: session viewer */}
      <div className="flex-1 flex flex-col h-full overflow-hidden">
        <SessionViewer
          session={session}
          loading={sessionLoading}
          error={sessionError}
          showDebug={showDebug}
          onToggleDebug={() => setShowDebug(v => !v)}
        />
      </div>
    </div>
  )
}
