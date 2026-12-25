import type { IHttpService } from '@joai/core'
import type { Agent, Proposal, ProposalAction, ProposalPollOption, Swarm } from '@joai/core'
import type { WarpChainName } from '@joai/warps'

export class SwarmsResource {
  constructor(private readonly http: IHttpService) {}

  listSwarms(team: string) {
    return this.http.get<Swarm[]>(`swarms?team=${team}`)
  }

  listAgents(swarm: string) {
    return this.http.get<Agent[]>(`swarms/${swarm}/agents`)
  }

  storeProposal(agent: string, swarm: string, title: string, description: string, actions: ProposalAction[], attachments: string[], poll: ProposalPollOption[]) {
    return this.http.post<Proposal>(`swarms/${swarm}/entities/proposals`, { agent, title, description, actions, attachments, poll })
  }

  finalizeProposal(swarm: string, txHash: string, proposal: string) {
    return this.http.post<void>(`swarms/${swarm}/entities/finalize-proposal`, { tx: txHash, proposal })
  }

  finalizeSignature(swarm: string, txHash: string, proposal: string) {
    return this.http.post<void>(`swarms/${swarm}/entities/finalize-signature`, { tx: txHash, proposal })
  }

  finalizeExecution(chain: WarpChainName, txHash: string, actions?: ProposalAction[]) {
    return this.http.post<void>('swarms/finalize-exec', { chain, tx: txHash, actions: actions || [] })
  }
}
