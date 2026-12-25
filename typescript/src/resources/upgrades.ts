import type { IHttpService, Upgrade, UpgradeStatus } from '@joai/core'

export class UpgradesResource {
  constructor(private readonly http: IHttpService) {}

  listPendingByTeam(teamSlug: string) {
    return this.http.get<Upgrade[]>(`teams/${teamSlug}/upgrades/pending`)
  }

  listPendingByAgent(agentId: string, entityType?: string, status?: UpgradeStatus) {
    const params = new URLSearchParams()
    if (entityType) params.set('entityType', entityType)
    if (status) params.set('status', status)
    const query = params.toString()
    return this.http.get<Upgrade[]>(`agents/${agentId}/upgrades${query ? `?${query}` : ''}`)
  }

  get(agentId: string, upgradeId: string) {
    return this.http.get<Upgrade>(`agents/${agentId}/upgrades/${upgradeId}`)
  }

  accept(agentId: string, upgradeId: string) {
    return this.http.post<Upgrade>(`agents/${agentId}/upgrades/${upgradeId}/accept`)
  }

  reject(agentId: string, upgradeId: string) {
    return this.http.post<Upgrade>(`agents/${agentId}/upgrades/${upgradeId}/reject`)
  }

  propose(agentId: string, entityType: 'character' | 'skill', proposedContent: string, reason?: string | null, entityId?: string | null) {
    return this.http.post<Upgrade>(`agents/${agentId}/upgrades`, {
      entityType,
      entityId: entityId || null,
      proposedContent,
      reason: reason || null,
    })
  }
}
