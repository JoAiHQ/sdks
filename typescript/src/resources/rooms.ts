import type { IHttpService } from '@joai/core'
import type { Room, RoomKind, Message } from '@joai/core'

export class RoomsResource {
  constructor(private readonly http: IHttpService) {}

  get(id: string) {
    return this.http.get<Room>(`rooms/${id}`)
  }

  list(options?: { team?: string; agent?: string; integration?: string; includeArchived?: boolean }) {
    const params = new URLSearchParams()
    if (options) {
      for (const [key, value] of Object.entries(options)) {
        if (value !== undefined) params.set(key, String(value))
      }
    }
    const qs = params.toString()
    return this.http.get<Room[]>(`rooms${qs ? '?' + qs : ''}`)
  }

  create(agent: string, name: string, description: string | null, isPublic: boolean, kind?: RoomKind | null, archivedAt?: string | null, meta?: Record<string, unknown>) {
    return this.http.post<Room>('rooms', { agent, name, description, public: isPublic, kind, archivedAt, meta })
  }

  update(id: string, data: { name?: string; description?: string | null; public?: boolean; kind?: RoomKind | null; archivedAt?: string | null; active?: boolean; meta?: Record<string, unknown> }) {
    return this.http.put<Room>(`rooms/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`rooms/${id}`)
  }

  messages(roomId: string, params?: { perPage?: number }) {
    const query = new URLSearchParams()
    if (params?.perPage) query.set('perPage', String(params.perPage))
    const qs = query.toString()
    return this.http.get<Message[]>(`rooms/${roomId}/messages${qs ? '?' + qs : ''}`)
  }
}
