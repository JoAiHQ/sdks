import type { IHttpService } from '@joai/core'
import type { Update, UpdateCreatePayload, UpdateRelation, UpdateStats, UpdateType, UpdateUpdatePayload } from '@joai/core'

export class UpdatesResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: {
    team?: string
    type?: UpdateType | string
    status?: string
    active?: boolean
    tags?: string
    with?: UpdateRelation[]
    sort?: string
    page?: number
    perPage?: number
    upcoming?: boolean
    past?: boolean
    /** Only updates whose end date is after this ISO datetime. Filters on ends_at and excludes updates without an end date. */
    endsAfter?: string
    /** Only updates whose end date is before this ISO datetime. Filters on ends_at and excludes updates without an end date. */
    endsBefore?: string
  }) {
    const query = new URLSearchParams()
    if (params?.team) query.set('team', params.team)
    if (params?.type) query.set('type', params.type)
    if (params?.status) query.set('status', params.status)
    if (params?.active != null) query.set('active', String(params.active))
    if (params?.tags) query.set('tags', params.tags)
    if (params?.with?.length) query.set('with', params.with.join(','))
    if (params?.sort) query.set('sort', params.sort)
    if (params?.page != null) query.set('page', String(params.page))
    if (params?.perPage != null) query.set('perPage', String(params.perPage))
    if (params?.upcoming) query.set('filter[upcoming]', '1')
    if (params?.past) query.set('filter[past]', '1')
    if (params?.endsAfter) query.set('filter[ends_after]', params.endsAfter)
    if (params?.endsBefore) query.set('filter[ends_before]', params.endsBefore)
    const qs = query.toString()
    return this.http.get<Update[]>(`updates${qs ? '?' + qs : ''}`)
  }

  /** Fetch by hashid or slug. Public for published updates when `team` is set (header or param). */
  get(id: string, params?: { team?: string }) {
    const query = new URLSearchParams()
    if (params?.team) query.set('team', params.team)
    const qs = query.toString()
    return this.http.get<Update>(`updates/${id}${qs ? '?' + qs : ''}`)
  }

  /** Public preview page lookup by share token. Works for drafts. */
  getShared(token: string) {
    return this.http.get<Update>(`updates/shared/${encodeURIComponent(token)}`)
  }

  create(payload: UpdateCreatePayload) {
    return this.http.post<Update>('updates', payload)
  }

  update(id: string, payload: UpdateUpdatePayload) {
    return this.http.patch<Update>(`updates/${id}`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`updates/${id}`)
  }

  stats() {
    return this.http.get<UpdateStats>('updates/stats')
  }
}
