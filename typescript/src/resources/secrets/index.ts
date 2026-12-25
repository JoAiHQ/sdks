import type { IHttpService } from '@joai/core'

export class SecretsResource {
  constructor(private readonly http: IHttpService) {}

  getStatus(agent: string, keys: string[]) {
    return this.http.get<Record<string, boolean>>(`agents/${agent}/secrets/status?keys=${keys.join(',')}`)
  }

  set(agent: string, key: string, value: string) {
    return this.http.put<{ key: string; isSet: boolean }>(`agents/${agent}/secrets/${key}`, { value })
  }

  clear(agent: string, key: string) {
    return this.http.delete<{ key: string; isSet: boolean }>(`agents/${agent}/secrets/${key}`)
  }
}
