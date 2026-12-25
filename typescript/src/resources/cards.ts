import type { IHttpService } from '@joai/core'
import type { Card } from '@joai/core'

export class CardsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string) {
    return this.http.get<Card[]>(`cards?agent=${agent}`)
  }

  create(agent: string, warp: string, inputs: string[] = []) {
    return this.http.post<Card>('cards', { agent, warp, inputs })
  }

  update(id: string, warp: string, inputs: string[] = []) {
    return this.http.put<Card>(`cards/${id}`, { warp, inputs })
  }

  delete(id: string) {
    return this.http.delete<void>(`cards/${id}`)
  }

  toggle(id: string) {
    return this.http.post<Card>(`cards/${id}/toggle`)
  }
}
