import type { HashidInput, IHttpService, MetricSource, Site, SiteBrand, SiteType, SiteUptime } from '@joai/core'

export type SiteListParams = {
  team: string
  monthlyReport?: boolean
}

export type SiteEventMetric = {
  event: string
  count: number
  uniqueActors: number
}

export type SiteEventMetricPoint = {
  date: string
  count: number
  uniqueActors: number
}

export type SiteAnalyticsLivePath = {
  path: string
  pageViews: number
}

export type SiteAnalyticsShare = {
  enabled: boolean
  token: string | null
  path: string | null
  includeLive: boolean
  passwordProtected: boolean
  expiresAt: string | null
  lastViewedAt: string | null
}

export type SiteAnalyticsLive = {
  source: 'analytics'
  site: string
  minutes: number
  uniqueVisitors: number
  pageViews: number
  topPaths: SiteAnalyticsLivePath[]
}

export type SiteEventPropertyValue = {
  value: string
  count: number
}

export type SiteEventProperties = {
  source: 'events'
  app: string
  team: string
  from: string
  to: string
  dimensions: Partial<Record<'channel' | 'plan' | 'locale' | 'platform', SiteEventPropertyValue[]>>
}

export type SiteEventMetrics = {
  source: 'events'
  app: string
  team: string
  from: string
  to: string
  total: number
  uniqueActors: number
  events: SiteEventMetric[]
  series: SiteEventMetricPoint[]
}

export class SitesResource {
  constructor(private readonly http: IHttpService) {}

  brands() {
    return this.http.get<SiteBrand[]>('sites/brands')
  }

  list(params: SiteListParams) {
    const query = new URLSearchParams({ team: params.team })
    if (params.monthlyReport != null) query.set('monthlyReport', String(params.monthlyReport))
    return this.http.get<Site[]>(`sites?${query.toString()}`)
  }

  create(
    teamSlug: string,
    data: {
      name: string
      url?: string | null
      type?: SiteType
      contactId?: string | null
      metricsSource?: MetricSource | null
      metricsResource?: string | null
      analyticsDomains?: string[]
      monthlyReport?: boolean
    }
  ) {
    return this.http.post<Site>('sites', { team: teamSlug, ...data })
  }

  provision(teamSlug: string, brandSlug: string, data?: { settings?: Record<string, unknown> }) {
    return this.http.post<Site>(`sites/${encodeURIComponent(brandSlug)}/provision`, data ?? {}, {
      headers: { 'X-Team': teamSlug },
    })
  }

  resolve(teamSlug: string, brandSlug?: string) {
    const query = brandSlug
      ? `team=${encodeURIComponent(teamSlug)}&brand=${encodeURIComponent(brandSlug)}`
      : `team=${encodeURIComponent(teamSlug)}`
    return this.http.get<Site>(`sites/resolve?${query}`)
  }

  resolveByDomain(domain: string) {
    return this.http.get<Site>(`sites/resolve?domain=${encodeURIComponent(domain)}`)
  }

  uptime(siteId: HashidInput) {
    return this.http.get<SiteUptime>(`sites/${siteId}/uptime`)
  }

  analyticsShare(siteId: HashidInput) {
    return this.http.get<SiteAnalyticsShare>(`sites/${siteId}/analytics-share`)
  }

  createAnalyticsShare(
    siteId: HashidInput,
    data?: { includeLive?: boolean; expiresInDays?: number | null; password?: string | null }
  ) {
    return this.http.post<SiteAnalyticsShare>(`sites/${siteId}/analytics-share`, data ?? {})
  }

  createAnalyticsHandoff(siteId: HashidInput) {
    return this.http.post<{ code: string; expiresIn: number }>(`sites/${siteId}/analytics-handoff`, {})
  }

  deleteAnalyticsShare(siteId: HashidInput) {
    return this.http.delete<SiteAnalyticsShare>(`sites/${siteId}/analytics-share`)
  }

  analyticsLive(siteId: HashidInput, params?: { minutes?: number }) {
    const query = params?.minutes ? `?minutes=${params.minutes}` : ''
    return this.http.get<SiteAnalyticsLive>(`sites/${siteId}/analytics/live${query}`)
  }

  eventMetrics(siteId: HashidInput, params: { from: string; to: string }) {
    const query = new URLSearchParams({ from: params.from, to: params.to })
    return this.http.get<SiteEventMetrics>(`sites/${siteId}/event-metrics?${query.toString()}`)
  }

  eventProperties(siteId: HashidInput, params: { from: string; to: string }) {
    const query = new URLSearchParams({ from: params.from, to: params.to })
    return this.http.get<SiteEventProperties>(`sites/${siteId}/event-properties?${query.toString()}`)
  }

  verifyCustomDomain(siteId: HashidInput) {
    return this.http.post<Site>(`sites/${siteId}/custom-domain/verify`)
  }

  update(
    siteId: HashidInput,
    data: {
      customDomain?: string | null
      enabled?: boolean
      modules?: string[]
      settings?: Record<string, unknown>
      name?: string | null
      url?: string | null
      type?: SiteType
      contactId?: string | null
      metricsSource?: MetricSource | null
      metricsResource?: string | null
      analyticsDomains?: string[]
      monthlyReport?: boolean
      uptime?: boolean
      uptimePath?: string | null
    }
  ) {
    return this.http.put<Site>(`sites/${siteId}`, data)
  }

  transfer(siteId: HashidInput, teamSlug: string) {
    return this.http.post<Site>(`sites/${siteId}/transfer`, { team: teamSlug })
  }

  delete(siteId: HashidInput) {
    return this.http.delete<void>(`sites/${siteId}`)
  }
}
