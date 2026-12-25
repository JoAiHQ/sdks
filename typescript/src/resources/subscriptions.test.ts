import { SubscriptionsResource } from './subscriptions'

describe('SubscriptionsResource.list', () => {
  it('limits the shopper subscriptions to a shop', () => {
    const http = { get: jest.fn() }
    const subscriptions = new SubscriptionsResource(http as any)

    subscriptions.list(undefined, { shop: 'genuss' })

    expect(http.get).toHaveBeenCalledWith('subscriptions?shop=genuss')
  })

  it('lists all subscriptions without a shop', () => {
    const http = { get: jest.fn() }
    const subscriptions = new SubscriptionsResource(http as any)

    subscriptions.list()

    expect(http.get).toHaveBeenCalledWith('subscriptions')
  })
})
