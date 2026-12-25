import type { IHttpService, Order, OrderStatus, PaymentAccount, PaymentAccountOnboarding, PaymentProvider, PickupPaymentMethod, Plan, Product, PurchaseResult, TeamOrderStats, TeamPrivate, TerminalConnectionToken, TerminalPaymentIntent } from '@joai/core'

type IapReceipt = {
  productId: string
  receipt: string
  platform: 'ios' | 'android'
}

const orderAccessHeaders = (accessToken?: string) => accessToken ? { headers: { 'X-Order-Access-Token': accessToken } } : undefined

export class BillingResource {
  constructor(private readonly http: IHttpService) {}

  plans(type: 'current' | 'all' = 'current') {
    return this.http.get<Plan[]>(`billing/plans?type=${type}`)
  }

  checkoutProduct(id: string) {
    return this.http.get<Product>(`products/${id}`)
  }

  orders(
    team: TeamPrivate | null,
    page = 1,
    filters: {
      contactId?: string
      couponId?: string
      search?: string
      status?: OrderStatus[]
      approvalState?: 'awaiting_confirmation' | 'awaiting_payment'
    } = {},
    perPage = 10,
  ) {
    let params = `orders?scope=${team ? 'team' : 'mine'}&page=${page}&perPage=${perPage}`
    if (filters.contactId) params += `&contactId=${encodeURIComponent(filters.contactId)}`
    if (filters.couponId) params += `&couponId=${encodeURIComponent(filters.couponId)}`
    if (filters.search) params += `&search=${encodeURIComponent(filters.search)}`
    if (filters.status?.length) params += `&status=${encodeURIComponent(filters.status.join(','))}`
    if (filters.approvalState) params += `&approvalState=${encodeURIComponent(filters.approvalState)}`
    return this.http.get<Order[]>(params, team ? { headers: { 'X-Team': team.slug } } : undefined)
  }

  orderStats(team: string) {
    return this.http.get<TeamOrderStats>(`orders/stats?team=${encodeURIComponent(team)}`, {
      headers: { 'X-Team': team },
    })
  }

  payOrder(id: string, provider?: PaymentProvider, accessToken?: string, expectedRevision?: number) {
    return this.http.post<{ url: string }>(
      `orders/${id}/pay`,
      {
        ...(provider ? { provider } : {}),
        ...(expectedRevision !== undefined ? { expectedRevision } : {}),
      },
      orderAccessHeaders(accessToken),
    )
  }

  checkout(input: {
    team: string
    provider: PaymentProvider
    sku: string
    quantity?: number
    fresh?: boolean
  }) {
    const { team, ...payload } = input

    return this.http.post<{ url: string }>('billing/checkout', payload, {
      headers: { 'X-Team': team },
    })
  }

  completePickupOrder(id: string, paymentMethod?: PickupPaymentMethod) {
    return this.http.post<Order>(`orders/${id}/pickup/complete`, paymentMethod ? { paymentMethod } : {})
  }

  deleteOrder(id: string) {
    return this.http.delete<void>(`orders/${id}`)
  }

  paymentAccount(team: string, provider: PaymentProvider) {
    return this.http.get<PaymentAccount>(`payment-accounts/${provider}`, { headers: { 'X-Team': team } })
  }

  createPaymentAccountOnboarding(team: string, provider: PaymentProvider) {
    return this.http.post<PaymentAccountOnboarding>(`payment-accounts/${provider}/onboarding`, undefined, { headers: { 'X-Team': team } })
  }

  disconnectPaymentAccount(team: string, provider: PaymentProvider) {
    return this.http.delete<{ disconnected: boolean }>(`payment-accounts/${provider}`, { headers: { 'X-Team': team } })
  }

  updatePaymentAccount(team: string, provider: PaymentProvider, input: { providerAccountId: string, chargesEnabled?: boolean, payoutsEnabled?: boolean, detailsSubmitted?: boolean, requirements?: string[] }) {
    return this.http.put<PaymentAccount>(`payment-accounts/${provider}`, input, { headers: { 'X-Team': team } })
  }

  createTerminalConnectionToken(team: string, provider: PaymentProvider) {
    return this.http.post<TerminalConnectionToken>(`payment-accounts/${provider}/terminal/connection-token`, undefined, { headers: { 'X-Team': team } })
  }

  createTerminalPaymentIntent(orderId: string, provider: PaymentProvider) {
    return this.http.post<TerminalPaymentIntent>(`orders/${orderId}/terminal/${provider}/payment-intent`)
  }

  captureTerminalPaymentIntent(orderId: string, provider: PaymentProvider, paymentIntentId: string) {
    return this.http.post<void>(`orders/${orderId}/terminal/${provider}/capture`, { paymentIntentId })
  }

  cancelTerminalPaymentIntent(orderId: string, provider: PaymentProvider, paymentIntentId: string) {
    return this.http.post<void>(`orders/${orderId}/terminal/${provider}/cancel`, { paymentIntentId })
  }

  cancelSubscription(teamSlug: string) {
    return this.http.post<void>('billing/plans/cancel', { team: teamSlug })
  }

  resumeSubscription(teamSlug: string) {
    return this.http.post<void>('billing/plans/resume', { team: teamSlug })
  }

  verifyIap(receipt: IapReceipt, team: string, meta?: Record<string, string>) {
    if (receipt.platform === 'ios') {
      return this.http.post<PurchaseResult>('billing/gateways/apple/validate-receipt', {
        receipt_data: receipt.receipt,
        team,
        ...meta,
      })
    }

    return this.http.post<PurchaseResult>('billing/gateways/google/validate-receipt', {
      product_id: receipt.productId,
      purchase_token: receipt.receipt,
      team,
      ...meta,
    })
  }
}
