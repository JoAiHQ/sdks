import type { IHttpService } from '@joai/core'
import { UsersResource } from './users'

const createHttp = () => {
  const calls: Array<[string, string]> = []
  const http = {
    delete: (url: string) => {
      calls.push(['delete', url])
      return Promise.resolve({ ok: true, data: undefined })
    },
  } as unknown as IHttpService

  return { http, calls }
}

describe('UsersResource.delete', () => {
  it('deletes the whole account', async () => {
    const { http, calls } = createHttp()
    await new UsersResource(http).delete()
    expect(calls).toEqual([['delete', 'me']])
  })

  it('deletes only the contact at one team', async () => {
    const { http, calls } = createHttp()
    await new UsersResource(http).delete({ type: 'contact', team: 'chompus thai' })
    expect(calls).toEqual([['delete', 'me?type=contact&team=chompus+thai']])
  })
})

describe('UsersResource.disconnectSocial', () => {
  it('deletes the linked social provider', async () => {
    const calls: Array<[string, string]> = []
    const http = {
      delete: (url: string) => {
        calls.push(['delete', url])
        return Promise.resolve({ ok: true, data: {} as any })
      },
    } as unknown as IHttpService

    await new UsersResource(http).disconnectSocial('x')
    expect(calls).toEqual([['delete', 'me/socials/x']])
  })
})
