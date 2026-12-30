import type {
  ClientProposal,
  IHttpService,
  ProposalAnalytics,
  ProposalCreateInput as CoreProposalCreateInput,
  ProposalItemInput,
  ProposalItemUpdateInput,
  ProposalPricing,
  ProposalStats,
  ProposalUpdateInput as CoreProposalUpdateInput,
  SharedProposal,
} from '@joai/core'
import type { ProposalPaymentMilestone, ProposalPaymentMilestoneInput } from './payment-milestones.ts'

const access = (password?: string) => password ? { headers: { 'X-Proposal-Password': password } } : undefined

export type ProposalCreateInput = CoreProposalCreateInput & {
  locale?: string
  paymentMilestones?: ProposalPaymentMilestoneInput[]
}

export type ProposalUpdateInput = CoreProposalUpdateInput & {
  locale?: string
  paymentMilestones?: ProposalPaymentMilestoneInput[]
}

export type ClientProposalWithPaymentMilestones = ClientProposal & {
  paymentMilestones?: ProposalPaymentMilestone[]
}

export type SharedProposalWithPaymentMilestones = SharedProposal & {
  paymentMilestones?: ProposalPaymentMilestone[]
}

export type ProposalListParams = {
  page?: number
  perPage?: number
  includeArchived?: boolean
}

/**
 * Team-scoped proposal endpoints. Create the client with `createClient({ team })`
 * so the team travels as the default `X-Team` header.
 */
export class ProposalsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: ProposalListParams) {
    const query = new URLSearchParams()
    if (params?.page != null) query.set('page', String(params.page))
    if (params?.perPage != null) query.set('perPage', String(params.perPage))
    if (params?.includeArchived != null) query.set('includeArchived', String(params.includeArchived))
    const qs = query.toString()
    return this.http.get<ClientProposalWithPaymentMilestones[]>(`proposals${qs ? `?${qs}` : ''}`)
  }

  stats() {
    return this.http.get<ProposalStats>('proposals/stats')
  }

  analytics(params?: { range?: number }) {
    return this.http.get<ProposalAnalytics>(`proposals/analytics${params?.range ? `?range=${params.range}` : ''}`)
  }

  get(id: string) {
    return this.http.get<ClientProposalWithPaymentMilestones>(`proposals/${id}`)
  }

  create(data: ProposalCreateInput) {
    return this.http.post<ClientProposalWithPaymentMilestones>('proposals', data)
  }

  update(id: string, data: ProposalUpdateInput) {
    return this.http.put<ClientProposalWithPaymentMilestones>(`proposals/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<{ deleted: boolean }>(`proposals/${id}`)
  }

  archive(id: string) {
    return this.http.post<ClientProposalWithPaymentMilestones>(`proposals/${id}/archive`)
  }

  publish(id: string) {
    return this.http.post<ClientProposalWithPaymentMilestones>(`proposals/${id}/publish`)
  }

  setItems(id: string, items: ProposalItemInput[]) {
    return this.http.put<ClientProposalWithPaymentMilestones>(`proposals/${id}/items`, { items })
  }

  addItem(id: string, item: ProposalItemInput) {
    return this.http.post<ClientProposalWithPaymentMilestones>(`proposals/${id}/items`, item)
  }

  updateItem(id: string, itemId: string, data: ProposalItemUpdateInput) {
    return this.http.put<ClientProposalWithPaymentMilestones>(`proposals/${id}/items/${itemId}`, data)
  }

  removeItem(id: string, itemId: string) {
    return this.http.delete<ClientProposalWithPaymentMilestones>(`proposals/${id}/items/${itemId}`)
  }

  getShared(slug: string, password?: string) {
    return this.http.get<SharedProposalWithPaymentMilestones>(`proposals/shared/${encodeURIComponent(slug)}`, access(password))
  }

  pricing(slug: string, password: string | undefined, itemIds: string[]) {
    return this.http.post<ProposalPricing>(`proposals/shared/${encodeURIComponent(slug)}/pricing`, { itemIds }, access(password))
  }

  confirm(slug: string, password: string | undefined, itemIds: string[]) {
    return this.http.post<SharedProposalWithPaymentMilestones>(`proposals/shared/${encodeURIComponent(slug)}/confirm`, { itemIds }, access(password))
  }
}
