import type { IHttpService } from '@joai/core'
import type {
  CalendarFeed,
  CalendarFeedInput,
  CalendarFeedSyncResult,
  CalendarStatus,
  EmailSignature,
  EmbedStatus,
  Integration,
  IntegrationType,
  SocialBot,
  SnmInventoryImportResult,
  SocialPlatform,
  XIntegrationStatus,
} from '@joai/core'

type CalendarEvent = {
  externalId: string
  title: string
  description?: string
  startAt: string
  endAt: string
  timezone?: string
  location?: string
  allDay: boolean
}

type PushCalendarEventsPayload = {
  events: CalendarEvent[]
  syncWindowFrom: string
  syncWindowTo: string
}

type PushCalendarEventsResponse = {
  synced: boolean
  pendingEvents: (CalendarEvent & { id: number })[]
}

export class IntegrationsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, page = 1) {
    return this.http.get<Integration[]>(`integrations?agent=${agent}&page=${page}`)
  }

  delete(id: string) {
    return this.http.delete<void>(`integrations/${id}`)
  }

  update(id: string, data: { meta?: Record<string, string | null> }) {
    return this.http.put<Integration>(`integrations/${id}`, data)
  }

  toggle(id: string) {
    return this.http.post<Integration>(`integrations/${id}/toggle`)
  }

  updateEmailSignature(agent: string, data: EmailSignature) {
    return this.http.put<Integration>(`integrations/email/${agent}/signature`, data)
  }

  storeBot(platform: SocialPlatform, agent: string, data: Record<string, unknown>) {
    return this.http.post<SocialBot>(`integrations/${platform}/${agent}/bot`, data)
  }

  getBot(platform: SocialPlatform, agent: string) {
    return this.http.get<SocialBot | null>(`integrations/${platform}/${agent}/bot`)
  }

  storeWhatsAppEmbeddedSignup(agent: string, data: { code: string; phoneNumberId: string; businessAccountId: string }) {
    return this.http.post<SocialBot>('integrations/whatsapp/' + agent + '/embedded-signup', data)
  }

  reconfigureWhatsAppWebhook(agent: string) {
    return this.http.post<{ reconfigured: boolean }>('integrations/whatsapp/' + agent + '/reconfigure')
  }

  getXStatus(agent: string) {
    return this.http.get<XIntegrationStatus>('integrations/x/' + agent + '/status')
  }

  setupX(agent: string) {
    return this.http.post<{ enabled: boolean; integrationId: string }>('integrations/x/' + agent + '/setup')
  }

  getCalendarStatus(agent: string) {
    return this.http.get<CalendarStatus>('integrations/calendar/' + agent)
  }

  syncCalendar(agent: string) {
    return this.http.post<{ synced: boolean }>('integrations/calendar/' + agent + '/sync')
  }

  connectCalendar(agent: string, provider: 'google' | 'microsoft') {
    return this.http.post<{ url: string }>('integrations/calendar/' + agent + '/connect/' + provider)
  }

  deleteCalendar(agent: string) {
    return this.http.delete<void>('integrations/calendar/' + agent)
  }

  getEmbedStatus(agentUuid: string) {
    return this.http.get<EmbedStatus>('integrations/embed/' + agentUuid)
  }

  setupEmbed(agentUuid: string, allowedDomains?: string[]) {
    return this.http.post<EmbedStatus>('integrations/embed/' + agentUuid + '/setup', { allowedDomains })
  }

  connectDeviceCalendar(agent: string, timezone: string | null) {
    return this.http.post<{ connected: boolean; provider: string; integrationId: number }>(
      'integrations/calendar/' + agent + '/connect/apple',
      { timezone }
    )
  }

  pushCalendarEvents(agent: string, payload: PushCalendarEventsPayload) {
    return this.http.post<PushCalendarEventsResponse>('integrations/calendar/' + agent + '/push-events', payload)
  }

  confirmDevicePush(agent: string, eventIds: number[]) {
    return this.http.post<{ confirmed: boolean }>('integrations/calendar/' + agent + '/confirm-push', { eventIds })
  }

  listCalendarFeeds() {
    return this.http.get<CalendarFeed[]>('calendar/feeds')
  }

  createCalendarFeed(data: CalendarFeedInput) {
    return this.http.post<CalendarFeed>('calendar/feeds', data)
  }

  updateCalendarFeed(id: string, data: Partial<CalendarFeedInput>) {
    return this.http.patch<CalendarFeed>('calendar/feeds/' + id, data)
  }

  deleteCalendarFeed(id: string) {
    return this.http.delete<void>('calendar/feeds/' + id)
  }

  syncCalendarFeed(id: string) {
    return this.http.post<CalendarFeedSyncResult>('calendar/feeds/' + id + '/sync')
  }

  setup(type: IntegrationType, agent: string, data?: Record<string, unknown>) {
    return this.http.post<Integration>(`integrations/${type}/${agent}/setup`, data ?? {})
  }

  uploadSnmInventory(agent: string, file: File, syncAt = new Date().toISOString()) {
    const form = new FormData()
    form.append('file', file)

    return this.http.post<SnmInventoryImportResult>(`integrations/snm/${agent}/inventory/upload`, form, {
      headers: { 'X-SNM-Sync-At': syncAt },
    })
  }

  rotateSnmKey(agent: string) {
    return this.http.post<Integration>(`integrations/snm/${agent}/rotate-key`)
  }
}
