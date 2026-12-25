import type { IHttpService } from '@joai/core'
import { MetricsResource } from './metrics'

it('serializes a generic metric query', () => {
  const http = { get: jest.fn() } as unknown as IHttpService

  new MetricsResource(http).query({
    source: 'cloudflare',
    resource: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
    from: '2026-08-01',
    to: '2026-08-31',
  })

  expect(http.get).toHaveBeenCalledWith('metrics?source=cloudflare&resource=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&from=2026-08-01&to=2026-08-31')
})
