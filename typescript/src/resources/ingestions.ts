import type { IHttpService } from '@joai/core'
import type { AppIngestion } from '@joai/core'

export class IngestionsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { page?: number; size?: number; agent?: string }) {
    const query = new URLSearchParams({ public: 'true' })
    if (params?.page !== undefined) query.set('page', String(params.page))
    if (params?.size !== undefined) query.set('size', String(params.size))
    if (params?.agent) query.set('agent', params.agent)
    return this.http.get<AppIngestion[]>(`ingestions?${query}`)
  }

  get(id: string) {
    return this.http.get<AppIngestion>(`ingestions/${id}`)
  }

  getShared(shareToken: string) {
    return this.http.get<AppIngestion>(`ingestions/${shareToken}`)
  }

  delete(id: string) {
    return this.http.delete<void>(`ingestions/${id}`)
  }

  publish(id: string) {
    return this.http.post<{ slug: string; url: string; isPublic: boolean }>(`ingestions/${id}/publish`, {})
  }

  unpublish(id: string) {
    return this.http.post<{ isPublic: boolean }>(`ingestions/${id}/unpublish`, {})
  }
}
