import type { IHttpService, Document } from '@joai/core'

export class DocumentsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, params?: { search?: string; archived?: boolean }) {
    const query = new URLSearchParams()
    if (params?.search) query.set('search', params.search)
    if (params?.archived) query.set('archived', '1')
    const qs = query.toString()
    return this.http.get<Document[]>(`agents/${agent}/documents${qs ? `?${qs}` : ''}`)
  }

  create(agent: string, data: { title: string; content: string; blueprint?: string }) {
    return this.http.post<Document>(`agents/${agent}/documents`, data)
  }

  get(id: string) {
    return this.http.get<Document>(`documents/${id}`)
  }

  getShared(slug: string, password?: string) {
    const query = password ? `?password=${encodeURIComponent(password)}` : ''
    return this.http.get<Document>(`documents/shared/${encodeURIComponent(slug)}${query}`)
  }

  update(
    id: string,
    data: {
      title?: string
      content?: string
      public?: boolean
      archived?: boolean
      password?: string | null
      clearPassword?: boolean
      meta?: Record<string, unknown>
    },
  ) {
    return this.http.put<Document>(`documents/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`documents/${id}`)
  }

  trainFromUrl(agent: string, url: string) {
    return this.http.post<Document>('documents/training/url', { agent, url })
  }

  uploadFile(agentUuid: string, name: string, document: string[]) {
    return this.http.post<Document>('documents/upload', { agent: agentUuid, name, document })
  }
}
