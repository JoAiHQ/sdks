import { OrdersResource } from './orders'

describe('OrdersResource.reorder', () => {
  it('passes the order access token for guest reorders', () => {
    const http = { post: jest.fn() }
    const orders = new OrdersResource(http as any)

    orders.reorder('order_1', 'guest-token')

    expect(http.post).toHaveBeenCalledWith(
      'orders/order_1/reorder',
      {},
      { headers: { 'X-Order-Access-Token': 'guest-token' }, withCartToken: true }
    )
  })
})
