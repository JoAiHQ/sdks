import type { IHttpService } from '@joai/core'
import type {
  Artifact,
  ArtifactCreatePayload,
  ArtifactDeliverPayload,
  ArtifactDelivery,
  ArtifactDeliveryPreview,
  ArtifactStatus,
  ArtifactType,
  ArtifactUpdatePayload,
  SharedArtifact,
} from '@joai/core'

export type ArtifactListParams = {
  type?: ArtifactType
  status?: ArtifactStatus
  contactId?: string
  orderId?: string
  ids?: string[] | string
  page?: number
  perPage?: number
}

export class ArtifactsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: ArtifactListParams) {
    const query = new URLSearchParams()
    if (params?.type) query.set('type', params.type)
    if (params?.status) query.set('status', params.status)
    if (params?.contactId) query.set('contactId', params.contactId)
    if (params?.orderId) query.set('orderId', params.orderId)
    if (params?.ids) {
      const ids = Array.isArray(params.ids) ? params.ids.join(',') : params.ids
      if (ids) query.set('ids', ids)
    }
    if (params?.page != null) query.set('page', String(params.page))
    if (params?.perPage != null) query.set('perPage', String(params.perPage))
    const qs = query.toString()
    return this.http.get<Artifact[]>(`artifacts${qs ? `?${qs}` : ''}`)
  }

  get(id: string) {
    return this.http.get<Artifact>(`artifacts/${id}`)
  }

  getShared(id: string, password?: string) {
    return this.http.get<SharedArtifact>(`artifacts/shared/${encodeURIComponent(id)}`, {
      headers: password ? { 'X-Artifact-Password': password } : undefined,
    })
  }

  create(payload: ArtifactCreatePayload) {
    return this.http.post<Artifact>('artifacts', payload)
  }

  update(id: string, payload: ArtifactUpdatePayload) {
    return this.http.patch<Artifact>(`artifacts/${id}`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`artifacts/${id}`)
  }

  deliver(payload: ArtifactDeliverPayload) {
    return this.http.post<ArtifactDelivery[]>('artifacts/deliver', payload)
  }

  previewDelivery(payload: ArtifactDeliverPayload) {
    return this.http.post<ArtifactDeliveryPreview>('artifacts/preview-delivery', payload)
  }
}
