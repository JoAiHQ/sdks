import type { ClientProposal, IHttpService, ProposalAnalytics, ProposalCreateInput, ProposalItemInput, ProposalItemUpdateInput, ProposalPricing, ProposalStats, ProposalUpdateInput, SharedProposal } from '@joai/core'

const access = (password?: string) => password ? { headers: { 'X-Proposal-Password': password } } : undefined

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
    return this.http.get<ClientProposal[]>(`proposals${qs ? `?${qs}` : ''}`)
  }

  stats() {
    return this.http.get<ProposalStats>('proposals/stats')
  }

  analytics(params?: { range?: number }) {
    return this.http.get<ProposalAnalytics>(`proposals/analytics${params?.range ? `?range=${params.range}` : ''}`)
  }

  get(id: string) {
    return this.http.get<ClientProposal>(`proposals/${id}`)
  }

  create(data: ProposalCreateInput) {
    return this.http.post<ClientProposal>('proposals', data)
  }

  update(id: string, data: ProposalUpdateInput) {
    return this.http.put<ClientProposal>(`proposals/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<{ deleted: boolean }>(`proposals/${id}`)
  }

  archive(id: string) {
    return this.http.post<ClientProposal>(`proposals/${id}/archive`)
  }

  publish(id: string) {
    return this.http.post<ClientProposal>(`proposals/${id}/publish`)
  }

  setItems(id: string, items: ProposalItemInput[]) {
    return this.http.put<ClientProposal>(`proposals/${id}/items`, { items })
  }

  addItem(id: string, item: ProposalItemInput) {
    return this.http.post<ClientProposal>(`proposals/${id}/items`, item)
  }

  updateItem(id: string, itemId: string, data: ProposalItemUpdateInput) {
    return this.http.put<ClientProposal>(`proposals/${id}/items/${itemId}`, data)
  }

  removeItem(id: string, itemId: string) {
    return this.http.delete<ClientProposal>(`proposals/${id}/items/${itemId}`)
  }

  getShared(slug: string, password?: string) {
    return this.http.get<SharedProposal>(`proposals/shared/${encodeURIComponent(slug)}`, access(password))
  }

  pricing(slug: string, password: string | undefined, itemIds: string[]) {
    return this.http.post<ProposalPricing>(`proposals/shared/${encodeURIComponent(slug)}/pricing`, { itemIds }, access(password))
  }

  confirm(slug: string, password: string | undefined, itemIds: string[]) {
    return this.http.post<SharedProposal>(`proposals/shared/${encodeURIComponent(slug)}/confirm`, { itemIds }, access(password))
  }
}
