import type { IHttpService } from '@joai/core'
import { AnalyticsResource } from './analytics'

it('returns the native tracker snippet for the configured environment', () => {
  const analytics = new AnalyticsResource({ get: jest.fn() } as unknown as IHttpService, 'devnet')
  expect(analytics.getScriptSnippet('site-key')).toBe('<script async src="https://devnet-cortex.joai.ai/analytics/tracker.js" data-site="site-key"></script>')
})

it('requests the public analytics configuration', () => {
  const http = { get: jest.fn() } as unknown as IHttpService
  new AnalyticsResource(http, 'mainnet').getConfiguration('site key')
  expect(http.get).toHaveBeenCalledWith('sites/analytics-config?key=site%20key')
})

it('records an anonymous UI event batch', () => {
  const http = { post: jest.fn() } as unknown as IHttpService
  const events = [{ id: '0b6f6f0e-2f6f-4c7f-9c1e-6f2f6f0e2f6f', event: 'cta_clicked', properties: { location: 'home' }, site: 'pwa' }]
  new AnalyticsResource(http, 'mainnet').trackEvents(events)
  expect(http.post).toHaveBeenCalledWith('tracking/events', { events })
})

it('asks for a site-bound tracker identity', () => {
  const http = { get: jest.fn() } as unknown as IHttpService
  new AnalyticsResource(http, 'mainnet').identity('13d70033-5e4f-403a-9253-7727153a7fda')
  expect(http.get).toHaveBeenCalledWith('analytics/identity?site=13d70033-5e4f-403a-9253-7727153a7fda')
})

it('records a conversion without accepting a contact ID', () => {
  const http = { post: jest.fn() } as unknown as IHttpService
  new AnalyticsResource(http, 'mainnet').recordEvent('site-1', { event: 'table_requested', properties: { guests: 4 } })
  expect(http.post).toHaveBeenCalledWith('sites/site-1/analytics/contact-events', { event: 'table_requested', properties: { guests: 4 } })
})
