import type { IHttpService } from '@joai/core'
import { ArtifactsResource } from './artifacts'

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
    patch: (url: string, payload?: unknown) => {
      calls.push(['patch', url, payload])
      return Promise.resolve({ ok: true, data: payload })
    },
    delete: (url: string) => {
      calls.push(['delete', url])
      return Promise.resolve({ ok: true, data: undefined })
    },
  } as unknown as IHttpService

  return { http, calls }
}

describe('ArtifactsResource', () => {
  it('builds list and deliver requests', async () => {
    const { http, calls } = createHttp()
    const resource = new ArtifactsResource(http)

    await resource.list({ type: 'demo', status: 'ready', page: 2 })
    await resource.get('art_1')
    await resource.deliver({
      artifactIds: ['art_1', 'art_2'],
      message: 'Here you go',
      integration: 'email',
      subject: 'Deliverables',
    })
    await resource.previewDelivery({
      artifactIds: ['art_1'],
      message: 'Intro',
      integration: 'email',
      subject: 'Preview',
    })

    expect(calls).toEqual([
      ['get', 'artifacts?type=demo&status=ready&page=2'],
      ['get', 'artifacts/art_1'],
      [
        'post',
        'artifacts/deliver',
        {
          artifactIds: ['art_1', 'art_2'],
          message: 'Here you go',
          integration: 'email',
          subject: 'Deliverables',
        },
      ],
      [
        'post',
        'artifacts/preview-delivery',
        {
          artifactIds: ['art_1'],
          message: 'Intro',
          integration: 'email',
          subject: 'Preview',
        },
      ],
    ])
  })
})

describe('ArtifactsResource.getShared', () => {
  it('loads the public artifact with the password header', async () => {
    const calls: Array<[string, unknown]> = []
    const http = {
      get: (url: string, options?: unknown) => {
        calls.push([url, options])
        return Promise.resolve({ ok: true, data: {} })
      },
    } as unknown as IHttpService

    await new ArtifactsResource(http).getShared('art_1', 'secret')

    expect(calls).toEqual([['artifacts/shared/art_1', { headers: { 'X-Artifact-Password': 'secret' } }]])
  })
})
