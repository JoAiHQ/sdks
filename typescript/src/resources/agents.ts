import type { AgentActionHistoryEntry, AgentPrivate, AgentSettings, AgentTeam, UserRole, AgentTrustedActionRule, IHttpService, StoreAgent, Media } from '@joai/core'
import { encodePathSegment } from '../path.ts'

export class AgentsResource {
  constructor(private readonly http: IHttpService) {}

  list(team?: string) {
    const url = team ? `agents?team=${encodeURIComponent(team)}` : 'agents?me=true'
    return this.http.get<AgentPrivate[]>(url)
  }

  get(uuid: string) {
    return this.http.get<AgentPrivate>(`agents/${encodePathSegment(uuid)}`)
  }

  getPublic(uuid: string) {
    return this.http.get<StoreAgent>(`agents/${encodePathSegment(uuid)}`)
  }

  create(params: { team: string; name: string; wallets?: any; settings?: { trainingUrl?: string | null } }) {
    return this.http.post<AgentPrivate>('agents', params)
  }

  update(uuid: string, name: string, description: string | null, avatar?: string[]) {
    return this.http.patch<AgentPrivate>(`agents/${encodePathSegment(uuid)}`, { name, description, avatar })
  }

  delete(uuid: string) {
    return this.http.delete<void>(`agents/${encodePathSegment(uuid)}`)
  }

  updatePassword(uuid: string, password: string) {
    return this.http.put<void>(`agents/${encodePathSegment(uuid)}/password`, { password })
  }

  storePassword(uuid: string, password: string) {
    return this.http.post<AgentPrivate>(`agents/${encodePathSegment(uuid)}/password`, { password })
  }

  verifyPassword(uuid: string, password: string) {
    return this.http.post<{ valid: boolean }>(`agents/${encodePathSegment(uuid)}/password/verify`, { password })
  }

  walletKey(uuid: string) {
    return this.http.get<{ secKey: string }>(`agents/${encodePathSegment(uuid)}/wallet-key`)
  }

  updateSetting<K extends keyof AgentSettings>(uuid: string, key: K, value: AgentSettings[K]) {
    return this.http.put<AgentPrivate>(`agents/${encodePathSegment(uuid)}/settings/${encodePathSegment(key)}`, { value })
  }

  getSettings(uuid: string, brand: string) {
    return this.http.get<Record<string, unknown>>(`agents/${encodePathSegment(uuid)}/settings?${new URLSearchParams({ brand })}`)
  }

  getSetting(uuid: string, key: string, brand: string) {
    return this.http.get<{ key: string; value: unknown }>(
      `agents/${encodePathSegment(uuid)}/settings/${encodePathSegment(key)}?${new URLSearchParams({ brand })}`
    )
  }

  upsertSetting(uuid: string, brand: string, key: string, value: unknown) {
    return this.http.post<{ key: string; value: unknown }>(`agents/${encodePathSegment(uuid)}/settings`, { brand, key, value })
  }

  updateMeta(uuid: string, key: string, value: unknown) {
    return this.http.put<AgentPrivate>(`agents/${encodePathSegment(uuid)}/meta/${encodePathSegment(key)}`, { value })
  }

  cloneVoice(uuid: string, name: string, samples: File[], description?: string) {
    const formData = new FormData()
    formData.append('name', name)
    if (description) formData.append('description', description)
    samples.forEach((sample) => formData.append('samples[]', sample, sample.name))
    return this.http.post<AgentPrivate>(`agents/${encodePathSegment(uuid)}/voice/clone`, formData, { isJson: false })
  }

  deleteVoice(uuid: string) {
    return this.http.delete<AgentPrivate>(`agents/${encodePathSegment(uuid)}/voice/clone`)
  }

  publish(uuid: string) {
    return this.http.post<AgentPrivate>(`agents/${encodePathSegment(uuid)}/publish`, {})
  }

  unpublish(uuid: string) {
    return this.http.delete<AgentPrivate>(`agents/${encodePathSegment(uuid)}/publish`)
  }

  moveToTeam(uuid: string, teamSlug: string) {
    return this.http.put<AgentPrivate>(`agents/${encodePathSegment(uuid)}/team`, { teamSlug })
  }

  getActions(uuid: string, page: number = 1) {
    return this.http.get<AgentActionHistoryEntry[]>(`agents/${encodePathSegment(uuid)}/actions?page=${page}`)
  }

  provisionPhone(uuid: string) {
    return this.http.post<AgentPrivate>(`integrations/${encodePathSegment(uuid)}/phone/provision`)
  }

  execute(
    agentUuid: string,
    payload: { sender: string; room: string; message: string; audio?: File; media?: Media[]; ghost?: boolean; context?: Record<string, unknown> },
    options?: { team?: string }
  ) {
    const { audio, media, ghost, context } = payload
    const mediaIds = media?.map((m) => m.id)
    const requestOptions = options?.team ? { headers: { 'X-Team': options.team } } : undefined

    if (audio) {
      const formData = new FormData()
      formData.append('audio', audio, audio.name)
      formData.append('sender', payload.sender)
      formData.append('room', payload.room)
      formData.append('message', payload.message)
      if (mediaIds) formData.append('media', JSON.stringify(mediaIds))
      formData.append('preferences[ghost]', ghost ? '1' : '0')
      if (context) {
        Object.entries(context).forEach(([key, value]) => {
          if (Array.isArray(value)) {
            value.forEach((v) => formData.append(`context[${key}][]`, String(v)))
          } else if (value != null) {
            formData.append(`context[${key}]`, String(value))
          }
        })
      }
      return this.http.post(`agents/${encodePathSegment(agentUuid)}/execute`, formData, { isJson: false, ...requestOptions })
    }
    return this.http.post(
      `agents/${encodePathSegment(agentUuid)}/execute`,
      { sender: payload.sender, room: payload.room, message: payload.message, media: mediaIds, context, preferences: { ghost: ghost ?? false } },
      requestOptions
    )
  }

  actionCallback(agent: string, room: string, action: string, result: { success: boolean; output?: string; error?: string; meta?: Record<string, any> }) {
    return this.http.post(`agents/${encodePathSegment(agent)}/action-callback`, { room, action, result })
  }

  listTrustedActions(uuid: string) {
    return this.http.get<{ rules: AgentTrustedActionRule[] }>(`agents/${encodePathSegment(uuid)}/trusted-actions`)
  }

  removeTrustedAction(uuid: string, ruleId: string) {
    return this.http.delete<{ rules: AgentTrustedActionRule[] }>(`agents/${encodePathSegment(uuid)}/trusted-actions/${encodePathSegment(ruleId)}`)
  }

  listTeams(uuid: string) {
    return this.http.get<AgentTeam[]>(`agents/${encodePathSegment(uuid)}/teams`)
  }

  grantTeam(uuid: string, team: string, role: UserRole) {
    return this.http.post<AgentTeam>(`agents/${encodePathSegment(uuid)}/teams`, { team, role })
  }

  revokeTeam(uuid: string, team: string) {
    return this.http.delete(`agents/${encodePathSegment(uuid)}/teams/${encodePathSegment(team)}`)
  }
}
