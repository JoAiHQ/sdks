import type { IHttpService } from '@joai/core'
import type { Inquiry, Message, Reactions } from '@joai/core'

export type PendingMediaImport = {
  provider: string
  team: string
  agentId: string
  roomId: string
  messageId: string
  action: string
  content: string
}

export type PendingApprovalMessage = Message & {
  team?: { slug: string; name: string } | null
  agentProfile?: { uuid: string; name: string; avatar: string | null } | null
}

export class MessagesResource {
  constructor(private readonly http: IHttpService) {}

  list(team: string, room: string, page = 1, perPage = 20) {
    return this.http.get<Message[]>(`messages?team=${team}&room=${room}&page=${page}&perPage=${perPage}`)
  }

  search(team: string, search: string) {
    return this.http.get<Message[]>(`messages/search?search=${encodeURIComponent(search)}`)
  }

  delete(messageId: string) {
    return this.http.delete<void>(`messages/${messageId}`)
  }

  pendingApprovals(teams: string[]) {
    const params = new URLSearchParams()
    teams.forEach((t) => params.append('teams[]', t))
    return this.http.get<PendingApprovalMessage[]>(`messages/pending-approvals?${params.toString()}`)
  }

  pendingMediaImports(teams: string[]) {
    const params = new URLSearchParams()
    teams.forEach((t) => params.append('teams[]', t))
    return this.http.get<PendingMediaImport[]>(`media-imports/pending?${params.toString()}`)
  }

  generateAudio(messageId: string) {
    return this.http.post<{ audioUrl: string }>(`messages/${messageId}/audio`, {})
  }

  attachMedia(messageId: string, file: File) {
    const form = new FormData()
    form.append('file', file, file.name)
    return this.http.post<Message>(`messages/${messageId}/media`, form, { isJson: false })
  }

  completeMediaImport(messageId: string, file?: File | null) {
    if (!file) {
      return this.http.post<Message>(`messages/${messageId}/media-import`, {})
    }

    const form = new FormData()
    form.append('file', file, file.name)
    return this.http.post<Message>(`messages/${messageId}/media-import`, form, { isJson: false })
  }

  storeFeedback(agent: string, message: string, positive: boolean, inquiry: Inquiry | null) {
    return this.http.post<void>('feedback', { agent, message, positive, inquiry: inquiry?.id || null })
  }

  toggleReaction(messageId: string, emoji: string) {
    return this.http.post<{ reactions: Reactions | null }>(`messages/${messageId}/reactions`, { emoji })
  }
}
