import type { IHttpService } from '@joai/core'
import type { ChangelogEntry } from '@joai/core'
import type { WarpLocale } from '@joai/warps'

export class ChangelogResource {
  constructor(private readonly http: IHttpService) {}

  get(locale: WarpLocale) {
    return this.http.get<ChangelogEntry[]>(`changelog?locale=${locale}`)
  }

  subscribe(email: string) {
    return this.http.post<void>('changelog/subscribe', { email })
  }
}
