import type { IHttpService } from '@joai/core'
import type { JoAiClientConfig } from '../client'
import type { Meeting, MeetingJoinInfo, MeetingSpeakerAssignment, MeetingSummary } from '@joai/core'

export class MeetingsResource {
  constructor(
    private readonly http: IHttpService,
    private readonly config: JoAiClientConfig,
  ) {}

  listUpcoming() {
    return this.http.get<Meeting[]>(`teams/${this.config.team}/meetings/upcoming`)
  }

  listCalendar(from: string, to: string) {
    return this.http.get<Meeting[]>(
      `teams/${this.config.team}/meetings/calendar?from=${encodeURIComponent(from)}&to=${encodeURIComponent(to)}`,
    )
  }

  get(id: string) {
    return this.http.get<Meeting>(`meetings/${id}`)
  }

  getSummary(id: string) {
    return this.http.get<MeetingSummary>(`meetings/${id}/summary`)
  }

  join(code: string) {
    return this.http.get<MeetingJoinInfo>(`meetings/join/${code}`)
  }

  cancel(code: string, options?: { reason?: string }) {
    const body = options?.reason ? { reason: options.reason } : {}

    return this.http.post<Meeting>(`meetings/cancel/${code}`, body)
  }

  reschedule(code: string, data: { scheduledAt: string; timezone?: string; note?: string }) {
    return this.http.post<MeetingJoinInfo>(`meetings/reschedule/${code}`, data)
  }

  share(id: string, recipients: { name: string; email: string }[]) {
    return this.http.post<void>(`meetings/${id}/share`, { recipients })
  }

  update(id: string, name: string | null, notify?: boolean, speakers?: MeetingSpeakerAssignment[]) {
    return this.http.put<Meeting>(`meetings/${id}`, { name, ...(notify !== undefined && { notify }), ...(speakers !== undefined && { speakers }) })
  }

  finalize(id: string, notify: boolean) {
    return this.http.post<Meeting>(`meetings/${id}/finalize`, { notify })
  }
}
