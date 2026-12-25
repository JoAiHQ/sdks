import type { CommissionAgreement, IHttpService, StoreData, StoreItem, StorePriceTier, StorePurchaseResult, TeamEarning, TeamEarningsBalance, TeamPayout, TeamPayoutAddress } from '@joai/core'

export class StoreResource {
  constructor(private readonly http: IHttpService) {}

  async get(locale = 'en'): Promise<StoreData> {
    const res = await this.http.get<Omit<StoreData, 'items'>>(`billing/catalog?locale=${locale}`)
    if (!res.ok || !res.data) {
      return { blueprints: [], skills: [], flows: [], creators: [], agents: [], forms: [], items: [] }
    }

    const { blueprints = [], skills = [], flows = [], creators = [], agents = [], forms = [] } = res.data
    const items: StoreItem[] = [
      ...agents.map((item): StoreItem => ({ type: 'agent', item })),
      ...blueprints.map((item): StoreItem => ({ type: 'blueprint', item })),
      ...flows.map((item): StoreItem => ({ type: 'flow', item })),
      ...skills.map((item): StoreItem => ({ type: 'skill', item })),
      ...forms.map((item): StoreItem => ({ type: 'form', item })),
    ]

    return { blueprints, skills, flows, creators, agents, forms, items }
  }

  earnings(teamSlug: string, page = 1) {
    return this.http.get<TeamEarning[]>(`earnings?team=${teamSlug}&page=${page}`)
  }

  earningsBalance(teamSlug: string) {
    return this.http.get<TeamEarningsBalance>(`earnings/balance?team=${teamSlug}`)
  }

  payouts(teamSlug: string, page = 1) {
    return this.http.get<TeamPayout[]>(`payouts?team=${teamSlug}&page=${page}`)
  }

  requestPayout(teamSlug: string) {
    return this.http.post<TeamPayout>('payouts', { team: teamSlug })
  }

  payoutAddress(teamSlug: string) {
    return this.http.get<TeamPayoutAddress>(`payouts/payout-address?team=${teamSlug}`)
  }

  updatePayoutAddress(teamSlug: string, address: string, chain?: string) {
    return this.http.put<void>('payouts/payout-address', { team: teamSlug, payoutAddress: address, payoutChain: chain })
  }

  commissions(teamSlug: string) {
    return this.http.get<CommissionAgreement[]>(`billing/commissions?team=${encodeURIComponent(teamSlug)}`)
  }

  priceTiers() {
    return this.http.get<StorePriceTier[]>('billing/price-tiers')
  }

  purchase(entityType: string, entityId: string, paymentMethod = 'balance') {
    return this.http.post<StorePurchaseResult>('billing/purchase', { entityType, entityId, paymentMethod })
  }
}
