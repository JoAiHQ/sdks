import type { AddressInput, AdTrackingPayload, CheckoutSnapshotRequest, FulfillmentLocation, GuestBuyer, IHttpService, Order, ShippingRate } from '@joai/core'

export type { GuestBuyer }

const checkoutRequest = { withCartToken: true }

export type PlaceCheckoutOrderRequest = CheckoutSnapshotRequest & {
  guest?: GuestBuyer
  notes?: string
  scheduledAt?: string
  serviceSlug?: string
  idempotencyKey?: string
  saveAddresses?: boolean
  sendConfirmation?: boolean
  adTracking?: AdTrackingPayload
}

export class CheckoutResource {
  constructor(private readonly http: IHttpService) {}

  validateCoupon(team: string, data: {
    couponCode: string
    items: CheckoutSnapshotRequest['items']
  }) {
    return this.http.post<{ code: string; discount: number; eligibleSubtotal: number }>(
      `shops/${encodeURIComponent(team)}/checkout/coupon`,
      data,
      checkoutRequest,
    )
  }

  snapshot(team: string, data: CheckoutSnapshotRequest) {
    return this.http.post<import('@joai/core').CheckoutSnapshot>(`shops/${encodeURIComponent(team)}/checkout/snapshots`, data, checkoutRequest)
  }

  preview(team: string, data: CheckoutSnapshotRequest) {
    return this.http.post<{ totals: import('@joai/core').CheckoutSnapshot['totals'] }>(
      `shops/${encodeURIComponent(team)}/checkout/preview`,
      data,
      checkoutRequest,
    )
  }

  placeOrder(team: string, data: PlaceCheckoutOrderRequest) {
    return this.http.post<Order>(`shops/${encodeURIComponent(team)}/checkout/orders`, data, checkoutRequest)
  }

  locations(team: string) {
    return this.http.get<FulfillmentLocation[]>(`shops/${encodeURIComponent(team)}/checkout/fulfillment-locations`)
  }

  shippingCountries(team: string) {
    return this.http.get<string[]>(`shops/${encodeURIComponent(team)}/checkout/shipping-countries`)
  }

  shippingRates(team: string, data: {
    address: { country: string; zipCode?: string }
    items: CheckoutSnapshotRequest['items']
  }) {
    return this.http.post<ShippingRate[]>(`shops/${encodeURIComponent(team)}/checkout/shipping-rates`, data, checkoutRequest)
  }
}
