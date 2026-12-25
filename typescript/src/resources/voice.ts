import type { IAppResponse, IHttpService } from '@joai/core'

type TranscriptionResponse = {
  text: string
  language?: string | null
  duration?: number | null
}

export class VoiceResource {
  constructor(private readonly http: IHttpService) {}

  transcribe(teamSlug: string, audio: File, language?: string | null, prompt?: string | null): Promise<IAppResponse<TranscriptionResponse>> {
    const formData = new FormData()
    formData.append('audio', audio, audio.name)
    formData.append('team', teamSlug)
    if (language) formData.append('language', language)
    if (prompt) formData.append('prompt', prompt)
    return this.http.post<TranscriptionResponse>('transcribe', formData, { isJson: false })
  }
}
