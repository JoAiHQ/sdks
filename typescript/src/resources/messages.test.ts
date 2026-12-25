jest.mock('@joai/warps', () => ({
  WarpClient: class {
    constructor() {}
  },
  WarpChainEnv: {},
}))

import { JoAiClient } from '../client.ts'

describe('MessagesResource media uploads', () => {
  it('posts completeMediaImport as multipart without forcing json', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: { id: 'msg1' } }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        }),
    )

    const client = new JoAiClient({
      env: 'devnet',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    const file = new File([new Uint8Array([0x4f, 0x67, 0x67, 0x53])], 'joai-wa-msg1.ogg', { type: 'audio/ogg' })
    await client.messages.completeMediaImport('msg1', file)

    expect(fetchMock).toHaveBeenCalled()
    const [url, init] = fetchMock.mock.calls[0] ?? []
    expect(String(url)).toContain('/v1/messages/msg1/media-import')
    expect(init?.body).toBeInstanceOf(FormData)
    expect(new Headers(init?.headers).get('Content-Type')).toBeNull()
    expect((init?.body as FormData).get('file')).toBeInstanceOf(File)
  })

  it('posts completeMediaImport without a file on the v1 media-import route', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: { id: 'msg1' } }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        }),
    )

    const client = new JoAiClient({
      env: 'devnet',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    await client.messages.completeMediaImport('msg1')

    const [url, init] = fetchMock.mock.calls[0] ?? []
    expect(String(url)).toBe('https://devnet-api.joai.ai/v1/messages/msg1/media-import')
    expect(init?.method).toBe('POST')
    expect(init?.body).toBe('{}')
  })

  it('posts attachMedia as multipart without forcing json', async () => {
    const fetchMock = jest.fn(
      async (_input: RequestInfo | URL, _init?: RequestInit) =>
        new Response(JSON.stringify({ data: { id: 'msg1' } }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        }),
    )

    const client = new JoAiClient({
      env: 'devnet',
      cache: { enabled: false },
      customFetch: fetchMock as unknown as typeof fetch,
    })

    const file = new File(['bytes'], 'photo.jpg', { type: 'image/jpeg' })
    await client.messages.attachMedia('msg1', file)

    const [, init] = fetchMock.mock.calls[0] ?? []
    expect(init?.body).toBeInstanceOf(FormData)
    expect(new Headers(init?.headers).get('Content-Type')).toBeNull()
  })
})
