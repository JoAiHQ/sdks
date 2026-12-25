import type { Character, IHttpService } from '@joai/core'

export class CharactersResource {
  constructor(private readonly http: IHttpService) {}

  getByAgent(agent: string) {
    return this.http.get<Character | null>(`agents/${agent}/character`)
  }

  create(agent: string, name: string, system: string, bio: string) {
    return this.http.post<Character>('agents/characters', { agent, name, system, bio })
  }

  update(id: string, name: string, system: string, bio: string) {
    return this.http.put<Character>(`agents/characters/${id}`, { name, system, bio })
  }
}
