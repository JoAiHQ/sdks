import type { IHttpService, Media, MediaAspectRatio } from '@joai/core'

export type MediaUploadType = 'brand' | 'reference' | 'template' | 'output' | 'preview'

export type AttachedMedia = {
  id: string
  custom_properties?: Record<string, unknown> | null
}


export class MediaResource {
  constructor(private readonly http: IHttpService) {}

  listPublic(params?: { tags?: string; team?: string; mime?: string }) {
    const query = new URLSearchParams()
    if (params?.tags) query.set('tags', params.tags)
    if (params?.team) query.set('team', params.team)
    if (params?.mime) query.set('mime', params.mime)
    const qs = query.toString()
    return this.http.get<Media[]>(`media/public${qs ? '?' + qs : ''}`)
  }

  upload(data: { team: string; file?: File; fileUrl?: string; fileName?: string; mimeType?: string; type: MediaUploadType; aspect?: MediaAspectRatio; label?: string; tags?: string[]; copyright?: string; aiGenerated?: boolean }) {
    const { team, file, fileUrl, fileName, mimeType, type, aspect, label, tags, copyright, aiGenerated } = data

    if (file) {
      const formData = new FormData()
      formData.append('file', file, file.name)
      formData.append('type', type)
      if (aspect) formData.append('aspect', aspect)
      if (label) formData.append('label', label)
      if (tags) tags.forEach((t) => formData.append('tags[]', t))
      if (copyright) formData.append('copyright', copyright)
      if (aiGenerated) formData.append('aiGenerated', '1')

      return this.http.post<Media>('media', formData, { headers: { 'X-Team': team } })
    }

    return this.http.post<Media>(
      'media',
      { fileUrl, fileName, mimeType, type, aspect, label, tags, copyright, aiGenerated },
      { headers: { 'X-Team': team } }
    )
  }

  list(team: string, params?: { page?: number; mime?: string }) {
    const query = new URLSearchParams()
    query.set('page', String(params?.page ?? 1))
    if (params?.mime) query.set('mime', params.mime)

    return this.http.get<Media[]>(`media?${query.toString()}`, { headers: { 'X-Team': team } })
  }

  get(team: string, mediaId: string) {
    return this.http.get<Media>(`media/${mediaId}`, { headers: { 'X-Team': team } })
  }

  delete(team: string, mediaId: string) {
    return this.http.delete<void>(`media/${mediaId}`, { headers: { 'X-Team': team } })
  }

  update(team: string, mediaId: string, data: { name: string; copyright?: string | null; aiGenerated?: boolean }) {
    return this.http.put<Media>(`media/${mediaId}`, data, { headers: { 'X-Team': team } })
  }

  updateTags(team: string, mediaId: string, tags: string[]) {
    return this.http.put<Media>(`media/${mediaId}/tags`, { tags }, { headers: { 'X-Team': team } })
  }

  /** Download the stored bytes of a media item as a File (used to re-edit existing images). */
  async download(team: string, mediaId: string, name: string, mime: string): Promise<File> {
    const url = `${this.http.baseUrl}/media/${mediaId}/download`
    const headers: Record<string, string> = { 'X-Team': team }
    if (this.http.authToken) headers['Authorization'] = `Bearer ${this.http.authToken}`

    const res = await fetch(url, { headers })
    if (!res.ok) throw new Error(`Failed to download media (${res.status})`)
    const blob = await res.blob()
    return new File([blob], name, { type: mime })
  }
}
