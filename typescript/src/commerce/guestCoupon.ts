import { cartLineTotal, cartPayableTotal, validationMessageFor, type CartLine, type IAppResponse } from '@joai/core'
import type { GuestCheckoutCartItem } from './guestCheckout.ts'

export type GuestCouponPreview = {
  code: string
  discount: number
  eligibleSubtotal: number
}

export type GuestCouponErrorCode = 'empty_code' | 'empty_cart' | 'invalid' | 'not_applicable'

export class GuestCouponError extends Error {
  constructor(
    public readonly code: GuestCouponErrorCode,
    /** Localized API message when present. */
    public readonly serverMessage?: string,
  ) {
    super(serverMessage ?? code)
    this.name = 'GuestCouponError'
  }
}

export type GuestCouponClient = {
  commerce: {
    checkout: {
      validateCoupon(
        team: string,
        data: { couponCode: string; items: GuestCheckoutCartItem[] },
      ): Promise<IAppResponse<GuestCouponPreview>>
    }
  }
}

/** First `couponCode` validation message from an API error payload. */
export const guestCouponMessageFromErrors = (errors: unknown): string | undefined =>
  validationMessageFor(errors, 'couponCode')


export const isGuestCouponError = (error: unknown): error is GuestCouponError => {
  if (error instanceof GuestCouponError) return true
  return (
    typeof error === 'object' &&
    error !== null &&
    (error as { name?: unknown }).name === 'GuestCouponError' &&
    typeof (error as { code?: unknown }).code === 'string'
  )
}

const toCheckoutItems = (items: GuestCheckoutCartItem[]) =>
  items.map(({ id, type, quantity }) => ({ id, type, quantity }))

export type GuestCartAmounts = {
  subtotal: number
  discount: number
  total: number
}

/**
 * Merchandise subtotal, coupon discount, and payable total (cents) for a guest cart.
 * Pass the validated preview (or null) so discount and total stay in sync.
 */
export const guestCartAmounts = <T extends CartLine>(
  cart: T[],
  preview?: GuestCouponPreview | null,
): GuestCartAmounts => {
  const subtotal = cartLineTotal(cart)
  const discount = Math.max(0, preview?.discount ?? 0)
  return { subtotal, discount, total: cartPayableTotal(cart, discount) }
}

/**
 * Validates a guest coupon against cart lines. Throws {@link GuestCouponError} when the
 * code is empty, the cart is empty, the API rejects it, or the preview discount is ≤ 0
 * (never treat a no-effect coupon as applied).
 */
export async function validateGuestCoupon(options: {
  client: GuestCouponClient
  team: string
  couponCode: string
  items: GuestCheckoutCartItem[]
}): Promise<GuestCouponPreview> {
  const code = options.couponCode.trim()
  if (!code) throw new GuestCouponError('empty_code')
  if (!options.items.length) throw new GuestCouponError('empty_cart')

  const response = await options.client.commerce.checkout.validateCoupon(options.team, {
    couponCode: code,
    items: toCheckoutItems(options.items),
  })

  if (!response.ok || !response.data?.code) {
    throw new GuestCouponError('invalid', guestCouponMessageFromErrors(response.errors))
  }

  if (response.data.discount <= 0) {
    throw new GuestCouponError('not_applicable', guestCouponMessageFromErrors(response.errors))
  }

  return response.data
}

export type RevalidateGuestCouponResult =
  | { status: 'none' }
  | { status: 'applied'; preview: GuestCouponPreview }
  | { status: 'rejected'; error: GuestCouponError }

/**
 * Re-checks a stored coupon against the current cart (hydrate / cart sync).
 * Never throws — use `status` to clear or re-apply the draft code.
 */
export async function revalidateGuestCoupon(options: {
  client: GuestCouponClient
  team: string
  couponCode?: string | null
  items: GuestCheckoutCartItem[]
}): Promise<RevalidateGuestCouponResult> {
  const code = options.couponCode?.trim()
  if (!code || !options.items.length) return { status: 'none' }

  try {
    const preview = await validateGuestCoupon({
      client: options.client,
      team: options.team,
      couponCode: code,
      items: options.items,
    })
    return { status: 'applied', preview }
  } catch (error) {
    if (isGuestCouponError(error)) return { status: 'rejected', error }
    return { status: 'rejected', error: new GuestCouponError('invalid') }
  }
}
