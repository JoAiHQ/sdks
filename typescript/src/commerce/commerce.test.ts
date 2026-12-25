import { CommerceResource } from './index'
import { AuthResource } from '../resources/auth'
import { OrdersResource } from '../resources/orders'
import { ProductsResource } from '../resources/products'
import { SubscriptionsResource } from '../resources/subscriptions'

describe('commerce resources', () => {
  const http = { get: jest.fn(), post: jest.fn(), put: jest.fn(), patch: jest.fn(), delete: jest.fn() }
  const commerce = new CommerceResource(http as any)

  beforeEach(() => jest.clearAllMocks())

  it('uses nested commerce paths under shops and orders', () => {
    commerce.checkout.shippingRates('shop name', { address: { country: 'AT' }, items: [] })
    commerce.checkout.locations('shop name')
    commerce.checkout.shippingCountries('shop name')
    commerce.fulfillments.list('order-1')
    commerce.fulfillments.carriers()
    commerce.fulfillments.update('order-1', '9', 'shipped')
    commerce.fulfillments.update('order-1', '9', { trackingNumber: 'FIXED' })
    commerce.returns.list('order-1')
    commerce.returns.listForTeam('merchant-team')
    new SubscriptionsResource(http as any).list()
    new SubscriptionsResource(http as any).list('merchant-team')

    expect(http.post).toHaveBeenCalledWith('shops/shop%20name/checkout/shipping-rates', { address: { country: 'AT' }, items: [] }, { withCartToken: true })
    expect(http.get).toHaveBeenCalledWith('shops/shop%20name/checkout/fulfillment-locations')
    expect(http.get).toHaveBeenCalledWith('shops/shop%20name/checkout/shipping-countries')
    expect(http.get).toHaveBeenCalledWith('orders/order-1/fulfillments')
    expect(http.get).toHaveBeenCalledWith('shipping-carriers')
    expect(http.patch).toHaveBeenCalledWith('orders/order-1/fulfillments/9', { status: 'shipped' })
    expect(http.patch).toHaveBeenCalledWith('orders/order-1/fulfillments/9', { trackingNumber: 'FIXED' })
    expect(http.get).toHaveBeenCalledWith('orders/order-1/returns', undefined)
    expect(http.get).toHaveBeenCalledWith('returns', { headers: { 'X-Team': 'merchant-team' } })
    expect(http.get).toHaveBeenCalledWith('subscriptions')
    expect(http.get).toHaveBeenCalledWith('subscriptions', { headers: { 'X-Team': 'merchant-team' } })
  })

  it('scopes merchant subscription actions to the selected team', () => {
    const subscriptions = new SubscriptionsResource(http as any)

    subscriptions.cancel('subscription-1', 'merchant-team')
    subscriptions.resume('subscription-1', 'merchant-team')

    expect(http.post).toHaveBeenCalledWith('subscriptions/subscription-1/cancel', undefined, { headers: { 'X-Team': 'merchant-team' } })
    expect(http.post).toHaveBeenCalledWith('subscriptions/subscription-1/resume', undefined, { headers: { 'X-Team': 'merchant-team' } })
  })

  it('requests team subscription stats with X-Team', () => {
    new SubscriptionsResource(http as any).stats('merchant team')

    expect(http.get).toHaveBeenCalledWith('subscriptions/stats?team=merchant%20team', { headers: { 'X-Team': 'merchant team' } })
  })

  it('lists own and team orders through one filterable method', () => {
    const orders = new OrdersResource(http as any)

    orders.list({ team: 'shop name', scope: 'team', page: 2, perPage: 20 })
    orders.list({ team: 'shop name', page: 2, perPage: 20 })

    expect(http.get).toHaveBeenNthCalledWith(1, 'orders?scope=team&page=2&perPage=20&team=shop+name', { headers: { 'X-Team': 'shop name' } })
    expect(http.get).toHaveBeenNthCalledWith(2, 'orders?scope=mine&page=2&perPage=20&team=shop+name', undefined)
  })

  it('updates order items with the order access token', () => {
    new OrdersResource(http as any).updateItems('order-1', [{ orderItemId: 'item-1', quantity: 2 }], 'order-token')

    expect(http.put).toHaveBeenCalledWith(
      'orders/order-1/items',
      { items: [{ orderItemId: 'item-1', quantity: 2 }] },
      { headers: { 'X-Order-Access-Token': 'order-token' } }
    )
  })

  it('sends X-Team on order create from the body team', () => {
    new ProductsResource(http as any).list({ team: 'shop name' })
    new OrdersResource(http as any).create({ team: 'shop name', items: [] })

    expect(http.get).toHaveBeenCalledWith('products?team=shop+name')
    expect(http.post).toHaveBeenCalledWith('orders', { team: 'shop name', items: [] }, { headers: { 'X-Team': 'shop name' } })
  })

  it('places checkout orders through the shop checkout route', () => {
    commerce.checkout.placeOrder('shop name', {
      fulfillmentMethod: 'shipping',
      items: [{ id: 'item-1', type: 'product', quantity: 1 }],
      shippingAddress: { name: 'Jane Doe', addressOne: 'Main Street 1', city: 'Vienna', zipCode: '1010', country: 'AT', type: 'shipping' },
      shippingRateId: 'r8Kx2',
      guest: { name: 'Jane Doe', email: 'guest@example.com' },
      couponCode: 'TESTQA10',
    })

    expect(http.post).toHaveBeenCalledWith(
      'shops/shop%20name/checkout/orders',
      expect.objectContaining({
        fulfillmentMethod: 'shipping',
        shippingRateId: 'r8Kx2',
        guest: { name: 'Jane Doe', email: 'guest@example.com' },
        couponCode: 'TESTQA10',
      }),
      { withCartToken: true }
    )
  })

  it('validates guest checkout coupons against cart items', () => {
    commerce.checkout.validateCoupon('shop name', {
      couponCode: 'TESTQA10',
      items: [{ id: 'item-1', type: 'product', quantity: 1 }],
    })

    expect(http.post).toHaveBeenCalledWith(
      'shops/shop%20name/checkout/coupon',
      {
        couponCode: 'TESTQA10',
        items: [{ id: 'item-1', type: 'product', quantity: 1 }],
      },
      { withCartToken: true }
    )
  })

  it('sends typed guest checkout addresses and authenticated returns to their ownership routes', () => {
    commerce.checkout.snapshot('shop name', {
      fulfillmentMethod: 'shipping',
      items: [],
      billingAddress: { name: 'Jane Doe', addressOne: 'Main Street 1', city: 'Vienna', zipCode: '1010', country: 'AT', type: 'billing' },
      shippingAddress: { name: 'Jane Doe', addressOne: 'Main Street 1', city: 'Vienna', zipCode: '1010', country: 'AT', type: 'shipping' },
    })
    commerce.returns.create('order-1', { reason: 'Damaged', items: [] })

    expect(http.post).toHaveBeenCalledWith(
      'shops/shop%20name/checkout/snapshots',
      expect.objectContaining({
        billingAddress: expect.objectContaining({ type: 'billing' }),
        shippingAddress: expect.objectContaining({ type: 'shipping' }),
      }),
      { withCartToken: true }
    )
    expect(http.post).toHaveBeenCalledWith('orders/order-1/returns', { reason: 'Damaged', items: [] }, undefined)
  })

  it('creates checkout previews through the shop checkout route', () => {
    commerce.checkout.preview('shop name', {
      fulfillmentMethod: 'shipping',
      items: [{ id: 'item-1', type: 'product', quantity: 1 }],
      billingAddress: { name: 'Jane Doe', addressOne: 'Main Street 1', city: 'Vienna', zipCode: '1010', country: 'AT', type: 'billing' },
      shippingAddress: { name: 'Jane Doe', addressOne: 'Main Street 1', city: 'Vienna', zipCode: '1010', country: 'AT', type: 'shipping' },
    })

    expect(http.post).toHaveBeenCalledWith(
      'shops/shop%20name/checkout/preview',
      expect.objectContaining({ fulfillmentMethod: 'shipping' }),
      { withCartToken: true }
    )
  })

  it('manages merchant shipping zones rates and locations', () => {
    commerce.shipping.zones('merchant')
    commerce.shipping.createZone('merchant', { name: 'AT', countries: ['AT'], postalCodeRules: ['10*'] })
    commerce.shipping.updateZone('merchant', 'z8Kx1', { name: 'Austria', countries: ['AT'], active: true })
    commerce.shipping.deleteZone('merchant', 'z8Kx1')
    commerce.shipping.createRate('merchant', 'z8Kx1', { name: 'Post', price: 490, freeShippingThreshold: 5000 })
    commerce.shipping.updateRate('merchant', 'z8Kx1', 'r8Kx2', { name: 'Express', price: 990 })
    commerce.shipping.deleteRate('merchant', 'z8Kx1', 'r8Kx2')
    commerce.shipping.locations('merchant')
    commerce.shipping.createLocation('merchant', { name: 'Shop', addressId: 'addr-9', instructions: 'Ring' })
    commerce.shipping.updateLocation('merchant', 'loc-3', { name: 'Shop 2', active: false })
    commerce.shipping.deleteLocation('merchant', 'loc-3')

    expect(http.get).toHaveBeenCalledWith('teams/merchant/shipping-zones')
    expect(http.post).toHaveBeenCalledWith('teams/merchant/shipping-zones', { name: 'AT', countries: ['AT'], postalCodeRules: ['10*'] })
    expect(http.patch).toHaveBeenCalledWith('teams/merchant/shipping-zones/z8Kx1', { name: 'Austria', countries: ['AT'], active: true })
    expect(http.delete).toHaveBeenCalledWith('teams/merchant/shipping-zones/z8Kx1')
    expect(http.post).toHaveBeenCalledWith('teams/merchant/shipping-zones/z8Kx1/rates', {
      name: 'Post',
      price: 490,
      freeShippingThreshold: 5000,
    })
    expect(http.patch).toHaveBeenCalledWith('teams/merchant/shipping-zones/z8Kx1/rates/r8Kx2', { name: 'Express', price: 990 })
    expect(http.delete).toHaveBeenCalledWith('teams/merchant/shipping-zones/z8Kx1/rates/r8Kx2')
    expect(http.get).toHaveBeenCalledWith('teams/merchant/fulfillment-locations')
    expect(http.post).toHaveBeenCalledWith('teams/merchant/fulfillment-locations', {
      name: 'Shop',
      addressId: 'addr-9',
      instructions: 'Ring',
    })
    expect(http.patch).toHaveBeenCalledWith('teams/merchant/fulfillment-locations/loc-3', { name: 'Shop 2', active: false })
    expect(http.delete).toHaveBeenCalledWith('teams/merchant/fulfillment-locations/loc-3')
  })

  it('accepts numeric ids for compatibility and passes hashid strings through', () => {
    commerce.shipping.updateZone('merchant', 12, { name: 'Austria', countries: ['AT'] })
    commerce.shipping.updateRate('merchant', 'z8Kx1', 'r8Kx2', { name: 'Express', price: 990 })

    expect(http.patch).toHaveBeenNthCalledWith(1, 'teams/merchant/shipping-zones/12', { name: 'Austria', countries: ['AT'] })
    expect(http.patch).toHaveBeenNthCalledWith(2, 'teams/merchant/shipping-zones/z8Kx1/rates/r8Kx2', {
      name: 'Express',
      price: 990,
    })
  })

  it('manages team tax classes by hash id with integer percent rates', () => {
    commerce.taxClasses.list('merchant')
    commerce.taxClasses.create('merchant', { name: 'Reduced', rate: 10, isDefault: false })
    commerce.taxClasses.update('merchant', 'taxHash', { name: 'Reduced food', rate: 10, isDefault: true })
    commerce.taxClasses.delete('merchant', 'taxHash')

    expect(http.get).toHaveBeenCalledWith('teams/merchant/tax-classes')
    expect(http.post).toHaveBeenCalledWith('teams/merchant/tax-classes', { name: 'Reduced', rate: 10, isDefault: false })
    expect(http.patch).toHaveBeenCalledWith('teams/merchant/tax-classes/taxHash', { name: 'Reduced food', rate: 10, isDefault: true })
    expect(http.delete).toHaveBeenCalledWith('teams/merchant/tax-classes/taxHash')
  })
})
