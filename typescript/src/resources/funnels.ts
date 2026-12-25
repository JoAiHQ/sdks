import type {
  Contact,
  Funnel,
  FunnelCreatePayload,
  FunnelMetrics,
  FunnelRun,
  FunnelUpdatePayload,
  IHttpService,
} from '@joai/core'

export class FunnelsResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<Funnel[]>('funnels')
  }

  events() {
    return this.http.get<{ events: { event: string; count: number }[] }>('funnels/events')
  }

  siteEvents(siteId: string) {
    return this.http.get<{ site: string; events: { event: string; count: number }[] }>(
      `funnels/sites/${encodeURIComponent(siteId)}/events`,
    )
  }

  get(key: string) {
    return this.http.get<Funnel>(`funnels/${encodeURIComponent(key)}`)
  }

  metrics(key: string, params?: { from?: string; to?: string }) {
    const query = new URLSearchParams()
    if (params?.from) query.set('from', params.from)
    if (params?.to) query.set('to', params.to)
    const qs = query.toString()
    return this.http.get<FunnelMetrics>(`funnels/${encodeURIComponent(key)}/metrics${qs ? '?' + qs : ''}`)
  }

  stepContacts(key: string, step: string) {
    return this.http.get<Contact[]>(`funnels/${encodeURIComponent(key)}/steps/${encodeURIComponent(step)}/contacts`)
  }

  runs(key: string, params?: { page?: number; perPage?: number }) {
    const query = new URLSearchParams()
    if (params?.page) query.set('page', String(params.page))
    if (params?.perPage) query.set('perPage', String(params.perPage))
    const qs = query.toString()
    return this.http.get<FunnelRun[]>(`funnels/${encodeURIComponent(key)}/runs${qs ? '?' + qs : ''}`)
  }

  create(payload: FunnelCreatePayload) {
    return this.http.post<Funnel>('funnels', payload)
  }

  update(key: string, payload: FunnelUpdatePayload) {
    return this.http.put<Funnel>(`funnels/${encodeURIComponent(key)}`, payload)
  }

  delete(key: string) {
    return this.http.delete<void>(`funnels/${encodeURIComponent(key)}`)
  }
}
