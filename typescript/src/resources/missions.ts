import type { IHttpService } from '@joai/core'
import type { Mission, MissionCreatePayload } from '@joai/core'

export class MissionsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, page = 1) {
    return this.http.get<Mission[]>(`missions?agent=${agent}&page=${page}`)
  }

  get(missionId: string) {
    return this.http.get<Mission>(`missions/${missionId}`)
  }

  create(agent: string, data: MissionCreatePayload) {
    return this.http.post<Mission>('missions', { agent, ...data })
  }

  cancel(missionId: string) {
    return this.http.delete<Mission>(`missions/${missionId}`)
  }

  pause(missionId: string) {
    return this.http.put<Mission>(`missions/${missionId}`, { status: 'paused' })
  }

  resume(missionId: string) {
    return this.http.put<Mission>(`missions/${missionId}`, { status: 'active' })
  }
}
