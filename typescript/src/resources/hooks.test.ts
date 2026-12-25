import type { IHttpService } from '@joai/core'
import { HooksResource } from './hooks'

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
    delete: (url: string) => {
      calls.push(['delete', url])
      return Promise.resolve({ ok: true, data: undefined })
    },
  } as unknown as IHttpService

  return { http, calls }
}

describe('HooksResource', () => {
  it('uses team-scoped hooks paths', async () => {
    const { http, calls } = createHttp()
    const resource = new HooksResource(http)

    await resource.list('agent-1')
    await resource.create('agent-1', { warpIdentifier: '@outreach-ai-draft', source: 'internal', trigger: { event: 'contact.created' } })
    await resource.create('agent-1', { source: 'web', name: 'Notify', url: 'https://example.com/hook', trigger: 'agent.message' })
    await resource.toggle('agent-1', 'abc123')
    await resource.removeByHook('agent-1', 'abc123')
    await resource.removeByWarp('agent-1', '@outreach-ai-draft')
    await resource.secret('agent-1', 'sentry')

    expect(calls).toEqual([
      ['get', 'hooks?agent=agent-1'],
      ['post', 'hooks?agent=agent-1', { warpIdentifier: '@outreach-ai-draft', source: 'internal', trigger: { event: 'contact.created' } }],
      ['post', 'hooks?agent=agent-1', { source: 'web', name: 'Notify', url: 'https://example.com/hook', trigger: 'agent.message' }],
      ['post', 'hooks/abc123/toggle?agent=agent-1'],
      ['delete', 'hooks?agent=agent-1&hookId=abc123'],
      ['delete', 'hooks?agent=agent-1&warpIdentifier=%40outreach-ai-draft'],
      ['get', 'agents/agent-1/hooks/sentry/secret'],
    ])
  })
})
