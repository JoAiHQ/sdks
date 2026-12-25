import { createGuestCommerceStorage } from './guest'

describe('guest commerce storage', () => {
  const store = new Map<string, string>()

  beforeEach(() => {
    store.clear()
    Object.defineProperty(global, 'localStorage', {
      configurable: true,
      value: {
        getItem: (key: string) => store.get(key) ?? null,
        setItem: (key: string, value: string) => store.set(key, value),
        removeItem: (key: string) => store.delete(key),
        key: (index: number) => Array.from(store.keys())[index] ?? null,
        get length() {
          return store.size
        },
      },
    })
  })

  it('persists checkout drafts without contact data', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })

    storage.saveCheckoutDraft({
      cart: [{ id: 'bread', quantity: 2 }],
      fulfillmentMethod: 'pickup',
      shippingRateId: null,
      fulfillmentLocationId: 'loc-4',
      scheduledAt: '2026-09-28T08:00:00.000Z',
      serviceSlug: 'abholung',
    })

    expect(storage.readCheckoutDraft({
      cart: [],
      fulfillmentMethod: 'shipping',
      shippingRateId: null,
      fulfillmentLocationId: null,
      scheduledAt: null,
      serviceSlug: null,
    })).toEqual({
      cart: [{ id: 'bread', quantity: 2 }],
      fulfillmentMethod: 'pickup',
      shippingRateId: null,
      fulfillmentLocationId: 'loc-4',
      scheduledAt: '2026-09-28T08:00:00.000Z',
      serviceSlug: 'abholung',
    })
  })

  it('stores guest order access tokens and lists recent orders', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })

    storage.saveOrderAccess({ orderId: 'order-1', accessToken: 'secret-1' })
    storage.saveOrderAccess({ orderId: 'order-2', accessToken: null })

    expect(storage.readOrderAccess('order-1')).toBe('secret-1')
    expect(storage.readOrderAccess('order-2')).toBeNull()
    expect(storage.listOrderAccess()).toEqual([
      { orderId: 'order-2', accessToken: null },
      { orderId: 'order-1', accessToken: 'secret-1' },
    ])
  })

  it('does not overwrite an existing order access token with null', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })

    storage.saveOrderAccess({ orderId: 'order-1', accessToken: 'secret-1' })
    storage.saveOrderAccess({ orderId: 'order-1', accessToken: null })

    expect(storage.readOrderAccess('order-1')).toBe('secret-1')
    expect(storage.listOrderAccess()[0]).toEqual({ orderId: 'order-1', accessToken: 'secret-1' })
  })

  it('prunes dedicated token keys when the order list is truncated', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop', maxOrders: 1 })

    storage.saveOrderAccess({ orderId: 'order-1', accessToken: 'secret-1' })
    storage.saveOrderAccess({ orderId: 'order-2', accessToken: 'secret-2' })

    expect(storage.readOrderAccess('order-1')).toBeNull()
    expect(storage.readOrderAccess('order-2')).toBe('secret-2')
    expect(storage.listOrderAccess()).toEqual([{ orderId: 'order-2', accessToken: 'secret-2' }])
  })

  it('isolates order access tokens per namespace', () => {
    const storeA = createGuestCommerceStorage({ namespace: 'shop-a' })
    const storeB = createGuestCommerceStorage({ namespace: 'shop-b' })

    storeA.saveOrderAccess({ orderId: 'order-1', accessToken: 'token-a' })
    storeB.saveOrderAccess({ orderId: 'order-1', accessToken: 'token-b' })

    expect(storeA.readOrderAccess('order-1')).toBe('token-a')
    expect(storeB.readOrderAccess('order-1')).toBe('token-b')
  })

  it('saves, reads and clears the pending order return', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })

    expect(storage.readPendingOrderReturn()).toBeNull()

    storage.savePendingOrderReturn('ord-1')
    expect(storage.readPendingOrderReturn()).toBe('ord-1')

    storage.clearPendingOrderReturn()
    expect(storage.readPendingOrderReturn()).toBeNull()
  })

  it('isolates the pending order return per namespace', () => {
    const storeA = createGuestCommerceStorage({ namespace: 'shop-a' })
    const storeB = createGuestCommerceStorage({ namespace: 'shop-b' })

    storeA.savePendingOrderReturn('ord-a')
    storeB.savePendingOrderReturn('ord-b')

    expect(storeA.readPendingOrderReturn()).toBe('ord-a')
    expect(storeB.readPendingOrderReturn()).toBe('ord-b')
  })

  it('returns null without throwing when localStorage is unavailable', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })
    const descriptor = Object.getOwnPropertyDescriptor(global, 'localStorage')
    Object.defineProperty(global, 'localStorage', { configurable: true, value: undefined })

    try {
      expect(storage.readPendingOrderReturn()).toBeNull()
      expect(() => storage.savePendingOrderReturn('ord-1')).not.toThrow()
      expect(() => storage.clearPendingOrderReturn()).not.toThrow()
    } finally {
      Object.defineProperty(global, 'localStorage', descriptor!)
    }
  })

  it('builds and claims payment return urls', () => {
    const storage = createGuestCommerceStorage({ namespace: 'demo-shop' })

    Object.defineProperty(global, 'window', {
      configurable: true,
      value: {
        location: {
          origin: 'https://shop.test',
          pathname: '/bestellungen',
          search: '?order=ord-1&orderAccessToken=tok-1',
        },
        history: { replaceState: jest.fn() },
      },
    })

    expect(storage.orderReturnUrl('/bestellungen', 'ord-1', 'tok-1')).toBe(
      'https://shop.test/bestellungen?order=ord-1&orderAccessToken=tok-1'
    )
    expect(storage.shopUrl('/bestellungen')).toBe('https://shop.test/bestellungen')

    expect(storage.claimOrderReturn()).toEqual({ orderId: 'ord-1', accessToken: 'tok-1' })
    expect(storage.readOrderAccess('ord-1')).toBe('tok-1')
    expect(window.history.replaceState).toHaveBeenCalledWith({}, '', '/bestellungen?order=ord-1')
  })
})
