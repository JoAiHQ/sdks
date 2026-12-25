import type { IHttpService, Return, ReturnItemInspection, ReturnStatus } from '@joai/core'

const orderAccessHeaders = (accessToken?: string) => accessToken ? { headers: { 'X-Order-Access-Token': accessToken } } : undefined

export class ReturnsResource {
  constructor(private readonly http: IHttpService) {}

  listForTeam(team?: string) {
    return this.http.get<Return[]>('returns', team ? { headers: { 'X-Team': team } } : undefined)
  }

  list(orderId: string, accessToken?: string) {
    return this.http.get<Return[]>(`orders/${orderId}/returns`, orderAccessHeaders(accessToken))
  }

  create(orderId: string, data: {
    reason: string
    fulfillmentId?: string
    items: { orderItemId: string; quantity: number; condition?: string }[]
  }, accessToken?: string) {
    return this.http.post<Return>(`orders/${orderId}/returns`, data, orderAccessHeaders(accessToken))
  }

  update(id: string, data: {
    status: Exclude<ReturnStatus, 'requested'>
    merchantNote?: string
    refundAmount?: number
    resolution?: number
    returnShippingCostPayer?: number
    items?: ReturnItemInspection[]
  }) {
    return this.http.patch<Return>(`returns/${id}`, data)
  }

  withdraw(data: {
    orderId: string
    email: string
    name: string
    statement?: string
  }) {
    return this.http.post<Return>('withdrawals', data)
  }
}
