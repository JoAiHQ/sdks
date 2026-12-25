import { ReturnsResource } from './returns'

describe('returns resource', () => {
  const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
  const returns = new ReturnsResource(http as any)

  beforeEach(() => jest.clearAllMocks())

  it('posts order item hashids through unchanged on create', () => {
    returns.create('order-1', {
      reason: 'Damaged',
      fulfillmentId: 'ful-1',
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1, condition: 'unopened' }],
    })

    expect(http.post).toHaveBeenCalledWith('orders/order-1/returns', {
      reason: 'Damaged',
      fulfillmentId: 'ful-1',
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1, condition: 'unopened' }],
    }, undefined)
  })

  it('sends the order access token header on create', () => {
    returns.create('order-1', {
      reason: 'Damaged',
      fulfillmentId: 'ful-1',
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1, condition: 'unopened' }],
    }, 'token-1')

    expect(http.post).toHaveBeenCalledWith('orders/order-1/returns', {
      reason: 'Damaged',
      fulfillmentId: 'ful-1',
      items: [{ orderItemId: 'Ab3dEf9hIj2k', quantity: 1, condition: 'unopened' }],
    }, { headers: { 'X-Order-Access-Token': 'token-1' } })
  })

  it('posts withdrawal requests', () => {
    returns.withdraw({
      orderId: 'AbC123',
      email: 'customer@example.com',
      name: 'Jane Doe',
      statement: 'Keep the rest',
    })

    expect(http.post).toHaveBeenCalledWith('withdrawals', {
      orderId: 'AbC123',
      email: 'customer@example.com',
      name: 'Jane Doe',
      statement: 'Keep the rest',
    })
  })

  it('preserves shipment lot quantities when inspecting a return', () => {
    const data = {
      status: 'received' as const,
      items: [{
        returnItemId: 'return-item', disposition: 'restock' as const, quantity: 2,
        lots: [{ fulfillmentLotId: 17, quantity: 1 }, { fulfillmentLotId: 18, quantity: 1 }],
      }],
    }
    returns.update('return-1', data)
    expect(http.patch).toHaveBeenCalledWith('returns/return-1', data)
  })
})
