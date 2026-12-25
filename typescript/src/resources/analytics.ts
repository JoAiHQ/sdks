import { getCortexBaseUrl } from '@joai/core'
import type { AnalyticsConfiguration, AnalyticsIdentity, AppEnv, ContactActivity, IdentifiedSiteEvent, IHttpService } from '@joai/core'

export class AnalyticsResource {
  constructor(private readonly http: IHttpService, private readonly env: AppEnv) {}

  getConfiguration(siteKey: string) {
    return this.http.get<AnalyticsConfiguration>(`sites/analytics-config?key=${encodeURIComponent(siteKey)}`)
  }

  getScriptSnippet(siteKey: string): string {
    return `<script async src="${getCortexBaseUrl(this.env)}/analytics/tracker.js" data-site="${siteKey}"></script>`
  }

  /** Issues a signed identity for the site tracker, bound to one site. */
  identity(siteKey: string) {
    return this.http.get<AnalyticsIdentity>(`analytics/identity?site=${encodeURIComponent(siteKey)}`)
  }

  /** Records a CRM conversion for the caller's authenticated contact only. */
  recordEvent(siteId: string, data: IdentifiedSiteEvent) {
    return this.http.post<ContactActivity>(`sites/${siteId}/analytics/contact-events`, data)
  }

  /** Records a batch of first-party UI events; no contact is required. */
  trackEvents(events: Array<{ id: string; event: string; properties?: Record<string, unknown>; site?: string }>) {
    return this.http.post<void>('tracking/events', { events })
  }
}
