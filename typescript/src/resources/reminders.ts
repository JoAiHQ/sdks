import type { IHttpService } from '@joai/core'
import type { Reminder } from '@joai/core'

export class RemindersResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<Reminder[]>('reminders')
  }

  add(payload: { agentId: string; text: string; scheduledAt: string }) {
    return this.http.post<Reminder>(`agents/${payload.agentId}/reminders`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`reminders/${id}`)
  }
}
