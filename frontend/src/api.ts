import type { Project, SessionDetail, SessionSummary } from './types'

const BASE = ''

export async function fetchProjects(): Promise<Project[]> {
  const res = await fetch(`${BASE}/api/projects`)
  if (!res.ok) throw new Error(`Failed to fetch projects: ${res.statusText}`)
  return res.json()
}

export async function fetchSessions(project: string): Promise<SessionSummary[]> {
  const res = await fetch(`${BASE}/api/projects/${encodeURIComponent(project)}/sessions`)
  if (!res.ok) throw new Error(`Failed to fetch sessions: ${res.statusText}`)
  return res.json()
}

export async function fetchSession(project: string, id: string): Promise<SessionDetail> {
  const res = await fetch(
    `${BASE}/api/projects/${encodeURIComponent(project)}/sessions/${encodeURIComponent(id)}`
  )
  if (!res.ok) throw new Error(`Failed to fetch session: ${res.statusText}`)
  return res.json()
}
