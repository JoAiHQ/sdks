import type { IHttpService } from '@joai/core'
import type { Goal, GoalCreatePayload } from '@joai/core'

export class GoalsResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<Goal[]>('goals')
  }

  create(payload: { agentId: string } & GoalCreatePayload) {
    return this.http.post<Goal>('goals', payload)
  }

  update(id: string, data: Partial<Goal>) {
    return this.http.put<Goal>(`goals/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`goals/${id}`)
  }
}
