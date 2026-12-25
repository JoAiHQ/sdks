Object.defineProperty(globalThis, 'window', {
  configurable: true,
  value: { location: { origin: 'https://app.example' } },
})

import { createBffFetch } from './fetch.ts'

describe('createBffFetch', () => {
  it('rewrites API URLs to the same-origin BFF', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response('{}'))
    globalThis.fetch = fetcher as typeof fetch

    await createBffFetch({ apiBaseUrl: 'https://api.example', basePath: '/api/joai' })(
      'https://api.example/v1/products?limit=2',
      { method: 'GET' },
    )

    expect(fetcher.mock.calls[0][0].toString()).toBe('https://app.example/api/joai/v1/products?limit=2')
    expect(fetcher.mock.calls[0][1]).toEqual(expect.objectContaining({ credentials: 'same-origin' }))
  })

  it('leaves non-API requests alone', async () => {
    const fetcher = jest.fn().mockResolvedValue(new Response('{}'))
    globalThis.fetch = fetcher as typeof fetch

    await createBffFetch({ apiBaseUrl: 'https://api.example', basePath: '/api/joai' })('https://other.example/v1/products')

    expect(fetcher.mock.calls[0][0]).toBe('https://other.example/v1/products')
  })
})
