import type {
  Fulfillment,
  FulfillmentItemLot,
  IHttpService,
  OrderFulfillmentLots,
  ShippingCarrierOption,
} from '@joai/core'

export type FulfillmentLineInput = {
  orderItemId: string
  quantity: number
  lots?: FulfillmentItemLot[]
}

export type FulfillmentUpdateInput = {
  status?: Fulfillment['status']
  carrierCode?: string | null
  trackingNumber?: string | null
  items?: FulfillmentLineInput[]
}

export class FulfillmentsResource {
  constructor(private readonly http: IHttpService) {}

  list(orderId: string) {
    return this.http.get<Fulfillment[]>(`orders/${orderId}/fulfillments`)
  }

  lots(orderId: string, fulfillmentId?: string) {
    const query = fulfillmentId ? `?${new URLSearchParams({ fulfillmentId })}` : ''
    return this.http.get<OrderFulfillmentLots[]>(`orders/${orderId}/fulfillment-lots${query}`)
  }

  carriers() {
    return this.http.get<ShippingCarrierOption[]>('shipping-carriers')
  }

  create(orderId: string, data: {
    items: FulfillmentLineInput[]
    carrierCode?: string
    trackingNumber?: string
    status?: Fulfillment['status']
  }) {
    return this.http.post<Fulfillment>(`orders/${orderId}/fulfillments`, data)
  }

  update(orderId: string, fulfillmentId: string, data: FulfillmentUpdateInput | Fulfillment['status']) {
    const body: FulfillmentUpdateInput = typeof data === 'string' ? { status: data } : data
    return this.http.patch<Fulfillment>(`orders/${orderId}/fulfillments/${fulfillmentId}`, body)
  }
}
