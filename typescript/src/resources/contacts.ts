import type { IHttpService, JsonValue, PaginatedResponse } from '@joai/core'
import type { AudienceGrowthReport, Contact, ContactActivity, ContactCreatePayload, ContactFormData, ContactRelation, ContactRelationPayload, ContactRelationUpdatePayload, ContactSuppression, ContactSuppressionPayload, IntegrationType } from '@joai/core'

export class ContactsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { search?: string; ids?: string[]; page?: number; perPage?: number; staleDays?: number; waitingOn?: boolean; overdue?: boolean }) {
    const query = new URLSearchParams()
    if (params?.search) query.set('filter[search]', params.search)
    if (params?.ids?.length) query.set('filter[ids]', params.ids.join(','))
    if (params?.page) query.set('page', String(params.page))
    if (params?.perPage) query.set('perPage', String(params.perPage))
    if (params?.staleDays) query.set('filter[stale_days]', String(params.staleDays))
    if (params?.waitingOn) query.set('filter[waiting_on]', '1')
    if (params?.overdue) query.set('filter[followup_overdue]', '1')
    const qs = query.toString()
    return this.http.get<Contact[]>(`contacts${qs ? '?' + qs : ''}`)
  }

  get(id: string) {
    return this.http.get<Contact>(`contacts/${id}`)
  }

  create(payload: ContactCreatePayload) {
    return this.http.post<Contact>('contacts', payload)
  }

  update(id: string, data: ContactFormData) {
    return this.http.put<Contact>(`contacts/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`contacts/${id}`)
  }

  merge(id: string, intoId: string) {
    return this.http.post<Contact>(`contacts/${id}/merge`, { intoId })
  }

  listActivities(id: string) {
    return this.http.get<ContactActivity[]>(`contacts/${id}/activities`)
  }

  getTimeline<T = Record<string, JsonValue>>(id: string, page = 1) {
    return this.http.get<PaginatedResponse<T>>(`contacts/${id}/timeline?page=${page}`)
  }

  addActivity(id: string, data: { type: ContactActivity['type']; description?: string; meta?: Record<string, JsonValue> }) {
    return this.http.post<ContactActivity>(`contacts/${id}/activities`, data)
  }

  updateActivity(id: string, activityId: string, data: { type?: ContactActivity['type']; description?: string | null; meta?: Record<string, JsonValue> | null }) {
    return this.http.put<ContactActivity>(`contacts/${id}/activities/${activityId}`, data)
  }

  deleteActivity(id: string, activityId: string) {
    return this.http.delete<void>(`contacts/${id}/activities/${activityId}`)
  }

  send(id: string, message: string, subject?: string, integration?: IntegrationType | 'preferred') {
    return this.http.post<void>(`contacts/${id}/send`, { message, subject, integration })
  }

  setProperty(id: string, key: string, value: string) {
    return this.http.post<void>(`contacts/${id}/properties`, { key, value })
  }

  listRelations(id: string) {
    return this.http.get<ContactRelation[]>(`contacts/${id}/relations`)
  }

  createRelation(id: string, data: ContactRelationPayload) {
    return this.http.post<ContactRelation>(`contacts/${id}/relations`, data)
  }

  updateRelation(id: string, relationId: string, data: ContactRelationUpdatePayload) {
    return this.http.put<ContactRelation>(`contacts/${id}/relations/${relationId}`, data)
  }

  deleteRelation(id: string, relationId: string) {
    return this.http.delete<void>(`contacts/${id}/relations/${relationId}`)
  }

  suppressions(params?: { channel?: string; reason?: string; search?: string; page?: number; perPage?: number }) {
    const query = new URLSearchParams()
    if (params?.channel) query.set('channel', params.channel)
    if (params?.reason) query.set('reason', params.reason)
    if (params?.search) query.set('search', params.search)
    if (params?.page) query.set('page', String(params.page))
    if (params?.perPage) query.set('perPage', String(params.perPage))
    const qs = query.toString()
    return this.http.get<ContactSuppression[]>(`contacts/suppressions${qs ? '?' + qs : ''}`)
  }

  suppress(id: string, payload: ContactSuppressionPayload) {
    return this.http.post<ContactSuppression>(`contacts/${id}/suppressions`, payload)
  }

  liftSuppression(id: string, channel: string) {
    return this.http.delete<void>(`contacts/${id}/suppressions/${channel}`)
  }

  audienceGrowth(params?: { from?: string; to?: string; interval?: 'day' | 'week' }) {
    const query = new URLSearchParams()
    if (params?.from) query.set('from', params.from)
    if (params?.to) query.set('to', params.to)
    if (params?.interval) query.set('interval', params.interval)
    const qs = query.toString()
    return this.http.get<AudienceGrowthReport>(`contacts/audience-growth${qs ? '?' + qs : ''}`)
  }
}
