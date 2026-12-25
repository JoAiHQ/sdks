import type { PaymentProvider } from '@joai/core'
import { firstValidationMessage, isCompleteAddressInput } from '@joai/core'
import type {
  AddressInput,
  CheckoutSnapshot,
  CheckoutSnapshotRequest,
  FulfillmentMethod,
  GuestBuyer,
  IAppResponse,
  Order,
  ShippingRate,
} from '@joai/core'
import type { GuestCheckoutDraft } from './guest.ts'

export type GuestCheckoutCartItem = {
  id: string
  type: 'product' | 'service' | 'coupon'
  quantity: number
}

export type GuestCheckoutState<TCart = GuestCheckoutCartItem[]> = GuestCheckoutDraft<TCart> & {
  identity: GuestBuyer
  address: AddressInput
}

export type GuestCheckoutErrorCode =
  | 'empty_cart'
  | 'missing_identity'
  | 'missing_pickup_phone'
  | 'missing_scheduled_at'
  | 'incomplete_shipping_address'
  | 'pickup_unavailable'
  | 'missing_shipping_rate'
  | 'rates_failed'
  | 'snapshot_failed'
  | 'review_required'
  | 'terms_required'
  | 'review_expired'
  | 'order_failed'
  | 'payment_failed'

export class GuestCheckoutError extends Error {
  constructor(public readonly code: GuestCheckoutErrorCode) {
    super(code)
    this.name = 'GuestCheckoutError'
  }
}

export type GuestCheckoutClient = {
  commerce: {
    checkout: {
      shippingRates(
        team: string,
        data: {
          address: { country: string; zipCode?: string }
          items: GuestCheckoutCartItem[]
        }
      ): Promise<IAppResponse<ShippingRate[]>>
      snapshot(team: string, data: CheckoutSnapshotRequest): Promise<IAppResponse<CheckoutSnapshot>>
    }
  }
  orders: {
    create(data: {
      team: string
      snapshotId?: string
      snapshotAccessToken?: string
      guest?: GuestBuyer
      idempotencyKey?: string
      notes?: string
      scheduledAt?: string
      serviceSlug?: string
      sendConfirmation?: boolean
    }): Promise<IAppResponse<Order>>
    pay(id: string, provider?: PaymentProvider, accessToken?: string): Promise<IAppResponse<{ url: string }>>
  }
}

export type CreateEmptyGuestCheckoutOptions = {
  country?: string
  fulfillmentMethod?: FulfillmentMethod
}

export const createEmptyGuestCheckoutState = <TCart = GuestCheckoutCartItem[]>(
  options: CreateEmptyGuestCheckoutOptions = {}
): GuestCheckoutState<TCart> => ({
  cart: [] as TCart,
  identity: { name: '', email: '', phone: '' },
  fulfillmentMethod: options.fulfillmentMethod ?? 'shipping',
  address: {
    name: '',
    addressOne: '',
    city: '',
    zipCode: '',
    country: options.country ?? 'AT',
    phone: '',
  },
  shippingRateId: null,
  fulfillmentLocationId: null,
  couponCode: null,
  scheduledAt: null,
  serviceSlug: null,
})

export const toGuestCheckoutDraft = <TCart>(state: GuestCheckoutState<TCart>): GuestCheckoutDraft<TCart> => ({
  cart: state.cart,
  fulfillmentMethod: state.fulfillmentMethod,
  shippingRateId: state.shippingRateId,
  fulfillmentLocationId: state.fulfillmentLocationId,
  couponCode: state.couponCode ?? null,
  scheduledAt: state.scheduledAt ?? null,
  serviceSlug: state.serviceSlug ?? null,
})

export const assertGuestCheckoutReady = (state: GuestCheckoutState, pickupLocationIds: string[] = []): void => {
  if (!state.cart.length) {
    throw new GuestCheckoutError('empty_cart')
  }
  if (!state.identity.name.trim() || !state.identity.email.trim()) {
    throw new GuestCheckoutError('missing_identity')
  }
  if (state.fulfillmentMethod === 'pickup' && !state.identity.phone?.trim()) {
    throw new GuestCheckoutError('missing_pickup_phone')
  }

  const address = { ...state.address, name: state.identity.name }
  if (state.fulfillmentMethod === 'shipping' && !isCompleteAddressInput(address)) {
    throw new GuestCheckoutError('incomplete_shipping_address')
  }
  if (state.fulfillmentMethod === 'pickup' && !state.fulfillmentLocationId && !pickupLocationIds[0]) {
    throw new GuestCheckoutError('pickup_unavailable')
  }
}

export const assertGuestPickupSlotReady = (state: GuestCheckoutState): void => {
  if (state.fulfillmentMethod === 'pickup' && !state.scheduledAt?.trim()) {
    throw new GuestCheckoutError('missing_scheduled_at')
  }
}

export const buildGuestCheckoutSnapshotRequest = (
  state: GuestCheckoutState,
  options: {
    shippingRates?: ShippingRate[]
    pickupLocationIds?: string[]
  } = {}
): CheckoutSnapshotRequest => {
  assertGuestCheckoutReady(state, options.pickupLocationIds ?? [])

  const items = state.cart.map(({ id, type, quantity }) => ({ id, type, quantity }))
  const address = { ...state.address, name: state.identity.name }

  if (state.fulfillmentMethod === 'shipping') {
    const rates = options.shippingRates ?? []
    const rate = state.shippingRateId == null ? rates[0] : rates.find((item) => item.id === state.shippingRateId)
    if (!rate) {
      throw new GuestCheckoutError('missing_shipping_rate')
    }

    return {
      fulfillmentMethod: 'shipping',
      items,
      billingAddress: { ...address, type: 'billing' },
      shippingAddress: { ...address, type: 'shipping' },
      shippingRateId: rate.id,
      couponCode: state.couponCode?.trim() || undefined,
    }
  }

  return {
    fulfillmentMethod: 'pickup',
    items,
    fulfillmentLocationId: state.fulfillmentLocationId || options.pickupLocationIds?.[0] || null,
    couponCode: state.couponCode?.trim() || undefined,
  }
}

