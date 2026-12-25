import type { IHttpService } from '@joai/core'
import type { Link, LinkCreatePayload, LinkStats, LinkUpdatePayload, LinkVariation, LinkVariationBatchCreatePayload, LinkVariationCreatePayload } from '@joai/core'

export class LinksResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { type?: string; active?: boolean }) {
    const query = new URLSearchParams()
    if (params?.type) query.set('type', params.type)
    if (params?.active != null) query.set('active', String(params.active))
    const qs = query.toString()
    return this.http.get<Link[]>(`links${qs ? '?' + qs : ''}`)
  }

  create(payload: LinkCreatePayload) {
    return this.http.post<Link>('links', payload)
  }

  update(id: string, payload: LinkUpdatePayload) {
    return this.http.patch<Link>(`links/${id}`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`links/${id}`)
  }

  stats() {
    return this.http.get<LinkStats>('links/stats')
  }

  variations(linkId: string) {
    return this.http.get<LinkVariation[]>(`links/${linkId}/variations`)
  }

  createVariation(linkId: string, payload: LinkVariationCreatePayload) {
    return this.http.post<LinkVariation>(`links/${linkId}/variations`, payload)
  }

  createVariationBatch(linkId: string, payload: LinkVariationBatchCreatePayload) {
    return this.http.post<LinkVariation[]>(`links/${linkId}/variations/batch`, payload)
  }

  deleteVariation(linkId: string, variationId: string) {
    return this.http.delete<void>(`links/${linkId}/variations/${variationId}`)
  }
}
