import type { IHttpService } from '@joai/core'
import type { Cart, Configuration } from '@joai/core'

export type CartCheckout = {
  url: string
}

const cartRequest = { withCartToken: true }

export class CartsResource {
  constructor(private readonly http: IHttpService) {}

  get(provider?: string) {
    return this.http.get<Cart>(provider ? `cart?provider=${provider}` : 'cart', cartRequest)
  }

  add(type: 'product' | 'service' | 'coupon', id: string, quantity = 1, options?: { fresh?: boolean; configuration?: Configuration }) {
    return this.http.post<Cart>('cart/add', { id, type, quantity, ...options }, cartRequest)
  }

  remove(type: 'product' | 'service' | 'coupon', id: string, cartLineId?: number) {
    return this.http.post<Cart>('cart/remove', { id, type, cartLineId }, cartRequest)
  }

  updateQuantity(type: 'product' | 'service' | 'coupon', id: string, quantity: number, cartLineId?: number) {
    return this.http.post<Cart>('cart/quantity', { id, type, quantity, cartLineId }, cartRequest)
  }

  clear() {
    return this.http.post<Cart>('cart/clear', {}, cartRequest)
  }

  checkoutUrl() {
    return this.http.post<CartCheckout>('cart/checkout', {}, cartRequest)
  }

  applyCoupon(code: string, team?: string) {
    return this.http.post<void>('cart/coupon', { code, ...(team ? { team } : {}) }, cartRequest)
  }

  removeCoupon() {
    return this.http.post<void>('cart/coupon/remove', {}, cartRequest)
  }
}
