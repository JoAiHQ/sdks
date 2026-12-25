import {
  assertGuestCheckoutReady,
  assertGuestPickupSlotReady,
  buildGuestCheckoutSnapshotRequest,
  createEmptyGuestCheckoutState,
  createGuestCheckoutSnapshot,
  GuestCheckoutError,
  isGuestCheckoutError,
  placeGuestCheckoutOrder,
  toGuestCheckoutDraft,
} from './guestCheckout'
import {
  buildGuestOrderReturnUrl,
  readGuestOrderReturnAccess,
  stripGuestOrderReturnToken,
} from './guest'

const readyShippingState = () => {
  const state = createEmptyGuestCheckoutState()
  state.cart = [{ id: 'sku-1', type: 'product', quantity: 1 }]
  state.identity = { name: 'Ada', email: 'ada@example.com', phone: '123' }
  state.address = {
    name: '',
    addressOne: 'Main 1',
    city: 'Vienna',
    zipCode: '1010',
    country: 'AT',
  }
  return state
}

const mockClient = (
  overrides: {
    shippingRates?: jest.Mock
    snapshot?: jest.Mock
    create?: jest.Mock
    pay?: jest.Mock
  } = {}
) => ({
  commerce: {
    checkout: {
      shippingRates: overrides.shippingRates ?? jest.fn(),
      snapshot: overrides.snapshot ?? jest.fn(),
    },
  },
  orders: {
    create: overrides.create ?? jest.fn(),
    pay: overrides.pay ?? jest.fn(),
  },
})

