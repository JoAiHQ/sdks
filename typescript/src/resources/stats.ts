import type { IHttpService } from '@joai/core'
import type { GamificationData } from '@joai/core'

export class StatsResource {
  constructor(private readonly http: IHttpService) {}

  getGamification() {
    return this.http.get<GamificationData>('me/stats')
  }
}
