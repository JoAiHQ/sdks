import type { CouponCode, CouponCodeRedemption, CouponCondition, CouponType, IHttpService, Coupon, CouponRestrictedItem, TranslatableValue, Voucher } from '@joai/core'

export type CouponPayload = {
  code: string
  name?: TranslatableValue
  percent?: number | null
  amount?: number | null
  price?: number | null
  type?: CouponType
  voucherValidityDays?: number | null
  digital?: boolean
  active?: boolean
  public?: boolean
  condition?: CouponCondition
  restrictedItems?: CouponRestrictedItem[] | null
  usesLeft?: number | null
  expiresAt?: string | null
  media?: string[]
}

export class CouponsResource {
  constructor(private readonly http: IHttpService) {}

  list(team: string, options?: { public?: boolean }) {
    const qs = options?.public ? `?team=${encodeURIComponent(team)}` : ''
    return this.http.get<Coupon[]>(`coupons${qs}`, options?.public ? {} : { headers: { 'X-Team': team } })
  }

  get(id: string) {
    return this.http.get<Coupon>(`coupons/${id}`)
  }

  create(team: string, data: CouponPayload) {
    return this.http.post<Coupon>('coupons', data, { headers: { 'X-Team': team } })
  }

  update(id: string, data: Partial<CouponPayload> & { clearExpiry?: boolean }) {
    return this.http.put<Coupon>(`coupons/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`coupons/${id}`)
  }

  listCodes(couponId: string, team: string) {
    return this.http.get<CouponCode[]>(`coupons/${couponId}/codes`, { headers: { 'X-Team': team } })
  }

  issueCodes(
    couponId: string,
    team: string,
    data: {
      quantity?: number
      contactId?: string
      orderId?: string
      email?: string
      name?: string
      expiresAt?: string
      validForMinutes?: number
    }
  ) {
    return this.http.post<CouponCode[]>(`coupons/${couponId}/codes`, data, { headers: { 'X-Team': team } })
  }

  getCode(code: string, team: string) {
    return this.http.get<CouponCode>(`coupon-codes/${encodeURIComponent(code)}`, { headers: { 'X-Team': team } })
  }

  redeemCode(code: string, team: string, data: { amount?: number | null; orderId?: string; meetingId?: string; via?: string }) {
    return this.http.post<{ redemption: CouponCodeRedemption; code: CouponCode }>(`coupon-codes/${encodeURIComponent(code)}/redeem`, data, { headers: { 'X-Team': team } })
  }

  voidCode(code: string, team: string) {
    return this.http.delete<CouponCode>(`coupon-codes/${encodeURIComponent(code)}`, { headers: { 'X-Team': team } })
  }

  getVoucher(team: string, code: string) {
    return this.http.get<Voucher>(`voucher/${encodeURIComponent(team)}/${encodeURIComponent(code)}`)
  }

  generateVoucherPass(team: string, code: string, platform: 'apple' | 'google') {
    return this.http.post<{ url: string }>(`voucher/${encodeURIComponent(team)}/${encodeURIComponent(code)}/pass`, { platform })
  }
}
