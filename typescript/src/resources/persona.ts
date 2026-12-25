import type { IHttpService } from '@joai/core'

export class PersonaResource {
  constructor(private readonly http: IHttpService) {}

  recordAnswer(questionKey: string, answer: string | string[]) {
    return this.http.post<void>('persona/answer', { questionKey, answer })
  }

  dismiss(questionKey: string) {
    return this.http.post<void>('persona/dismiss', { questionKey })
  }
}
