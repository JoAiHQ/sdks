jest.mock('@joai/warps', () => ({
  WarpClient: class {
    constructor() {}
  },
  WarpChainEnv: {},
}))

import { JoAiClient } from '../client.ts'

describe('WarpsResource form uploads', () => {
  it('posts form files as multipart data with the field and locale', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: { id: 'upload-1', name: 'cv.pdf', mime: 'application/pdf', size: 10, downloadUrl: 'https://example.test/cv.pdf' } }), {
          status: 201,
          headers: { 'Content-Type': 'application/json' },
        }),
    )

    const client = new JoAiClient({
      env: 'devnet',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    const file = new File(['%PDF-1.4'], 'cv.pdf', { type: 'application/pdf' })
    await client.privateWarps.upload('private_abc', 'cv', file, 'de')

    const [url, init] = fetchMock.mock.calls[0] ?? []
    expect(String(url)).toContain('/v1/warps/private_abc/uploads')
    expect(init?.method).toBe('POST')
    expect(init?.body).toBeInstanceOf(FormData)
    expect(new Headers(init?.headers).get('Content-Type')).toBeNull()
    expect((init?.body as FormData).get('field')).toBe('cv')
    expect((init?.body as FormData).get('locale')).toBe('de')
    expect((init?.body as FormData).get('file')).toBeInstanceOf(File)
  })
})
