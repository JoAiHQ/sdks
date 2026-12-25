import type { IHttpService } from '@joai/core'
import type { Intent } from '@joai/core'

export class IntentsResource {
  constructor(private readonly http: IHttpService) {}

  getUnseen(agent: string) {
    return this.http.get<Intent[]>(`intents?agent=${agent}&unseen`)
  }
}
