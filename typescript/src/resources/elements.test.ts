import type { IHttpService } from '@joai/core'
import { ElementsResource } from './elements'

describe('ElementsResource', () => {
  it('renders elements and variations with test values', async () => {
    const calls: Array<[string, unknown]> = []
    const http = {
      post: (url: string, payload: unknown) => {
        calls.push([url, payload])
        return Promise.resolve({ ok: true, data: { imageBase64: 'abc', mimeType: 'image/png' } })
      },
    } as unknown as IHttpService
    const resource = new ElementsResource(http)

    await resource.render('team-1', 'el1', { values: { title: 'Hi' }, mode: 'dark' })
    await resource.renderVariation('team-1', 'el1', 'var1', { values: {} })

    expect(calls).toEqual([
      ['teams/team-1/elements/el1/render', { values: { title: 'Hi' }, mode: 'dark' }],
      ['teams/team-1/elements/el1/variations/var1/render', { values: {} }],
    ])
  })

  it('generates a template variation in a mode', async () => {
    const calls: Array<[string, unknown]> = []
    const http = {
      post: (url: string, payload: unknown) => {
        calls.push([url, payload])
        return Promise.resolve({ ok: true, data: {} })
      },
    } as unknown as IHttpService
    const resource = new ElementsResource(http)

    await resource.generateVariation('team-1', 'el1', { mode: 'dark', label: 'Dark' })

    expect(calls).toEqual([['teams/team-1/elements/el1/generate-variation', { mode: 'dark', label: 'Dark' }]])
  })
})
