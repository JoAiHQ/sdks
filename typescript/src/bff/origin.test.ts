import { resolveRequestOrigin } from './origin.ts'

const request = (url: string, init: RequestInit = {}) => new Request(url, init)

describe('resolveRequestOrigin', () => {
  it('uses the first forwarded host and proto behind a proxy', () => {
    const origin = resolveRequestOrigin(
      request('https://localhost:3102/api/joai/v1/auth/logout', {
        headers: {
          host: 'localhost:3102',
          'x-forwarded-host': 'shop.example, internal.example',
          'x-forwarded-proto': 'https, http',
        },
      }),
    )

    expect(origin).toBe('https://shop.example')
  })

  it('falls back to the host header and the request protocol', () => {
    const origin = resolveRequestOrigin(
      request('http://localhost:3000/api/auth/login', {
        headers: { host: 'shop.example:3000' },
      }),
    )

    expect(origin).toBe('http://shop.example:3000')
  })

  it('falls back to the request URL origin without proxy headers', () => {
    expect(resolveRequestOrigin(request('https://shop.example/api/joai/v1/auth/me'))).toBe('https://shop.example')
  })
})
