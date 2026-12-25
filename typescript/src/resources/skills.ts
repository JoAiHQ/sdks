import type { IHttpService } from '@joai/core'
import type { AttachedMedia } from './media.ts'
import type { Skill, SkillScopeValue } from '@joai/core'

export class SkillsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string) {
    return this.http.get<Skill[]>(`skills?agent=${encodeURIComponent(agent)}`)
  }

  get(id: string) {
    return this.http.get<Skill>(`skills/${id}`)
  }

  create(params: {
    agent: string
    name: string
    content: string
    description: string
    scope: SkillScopeValue
    meta?: Record<string, unknown>
    license?: string
    compatibility?: string
    allowedTools?: string
    media?: AttachedMedia[]
    active?: boolean
    isPublic?: boolean
    price?: number
  }) {
    return this.http.post<Skill>('skills', params)
  }

  update(id: string, data: Partial<Omit<Skill, 'media' | 'store'>> & { media?: AttachedMedia[]; public?: boolean; price?: number }) {
    return this.http.put<Skill>(`skills/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`skills/${id}`)
  }

  toggle(id: string) {
    return this.http.post<Skill>(`skills/${id}/toggle`)
  }

  parseFile(content: string) {
    return this.http.post<{ name: string; description: string; content: string; meta: Record<string, unknown> | null }>('skills/parse', { content })
  }

  importSkill(agent: string, content: string) {
    return this.http.post<Skill>('skills/import', { agent, content })
  }

  exportSkill(id: string) {
    return this.http.get<{ content: string; filename: string }>(`skills/${id}/export`)
  }
}
