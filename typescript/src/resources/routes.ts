import type { IHttpService } from '@joai/core'
import type { Route, RouteInput, RouteListParams, RouteUpdateInput } from '@joai/core'

export class RoutesResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: RouteListParams) {
    const query = new URLSearchParams()
    if (params?.team) query.set('team', params.team)
    if (params?.city) query.set('city', params.city)
    if (params?.tag) query.set('tag', params.tag)
    if (params?.search) query.set('search', params.search)
    if (params?.limit) query.set('limit', String(params.limit))
    if (params?.page) query.set('page', String(params.page))
    const qs = query.toString()
    return this.http.get<Route[]>(`routes${qs ? '?' + qs : ''}`)
  }

  get(slug: string, params?: { team?: string }) {
    const query = params?.team ? `?team=${encodeURIComponent(params.team)}` : ''
    return this.http.get<Route>(`routes/${encodeURIComponent(slug)}${query}`)
  }

  create(data: RouteInput) {
    return this.http.post<Route>('routes', data)
  }

  update(id: string, data: RouteUpdateInput) {
    return this.http.patch<Route>(`routes/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`routes/${id}`)
  }
}
