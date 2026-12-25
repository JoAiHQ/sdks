import { createBffSessionCodec } from './session.ts'
import { handleBffProxy, type BffProxyRoute } from './proxy.ts'

const secret = Buffer.alloc(32, 7).toString('base64')
const session = createBffSessionCodec({
  secret,
  cookieName: 'joai_session',
  maxAge: 3600,
  path: '/',
  sameSite: 'lax',
  secure: true,
})
const routes: BffProxyRoute[] = [
  { method: 'GET', path: /^v1\/auth\/me$/ },
  { method: 'POST', path: /^v1\/cart\/add$/ },
]
const options = { apiBaseUrl: 'https://api.example', routes, session }

const request = (url: string, init: RequestInit = {}) => new Request(url, init)

describe('handleBffProxy', () => {
  it('adds the server-held bearer and forwards allowed requests', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response('{"ok":true}', { status: 200 }))
    const cookie = session.setSessionCookie('shopper-token').split(';')[0]

    const response = await handleBffProxy(
      request('https://app.example/api/joai/v1/auth/me?x=1', {
        headers: { cookie, 'x-team': 'demo' },
      }),
      ['v1', 'auth', 'me'],
      'GET',
      { ...options, fetcher },
    )

    expect(response.status).toBe(200)
    expect(response.headers.get('cache-control')).toBe('no-store')
    const [url, init] = fetcher.mock.calls[0]
    expect(url.toString()).toBe('https://api.example/v1/auth/me?x=1')
    expect(init.headers.get('authorization')).toBe('Bearer shopper-token')
    expect(init.headers.get('x-team')).toBe('demo')
  })

  it('rejects paths outside the allowlist and cross-origin mutations', async () => {
    const fetcher = jest.fn()
    await expect(handleBffProxy(request('https://app.example/api/joai/v1/users'), ['v1', 'users'], 'GET', { ...options, fetcher })).resolves.toHaveProperty('status', 404)
    await expect(handleBffProxy(request('https://app.example/api/joai/v1/cart/add', { method: 'POST', body: '{}' }), ['v1', 'cart', 'add'], 'POST', { ...options, fetcher })).resolves.toHaveProperty('status', 403)
    expect(fetcher).not.toHaveBeenCalled()
  })

  it('allows a proxied mutation when the public origin matches', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response('{"ok":true}', { status: 200 }))

    const response = await handleBffProxy(
      request('https://localhost:3102/api/joai/v1/cart/add', {
        method: 'POST',
        body: '{}',
        headers: {
          host: 'localhost:3102',
          'x-forwarded-host': 'shop.example',
          'x-forwarded-proto': 'https',
          origin: 'https://shop.example',
        },
      }),
      ['v1', 'cart', 'add'],
      'POST',
      { ...options, fetcher },
    )

    expect(response.status).toBe(200)
    expect(fetcher).toHaveBeenCalledTimes(1)
  })

  it('rejects a foreign origin', async () => {
    const fetcher = jest.fn()

    const response = await handleBffProxy(
      request('https://localhost:3102/api/joai/v1/cart/add', {
        method: 'POST',
        body: '{}',
        headers: {
          host: 'localhost:3102',
          'x-forwarded-host': 'shop.example',
          'x-forwarded-proto': 'https',
          origin: 'https://evil.example',
        },
      }),
      ['v1', 'cart', 'add'],
      'POST',
      { ...options, fetcher },
    )

    expect(response.status).toBe(403)
    expect(fetcher).not.toHaveBeenCalled()
  })

  it('rejects a mutation without an origin', async () => {
    const fetcher = jest.fn()

    const response = await handleBffProxy(
      request('https://localhost:3102/api/joai/v1/cart/add', {
        method: 'POST',
        body: '{}',
        headers: {
          host: 'localhost:3102',
          'x-forwarded-host': 'shop.example',
          'x-forwarded-proto': 'https',
        },
      }),
      ['v1', 'cart', 'add'],
      'POST',
      { ...options, fetcher },
    )

    expect(response.status).toBe(403)
    expect(fetcher).not.toHaveBeenCalled()
  })

  it('does not require an origin for GET requests', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response('{"ok":true}', { status: 200 }))

    const response = await handleBffProxy(
      request('https://localhost:3102/api/joai/v1/auth/me', {
        headers: {
          host: 'localhost:3102',
          'x-forwarded-host': 'shop.example',
          'x-forwarded-proto': 'https',
        },
      }),
      ['v1', 'auth', 'me'],
      'GET',
      { ...options, fetcher },
    )

    expect(response.status).toBe(200)
    expect(fetcher).toHaveBeenCalledTimes(1)
  })

  it('clears session cookies on unauthorized responses', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response(null, { status: 401 }))

    const response = await handleBffProxy(
      request('https://app.example/api/joai/v1/auth/me'),
      ['v1', 'auth', 'me'],
      'GET',
      { ...options, fetcher },
    )

    expect(response.status).toBe(401)
    expect(response.headers.get('set-cookie')).toContain('joai_session=')
  })
})
