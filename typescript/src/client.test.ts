jest.mock('@joai/warps', () => ({
  WarpClient: class {
    constructor() {}
  },
  WarpChainEnv: {},
}))

import { JoAiClient } from './client.ts'

describe('JoAiClient withTeam', () => {
  it('returns a scoped client without mutating the original', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: null }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        })
    )

    const client = new JoAiClient({
      env: 'devnet',
      team: 'alpha',
      locale: 'de',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    const scoped = client.withTeam('beta')
    expect(scoped).not.toBe(client)

    await scoped.http.get('health')
    await client.http.get('health')

    const scopedHeaders = new Headers(fetchMock.mock.calls[0]?.[1]?.headers)
    const originalHeaders = new Headers(fetchMock.mock.calls[1]?.[1]?.headers)
    expect(scopedHeaders.get('X-Team')).toBe('beta')
    expect(originalHeaders.get('X-Team')).toBe('alpha')
    expect(scopedHeaders.get('Accept-Language')).toBe('de')
  })
})

describe('JoAiClient locale', () => {
  it('sends Accept-Language when locale is configured', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: null }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        })
    )

    const client = new JoAiClient({
      env: 'devnet',
      team: 'glutenfreier-genuss',
      locale: 'de',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    await client.http.get('health')

    expect(fetchMock).toHaveBeenCalled()
    const [, init] = fetchMock.mock.calls[0] ?? []
    const headers = new Headers(init?.headers)
    expect(headers.get('Accept-Language')).toBe('de')
    expect(headers.get('X-Team')).toBe('glutenfreier-genuss')
  })

  it('omits Accept-Language when locale is not set', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: null }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        })
    )

    const client = new JoAiClient({
      env: 'devnet',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    await client.http.get('health')

    const [, init] = fetchMock.mock.calls[0] ?? []
    const headers = new Headers(init?.headers)
    expect(headers.get('Accept-Language')).toBeNull()
  })
})

describe('JoAiClient cart token', () => {
  it('sends X-Cart-Token for hybrid guest carts', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: null }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        })
    )

    const client = new JoAiClient({
      env: 'devnet',
      cartToken: 'guest-cart-token',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    await client.cart.get()

    const [, init] = fetchMock.mock.calls[0] ?? []
    expect(new Headers(init?.headers).get('X-Cart-Token')).toBe('guest-cart-token')
  })

  it('does not send X-Cart-Token outside cart and checkout requests', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: null }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        })
    )

    const client = new JoAiClient({
      env: 'devnet',
      cartToken: 'guest-cart-token',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    await client.cart.get()
    await client.http.get('products')

    const [, cartInit] = fetchMock.mock.calls[0] ?? []
    const [, productsInit] = fetchMock.mock.calls[1] ?? []
    expect(new Headers(cartInit?.headers).get('X-Cart-Token')).toBe('guest-cart-token')
    expect(new Headers(productsInit?.headers).get('X-Cart-Token')).toBeNull()
  })
})

describe('JoAiClient shared cache', () => {
  let teamCounter = 0
  const nextTeam = () => `shared-cache-team-${++teamCounter}`

  const jsonResponse = (data: unknown) =>
    new Response(JSON.stringify({ data }), {
      status: 200,
      headers: { 'Content-Type': 'application/json' },
    })

  it('shares cached reads across clients with the same namespace', async () => {
    const team = nextTeam()
    const fetchA = jest.fn(async () => jsonResponse([{ id: 'p1' }]))
    const fetchB = jest.fn(async () => jsonResponse([]))
    const config = {
      env: 'devnet' as const,
      team,
      apiToken: 'token',
      cache: { shared: true },
    }

    const a = new JoAiClient({ ...config, customFetch: fetchA as unknown as typeof fetch })
    const b = new JoAiClient({ ...config, customFetch: fetchB as unknown as typeof fetch })

    await a.http.get('products')
    await b.http.get('products')

    expect(fetchA).toHaveBeenCalledTimes(1)
    expect(fetchB).not.toHaveBeenCalled()
  })

  it('does not share cached reads across teams', async () => {
    const fetchA = jest.fn(async () => jsonResponse([]))
    const fetchB = jest.fn(async () => jsonResponse([]))
    const a = new JoAiClient({
      env: 'devnet',
      team: nextTeam(),
      apiToken: 'token',
      cache: { shared: true },
      customFetch: fetchA as unknown as typeof fetch,
    })
    const b = new JoAiClient({
      env: 'devnet',
      team: nextTeam(),
      apiToken: 'token',
      cache: { shared: true },
      customFetch: fetchB as unknown as typeof fetch,
    })

    await a.http.get('products')
    await b.http.get('products')

    expect(fetchA).toHaveBeenCalledTimes(1)
    expect(fetchB).toHaveBeenCalledTimes(1)
  })
})

describe('JoAiClient skipCache', () => {
  const jsonResponse = (data: unknown) =>
    new Response(JSON.stringify({ data }), {
      status: 200,
      headers: { 'Content-Type': 'application/json' },
    })

  it('reads fresh data through the same resources and is memoized', async () => {
    let calls = 0
    const fetchMock = jest.fn(async (_input: RequestInfo | URL) => jsonResponse([{ id: String(++calls) }]))
    const client = new JoAiClient({ env: 'devnet', team: 'acme', apiToken: 'token', customFetch: fetchMock as unknown as typeof fetch })

    await client.meetings.listUpcoming()
    await client.meetings.listUpcoming()
    expect(fetchMock).toHaveBeenCalledTimes(1)

    await expect(client.skipCache.meetings.listUpcoming()).resolves.toMatchObject({ data: [{ id: '2' }] })
    expect(String(fetchMock.mock.calls[1]?.[0])).toContain('/teams/acme/meetings/upcoming')
    expect(client.skipCache).toBe(client.skipCache)
  })

  it('still invalidates the shared cache when writing through skipCache', async () => {
    let meetings = [{ id: 'm1' }]
    const fetchMock = jest.fn(async (_input: RequestInfo | URL, init?: RequestInit) => {
      if (init?.method === 'POST') meetings = []
      return jsonResponse(meetings)
    })
    const client = new JoAiClient({ env: 'devnet', team: 'acme', apiToken: 'token', customFetch: fetchMock as unknown as typeof fetch })

    await client.meetings.get('m1')
    await client.skipCache.meetings.cancel('ABC123')

    await expect(client.meetings.get('m1')).resolves.toMatchObject({ data: [] })
  })
})
