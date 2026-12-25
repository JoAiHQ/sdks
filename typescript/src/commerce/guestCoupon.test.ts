import {
  GuestCouponError,
  guestCartAmounts,
  guestCouponMessageFromErrors,
  isGuestCouponError,
  revalidateGuestCoupon,
  validateGuestCoupon,
} from './guestCoupon'

const clientWith = (validateCoupon: jest.Mock) => ({
  commerce: { checkout: { validateCoupon } },
})

const cart = [{ id: 'pasta', type: 'product' as const, quantity: 1 }]

describe('guest coupon helpers', () => {
  it('reads couponCode from API error payloads', () => {
    expect(guestCouponMessageFromErrors({ couponCode: ['Nope'] })).toBe('Nope')
    expect(guestCouponMessageFromErrors({ couponCode: 'Nope' })).toBe('Nope')
    expect(guestCouponMessageFromErrors(null)).toBeUndefined()
  })

  it('rejects empty code and empty cart without calling the API', async () => {
    const validateCoupon = jest.fn()
    const client = clientWith(validateCoupon)

    await expect(
      validateGuestCoupon({ client, team: 'shop', couponCode: '  ', items: cart }),
    ).rejects.toMatchObject({ code: 'empty_code' })
    await expect(
      validateGuestCoupon({ client, team: 'shop', couponCode: 'SAVE', items: [] }),
    ).rejects.toMatchObject({ code: 'empty_cart' })
    expect(validateCoupon).not.toHaveBeenCalled()
  })

  it('rejects invalid API responses with server message when present', async () => {
    const validateCoupon = jest.fn(async () => ({
      ok: false,
      data: null,
      errors: { couponCode: ['Ungültiger Gutscheincode'] },
    }))

    await expect(
      validateGuestCoupon({ client: clientWith(validateCoupon), team: 'shop', couponCode: 'BAD', items: cart }),
    ).rejects.toEqual(new GuestCouponError('invalid', 'Ungültiger Gutscheincode'))
  })

  it('rejects zero-discount previews as not applicable', async () => {
    const validateCoupon = jest.fn(async () => ({
      ok: true,
      data: { code: 'TESSQA10', discount: 0, eligibleSubtotal: 0 },
    }))

    await expect(
      validateGuestCoupon({ client: clientWith(validateCoupon), team: 'shop', couponCode: 'TESSQA10', items: cart }),
    ).rejects.toMatchObject({ code: 'not_applicable' })
  })

  it('returns a preview for a valid coupon', async () => {
    const validateCoupon = jest.fn(async () => ({
      ok: true,
      data: { code: 'SAVE10', discount: 10, eligibleSubtotal: 100 },
    }))

    await expect(
      validateGuestCoupon({ client: clientWith(validateCoupon), team: 'shop', couponCode: 'SAVE10', items: cart }),
    ).resolves.toEqual({ code: 'SAVE10', discount: 10, eligibleSubtotal: 100 })

    expect(validateCoupon).toHaveBeenCalledWith('shop', {
      couponCode: 'SAVE10',
      items: [{ id: 'pasta', type: 'product', quantity: 1 }],
    })
  })

  it('revalidate returns none / applied / rejected without throwing', async () => {
    expect(
      await revalidateGuestCoupon({
        client: clientWith(jest.fn()),
        team: 'shop',
        couponCode: null,
        items: cart,
      }),
    ).toEqual({ status: 'none' })

    const ok = jest.fn(async () => ({
      ok: true,
      data: { code: 'SAVE10', discount: 5, eligibleSubtotal: 50 },
    }))
    expect(
      await revalidateGuestCoupon({
        client: clientWith(ok),
        team: 'shop',
        couponCode: 'SAVE10',
        items: cart,
      }),
    ).toEqual({
      status: 'applied',
      preview: { code: 'SAVE10', discount: 5, eligibleSubtotal: 50 },
    })

    const bad = jest.fn(async () => ({ ok: false, data: null, errors: { couponCode: ['nope'] } }))
    const rejected = await revalidateGuestCoupon({
      client: clientWith(bad),
      team: 'shop',
      couponCode: 'BAD',
      items: cart,
    })
    expect(rejected.status).toBe('rejected')
    if (rejected.status === 'rejected') {
      expect(isGuestCouponError(rejected.error)).toBe(true)
      expect(rejected.error.code).toBe('invalid')
    }
  })

  it('derives subtotal, discount, and payable total from cart + preview', () => {
    const lines = [
      { price: 100, quantity: 1 },
      { price: 50, quantity: 2 },
    ]

    expect(guestCartAmounts(lines)).toEqual({ subtotal: 200, discount: 0, total: 200 })
    expect(guestCartAmounts(lines, null)).toEqual({ subtotal: 200, discount: 0, total: 200 })
    expect(
      guestCartAmounts(lines, {
        code: 'SAVE10',
        discount: 10,
        eligibleSubtotal: 200,
      }),
    ).toEqual({ subtotal: 200, discount: 10, total: 190 })
    expect(
      guestCartAmounts(lines, {
        code: 'FREE',
        discount: 1000,
        eligibleSubtotal: 200,
      }),
    ).toEqual({ subtotal: 200, discount: 1000, total: 0 })
    expect(
      guestCartAmounts(lines, {
        code: 'BAD',
        discount: -5,
        eligibleSubtotal: 200,
      }),
    ).toEqual({ subtotal: 200, discount: 0, total: 200 })
    expect(guestCartAmounts([])).toEqual({ subtotal: 0, discount: 0, total: 0 })
  })

  it('keeps discount and total in sync after validateGuestCoupon', async () => {
    const validateCoupon = jest.fn(async () => ({
      ok: true,
      data: { code: 'SAVE10', discount: 10, eligibleSubtotal: 100 },
    }))
    const preview = await validateGuestCoupon({
      client: clientWith(validateCoupon),
      team: 'shop',
      couponCode: 'SAVE10',
      items: cart,
    })

    expect(guestCartAmounts([{ price: 100, quantity: 1 }], preview)).toEqual({
      subtotal: 100,
      discount: 10,
      total: 90,
    })
  })
})
