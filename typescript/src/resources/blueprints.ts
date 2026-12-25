import type { IHttpService, AgentPrivate } from '@joai/core'
import type { Blueprint, BlueprintSettings } from '@joai/core'

export class BlueprintsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { page?: number; size?: number; locale?: string; team?: string; verified?: boolean }) {
    const query = new URLSearchParams()
    if (params?.page !== undefined) query.set('page', String(params.page))
    if (params?.size !== undefined) query.set('size', String(params.size))
    if (params?.locale) query.set('locale', params.locale)
    if (params?.team) query.set('team', params.team)
    if (params?.verified) query.set('verified', 'true')
    const qs = query.toString()
    return this.http.get<Blueprint[]>(qs ? `blueprints?${qs}` : 'blueprints')
  }

  get(slug: string, locale = 'en', team?: string) {
    let path = `blueprints/${slug}?locale=${locale}`
    if (team) path += `&team=${team}`
    return this.http.get<Blueprint>(path)
  }

  create(data: {
    team: string
    name: string
    description: string | null
    settings: BlueprintSettings
    price?: number
  }) {
    return this.http.post<Blueprint>('blueprints', data)
  }

  assemble(blueprint: string, team: string, name?: string) {
    return this.http.post<AgentPrivate>(`blueprints/${blueprint}/assemble`, { team, name })
  }
}
