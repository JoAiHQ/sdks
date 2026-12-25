import type { Entity, IHttpService, Proposal } from '@joai/core'

export class EntitiesResource {
  constructor(private readonly http: IHttpService) {}

  get(entityId: string, withParams?: string[]) {
    const queries = withParams && withParams.length > 0 ? `with=${withParams.join(',')}` : ''
    return this.http.get<Entity>(`entities/${entityId}?${queries}`)
  }

  listProposals(entityId: string, page = 1) {
    return this.http.get<Proposal[]>(`proposals?entity=${entityId}&page=${page}`)
  }

  getProposal(proposalId: string, withParams?: string[]) {
    const queries = withParams && withParams.length > 0 ? `with=${withParams.join(',')}` : ''
    return this.http.get<Proposal>(`proposals/${proposalId}?${queries}`)
  }
}
