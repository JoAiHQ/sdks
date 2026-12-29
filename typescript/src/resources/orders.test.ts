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

describe('OrdersResource.triggerPaymentMilestone', () => {
  it('posts to the milestone trigger endpoint', async () => {
    const response = { ok: true, data: { id: 'order_1', paymentMilestones: [] } }
    const http = { post: jest.fn().mockResolvedValue(response) }
    const orders = new OrdersResource(http as any)

    const result = await orders.triggerPaymentMilestone('order_1', 'milestone_1')

    expect(http.post).toHaveBeenCalledWith('orders/order_1/payment-milestones/milestone_1/trigger', {})
    expect(result).toBe(response)
  })
})
