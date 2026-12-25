import type { IHttpService } from '@joai/core'
import type {
  Campaign,
  CampaignAudiencePreview,
  CampaignAudiencePreviewPayload,
  CampaignChannelStatus,
  CampaignCreatePayload,
  CampaignRecipient,
  CampaignRecipientStatus,
  CampaignSendTestDraftPayload,
  CampaignStats,
  CampaignSubscribePayload,
  CampaignSubscription,
  CampaignTemplate,
  CampaignTemplatePayload,
  CampaignUpdatePayload,
} from '@joai/core'

export class CampaignsResource {
  constructor(private readonly http: IHttpService) {}

  stats() {
    return this.http.get<CampaignStats>('campaigns/stats')
  }

  /** Public double opt-in subscription; the client's X-Team header selects the team. */
  subscribe(payload: CampaignSubscribePayload) {
    return this.http.post<CampaignSubscription>('campaigns/subscribe', payload)
  }

  channelStatus() {
    return this.http.get<CampaignChannelStatus>('campaigns/channel-status')
  }

  templates() {
    return this.http.get<CampaignTemplate[]>('campaign-templates')
  }

  createTemplate(payload: CampaignTemplatePayload) {
    return this.http.post<CampaignTemplate>('campaign-templates', payload)
  }

  updateTemplate(id: string, payload: CampaignTemplatePayload) {
    return this.http.put<CampaignTemplate>(`campaign-templates/${id}`, payload)
  }

  deleteTemplate(id: string) {
    return this.http.delete<void>(`campaign-templates/${id}`)
  }

  list(params?: { archived?: boolean }) {
    const query = params?.archived ? '?archived=1' : ''
    return this.http.get<Campaign[]>(`campaigns${query}`)
  }

  get(id: string) {
    return this.http.get<Campaign>(`campaigns/${id}`)
  }

  recipients(id: string, params?: { status?: CampaignRecipientStatus; page?: number; perPage?: number }) {
    const search = new URLSearchParams()

    if (params?.status) search.set('status', params.status)
    if (params?.page) search.set('page', String(params.page))
    if (params?.perPage) search.set('perPage', String(params.perPage))

    const query = search.toString()
    return this.http.get<CampaignRecipient[]>(`campaigns/${id}/recipients${query ? `?${query}` : ''}`)
  }

  retry(id: string, payload?: { contactIds?: string[]; installIds?: string[] }) {
    return this.http.post<{ retried: number }>(`campaigns/${id}/retry`, payload ?? {})
  }

  previewAudience(payload: CampaignAudiencePreviewPayload) {
    return this.http.get<CampaignAudiencePreview>(`campaigns/audience-preview${audiencePreviewQuery(payload)}`)
  }

  create(payload: CampaignCreatePayload) {
    return this.http.post<Campaign>('campaigns', payload)
  }

  update(id: string, payload: CampaignUpdatePayload) {
    return this.http.put<Campaign>(`campaigns/${id}`, payload)
  }

  submitForApproval(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/submit`)
  }

  duplicate(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/duplicate`)
  }

  refreshApproval(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/refresh`)
  }

  send(id: string, payload?: { scheduledAt?: string }) {
    return this.http.post<Campaign>(`campaigns/${id}/send`, payload ?? {})
  }

  sendTest(id: string, payload: { contactId?: string; installId?: string; email?: string; variant?: 'a' | 'b' }) {
    return this.http.post<void>(`campaigns/${id}/send-test`, payload)
  }

  /** Test-send current form fields without creating a campaign. */
  sendTestDraft(payload: CampaignSendTestDraftPayload) {
    return this.http.post<void>('campaigns/send-test', payload)
  }

  cancelSchedule(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/cancel-schedule`)
  }

  cancel(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/cancel`)
  }

  archive(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/archive`)
  }

  unarchive(id: string) {
    return this.http.post<Campaign>(`campaigns/${id}/unarchive`)
  }

  delete(id: string) {
    return this.http.delete<void>(`campaigns/${id}`)
  }
}

const audiencePreviewQuery = (payload: CampaignAudiencePreviewPayload) => {
  const search = new URLSearchParams()

  if ('campaignId' in payload) {
    search.set('campaignId', payload.campaignId)
  } else {
    search.set('channel', payload.channel)
    if (payload.segmentId) search.set('segmentId', payload.segmentId)
    if (payload.tags?.length) search.set('tags', payload.tags.join(','))
    if (payload.contactIds?.length) search.set('contactIds', payload.contactIds.join(','))
    if (payload.installIds?.length) search.set('installIds', payload.installIds.join(','))
  }

  const query = search.toString()
  return query ? `?${query}` : ''
}
