import type { AppendKvEntryResult, CreateKvFieldPayload, IHttpService, KvEntryPayload, KvField, KvFieldWithEntries, SetKvEntryResult, ToggleKvFieldResult } from '@joai/core'

export class KvResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<KvField[]>('kv')
  }

  create(payload: CreateKvFieldPayload) {
    return this.http.post<KvField>('kv', payload)
  }

  entries(params?: { field?: string; since?: string; until?: string; page?: number; perPage?: number }) {
    const query = new URLSearchParams()
    if (params?.field) query.set('field', params.field)
    if (params?.since) query.set('since', params.since)
    if (params?.until) query.set('until', params.until)
    if (params?.page != null) query.set('page', String(params.page))
    if (params?.perPage != null) query.set('perPage', String(params.perPage))
    const qs = query.toString()
    return this.http.get<KvFieldWithEntries>(`kv/entries${qs ? '?' + qs : ''}`)
  }

  setEntry(payload: KvEntryPayload) {
    return this.http.post<SetKvEntryResult>('kv/entries', payload)
  }

  appendEntry(payload: KvEntryPayload) {
    return this.http.post<AppendKvEntryResult>('kv/entries/append', payload)
  }

  toggle(field?: string) {
    return this.http.post<ToggleKvFieldResult>('kv/toggle', { field })
  }

  delete(field: string) {
    return this.http.delete<void>(`kv/${encodeURIComponent(field)}`)
  }
}
