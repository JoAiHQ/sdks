import type {
  AddressInput,
  IHttpService,
  Order,
  OrderType,
  OrderContext,
  OrderPriceMode,
  OrderStatus,
  Configuration,
  PaymentProvider,
  FulfillmentMethod,
  HashidInput,
} from '@joai/core'
import type { OrderPaymentMilestone, ProposalPaymentMilestoneInput } from './payment-milestones.ts'

const orderAccessHeaders = (accessToken?: string) => (accessToken ? { headers: { 'X-Order-Access-Token': accessToken } } : undefined)

export type OrderWithPaymentMilestones = Order & {
  paymentMilestones?: OrderPaymentMilestone[]
}

export class OrdersResource {
  constructor(private readonly http: IHttpService) {}

  list(
    filters: {
      team?: string
      page?: number
      perPage?: number
      scope?: 'mine' | 'team'
      contactId?: string
      couponId?: string
      search?: string
      status?: OrderStatus[]
      approvalState?: 'awaiting_confirmation' | 'awaiting_payment'
    } = {}
  ) {
    const params = new URLSearchParams({
      scope: filters.scope ?? 'mine',
      page: String(filters.page ?? 1),
      perPage: String(filters.perPage ?? 10),
    })
    if (filters.team) params.set('team', filters.team)
    if (filters.contactId) params.set('contactId', filters.contactId)
    if (filters.couponId) params.set('couponId', filters.couponId)
    if (filters.search) params.set('search', filters.search)
    if (filters.status?.length) params.set('status', filters.status.join(','))
    if (filters.approvalState) params.set('approvalState', filters.approvalState)

    return this.http.get<OrderWithPaymentMilestones[]>(
      `orders?${params}`,
      filters.scope === 'team' && filters.team ? { headers: { 'X-Team': filters.team } } : undefined
    )
  }

  get(id: string, accessToken?: string) {
    return this.http.get<OrderWithPaymentMilestones>(`orders/${id}`, orderAccessHeaders(accessToken))
  }

  create(data: {
    contactId?: string
    invoiceContactId?: string
    notes?: string
    team: string
    fresh?: boolean
    source?: 'kiosk'
    context?: OrderContext
    linkVariationId?: string
    priceMode?: OrderPriceMode
    type?: OrderType
    sendConfirmation?: boolean
    invoiceDate?: string
    serviceDate?: string
    items?: {
      id?: string
      type: 'product' | 'service' | 'coupon' | 'custom'
      quantity: number
      name?: string
      unitPrice?: number
      taxClassId?: string | null
      configuration?: Configuration
    }[]
    fulfillmentMethod?: FulfillmentMethod
    snapshotId?: string
    snapshotAccessToken?: string
    billingAddressId?: string
    shippingAddressId?: string
    billingAddress?: AddressInput
    shippingAddress?: AddressInput
    shippingRateId?: HashidInput
    fulfillmentLocationId?: string
    idempotencyKey?: string
    guest?: { name: string; email: string; phone?: string }
    scheduledAt?: string
    serviceSlug?: string
    couponCode?: string
  }) {
    return this.http.post<OrderWithPaymentMilestones>('orders', data, { headers: { 'X-Team': data.team } })
  }

  update(
    id: string,
    data: {
      status?: OrderStatus
      date?: string
      serviceDate?: string
      type?: OrderType
      invoiceContactId?: string | null
      priceMode?: OrderPriceMode
      cancelReason?: string | null
    }
  ) {
    return this.http.put<OrderWithPaymentMilestones>(`orders/${id}`, data)
  }

  convertToOrder(id: string) {
    return this.update(id, { type: 'order' })
  }

  delete(id: string) {
    return this.http.delete<void>(`orders/${id}`)
  }

  pay(id: string, provider?: PaymentProvider, accessToken?: string, expectedRevision?: number) {
    return this.http.post<{ url: string }>(
      `orders/${id}/pay`,
      {
        ...(provider ? { provider } : {}),
        ...(expectedRevision !== undefined ? { expectedRevision } : {}),
      },
      orderAccessHeaders(accessToken)
    )
  }

  previewApproval(id: string, items: Array<{ orderItemId?: string; variationId?: string; quantity: number }>) {
    return this.http.post<{
      items: Array<{
        orderItemId: string
        variationId: string | null
        name: string
        quantity: number
        unitPrice: number
        taxRate: number | null
      }>
      subtotal: number
      discount: number
      shippingFee: number
      taxBreakdown: Array<{ rate: number; name: string | null; net: number; tax: number }>
      total: number
    }>(`orders/${id}/approval-preview`, { items })
  }

  approve(id: string, items?: Array<{ orderItemId?: string; variationId?: string; quantity: number }>) {
    return this.http.post<OrderWithPaymentMilestones>(`orders/${id}/approve`, { items: items ?? [] })
  }

  updateItems(id: string, items: Array<{ orderItemId?: string; variationId?: string; quantity: number }>, accessToken?: string) {
    return this.http.put<OrderWithPaymentMilestones>(`orders/${id}/items`, { items }, orderAccessHeaders(accessToken))
  }

  cancel(id: string, accessToken?: string) {
    return this.http.post<OrderWithPaymentMilestones>(`orders/${id}/cancel`, {}, orderAccessHeaders(accessToken))
  }

  triggerPaymentMilestone(orderId: string, milestoneId: string) {
    return this.http.post<OrderWithPaymentMilestones>(`orders/${orderId}/payment-milestones/${milestoneId}/trigger`, {})
  }

  updatePaymentSchedule(orderId: string, paymentMilestones: ProposalPaymentMilestoneInput[]) {
    return this.http.put<OrderWithPaymentMilestones>(`orders/${orderId}/payment-milestones`, { paymentMilestones })
  }

  reorder(id: string, accessToken?: string) {
    return this.http.post<{
      added: Array<{ id: string; name: string; quantity: number }>
      skipped: Array<{ name: string; reason: string }>
    }>(`orders/${id}/reorder`, {}, { ...orderAccessHeaders(accessToken), withCartToken: true })
  }

  notify(id: string, type = 'confirmation', agentId?: string) {
    return this.http.post<{ message: string }>(`orders/${id}/notify`, {
      type,
      ...(agentId ? { agentId } : {}),
    })
  }
}
