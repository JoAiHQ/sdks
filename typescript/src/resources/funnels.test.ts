import { FunnelsResource } from './funnels'

describe('FunnelsResource', () => {
  it('lists, gets, creates, updates and deletes funnels', () => {
    const http = { get: jest.fn(), post: jest.fn(), put: jest.fn(), delete: jest.fn() }
    const funnels = new FunnelsResource(http as any)
    const payload = {
      key: 'crm-pipeline',
      name: 'CRM pipeline',
      steps: [
        { key: 'lead', type: 'contact_stage' as const, sourceKey: 'lead' },
        { key: 'customer', type: 'contact_stage' as const, sourceKey: 'customer' },
      ],
    }

    funnels.list()
    funnels.get('crm-pipeline')
    funnels.create(payload)
    funnels.update('crm-pipeline', { windowDays: 14 })
    funnels.delete('crm-pipeline')

    expect(http.get).toHaveBeenNthCalledWith(1, 'funnels')
    expect(http.get).toHaveBeenNthCalledWith(2, 'funnels/crm-pipeline')
    expect(http.post).toHaveBeenCalledWith('funnels', payload)
    expect(http.put).toHaveBeenCalledWith('funnels/crm-pipeline', { windowDays: 14 })
    expect(http.delete).toHaveBeenCalledWith('funnels/crm-pipeline')
  })

  it('queries metrics and runs with encoded keys', () => {
    const http = { get: jest.fn() }
    const funnels = new FunnelsResource(http as any)

    funnels.metrics('crm/pipeline', { from: '2026-11-01', to: '2026-11-20' })
    funnels.runs('crm/pipeline', { page: 2, perPage: 25 })

    expect(http.get).toHaveBeenNthCalledWith(1, 'funnels/crm%2Fpipeline/metrics?from=2026-11-01&to=2026-11-20')
    expect(http.get).toHaveBeenNthCalledWith(2, 'funnels/crm%2Fpipeline/runs?page=2&perPage=25')
  })

  it('lists the site events of a site', () => {
    const http = { get: jest.fn() }
    const funnels = new FunnelsResource(http as any)

    funnels.siteEvents('site/key')

    expect(http.get).toHaveBeenCalledWith('funnels/sites/site%2Fkey/events')
  })
})
