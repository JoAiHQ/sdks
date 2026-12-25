import type { IHttpService } from '@joai/core'
import { CampaignsResource } from './campaigns'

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
  } as unknown as IHttpService

  return { http, calls }
}

describe('CampaignsResource', () => {
  it('builds recipient and retry requests', async () => {
    const { http, calls } = createHttp()
    const resource = new CampaignsResource(http)

    await resource.recipients('cmp_1')
    await resource.recipients('cmp_1', { status: 'failed', page: 2, perPage: 50 })
    await resource.retry('cmp_1')
    await resource.retry('cmp_1', { contactIds: ['ct_1'] })
    await resource.retry('cmp_1', { installIds: ['inst_1'] })
    await resource.sendTestDraft({ channel: 'email', content: 'Hi', contactId: 'ct_1' })
    await resource.sendTestDraft({
      channel: 'push',
      content: 'Hello city',
      subject: 'News',
      installId: 'inst_1',
    })
    await resource.sendTestDraft({
      channel: 'email',
      content: 'Hi',
      subject: 'A',
      subjectB: 'B',
      variant: 'b',
      contactId: 'ct_1',
    })
    await resource.sendTest('cmp_1', { contactId: 'ct_1' })
    await resource.sendTest('cmp_1', { installId: 'inst_1' })
    await resource.sendTest('cmp_1', { email: 'me@example.com', variant: 'b' })
    await resource.previewAudience({ channel: 'push', installIds: ['inst_1', 'inst_2'] })
    await resource.create({
      name: 'Push',
      channel: 'push',
      content: 'Hi',
      subject: 'Title',
      installIds: ['inst_1'],
    })
    await resource.create({
      name: 'Push now',
      channel: 'push',
      content: 'Hi',
      subject: 'Title',
      send: true,
    })
    await resource.create({
      name: 'Push later',
      channel: 'push',
      content: 'Hi',
      subject: 'Title',
      scheduledAt: '2026-10-15T10:00:00.000Z',
    })
    await resource.send('cmp_1', { scheduledAt: '2026-10-15T10:00:00.000Z' })
    await resource.subscribe({
      email: 'jane@example.com',
      name: 'Jane',
      marketingConsent: true,
      locale: 'de',
      sourceUrl: 'https://shop.example/offers',
    })

    expect(calls).toEqual([
      ['get', 'campaigns/cmp_1/recipients'],
      ['get', 'campaigns/cmp_1/recipients?status=failed&page=2&perPage=50'],
      ['post', 'campaigns/cmp_1/retry', {}],
      ['post', 'campaigns/cmp_1/retry', { contactIds: ['ct_1'] }],
      ['post', 'campaigns/cmp_1/retry', { installIds: ['inst_1'] }],
      ['post', 'campaigns/send-test', { channel: 'email', content: 'Hi', contactId: 'ct_1' }],
      [
        'post',
        'campaigns/send-test',
        { channel: 'push', content: 'Hello city', subject: 'News', installId: 'inst_1' },
      ],
      [
        'post',
        'campaigns/send-test',
        { channel: 'email', content: 'Hi', subject: 'A', subjectB: 'B', variant: 'b', contactId: 'ct_1' },
      ],
      ['post', 'campaigns/cmp_1/send-test', { contactId: 'ct_1' }],
      ['post', 'campaigns/cmp_1/send-test', { installId: 'inst_1' }],
      ['post', 'campaigns/cmp_1/send-test', { email: 'me@example.com', variant: 'b' }],
      ['get', 'campaigns/audience-preview?channel=push&installIds=inst_1%2Cinst_2'],
      [
        'post',
        'campaigns',
        { name: 'Push', channel: 'push', content: 'Hi', subject: 'Title', installIds: ['inst_1'] },
      ],
      [
        'post',
        'campaigns',
        { name: 'Push now', channel: 'push', content: 'Hi', subject: 'Title', send: true },
      ],
      [
        'post',
        'campaigns',
        {
          name: 'Push later',
          channel: 'push',
          content: 'Hi',
          subject: 'Title',
          scheduledAt: '2026-10-15T10:00:00.000Z',
        },
      ],
      ['post', 'campaigns/cmp_1/send', { scheduledAt: '2026-10-15T10:00:00.000Z' }],
      [
        'post',
        'campaigns/subscribe',
        {
          email: 'jane@example.com',
          name: 'Jane',
          marketingConsent: true,
          locale: 'de',
          sourceUrl: 'https://shop.example/offers',
        },
      ],
    ])
  })
})
