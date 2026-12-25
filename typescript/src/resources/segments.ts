import type { IHttpService } from '@joai/core'
import type { Contact, Install, Segment, SegmentCountPayload, SegmentCountResult, SegmentCreatePayload } from '@joai/core'

export class SegmentsResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<Segment[]>('segments')
  }

  create(payload: SegmentCreatePayload) {
    return this.http.post<Segment>('segments', payload)
  }

  update(id: string, payload: SegmentCreatePayload) {
    return this.http.patch<Segment>(`segments/${id}`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`segments/${id}`)
  }

  count(payload: SegmentCountPayload) {
    return this.http.post<SegmentCountResult>('segments/count', payload)
  }

  contacts(id: string, params?: { page?: number; perPage?: number }) {
    const search = new URLSearchParams()
    if (params?.page != null) search.set('page', String(params.page))
    if (params?.perPage != null) search.set('perPage', String(params.perPage))
    const query = search.toString()
    return this.http.get<Contact[]>(`segments/${id}/contacts${query ? `?${query}` : ''}`)
  }

  /** Device members for install-only segments (includes anonymous). */
  installs(id: string, params?: { page?: number; perPage?: number }) {
    const search = new URLSearchParams()
    if (params?.page != null) search.set('page', String(params.page))
    if (params?.perPage != null) search.set('perPage', String(params.perPage))
    const query = search.toString()
    return this.http.get<Install[]>(`segments/${id}/installs${query ? `?${query}` : ''}`)
  }
}
