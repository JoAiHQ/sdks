import type { IHttpService } from '@joai/core'

type DeskUploadResponse = {
  media: Array<{ id: string; name: string; mime: string; url: string }>
}

export class DeskResource {
  constructor(private readonly http: IHttpService) {}

  upload(agentUuid: string, roomId: string, files: File[]) {
    const formData = new FormData()
    formData.append('room', roomId)
    files.forEach((file) => formData.append('files[]', file, file.name))
    return this.http.post<DeskUploadResponse>(`agents/${agentUuid}/desk/upload`, formData, { isJson: false })
  }
}