export type GuestCheckoutSnapshotResult = {
  snapshot: CheckoutSnapshot & { accessToken: string }
  shippingRates: ShippingRate[]
  shippingRateId: string | null
}

export async function createGuestCheckoutSnapshot(options: {
  client: GuestCheckoutClient
  team: string
  state: GuestCheckoutState
  pickupLocationIds?: string[]
  shippingRates?: ShippingRate[]
}): Promise<GuestCheckoutSnapshotResult> {
  const { client, team, state } = options
  const items = state.cart.map(({ id, type, quantity }) => ({ id, type, quantity }))
  let shippingRates = options.shippingRates ?? []

  if (state.fulfillmentMethod === 'shipping' && !options.shippingRates) {
    const address = { ...state.address, name: state.identity.name }
    const ratesResponse = await client.commerce.checkout.shippingRates(team, {
      address: { country: address.country, zipCode: address.zipCode },
      items,
    })
    if (!ratesResponse.ok || !Array.isArray(ratesResponse.data)) {
      throw new GuestCheckoutError('rates_failed')
    }
    shippingRates = ratesResponse.data
  }

  const snapshotRequest = buildGuestCheckoutSnapshotRequest(state, {
    shippingRates,
    pickupLocationIds: options.pickupLocationIds,
  })

  const snapshot = await client.commerce.checkout.snapshot(team, snapshotRequest)
  if (!snapshot.ok || !snapshot.data?.id || !snapshot.data.accessToken) {
    throw new GuestCheckoutError('snapshot_failed')
  }

  return {
    snapshot: { ...snapshot.data, accessToken: snapshot.data.accessToken },
    shippingRates,
    shippingRateId: typeof snapshotRequest.shippingRateId === 'string' ? snapshotRequest.shippingRateId : null,
  }
}

export type PlaceGuestCheckoutOrderResult = {
  order: Order
  accessToken: string | null
  /** Payment provider redirect URL from `orders.pay`. Never the JoAi thank-you page. */
  paymentUrl: string | null
}

/**
 * Places a guest order from a checkout snapshot and optionally starts payment.
 *
 * The client must already carry team context (e.g. `createClient({ team })` → `X-Team`).
 * Body `team` alone is not enough for `orders.create`.
 *
 * When `pay` is enabled (default), `paymentUrl` is only set from a successful `orders.pay`
 * response. `order.paymentUrl` from create is the JoAi thank-you URL and must not be used
 * as a gateway redirect. After payment, the thank-you page redirects to the team's shop
 * site URL when one is configured (`sites.type = shop`).
 */
export async function placeGuestCheckoutOrder(options: {
  client: GuestCheckoutClient
  team: string
  snapshot: Pick<CheckoutSnapshot, 'id' | 'expiresAt'> & { accessToken: string }
  guest: GuestBuyer
  acceptedTerms?: boolean
  notes?: string
  scheduledAt?: string
  serviceSlug?: string
  idempotencyKey?: string
  pay?: boolean
}): Promise<PlaceGuestCheckoutOrderResult> {
  if (!options.acceptedTerms) {
    throw new GuestCheckoutError('terms_required')
  }
  const expiresAt = new Date(options.snapshot.expiresAt).getTime()
  if (!Number.isFinite(expiresAt) || expiresAt <= Date.now()) {
    throw new GuestCheckoutError('review_expired')
  }

  const order = await options.client.orders.create({
    team: options.team,
    snapshotId: options.snapshot.id,
    snapshotAccessToken: options.snapshot.accessToken,
    guest: options.guest,
    idempotencyKey: options.idempotencyKey ?? crypto.randomUUID(),
    notes: options.notes,
    scheduledAt: options.scheduledAt,
    serviceSlug: options.serviceSlug,
    sendConfirmation: true,
  })

  if (!order.ok || !order.data?.id) {
    const validationMessage = firstValidationMessage(order.errors)
    if (validationMessage) throw new Error(validationMessage)
    throw new GuestCheckoutError('order_failed')
  }

  const accessToken = typeof order.meta?.orderAccessToken === 'string' ? order.meta.orderAccessToken : null

  if (options.pay === false) {
    return { order: order.data, accessToken, paymentUrl: null }
  }

  // A fully discounted order is settled at creation — there is no gateway to open.
  if (order.data.status !== 'pending') {
    return { order: order.data, accessToken, paymentUrl: null }
  }

  if (!accessToken) {
    throw new GuestCheckoutError('payment_failed')
  }

  const payment = await options.client.orders.pay(order.data.id, undefined, accessToken)
  if (!payment.ok || !payment.data?.url) {
    // Order exists; return the token so the shop can retry pay without treating the
    // JoAi thank-you `order.paymentUrl` as a gateway redirect.
    return { order: order.data, accessToken, paymentUrl: null }
  }

  return { order: order.data, accessToken, paymentUrl: payment.data.url }
}

export const isGuestCheckoutError = (error: unknown): error is GuestCheckoutError => {
  if (error instanceof GuestCheckoutError) {
    return true
  }
  return (
    typeof error === 'object' &&
    error !== null &&
    (error as { name?: unknown }).name === 'GuestCheckoutError' &&
    typeof (error as { code?: unknown }).code === 'string'
  )
}
