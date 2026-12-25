import type { IAppResponse, IHttpService } from '@joai/core'
import { CachedHttpService } from './cached-http'

const response = <T>(data: T) => ({ ok: true, data }) as IAppResponse<T>

let namespaceCounter = 0
const namespace = (name: string) => `test-${name}-${++namespaceCounter}`

describe('CachedHttpService', () => {
  it('invalidates cached collections before and after a mutation', async () => {
    let items = ['old']
    let resolveMutation: ((value: IAppResponse<void>) => void) | undefined
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response([...items])
      },
      put: () => new Promise<IAppResponse<void>>((resolve) => {
        resolveMutation = resolve
      }),
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get<string[]>('items')
    const mutation = http.put<void>('items/item-1', { status: 'done' })
    items = ['updated']

    await expect(http.get<string[]>('items')).resolves.toMatchObject({ data: ['updated'] })
    expect(getCalls).toBe(2)

    resolveMutation!(response(undefined))
    await mutation
    await http.get<string[]>('items')

    expect(getCalls).toBe(3)
  })

  it('does not cache a read that started before a mutation', async () => {
    let resolveRead: ((value: IAppResponse<string[]>) => void) | undefined
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: () => {
        getCalls++
        if (getCalls === 1) {
          return new Promise<IAppResponse<string[]>>((resolve) => {
            resolveRead = resolve
          })
        }
        return Promise.resolve(response(['current']))
      },
      put: () => Promise.resolve(response(undefined)),
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    const staleRead = http.get<string[]>('items')
    await http.put<void>('items/item-1', { status: 'done' })
    resolveRead!(response(['stale']))
    await staleRead

    await expect(http.get<string[]>('items')).resolves.toMatchObject({ data: ['current'] })
    expect(getCalls).toBe(2)
  })

  it('invalidates meetings-prefixed cache when cancelling a meeting', async () => {
    let meetings = [{ id: '1', status: 'scheduled' }]
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response([...meetings])
      },
      post: async () => {
        meetings = []
        return response(undefined)
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('meetings/abc')
    expect(getCalls).toBe(1)

    await http.post('meetings/cancel/ABC123', {})

    await expect(http.get('meetings/abc')).resolves.toMatchObject({ data: [] })
    expect(getCalls).toBe(2)
  })

  it('invalidates public content after an authenticated content mutation', async () => {
    let title = 'Before'
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: 'token',
      get: async () => {
        getCalls++
        return response({ title })
      },
      patch: async () => {
        title = 'After'
        return response(undefined)
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('content/site-slug')
    await http.patch('contents/content-id', { title: 'After' })

    await expect(http.get('content/site-slug')).resolves.toMatchObject({ data: { title: 'After' } })
    expect(getCalls).toBe(2)
  })

  it('invalidates related cache entries with leading-slash URLs', async () => {
    let title = 'Before'
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: 'token',
      get: async () => {
        getCalls++
        return response({ title })
      },
      patch: async () => {
        title = 'After'
        return response(undefined)
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('/content/site-slug')
    await http.patch('/contents/content-id', { title: 'After' })

    await expect(http.get('/content/site-slug')).resolves.toMatchObject({ data: { title: 'After' } })
    expect(getCalls).toBe(2)
  })

  it('invalidates order caches when a return is updated', async () => {
    let orderStatus = 'pending'
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response({ status: orderStatus })
      },
      patch: async () => {
        orderStatus = 'approved'
        return response(undefined)
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('orders/order-1')
    await http.get('orders?team=team-1')
    expect(getCalls).toBe(2)

    await http.patch('returns/return-1', { status: 'approved' })

    await expect(http.get('orders/order-1')).resolves.toMatchObject({ data: { status: 'approved' } })
    await expect(http.get('orders?team=team-1')).resolves.toMatchObject({ data: { status: 'approved' } })
    expect(getCalls).toBe(4)
  })

  it('invalidates returns when an order is updated', async () => {
    let returnStatus = 'pending'
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response({ status: returnStatus })
      },
      patch: async () => {
        returnStatus = 'received'
        return response(undefined)
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('returns?team=team-1')
    expect(getCalls).toBe(1)

    await http.patch('orders/order-1', { status: 'delivered' })

    await expect(http.get('returns?team=team-1')).resolves.toMatchObject({ data: { status: 'received' } })
    expect(getCalls).toBe(2)
  })

  it('invalidates reads cached by another client after a mutation', async () => {
    let orders = ['old']
    let getCallsA = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCallsA++
        return response([...orders])
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: async () => {
        orders = ['delivered']
        return response(undefined)
      },
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA)
    const b = new CachedHttpService(innerB)

    await a.get('orders?page=1&perPage=10')
    await b.patch('orders/o1/fulfillments/f1', { status: 'delivered' })

    await expect(a.get('orders?page=1&perPage=10')).resolves.toMatchObject({ data: ['delivered'] })
    expect(getCallsA).toBe(2)
  })

  it('drops stale versions of a url read after another client mutation', async () => {
    let orders = ['old']
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => response([...orders]),
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: async () => {
        orders = ['delivered']
        return response(undefined)
      },
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA)
    const b = new CachedHttpService(innerB)

    await a.get('orders?page=1')
    await b.patch('orders/o1', { status: 'delivered' })
    await a.get('orders?page=1')

    const keys = [...((a as any).cache.store as Map<string, unknown>).keys()].filter((key) =>
      key.startsWith('orders?page=1#'),
    )
    expect(keys).toHaveLength(1)
  })

  it('invalidates related prefixes across clients', async () => {
    let orders = ['old']
    let getCalls = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response([...orders])
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: async () => {
        orders = ['approved']
        return response(undefined)
      },
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA)
    const b = new CachedHttpService(innerB)

    await a.get('orders?page=1')
    await b.patch('returns/r1', { status: 'approved' })

    await expect(a.get('orders?page=1')).resolves.toMatchObject({ data: ['approved'] })
    expect(getCalls).toBe(2)
  })

  it("does not cache a read that started before another client's mutation", async () => {
    let resolveRead: ((value: IAppResponse<string[]>) => void) | undefined
    let getCalls = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: () => {
        getCalls++
        if (getCalls === 1) {
          return new Promise<IAppResponse<string[]>>((resolve) => {
            resolveRead = resolve
          })
        }
        return Promise.resolve(response(['current']))
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: () => Promise.resolve(response(undefined)),
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA)
    const b = new CachedHttpService(innerB)

    const staleRead = a.get<string[]>('orders?page=1')
    await b.patch<void>('orders/o1/fulfillments/f1', { status: 'delivered' })
    resolveRead!(response(['stale']))
    await staleRead

    await expect(a.get<string[]>('orders?page=1')).resolves.toMatchObject({ data: ['current'] })
    expect(getCalls).toBe(2)
  })

  it('reuses the cache across reads without a mutation', async () => {
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response(['current'])
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await http.get('orders?page=1')
    await http.get('orders?page=1')

    expect(getCalls).toBe(1)
  })

  it('forwards status callbacks to the inner service', () => {
    const inner = {
      baseUrl: '',
      authToken: null,
      onNetworkError: () => {},
      onUnauthorized: () => {},
      onSuccessfulResponse: () => {},
      onMaintenanceMode: () => {},
      onTooManyRequests: () => {},
      get: async () => response(null),
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)
    const handler = () => {}

    http.onTooManyRequests = handler

    expect(inner.onTooManyRequests).toBe(handler)
    expect(http.onTooManyRequests).toBe(handler)
  })

  it('dedupes concurrent reads', async () => {
    let resolveRead: ((value: IAppResponse<string[]>) => void) | undefined
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: () => {
        getCalls++
        return new Promise<IAppResponse<string[]>>((resolve) => {
          resolveRead = resolve
        })
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    const first = http.get<string[]>('orders?page=1')
    const second = http.get<string[]>('orders?page=1')
    resolveRead!(response(['current']))

    await expect(first).resolves.toMatchObject({ data: ['current'] })
    await expect(second).resolves.toMatchObject({ data: ['current'] })
    expect(getCalls).toBe(1)
  })

  it('does not dedupe reads with abort signals', async () => {
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response([])
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner)

    await Promise.all([
      http.get('orders?page=1', { signal: new AbortController().signal }),
      http.get('orders?page=1', { signal: new AbortController().signal }),
    ])
    expect(getCalls).toBe(2)
  })

  it('shares cache across instances in the same namespace', async () => {
    const ns = namespace('shared')
    let getCallsA = 0
    let getCallsB = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCallsA++
        return response(['a'])
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCallsB++
        return response(['b'])
      },
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA, undefined, undefined, ns)
    const b = new CachedHttpService(innerB, undefined, undefined, ns)

    await a.get('orders?page=1')
    await expect(b.get('orders?page=1')).resolves.toMatchObject({ data: ['a'] })
    expect(getCallsA).toBe(1)
    expect(getCallsB).toBe(0)
  })

  it('isolates caches between namespaces', async () => {
    let getCallsA = 0
    let getCallsB = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCallsA++
        return response(['a'])
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCallsB++
        return response(['b'])
      },
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA, undefined, undefined, namespace('a'))
    const b = new CachedHttpService(innerB, undefined, undefined, namespace('b'))

    await a.get('orders?page=1')
    await b.get('orders?page=1')
    expect(getCallsB).toBe(1)
  })

  it('keys reads by request headers', async () => {
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response({ id: String(getCalls) })
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner, undefined, undefined, namespace('headers'))

    await http.get('media/1', { headers: { 'X-Team': 'a' } })
    await http.get('media/1', { headers: { 'X-Team': 'b' } })
    expect(getCalls).toBe(2)
  })

  it('notifies invalidation listeners after mutations across shared clients', async () => {
    const ns = namespace('events')
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: async () => response([]),
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: async () => response(undefined),
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA, undefined, undefined, ns)
    const b = new CachedHttpService(innerB, undefined, undefined, ns)
    const seen: string[] = []
    const unsubscribe = a.subscribeCacheInvalidation((prefix) => seen.push(prefix))

    await b.patch('teams/acme/tax-classes/tax-1', {})
    expect(seen).toEqual(['teams'])

    unsubscribe()
    await b.patch('teams/acme/tax-classes/tax-1', {})
    expect(seen).toEqual(['teams'])
  })

  it('does not cache a read from a shared namespace after another client mutation', async () => {
    const ns = namespace('stale-shared')
    let resolveRead: ((value: IAppResponse<string[]>) => void) | undefined
    let getCalls = 0
    const innerA = {
      baseUrl: '',
      authToken: null,
      get: () => {
        getCalls++
        if (getCalls === 1) {
          return new Promise<IAppResponse<string[]>>((resolve) => {
            resolveRead = resolve
          })
        }
        return Promise.resolve(response(['current']))
      },
    } as unknown as IHttpService
    const innerB = {
      baseUrl: '',
      authToken: null,
      patch: async () => response(undefined),
    } as unknown as IHttpService
    const a = new CachedHttpService(innerA, undefined, undefined, ns)
    const b = new CachedHttpService(innerB, undefined, undefined, ns)

    const staleRead = a.get<string[]>('orders?page=1')
    await b.patch<void>('orders/o1', { status: 'delivered' })
    resolveRead!(response(['stale']))
    await staleRead

    await expect(a.get<string[]>('orders?page=1')).resolves.toMatchObject({ data: ['current'] })
    expect(getCalls).toBe(2)
  })

  it('skips the cache and in-flight dedupe when skipCache is set', async () => {
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response({ id: String(getCalls) })
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner, undefined, undefined, namespace('skip-cache'))

    await expect(http.get('orders/1')).resolves.toMatchObject({ data: { id: '1' } })
    await expect(http.get('orders/1')).resolves.toMatchObject({ data: { id: '1' } })
    expect(getCalls).toBe(1)

    await expect(http.get('orders/1', { skipCache: true })).resolves.toMatchObject({ data: { id: '2' } })
    await expect(http.get('orders/1', { skipCache: true })).resolves.toMatchObject({ data: { id: '3' } })
    expect(getCalls).toBe(3)

    await expect(http.get('orders/1')).resolves.toMatchObject({ data: { id: '1' } })
    expect(getCalls).toBe(3)
  })

  it('bypasses the cache for cart-token reads', async () => {
    let getCalls = 0
    const inner = {
      baseUrl: '',
      authToken: null,
      get: async () => {
        getCalls++
        return response({ id: String(getCalls) })
      },
    } as unknown as IHttpService
    const http = new CachedHttpService(inner, undefined, undefined, namespace('cart-token'))

    await expect(http.get('cart', { withCartToken: true })).resolves.toMatchObject({ data: { id: '1' } })
    await expect(http.get('cart', { withCartToken: true })).resolves.toMatchObject({ data: { id: '2' } })
    expect(getCalls).toBe(2)
  })
})
