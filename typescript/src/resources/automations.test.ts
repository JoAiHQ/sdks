import type { IHttpService } from '@joai/core'
import { AutomationsResource } from './automations'

const createHttp = () => {
  const calls: Array<[string, string, unknown?]> = []
  const http = {
    get: (url: string) => {
      calls.push(['get', url])
      return Promise.resolve({ ok: true, data: [] })
    },
    post: (url: string, payload?: unknown) => {
      calls.push(['post', url, payload])
      return Promise.resolve({ ok: true, data: payload })
    },
    put: (url: string, payload?: unknown) => {
      calls.push(['put', url, payload])
      return Promise.resolve({ ok: true, data: payload })
    },
    delete: (url: string) => {
      calls.push(['delete', url])
      return Promise.resolve({ ok: true, data: undefined })
    },
  } as unknown as IHttpService

  return { http, calls }
}

describe('AutomationsResource', () => {
  it('builds list create run and actions requests', async () => {
    const { http, calls } = createHttp()
    const resource = new AutomationsResource(http)

    await resource.list()
    await resource.stats()
    await resource.get('auto_1')
    await resource.create({
      name: 'Welcome',
      triggerType: 'prop',
      triggerConfig: { propKey: 'onboarding-stage', propValue: 'done' },
      actions: [{ type: 'halt', config: {} }],
    })
    await resource.update('auto_1', { enabled: false })
    await resource.setActions('auto_1', [
      { type: 'wait', config: { delayMinutes: 0 } },
      { type: 'halt', config: {} },
    ])
    await resource.delete('auto_1')
    await resource.enrollments('auto_1', { page: 2, perPage: 10 })
    await resource.run('auto_1', { contactId: 'ct_1' })
    await resource.retryEnrollment('auto_1', 'enr_1')
    await resource.previewAudience('auto_1')

    expect(calls).toEqual([
      ['get', 'automations'],
      ['get', 'automations/stats'],
      ['get', 'automations/auto_1'],
      [
        'post',
        'automations',
        {
          name: 'Welcome',
          triggerType: 'prop',
          triggerConfig: { propKey: 'onboarding-stage', propValue: 'done' },
          actions: [{ type: 'halt', config: {} }],
        },
      ],
      ['put', 'automations/auto_1', { enabled: false }],
      [
        'put',
        'automations/auto_1/actions',
        {
          actions: [
            { type: 'wait', config: { delayMinutes: 0 } },
            { type: 'halt', config: {} },
          ],
        },
      ],
      ['delete', 'automations/auto_1'],
      ['get', 'automations/auto_1/enrollments?page=2&perPage=10'],
      ['post', 'automations/auto_1/run', { contactId: 'ct_1' }],
      ['post', 'automations/auto_1/enrollments/enr_1/retry'],
      ['get', 'automations/auto_1/audience-preview'],
    ])
  })
})
