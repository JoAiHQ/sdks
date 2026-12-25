import type { ApiToken, IHttpService } from '@joai/core'

export class ApiTokensResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<ApiToken[]>('api-tokens')
  }

  create(name: string, teams?: string[] | null) {
    return this.http.post<ApiToken>('api-tokens', { name, teams })
  }

  update(id: number, teams: string[] | null) {
    return this.http.put<ApiToken>(`api-tokens/${id}`, { teams })
  }

  delete(id: number) {
    return this.http.delete<void>(`api-tokens/${id}`)
  }
}
