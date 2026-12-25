import type { IHttpService } from '@joai/core'
import type { Project, ProjectExportResponse, ProjectInputAssistIntent, ProjectInputAssistResponse, ProjectMutation, ProjectOutputPreset, ProjectOutputType, ProjectStudioHistoryEntry } from '@joai/core'

export class ProjectsResource {
  constructor(private readonly http: IHttpService) {}

  list(team: string) {
    return this.http.get<Project[]>(`teams/${team}/projects`)
  }

  get(team: string, projectId: string) {
    return this.http.get<Project>(`teams/${team}/projects/${projectId}`)
  }

  update(team: string, agent: string, projectId: string, payload: ProjectMutation) {
    return this.http.put<Project>(`teams/${team}/projects/${projectId}`, { ...payload, agentId: agent })
  }

  orchestrate(team: string, agent: string, payload: {
    message: string
    projectId?: string | null
    history?: ProjectStudioHistoryEntry[]
    selectedSkills?: string[]
    elementIds?: string[]
    outputPreset?: ProjectOutputPreset | null
    outputType?: ProjectOutputType | null
    sourceUrl?: string | null
    nsfw?: boolean
  }) {
    return this.http.post<{ project: Project }>(`teams/${team}/projects/studio`, { ...payload, agentId: agent })
  }

  assist(team: string, agent: string, payload: {
    draft: string
    intent: ProjectInputAssistIntent
    projectId?: string | null
    selectedSkills?: string[]
    outputPreset?: ProjectOutputPreset | null
  }) {
    return this.http.post<ProjectInputAssistResponse>(`teams/${team}/projects/assist`, { ...payload, agentId: agent })
  }

  delete(team: string, projectId: string) {
    return this.http.delete<void>(`teams/${team}/projects/${projectId}`)
  }

  produce(team: string, agent: string, projectId: string) {
    return this.http.post<{ status: string }>(`studio/projects/${projectId}/produce`, { agentId: agent, team })
  }

  exportProject(team: string, agent: string, projectId: string) {
    return this.http.post<ProjectExportResponse>(`teams/${team}/projects/${projectId}/export`, { agentId: agent })
  }
}
