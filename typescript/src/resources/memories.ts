import type { IHttpService } from '@joai/core'
import type { Memory } from '@joai/core'

export class MemoriesResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { search?: string; contactId?: string }) {
    const query = new URLSearchParams()
    if (params?.search) query.set('search', params.search)
    if (params?.contactId) query.set('contactId', params.contactId)
    const qs = query.toString()
    return this.http.get<Memory[]>(`memories${qs ? '?' + qs : ''}`)
  }

  add(payload: { agentId: string; content: string; contactId?: string }) {
    return this.http.post<Memory>(`agents/${payload.agentId}/memories`, payload)
  }

  update(id: string, data: { name: string; content: string }) {
    return this.http.put<Memory>(`memories/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`memories/${id}`)
  }
}
