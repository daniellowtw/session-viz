import { useState, useEffect } from 'react'
import { fetchProjects, fetchSessions, fetchSession } from './api'
import type { Project, SessionSummary, SessionDetail } from './types'
import { ProjectList } from './components/ProjectList'
import { SessionList } from './components/SessionList'
import { SessionViewer } from './components/SessionViewer'

export default function App() {
  // Projects
  const [projects, setProjects] = useState<Project[]>([])
  const [projectsLoading, setProjectsLoading] = useState(true)
  const [projectsError, setProjectsError] = useState<string | null>(null)
  const [activeProject, setActiveProject] = useState<Project | null>(null)

  // Sessions (within active project)
  const [sessions, setSessions] = useState<SessionSummary[]>([])
  const [sessionsLoading, setSessionsLoading] = useState(false)
  const [sessionsError, setSessionsError] = useState<string | null>(null)

  // Selected session
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [session, setSession] = useState<SessionDetail | null>(null)
  const [sessionLoading, setSessionLoading] = useState(false)
  const [sessionError, setSessionError] = useState<string | null>(null)

  const [showDebug, setShowDebug] = useState(false)

  // Load projects on mount
  useEffect(() => {
    setProjectsLoading(true)
    fetchProjects()
      .then(data => {
        setProjects(data)
        setProjectsError(null)
      })
      .catch(e => setProjectsError(e.message))
      .finally(() => setProjectsLoading(false))
  }, [])

  // Load sessions when project selected
  useEffect(() => {
    if (!activeProject) {
      setSessions([])
      return
    }
    setSessionsLoading(true)
    setSessionsError(null)
    setSelectedId(null)
    setSession(null)
    fetchSessions(activeProject.id)
      .then(data => setSessions(data))
      .catch(e => setSessionsError(e.message))
      .finally(() => setSessionsLoading(false))
  }, [activeProject])

  // Load session when selected
  useEffect(() => {
    if (!selectedId || !activeProject) return
    setSessionLoading(true)
    setSession(null)
    setSessionError(null)
    fetchSession(activeProject.id, selectedId)
      .then(data => setSession(data))
      .catch(e => setSessionError(e.message))
      .finally(() => setSessionLoading(false))
  }, [selectedId, activeProject])

  if (!activeProject) {
    return (
      <ProjectList
        projects={projects}
        loading={projectsLoading}
        error={projectsError}
        onSelect={setActiveProject}
      />
    )
  }

  return (
    <div className="flex h-screen bg-gray-50 font-sans">
      <div className="w-72 flex-shrink-0 flex flex-col h-full overflow-hidden">
        <SessionList
          sessions={sessions}
          selectedId={selectedId}
          onSelect={setSelectedId}
          loading={sessionsLoading}
          error={sessionsError}
          projectName={activeProject.name}
          onBack={() => setActiveProject(null)}
        />
      </div>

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
