import type { AgentPrivate, IHttpService, RampProviderInfo } from '@joai/core'
import type { WarpChainName, WarpWalletProvider } from '@joai/warps'

export class WalletsResource {
  constructor(private readonly http: IHttpService) {}

  store(agentUuid: string, provider: WarpWalletProvider, chain: WarpChainName, address: string | null) {
    return this.http.post<AgentPrivate>('wallets', { agent: agentUuid, provider, chain, address })
  }

  delete(agentUuid: string, chain: WarpChainName) {
    return this.http.delete<AgentPrivate>(`wallets?agent=${agentUuid}&chain=${chain}`)
  }

  sort(agentUuid: string, walletOrders: { chain: WarpChainName; order: number }[]) {
    return this.http.post<AgentPrivate>('wallets/sort', { agent: agentUuid, walletOrders })
  }

  getProviders(agentUuid: string) {
    return this.http.get<Record<string, unknown>>(`wallets/providers?agent=${agentUuid}`)
  }

  listRampProviders() {
    return this.http.get<RampProviderInfo[]>('ramp/providers')
  }
}
