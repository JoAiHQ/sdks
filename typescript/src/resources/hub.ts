import type { IHttpService } from '@joai/core'

export class HubResource {
  constructor(private readonly http: IHttpService) {}

  subscribe(email: string, tag: 'blueprint' | 'digest' | 'marketplace') {
    return this.http.post<void>('hub/subscribe', { email, tag })
  }
}
