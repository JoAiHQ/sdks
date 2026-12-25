import { CartsResource } from './carts'

describe('CartsResource.applyCoupon', () => {
  it('sends team when provided', () => {
    const http = { post: jest.fn() }
    const carts = new CartsResource(http as any)

    carts.applyCoupon('SAVE10', 'genuss')

    expect(http.post).toHaveBeenCalledWith('cart/coupon', { code: 'SAVE10', team: 'genuss' }, { withCartToken: true })
  })

  it('omits team when unset', () => {
    const http = { post: jest.fn() }
    const carts = new CartsResource(http as any)

    carts.applyCoupon('SAVE10')

    expect(http.post).toHaveBeenCalledWith('cart/coupon', { code: 'SAVE10' }, { withCartToken: true })
  })
})

describe('CartsResource.checkoutUrl', () => {
  it('uses the team configured on the client', () => {
    const http = { post: jest.fn() }
    const carts = new CartsResource(http as any)

    carts.checkoutUrl()

    expect(http.post).toHaveBeenCalledWith('cart/checkout', {}, { withCartToken: true })
  })
})

describe('configured cart lines', () => {
  it('identifies the exact line when changing quantity or removing it', () => {
    const http = { post: jest.fn() }
    const carts = new CartsResource(http as any)

    carts.updateQuantity('product', 'variant', 3, 42)
    carts.remove('product', 'variant', 42)

    expect(http.post).toHaveBeenNthCalledWith(1, 'cart/quantity', { id: 'variant', type: 'product', quantity: 3, cartLineId: 42 }, { withCartToken: true })
    expect(http.post).toHaveBeenNthCalledWith(2, 'cart/remove', { id: 'variant', type: 'product', cartLineId: 42 }, { withCartToken: true })
  })
})