describe('guest checkout helpers', () => {
  it('creates an empty checkout state with defaults', () => {
    expect(createEmptyGuestCheckoutState({ country: 'DE' })).toEqual({
      cart: [],
      identity: { name: '', email: '', phone: '' },
      fulfillmentMethod: 'shipping',
      address: {
        name: '',
        addressOne: '',
        city: '',
        zipCode: '',
        country: 'DE',
        phone: '',
      },
      shippingRateId: null,
      fulfillmentLocationId: null,
      couponCode: null,
      scheduledAt: null,
      serviceSlug: null,
    })
  })

  it('persists only non-PII fields in drafts', () => {
    const state = createEmptyGuestCheckoutState()
    state.identity = { name: 'Ada', email: 'ada@example.com', phone: '123' }
    state.address.name = 'Ada'
    state.cart = [{ id: 'sku-1', type: 'product', quantity: 2 }]
    state.fulfillmentLocationId = 'loc-9'
    state.couponCode = 'SAVE10'

    expect(toGuestCheckoutDraft(state)).toEqual({
      cart: [{ id: 'sku-1', type: 'product', quantity: 2 }],
      fulfillmentMethod: 'shipping',
      shippingRateId: null,
      fulfillmentLocationId: 'loc-9',
      couponCode: 'SAVE10',
      scheduledAt: null,
      serviceSlug: null,
    })
  })

  it('requires scheduledAt before placing a pickup order', () => {
    const state = createEmptyGuestCheckoutState({ fulfillmentMethod: 'pickup' })
    state.cart = [{ id: 'sku-1', type: 'product', quantity: 1 }]
    state.identity = { name: 'Ada', email: 'ada@example.com', phone: '123' }
    state.fulfillmentLocationId = 'loc-1'
    expect(() => assertGuestPickupSlotReady(state)).toThrow(new GuestCheckoutError('missing_scheduled_at'))
    state.scheduledAt = '2026-09-28T08:00:00.000Z'
    expect(() => assertGuestPickupSlotReady(state)).not.toThrow()
  })

  it('asserts empty cart and missing identity', () => {
    const state = createEmptyGuestCheckoutState()
    expect(() => assertGuestCheckoutReady(state)).toThrow(new GuestCheckoutError('empty_cart'))

    state.cart = [{ id: 'sku-1', type: 'product', quantity: 1 }]
    expect(() => assertGuestCheckoutReady(state)).toThrow(new GuestCheckoutError('missing_identity'))
  })

  it('requires pickup phone and shipping address before snapshot', () => {
    const state = createEmptyGuestCheckoutState()
    state.cart = [{ id: 'sku-1', type: 'product', quantity: 1 }]
    state.identity = { name: 'Ada', email: 'ada@example.com' }
    state.fulfillmentMethod = 'pickup'

    expect(() => assertGuestCheckoutReady(state, [])).toThrow(new GuestCheckoutError('missing_pickup_phone'))

    state.identity.phone = '123'
    expect(() => assertGuestCheckoutReady(state, [])).toThrow(new GuestCheckoutError('pickup_unavailable'))

    state.fulfillmentMethod = 'shipping'
    expect(() => assertGuestCheckoutReady(state)).toThrow(new GuestCheckoutError('incomplete_shipping_address'))
  })

  it('builds shipping and pickup snapshot requests', () => {
    const state = readyShippingState()
    state.couponCode = 'SAVE10'

    expect(
      buildGuestCheckoutSnapshotRequest(state, {
        shippingRates: [{ id: 'r8Kx2', name: 'Post', price: 490 }],
      })
    ).toEqual({
      fulfillmentMethod: 'shipping',
      items: [{ id: 'sku-1', type: 'product', quantity: 1 }],
      billingAddress: expect.objectContaining({ type: 'billing', name: 'Ada', addressOne: 'Main 1' }),
      shippingAddress: expect.objectContaining({ type: 'shipping', name: 'Ada' }),
      shippingRateId: 'r8Kx2',
      couponCode: 'SAVE10',
    })

    state.fulfillmentMethod = 'pickup'
    expect(buildGuestCheckoutSnapshotRequest(state, { pickupLocationIds: ['loc-4'] })).toEqual({
      fulfillmentMethod: 'pickup',
      items: [{ id: 'sku-1', type: 'product', quantity: 1 }],
      fulfillmentLocationId: 'loc-4',
      couponCode: 'SAVE10',
    })
  })

  it('does not silently substitute a different shipping rate when selection is stale', () => {
    const state = readyShippingState()
    state.shippingRateId = 'r8Kx9'

    expect(() =>
      buildGuestCheckoutSnapshotRequest(state, {
        shippingRates: [{ id: 'r8Kx2', name: 'Post', price: 490 }],
      })
    ).toThrow(new GuestCheckoutError('missing_shipping_rate'))
  })

  it('creates a snapshot through the commerce client', async () => {
    const client = mockClient({
      shippingRates: jest.fn().mockResolvedValue({
        ok: true,
        data: [{ id: 'r8Kx2', name: 'Post', price: 490 }],
      }),
      snapshot: jest.fn().mockResolvedValue({
        ok: true,
        data: {
          id: 'snap-1',
          fulfillmentMethod: 'shipping',
          totals: { subtotal: 1000, shippingFee: 490, total: 1490 },
          expiresAt: '2099-01-01T00:00:00.000Z',
          accessToken: 'token-1',
        },
      }),
    })

    const result = await createGuestCheckoutSnapshot({
      client: client as any,
      team: 'genuss',
      state: readyShippingState(),
    })

    expect(result.snapshot.id).toBe('snap-1')
    expect(result.shippingRates).toHaveLength(1)
    expect(result.shippingRateId).toBe('r8Kx2')
    expect(client.commerce.checkout.shippingRates).toHaveBeenCalledWith(
      'genuss',
      expect.objectContaining({
        address: { country: 'AT', zipCode: '1010' },
        items: [{ id: 'sku-1', type: 'product', quantity: 1 }],
      })
    )
    expect(client.commerce.checkout.snapshot).toHaveBeenCalledWith(
      'genuss',
      expect.objectContaining({ fulfillmentMethod: 'shipping', shippingRateId: 'r8Kx2' })
    )
  })

  it('creates a pickup snapshot without loading shipping rates', async () => {
    const client = mockClient({
      snapshot: jest.fn().mockResolvedValue({
        ok: true,
        data: {
          id: 'snap-pickup',
          fulfillmentMethod: 'pickup',
          totals: { subtotal: 1000, shippingFee: 0, total: 1000 },
          expiresAt: '2099-01-01T00:00:00.000Z',
          accessToken: 'token-pickup',
        },
      }),
    })

    const state = readyShippingState()
    state.fulfillmentMethod = 'pickup'
    state.fulfillmentLocationId = 'loc-4'

    const result = await createGuestCheckoutSnapshot({
      client: client as any,
      team: 'genuss',
      state,
      pickupLocationIds: ['loc-4'],
    })

    expect(result.snapshot.id).toBe('snap-pickup')
    expect(result.shippingRateId).toBeNull()
    expect(client.commerce.checkout.shippingRates).not.toHaveBeenCalled()
    expect(client.commerce.checkout.snapshot).toHaveBeenCalledWith(
      'genuss',
      expect.objectContaining({ fulfillmentMethod: 'pickup', fulfillmentLocationId: 'loc-4' })
    )
  })

  it('fails when shipping rates cannot be loaded', async () => {
    const client = mockClient({
      shippingRates: jest.fn().mockResolvedValue({ ok: false, data: null }),
    })

    await expect(
      createGuestCheckoutSnapshot({
        client: client as any,
        team: 'genuss',
        state: readyShippingState(),
      })
    ).rejects.toThrow(new GuestCheckoutError('rates_failed'))
  })

  it('fails when snapshot create is unsuccessful', async () => {
    const client = mockClient({
      shippingRates: jest.fn().mockResolvedValue({
        ok: true,
        data: [{ id: 'r8Kx2', name: 'Post', price: 490 }],
      }),
      snapshot: jest.fn().mockResolvedValue({ ok: false, data: null }),
    })

    await expect(
      createGuestCheckoutSnapshot({
        client: client as any,
        team: 'genuss',
        state: readyShippingState(),
      })
    ).rejects.toThrow(new GuestCheckoutError('snapshot_failed'))
  })

  it('places a guest order and pays when an access token is returned', async () => {
    const client = mockClient({
      create: jest.fn().mockResolvedValue({
        ok: true,
        data: { id: 'ord-1', status: 'pending', paymentUrl: 'https://app.joai.ai/orders?id=ord-1' },
        meta: { orderAccessToken: 'access-1' },
      }),
      pay: jest.fn().mockResolvedValue({ ok: true, data: { url: 'https://pay.example/1' } }),
    })

    const result = await placeGuestCheckoutOrder({
      client: client as any,
      team: 'genuss',
      snapshot: {
        id: 'snap-1',
        accessToken: 'token-1',
        expiresAt: '2099-01-01T00:00:00.000Z',
      },
      guest: { name: 'Ada', email: 'ada@example.com', phone: '123' },
      acceptedTerms: true,
      notes: 'Bitte bei der Nachbarin abgeben',
      scheduledAt: '2026-09-28T08:00:00.000Z',
      serviceSlug: 'abholung',
      idempotencyKey: 'idem-1',
    })

    expect(result).toEqual({
      order: { id: 'ord-1', status: 'pending', paymentUrl: 'https://app.joai.ai/orders?id=ord-1' },
      accessToken: 'access-1',
      paymentUrl: 'https://pay.example/1',
    })
    expect(client.orders.create).toHaveBeenCalledWith(
      expect.objectContaining({
        team: 'genuss',
        snapshotId: 'snap-1',
        snapshotAccessToken: 'token-1',
        notes: 'Bitte bei der Nachbarin abgeben',
        scheduledAt: '2026-09-28T08:00:00.000Z',
        serviceSlug: 'abholung',
        idempotencyKey: 'idem-1',
      })
    )
    expect(client.orders.pay).toHaveBeenCalledWith('ord-1', undefined, 'access-1')
  })

  it('fails closed when payment is required but the guest access token is missing', async () => {
    const client = mockClient({
      create: jest.fn().mockResolvedValue({
        ok: true,
        data: { id: 'ord-1', status: 'pending', paymentUrl: 'https://app.joai.ai/orders?id=ord-1' },
        meta: {},
      }),
    })

    await expect(
      placeGuestCheckoutOrder({
        client: client as any,
        team: 'genuss',
        snapshot: {
          id: 'snap-1',
          accessToken: 'token-1',
          expiresAt: '2099-01-01T00:00:00.000Z',
        },
        guest: { name: 'Ada', email: 'ada@example.com' },
        acceptedTerms: true,
      })
    ).rejects.toThrow(new GuestCheckoutError('payment_failed'))
    expect(client.orders.pay).not.toHaveBeenCalled()
  })

  it('skips payment when pay is disabled', async () => {
    const client = mockClient({
      create: jest.fn().mockResolvedValue({
        ok: true,
        data: { id: 'ord-1', paymentUrl: 'https://app.joai.ai/orders?id=ord-1' },
        meta: { orderAccessToken: 'access-1' },
      }),
    })

    const result = await placeGuestCheckoutOrder({
      client: client as any,
      team: 'genuss',
      snapshot: {
        id: 'snap-1',
        accessToken: 'token-1',
        expiresAt: '2099-01-01T00:00:00.000Z',
      },
      guest: { name: 'Ada', email: 'ada@example.com' },
      acceptedTerms: true,
      pay: false,
    })

    expect(result).toEqual({
      order: { id: 'ord-1', paymentUrl: 'https://app.joai.ai/orders?id=ord-1' },
      accessToken: 'access-1',
      paymentUrl: null,
    })
    expect(client.orders.pay).not.toHaveBeenCalled()
  })

  it('skips payment for an already settled (free) order', async () => {
    const client = mockClient({
      create: jest.fn().mockResolvedValue({
        ok: true,
        data: { id: 'ord-1', status: 'confirmed', paymentUrl: null },
        meta: { orderAccessToken: 'access-1' },
      }),
    })

    const result = await placeGuestCheckoutOrder({
      client: client as any,
      team: 'genuss',
      snapshot: {
        id: 'snap-1',
        accessToken: 'token-1',
        expiresAt: '2099-01-01T00:00:00.000Z',
      },
      guest: { name: 'Ada', email: 'ada@example.com' },
      acceptedTerms: true,
    })

    expect(result).toEqual({
      order: { id: 'ord-1', status: 'confirmed', paymentUrl: null },
      accessToken: 'access-1',
      paymentUrl: null,
    })
    expect(client.orders.pay).not.toHaveBeenCalled()
  })

  it('rejects expired reviews, missing terms, and failed order create', async () => {
    const client = mockClient({
      create: jest.fn().mockResolvedValue({ ok: false, data: null }),
    })

    await expect(
      placeGuestCheckoutOrder({
        client: client as any,
        team: 'genuss',
        snapshot: { id: 'snap-1', accessToken: 'token-1', expiresAt: '2099-01-01T00:00:00.000Z' },
        guest: { name: 'Ada', email: 'ada@example.com' },
        acceptedTerms: false,
      })
    ).rejects.toThrow(new GuestCheckoutError('terms_required'))

    await expect(
      placeGuestCheckoutOrder({
        client: client as any,
        team: 'genuss',
        snapshot: { id: 'snap-1', accessToken: 'token-1', expiresAt: '2000-01-01T00:00:00.000Z' },
        guest: { name: 'Ada', email: 'ada@example.com' },
        acceptedTerms: true,
      })
    ).rejects.toThrow(new GuestCheckoutError('review_expired'))

    await expect(
      placeGuestCheckoutOrder({
        client: client as any,
        team: 'genuss',
        snapshot: { id: 'snap-1', accessToken: 'token-1', expiresAt: 'not-a-date' },
        guest: { name: 'Ada', email: 'ada@example.com' },
        acceptedTerms: true,
      })
    ).rejects.toThrow(new GuestCheckoutError('review_expired'))

    await expect(
      placeGuestCheckoutOrder({
        client: client as any,
        team: 'genuss',
        snapshot: { id: 'snap-1', accessToken: 'token-1', expiresAt: '2099-01-01T00:00:00.000Z' },
        guest: { name: 'Ada', email: 'ada@example.com' },
        acceptedTerms: true,
      })
    ).rejects.toThrow(new GuestCheckoutError('order_failed'))
  })

  it('detects GuestCheckoutError across realm boundaries by name and code', () => {
    const real = new GuestCheckoutError('terms_required')
    const duck = Object.assign(new Error('terms_required'), {
      name: 'GuestCheckoutError',
      code: 'terms_required',
    })

    expect(isGuestCheckoutError(real)).toBe(true)
    expect(isGuestCheckoutError(duck)).toBe(true)
    expect(isGuestCheckoutError(new Error('nope'))).toBe(false)
  })
})

describe('guest order return urls', () => {
  it('builds and reads confirmation urls', () => {
    expect(
      buildGuestOrderReturnUrl('https://shop.test/orders', 'ord-1', 'tok-1')
    ).toBe('https://shop.test/orders?order=ord-1&orderAccessToken=tok-1')

    expect(readGuestOrderReturnAccess('?order=ord-1&orderAccessToken=tok-1')).toEqual({
      orderId: 'ord-1',
      accessToken: 'tok-1',
    })

    expect(
      stripGuestOrderReturnToken('/orders', '?order=ord-1&orderAccessToken=tok-1')
    ).toBe('/orders?order=ord-1')
  })

  it('appends claim params to a bare shop site origin', () => {
    expect(
      buildGuestOrderReturnUrl('https://shop.example', 'ord-9', 'tok-9')
    ).toBe('https://shop.example/?order=ord-9&orderAccessToken=tok-9')
  })

  it('returns the original url when the shop return url is invalid', () => {
    expect(buildGuestOrderReturnUrl('not a url', 'ord-1', 'tok-1')).toBe('not a url')
    expect(buildGuestOrderReturnUrl('javascript:alert(1)', 'ord-1', 'tok-1')).toBe(
      'javascript:alert(1)'
    )
  })
})
