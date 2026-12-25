import type { IHttpService } from '@joai/core'
import type { Alert } from '@joai/core'

export class AlertsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, page = 1) {
    return this.http.get<Alert[]>(`alerts?agent=${agent}&page=${page}`)
  }

  delete(id: string) {
    return this.http.delete<void>(`alerts/${id}`)
  }

  toggle(id: string) {
    return this.http.post<Alert>(`alerts/${id}/toggle`)
  }
}
