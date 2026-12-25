import type { CreateHookPayload, Hook, HookSample, IHttpService } from '@joai/core'

export class HooksResource {
  constructor(private readonly http: IHttpService) {}

  list(agentId: string) {
    return this.http.get<Hook[]>(`hooks?agent=${agentId}`)
  }

  create(agentId: string, payload: CreateHookPayload) {
    return this.http.post<Hook>(`hooks?agent=${agentId}`, payload)
  }

  sample(agentId: string, source: string) {
    return this.http.get<HookSample>(`hooks/sample?agent=${agentId}&source=${encodeURIComponent(source)}`)
  }

  secret(agentId: string, source: string) {
    return this.http.get<{ source: string; secret: string }>(`agents/${agentId}/hooks/${encodeURIComponent(source)}/secret`)
  }

  rotateSecret(agentId: string, source: string) {
    return this.http.post<{ source: string; secret: string }>(`agents/${agentId}/hooks/${encodeURIComponent(source)}/secret/rotate`)
  }

  toggle(agentId: string, hookId: string) {
    return this.http.post<Hook>(`hooks/${hookId}/toggle?agent=${agentId}`)
  }

  removeByHook(agentId: string, hookId: string) {
    return this.http.delete<void>(`hooks?agent=${agentId}&hookId=${encodeURIComponent(hookId)}`)
  }

  removeByWarp(agentId: string, warpIdentifier: string) {
    return this.http.delete<void>(`hooks?agent=${agentId}&warpIdentifier=${encodeURIComponent(warpIdentifier)}`)
  }
}
