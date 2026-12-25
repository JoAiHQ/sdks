import type { IHttpService } from '@joai/core'
import type { Flow } from '@joai/core'

export class FlowsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { locale?: string; page?: number; team?: string; all?: boolean }) {
    const query = new URLSearchParams()
    if (params?.locale) query.set('locale', params.locale)
    if (params?.page !== undefined) query.set('page', String(params.page))
    if (params?.team) query.set('team', params.team)
    if (params?.all) query.set('all', 'true')
    const qs = query.toString()
    return this.http.get<Flow[]>(qs ? `flows?${qs}` : 'flows')
  }

  get(slug: string, locale = 'en') {
    return this.http.get<Flow>(`flows/${slug}?locale=${locale}`)
  }

  create(data: { team: string; name: string; description?: string }) {
    return this.http.post<Flow>('flows', data)
  }

  update(slug: string, data: { name?: string; description?: string; steps?: any[]; price?: number | null }) {
    return this.http.put<Flow>(`flows/${slug}`, data)
  }

  delete(slug: string) {
    return this.http.delete<void>(`flows/${slug}`)
  }
}
