import type { IHttpService } from '@joai/core'
import type {
  SharedSocialPost,
  SocialPost,
  SocialPostAnalytics,
  SocialPostConnection,
  SocialPostCreatePayload,
  SocialPostGenerateCaptionPayload,
  SocialPostGeneratedCaption,
  SocialPostPlatform,
  SocialPostScheduleSlot,
  SocialPostStatus,
  SocialPostUpdatePayload,
} from '@joai/core'

export class SocialPostsResource {
  constructor(private readonly http: IHttpService) {}

  connections() {
    return this.http.get<SocialPostConnection[]>('social-posts/connections')
  }

  generateCaption(payload: SocialPostGenerateCaptionPayload) {
    return this.http.post<SocialPostGeneratedCaption>('social-posts/generate-caption', payload)
  }

  bestTimes(params?: { platform?: SocialPostPlatform; accountId?: string | null; limit?: number }) {
    const query = new URLSearchParams()
    if (params?.platform) query.set('platform', params.platform)
    if (params?.accountId) query.set('accountId', params.accountId)
    if (params?.limit) query.set('limit', String(params.limit))
    const qs = query.toString()
    return this.http.get<SocialPostScheduleSlot[]>(`social-posts/best-times${qs ? '?' + qs : ''}`)
  }

  list(params?: { status?: SocialPostStatus; platform?: SocialPostPlatform }) {
    const query = new URLSearchParams()
    if (params?.status) query.set('status', params.status)
    if (params?.platform) query.set('platform', params.platform)
    const qs = query.toString()
    return this.http.get<SocialPost[]>(`social-posts${qs ? '?' + qs : ''}`)
  }

  create(payload: SocialPostCreatePayload) {
    return this.http.post<SocialPost>('social-posts', payload)
  }

  update(id: string, payload: SocialPostUpdatePayload) {
    return this.http.patch<SocialPost>(`social-posts/${id}`, payload)
  }

  schedule(id: string, scheduledAt?: string | null) {
    return this.http.post<SocialPost>(`social-posts/${id}/schedule`, scheduledAt ? { scheduledAt } : {})
  }

  publishNow(id: string) {
    return this.http.post<SocialPost>(`social-posts/${id}/publish-now`, {})
  }

  syncInsights(id: string) {
    return this.http.post<SocialPost>(`social-posts/${id}/sync-insights`, {})
  }

  analytics(days = 30) {
    return this.http.get<SocialPostAnalytics>(`social-posts/analytics?days=${days}`)
  }

  cancel(id: string) {
    return this.http.post<SocialPost>(`social-posts/${id}/cancel`, {})
  }

  retry(id: string) {
    return this.http.post<SocialPost>(`social-posts/${id}/retry`, {})
  }

  share(id: string) {
    return this.http.post<SocialPost>(`social-posts/${id}/share`, {})
  }

  revokeShare(id: string) {
    return this.http.delete<SocialPost>(`social-posts/${id}/share`)
  }

  getShared(token: string) {
    return this.http.get<SharedSocialPost>(`social-posts/shared/${token}`)
  }

  delete(id: string) {
    return this.http.delete<void>(`social-posts/${id}`)
  }
}
