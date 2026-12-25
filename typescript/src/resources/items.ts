import type { IHttpService } from '@joai/core'
import type { Item, ItemCreatePayload, ItemUpdatePayload } from '@joai/core'

export type ItemListParams = {
  status?: string
  priority?: string
  dueToday?: boolean
  scope?: 'mine' | 'all'
  tag?: string
}

export class ItemsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: ItemListParams) {
    const query = new URLSearchParams()
    if (params?.status) query.set('status', params.status)
    if (params?.priority) query.set('priority', params.priority)
    if (params?.dueToday) query.set('dueToday', '1')
    if (params?.scope) query.set('scope', params.scope)
    if (params?.tag) query.set('tag', params.tag)
    const qs = query.toString()
    return this.http.get<Item[]>(`items${qs ? '?' + qs : ''}`)
  }

  get(id: string) {
    return this.http.get<Item>(`items/${id}`)
  }

  create(payload: ItemCreatePayload) {
    return this.http.post<Item>('items', payload)
  }

  update(id: string, data: ItemUpdatePayload) {
    return this.http.put<Item>(`items/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`items/${id}`)
  }

  sort(team: string, itemIds: string[]) {
    return this.http.post<void>('items/sort', { team, itemIds })
  }
}
