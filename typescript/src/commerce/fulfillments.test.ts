import { FulfillmentsResource } from './fulfillments'

describe('fulfillments resource', () => {
  const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
  const fulfillments = new FulfillmentsResource(http as any)

  beforeEach(() => jest.clearAllMocks())

  it('posts order item hashids through unchanged on create', () => {
    fulfillments.create('order-1', {
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 2 }],
      carrierCode: 'post_at',
      trackingNumber: 'RR1',
    })

    expect(http.post).toHaveBeenCalledWith('orders/order-1/fulfillments', {
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 2 }],
      carrierCode: 'post_at',
      trackingNumber: 'RR1',
    })
  })

  it('posts the target status on create when provided', () => {
    fulfillments.create('order-1', {
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1 }],
      status: 'shipped',
    })

    expect(http.post).toHaveBeenCalledWith('orders/order-1/fulfillments', {
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1 }],
      status: 'shipped',
    })
  })

  it('loads picked lots for the requested fulfillment and encodes its identifier', () => {
    fulfillments.lots('order-1', 'pickup + 1')
    expect(http.get).toHaveBeenCalledWith('orders/order-1/fulfillment-lots?fulfillmentId=pickup+%2B+1')
  })

  it('passes explicit multi-lot picks on pickup handover', () => {
    const items = [{
      orderItemId: 'item-1', quantity: 2,
      lots: [{ variationId: 8, batchId: 10, quantity: 1 }, { variationId: 8, batchId: 11, quantity: 1 }],
    }]
    fulfillments.update('order-1', 'ful-1', { status: 'delivered', items })
    expect(http.patch).toHaveBeenCalledWith('orders/order-1/fulfillments/ful-1', { status: 'delivered', items })
  })
})
