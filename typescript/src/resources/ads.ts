import type { IHttpService } from '@joai/core'
import type {
  AdAccount,
  AdAccountCreatePayload,
  AdAccountUpdatePayload,
  AdAction,
  AdAudience,
  AdAudienceCreatePayload,
  AdAudienceMemberInput,
  AdAudienceUpdatePayload,
  AdEvent,
  AdEventCreatePayload,
  AdCampaign,
  AdCampaignCreatePayload,
  AdCampaignUpdatePayload,
  AdConversionPayload,
  AdCreative,
  AdCreativeCreatePayload,
  AdCreativeUpdatePayload,
  AdExperiment,
  AdExperimentCreatePayload,
  AdExperimentUpdatePayload,
  AdOverview,
  AdPerformanceRow,
  AdPolicy,
  AdPlatform,
  AdPolicyUpdatePayload,
  AdProviderDefinition,
  AdRecommendation,
} from '@joai/core'

export class AdsResource {
  constructor(private readonly http: IHttpService) {}

  overview(params?: { from?: string; to?: string }) {
    return this.http.get<AdOverview>(`ads/overview${query(params)}`)
  }

  providers() {
    return this.http.get<AdProviderDefinition[]>('ads/providers')
  }

  startOAuth(platform: AdPlatform, returnOrigin?: string) {
    return this.http.post<{ url: string }>(`ads/oauth/${platform}/start`, returnOrigin ? { returnOrigin } : {})
  }

  accounts() {
    return this.http.get<AdAccount[]>('ads/accounts')
  }

  createAccount(payload: AdAccountCreatePayload) {
    return this.http.post<AdAccount>('ads/accounts', payload)
  }

  updateAccount(id: string, payload: AdAccountUpdatePayload) {
    return this.http.patch<AdAccount>(`ads/accounts/${id}`, payload)
  }

  syncAccount(id: string, payload?: { from?: string; to?: string }) {
    return this.http.post<{ rows: number; from: string; to: string }>(`ads/accounts/${id}/sync`, payload ?? {})
  }

  policy() {
    return this.http.get<AdPolicy>('ads/policy')
  }

  updatePolicy(payload: AdPolicyUpdatePayload) {
    return this.http.put<AdPolicy>('ads/policy', payload)
  }

  campaigns(params?: { status?: string }) {
    return this.http.get<AdCampaign[]>(`ads/campaigns${query(params)}`)
  }

  campaign(id: string) {
    return this.http.get<AdCampaign>(`ads/campaigns/${id}`)
  }

  createCampaign(payload: AdCampaignCreatePayload) {
    return this.http.post<AdCampaign>('ads/campaigns', payload)
  }

  updateCampaign(id: string, payload: AdCampaignUpdatePayload) {
    return this.http.patch<AdCampaign>(`ads/campaigns/${id}`, payload)
  }

  creatives() {
    return this.http.get<AdCreative[]>('ads/creatives')
  }

  creative(id: string) {
    return this.http.get<AdCreative>(`ads/creatives/${id}`)
  }

  createCreative(payload: AdCreativeCreatePayload) {
    return this.http.post<AdCreative>('ads/creatives', payload)
  }

  updateCreative(id: string, payload: AdCreativeUpdatePayload) {
    return this.http.patch<AdCreative>(`ads/creatives/${id}`, payload)
  }

  experiments(params?: { campaignId?: string; status?: string }) {
    return this.http.get<AdExperiment[]>(`ads/experiments${query(params)}`)
  }

  experiment(id: string) {
    return this.http.get<AdExperiment>(`ads/experiments/${id}`)
  }

  createExperiment(payload: AdExperimentCreatePayload) {
    return this.http.post<AdExperiment>('ads/experiments', payload)
  }

  updateExperiment(id: string, payload: AdExperimentUpdatePayload) {
    return this.http.patch<AdExperiment>(`ads/experiments/${id}`, payload)
  }

  launchExperiment(id: string) {
    return this.http.post<AdExperiment>(`ads/experiments/${id}/launch`)
  }

  pauseExperiment(id: string, payload?: { reason?: string }) {
    return this.http.post<AdExperiment>(`ads/experiments/${id}/pause`, payload ?? {})
  }

  updateExperimentBudget(id: string, budgetCents: number) {
    return this.http.post<AdExperiment>(`ads/experiments/${id}/budget`, { budgetCents })
  }

  recommendations() {
    return this.http.get<AdRecommendation[]>('ads/recommendations')
  }

  performance(params?: { from?: string; to?: string; campaignId?: string }) {
    return this.http.get<AdPerformanceRow[]>(`ads/performance${query(params)}`)
  }

  actions(params?: { experimentId?: string; type?: string; status?: string }) {
    return this.http.get<AdAction[]>(`ads/actions${query(params)}`)
  }

  recordConversion(payload: AdConversionPayload) {
    return this.http.post('ads/conversions', payload)
  }

  audiences() {
    return this.http.get<AdAudience[]>('ads/audiences')
  }

  audience(id: string) {
    return this.http.get<AdAudience>(`ads/audiences/${id}`)
  }

  createAudience(payload: AdAudienceCreatePayload) {
    return this.http.post<AdAudience>('ads/audiences', payload)
  }

  updateAudience(id: string, payload: AdAudienceUpdatePayload) {
    return this.http.patch<AdAudience>(`ads/audiences/${id}`, payload)
  }

  deleteAudience(id: string) {
    return this.http.delete<{ deleted: boolean }>(`ads/audiences/${id}`)
  }

  syncAudience(id: string) {
    return this.http.post<AdAudience>(`ads/audiences/${id}/sync`)
  }

  addAudienceMembers(id: string, members: AdAudienceMemberInput[]) {
    return this.http.post<AdAudience>(`ads/audiences/${id}/members`, { members })
  }

  events(params?: { eventName?: string }) {
    return this.http.get<AdEvent[]>(`ads/events${query(params)}`)
  }

  recordEvent(payload: AdEventCreatePayload) {
    return this.http.post<AdEvent>('ads/events', payload)
  }
}

function query(params?: Record<string, string | undefined>): string {
  if (!params) return ''
  const search = new URLSearchParams()
  Object.entries(params).forEach(([key, value]) => {
    if (value) search.set(key, value)
  })
  const qs = search.toString()
  return qs ? `?${qs}` : ''
}
