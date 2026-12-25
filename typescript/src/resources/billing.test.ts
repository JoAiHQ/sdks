import { BillingResource } from './billing'

describe('BillingResource.orders', () => {
  it('appends contactId and couponId filter query params', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders({ slug: 'genuss' } as any, 2, { contactId: 'ct_1', couponId: 'cp_2' })

    expect(http.get).toHaveBeenCalledWith('orders?scope=team&page=2&perPage=10&contactId=ct_1&couponId=cp_2', {
      headers: { 'X-Team': 'genuss' },
    })
  })

  it('omits unset filters', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders(null, 1)

    expect(http.get).toHaveBeenCalledWith('orders?scope=mine&page=1&perPage=10', undefined)
  })

  it('encodes filter values and accepts perPage', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders(null, 1, { couponId: 'a/b' }, 50)

    expect(http.get).toHaveBeenCalledWith('orders?scope=mine&page=1&perPage=50&couponId=a%2Fb', undefined)
  })

  it('appends a single status and search query param', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders({ slug: 'genuss' } as any, 1, { search: 'anna@vleap.at', status: ['confirmed'] })

    expect(http.get).toHaveBeenCalledWith('orders?scope=team&page=1&perPage=10&search=anna%40vleap.at&status=confirmed', {
      headers: { 'X-Team': 'genuss' },
    })
  })

  it('joins multiple status values into one comma-separated query param', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders(null, 1, { status: ['confirmed', 'processing'] })

    expect(http.get).toHaveBeenCalledWith('orders?scope=mine&page=1&perPage=10&status=confirmed%2Cprocessing', undefined)
  })

  it('omits the status query param for an empty list', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orders(null, 1, { status: [] })

    expect(http.get).toHaveBeenCalledWith('orders?scope=mine&page=1&perPage=10', undefined)
  })
})

describe('BillingResource.checkout', () => {
  it('posts the checkout payload with the team header', () => {
    const http = { post: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.checkout({ team: 'genuss', provider: 'xmoney', sku: 'plus-monthly-00', quantity: 2, fresh: true })

    expect(http.post).toHaveBeenCalledWith(
      'billing/checkout',
      { provider: 'xmoney', sku: 'plus-monthly-00', quantity: 2, fresh: true },
      { headers: { 'X-Team': 'genuss' } }
    )
  })
})

describe('BillingResource.orderStats', () => {
  it('requests team order stats with X-Team', () => {
    const http = { get: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.orderStats('genuss')

    expect(http.get).toHaveBeenCalledWith('orders/stats?team=genuss', {
      headers: { 'X-Team': 'genuss' },
    })
  })
})

describe('BillingResource.completePickupOrder', () => {
  it('posts the on-site payment method', () => {
    const http = { post: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.completePickupOrder('ord_1', 'cash')

    expect(http.post).toHaveBeenCalledWith('orders/ord_1/pickup/complete', { paymentMethod: 'cash' })
  })

  it('omits the payment method for an already paid order', () => {
    const http = { post: jest.fn() }
    const billing = new BillingResource(http as any)

    billing.completePickupOrder('ord_2')

    expect(http.post).toHaveBeenCalledWith('orders/ord_2/pickup/complete', {})
  })
})
