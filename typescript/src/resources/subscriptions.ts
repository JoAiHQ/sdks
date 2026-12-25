import type { HashidInput, IHttpService } from '@joai/core'
import type { Subscription, TeamSubscriptionStats } from '@joai/core'

export class SubscriptionsResource {
  constructor(private readonly http: IHttpService) {}

  list(team?: string, filters: { shop?: string } = {}) {
    const url = filters.shop ? `subscriptions?shop=${encodeURIComponent(filters.shop)}` : 'subscriptions'
    return team
      ? this.http.get<Subscription[]>(url, { headers: { 'X-Team': team } })
      : this.http.get<Subscription[]>(url)
  }

  stats(team: string) {
    return this.http.get<TeamSubscriptionStats>(`subscriptions/stats?team=${encodeURIComponent(team)}`, {
      headers: { 'X-Team': team },
    })
  }

  get(id: string) {
    return this.http.get<Subscription>(`subscriptions/${id}`)
  }

  cancel(id: string, team: string) {
    return this.http.post<Subscription>(`subscriptions/${id}/cancel`, undefined, { headers: { 'X-Team': team } })
  }

  resume(id: string, team: string) {
    return this.http.post<Subscription>(`subscriptions/${id}/resume`, undefined, { headers: { 'X-Team': team } })
  }

  updateDelivery(id: string, data: {
    fulfillmentMethod: 'shipping' | 'pickup'
    shippingAddressId?: string | null
    shippingRateId?: HashidInput | null
    fulfillmentLocationId?: string | null
  }) {
    return this.http.patch<Subscription>(`subscriptions/${id}/delivery`, data)
  }

  skip(id: string) {
    return this.http.post<Subscription>(`subscriptions/${id}/skip`)
  }

  pause(id: string) {
    return this.http.post<Subscription>(`subscriptions/${id}/pause`)
  }

  resumeDelivery(id: string) {
    return this.http.post<Subscription>(`subscriptions/${id}/resume-delivery`)
  }

  cancelPlan(team: string) {
    return this.http.post<void>('billing/plans/cancel', { team })
  }

  resumePlan(team: string) {
    return this.http.post<void>('billing/plans/resume', { team })
  }
}
