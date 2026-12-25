import type { IHttpService } from '@joai/core'
import type {
  Automation,
  AutomationAudiencePreview,
  AutomationCreatePayload,
  AutomationEnrollment,
  AutomationActionInput,
  AutomationStats,
  AutomationUpdatePayload,
} from '@joai/core'

export class AutomationsResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<Automation[]>('automations')
  }

  stats() {
    return this.http.get<AutomationStats>('automations/stats')
  }

  get(id: string) {
    return this.http.get<Automation>(`automations/${id}`)
  }

  create(payload: AutomationCreatePayload) {
    return this.http.post<Automation>('automations', payload)
  }

  update(id: string, payload: AutomationUpdatePayload) {
    return this.http.put<Automation>(`automations/${id}`, payload)
  }

  setActions(id: string, actions: AutomationActionInput[]) {
    return this.http.put<Automation>(`automations/${id}/actions`, { actions })
  }

  delete(id: string) {
    return this.http.delete<void>(`automations/${id}`)
  }

  enrollments(id: string, params?: { page?: number; perPage?: number }) {
    const search = new URLSearchParams()
    if (params?.page) search.set('page', String(params.page))
    if (params?.perPage) search.set('perPage', String(params.perPage))
    const query = search.toString()

    return this.http.get<AutomationEnrollment[]>(
      `automations/${id}/enrollments${query ? `?${query}` : ''}`,
    )
  }

  run(id: string, payload: { contactId: string }) {
    return this.http.post<AutomationEnrollment>(`automations/${id}/run`, payload)
  }

  retryEnrollment(id: string, enrollmentId: string) {
    return this.http.post<AutomationEnrollment>(`automations/${id}/enrollments/${enrollmentId}/retry`)
  }

  previewAudience(id: string) {
    return this.http.get<AutomationAudiencePreview>(`automations/${id}/audience-preview`)
  }
}
