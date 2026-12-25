import type {
  IHttpService,
  Install,
  InstallClaimPayload,
  InstallOptOutPayload,
  InstallRegisterPayload,
} from '@joai/core'

export class InstallsResource {
  constructor(private readonly http: IHttpService) {}

  /** Team-manager listing of device installs (includes anonymous). */
  list(params?: { pushStatus?: Install['pushStatus']; perPage?: number; page?: number; q?: string }) {
    const search = new URLSearchParams()
    if (params?.pushStatus) search.set('pushStatus', params.pushStatus)
    if (params?.perPage) search.set('perPage', String(params.perPage))
    if (params?.page) search.set('page', String(params.page))
    if (params?.q?.trim()) search.set('q', params.q.trim())
    const query = search.toString()
    return this.http.get<Install[]>(`installs${query ? `?${query}` : ''}`)
  }

  /** Upsert a device install for the current team (`X-Team`). Works anonymously or signed-in. */
  register(data: InstallRegisterPayload) {
    return this.http.post<Install>('installs', data)
  }

  /** Attach the signed-in user (and their contact, when present) to an existing install. */
  claim(data: InstallClaimPayload) {
    return this.http.post<Install>('installs/claim', data)
  }

  /** Mark push as opted out / unavailable for this provider device ref. */
  optOut(data: InstallOptOutPayload) {
    return this.http.post<Install>('installs/opt-out', data)
  }
}
