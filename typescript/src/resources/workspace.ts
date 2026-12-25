import type { IHttpService, WorkspaceCloudFile, WorkspaceInfo } from '@joai/core'

export class WorkspaceResource {
  constructor(private readonly http: IHttpService) {}

  register(teamId: string, deviceId: string, deviceName: string, deviceType: string, workspacePath: string, encryptionKeyHash: string, platformVersion: string, name?: string) {
    const isNumeric = /^\d+$/.test(teamId)
    const body: Record<string, unknown> = {
      deviceId,
      deviceName,
      deviceType,
      workspacePath,
      encryptionKeyHash,
      platformVersion,
      ...(name != null ? { name } : {}),
    }
    if (isNumeric) body.teamId = Number(teamId)
    else body.team = teamId
    return this.http.post<WorkspaceInfo>('workspaces/register', body)
  }

  get(teamIdOrSlug: string) {
    const isNumeric = /^\d+$/.test(teamIdOrSlug)
    const query = isNumeric ? `teamId=${teamIdOrSlug}` : `team=${encodeURIComponent(teamIdOrSlug)}`
    return this.http.get<WorkspaceInfo[]>(`workspaces?${query}`)
  }

  files(workspaceId: string, opts?: { path?: string; offset?: number; limit?: number }) {
    const params = new URLSearchParams()
    if (opts?.path != null) params.set('path', opts.path)
    if (opts?.offset != null) params.set('offset', String(opts.offset))
    if (opts?.limit != null) params.set('limit', String(opts.limit))
    const q = params.toString()
    return this.http.get<WorkspaceCloudFile[]>(`workspaces/${workspaceId}/files${q ? `?${q}` : ''}`)
  }

  uploadFile(workspaceId: string, file: File, pathOverride?: string) {
    const path = pathOverride ?? file.name
    const form = new FormData()
    form.append('file', file)
    form.append('path', path)
    return this.http.post<unknown>(`workspaces/${workspaceId}/files/upload`, form, { isJson: false })
  }

  delete(id: string) {
    return this.http.delete<void>(`workspaces/${id}`)
  }
}
