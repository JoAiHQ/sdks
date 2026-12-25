import type { Follow, FollowListParams, FollowPayload, IHttpService } from '@joai/core'

export class FollowsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: FollowListParams) {
    const search = new URLSearchParams()
    if (params?.type) search.set('type', params.type)
    if (params?.team) search.set('team', params.team)
    if (params?.perPage) search.set('perPage', String(params.perPage))
    if (params?.page) search.set('page', String(params.page))
    const query = search.toString()
    return this.http.get<Follow[]>(`follows${query ? `?${query}` : ''}`)
  }

  /** Idempotent: following twice returns the existing follow. */
  create(payload: FollowPayload) {
    return this.http.post<Follow>('follows', payload)
  }

  /** Idempotent: deleting a follow that does not exist is a no-op. */
  delete(payload: FollowPayload) {
    const query = new URLSearchParams({ type: payload.type, followable: payload.followable })
    return this.http.delete<void>(`follows?${query.toString()}`)
  }
}
