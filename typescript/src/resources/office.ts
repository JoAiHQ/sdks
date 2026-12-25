import type { IHttpService } from '@joai/core'
import type { OfficeSnapshot } from '@joai/core'

export class OfficeResource {
  constructor(private readonly http: IHttpService) {}

  getSnapshot(team: string) {
    return this.http.get<OfficeSnapshot>(`teams/${team}/office`)
  }
}
