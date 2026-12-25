import type { IHttpService } from '@joai/core'
import type { Shortcut } from '@joai/core'

export class ShortcutsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, page = 1) {
    return this.http.get<Shortcut[]>(`shortcuts?agent=${agent}&page=${page}`)
  }

  create(agent: string, name: string, warp: string, options: { description?: string | null; inputs?: string[] | null; chat?: boolean } = {}) {
    return this.http.post<Shortcut>('shortcuts', { agent, name, warp, description: options.description ?? null, inputs: options.inputs ?? null, chat: options.chat ?? false })
  }

  update(id: string, name: string, warp: string, options: { description?: string | null; inputs?: string[] | null; chat?: boolean } = {}) {
    return this.http.put<Shortcut>(`shortcuts/${id}`, { name, warp, description: options.description ?? null, inputs: options.inputs ?? null, chat: options.chat ?? false })
  }

  delete(id: string) {
    return this.http.delete<void>(`shortcuts/${id}`)
  }
}
