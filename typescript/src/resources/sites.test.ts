import { SitesResource } from './sites'

describe('SitesResource', () => {
  it('creates a site with optional type and url', () => {
    const http = { post: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.create('acme', {
      name: 'Online Shop',
      url: 'https://shop.example',
      type: 'shop',
    })

    expect(http.post).toHaveBeenCalledWith('sites', {
      team: 'acme',
      name: 'Online Shop',
      url: 'https://shop.example',
      type: 'shop',
    })
  })

  it('updates a site type including clearing shop', () => {
    const http = { put: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.update('s8Kx2', {
      type: 'shop',
      url: 'https://shop.example',
    })
    sites.update('s8Kx2', { type: 'undefined' })

    expect(http.put).toHaveBeenNthCalledWith(1, 'sites/s8Kx2', {
      type: 'shop',
      url: 'https://shop.example',
    })
    expect(http.put).toHaveBeenNthCalledWith(2, 'sites/s8Kx2', { type: 'undefined' })
  })

  it('updates site uptime opt-in', () => {
    const http = { put: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.update('s8Kx2', { uptime: true })

    expect(http.put).toHaveBeenCalledWith('sites/s8Kx2', { uptime: true })
  })

  it('updates site uptime path', () => {
    const http = { put: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.update('s8Kx2', { uptimePath: '/health' })

    expect(http.put).toHaveBeenCalledWith('sites/s8Kx2', { uptimePath: '/health' })
  })

  it('fetches site uptime', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.uptime('s8Kx2')

    expect(http.get).toHaveBeenCalledWith('sites/s8Kx2/uptime')
  })

  it('loads, creates and deletes a public analytics share', () => {
    const http = { get: jest.fn(), post: jest.fn(), delete: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.analyticsShare('s8Kx2')
    sites.createAnalyticsShare('s8Kx2', { includeLive: true, expiresInDays: 30 })
    sites.createAnalyticsShare('s8Kx2', { password: 'correct-horse' })
    sites.deleteAnalyticsShare('s8Kx2')

    expect(http.get).toHaveBeenCalledWith('sites/s8Kx2/analytics-share')
    expect(http.post).toHaveBeenCalledWith('sites/s8Kx2/analytics-share', { includeLive: true, expiresInDays: 30 })
    expect(http.post).toHaveBeenCalledWith('sites/s8Kx2/analytics-share', { password: 'correct-horse' })
    expect(http.delete).toHaveBeenCalledWith('sites/s8Kx2/analytics-share')
  })

  it('fetches live site visitors', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.analyticsLive('s8Kx2', { minutes: 5 })

    expect(http.get).toHaveBeenCalledWith('sites/s8Kx2/analytics/live?minutes=5')
  })

  it('fetches team-scoped site event metrics', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.eventMetrics('s8Kx2', { from: '2026-11-01', to: '2026-11-30' })

    expect(http.get).toHaveBeenCalledWith('sites/s8Kx2/event-metrics?from=2026-11-01&to=2026-11-30')
  })

  it('creates an analytics handoff code', () => {
    const http = { post: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.createAnalyticsHandoff('s8Kx2')

    expect(http.post).toHaveBeenCalledWith('sites/s8Kx2/analytics-handoff', {})
  })

  it('fetches event property breakdowns', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.eventProperties('s8Kx2', { from: '2026-11-01', to: '2026-11-30' })

    expect(http.get).toHaveBeenCalledWith('sites/s8Kx2/event-properties?from=2026-11-01&to=2026-11-30')
  })

  it('verifies a custom domain', () => {
    const http = { post: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.verifyCustomDomain('s8Kx2')

    expect(http.post).toHaveBeenCalledWith('sites/s8Kx2/custom-domain/verify')
  })

  it('deletes a site', () => {
    const http = { delete: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.delete('s8Kx2')

    expect(http.delete).toHaveBeenCalledWith('sites/s8Kx2')
  })

  it('updates site settings', () => {
    const http = { put: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.update('s8Kx2', {
      settings: { theme: 'client-theme', content: 'website-content' },
      modules: ['form'],
    })

    expect(http.put).toHaveBeenCalledWith('sites/s8Kx2', {
      settings: { theme: 'client-theme', content: 'website-content' },
      modules: ['form'],
    })
  })

  it('lists team sites with the monthly report filter', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.list({ team: 'acmecorp', monthlyReport: true })

    expect(http.get).toHaveBeenCalledWith('sites?team=acmecorp&monthlyReport=true')
  })

  it('omits the monthly report filter when it is not set', () => {
    const http = { get: jest.fn() }
    const sites = new SitesResource(http as any)

    sites.list({ team: 'acme corp' })

    expect(http.get).toHaveBeenCalledWith('sites?team=acme+corp')
  })
})
