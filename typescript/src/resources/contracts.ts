import type { IHttpService } from '@joai/core'
import type { Contract, ContractCategoryName, ContractVersion } from '@joai/core'

export class ContractsResource {
  constructor(private readonly http: IHttpService) {}

  list(agentUuid: string) {
    return this.http.get<Contract[]>(`contracts?agent=${agentUuid}`)
  }

  get(uuid: string) {
    return this.http.get<Contract>(`contracts/${uuid}`)
  }

  create(agentUuid: string, name: string, chain: string, category: ContractCategoryName = 'default', isPublic = false, description?: string) {
    return this.http.post<Contract>('contracts', { agent: agentUuid, name, chain, category, public: isPublic, description })
  }

  update(uuid: string, data: { name?: string; description?: string }) {
    return this.http.put<Contract>(`contracts/${uuid}`, data)
  }

  delete(uuid: string) {
    return this.http.delete<void>(`contracts/${uuid}`)
  }

  deploy(uuid: string, env: string, txHash: string, type: 'deploy' | 'upgrade') {
    return this.http.post<ContractVersion>(`contracts/${uuid}/deployment`, { env, tx: txHash, type })
  }

  setAddress(uuid: string, env: string, address: string) {
    return this.http.post<Contract>(`contracts/${uuid}/addresses`, { env, address })
  }

  resetAddress(uuid: string, env: string) {
    return this.http.post<Contract>(`contracts/${uuid}/reset`, { env })
  }

  listVersions(uuid: string) {
    return this.http.get<ContractVersion[]>(`contracts/${uuid}/versions`)
  }

  uploadAbi(uuid: string, file: File) {
    const fd = new FormData()
    fd.append('abi', file)
    return this.http.post<Contract>(`contracts/${uuid}/abi`, fd, { isJson: false })
  }

  uploadCode(uuid: string, versionId: number, file: File) {
    const fd = new FormData()
    fd.append('wasm', file)
    return this.http.post<void>(`contracts/${uuid}/versions/${versionId}/code`, fd, { isJson: false })
  }

  getCode(uuid: string, versionId: number) {
    return this.http.get<{ code: string }>(`contracts/${uuid}/versions/${versionId}/code`)
  }

  prepareVerification(uuid: string, data: { env: string; sourceCode: object; dockerImage?: string }) {
    return this.http.post<{ message: string }>(`contracts/${uuid}/verify/prepare`, data)
  }

  submitVerification(uuid: string, data: { env: string; signature: string }) {
    return this.http.post<{ taskId: string | null; contract: Contract }>(`contracts/${uuid}/verify`, data)
  }
}
