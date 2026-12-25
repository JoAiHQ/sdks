const storage = new Map<string, string>()

Object.defineProperty(globalThis, 'window', {
  configurable: true,
  value: {
    localStorage: {
      getItem: (key: string) => storage.get(key) ?? null,
      setItem: (key: string, value: string) => storage.set(key, value),
      removeItem: (key: string) => storage.delete(key),
    },
  },
})

const exchangeAppAuthCode = jest.fn()
jest.mock('./app-code.ts', () => ({
  createAppAuthRequest: jest.fn(async ({ callbackUrl }: { callbackUrl: string }) => ({
    url: `https://joai.ai/login?redirect=${encodeURIComponent(callbackUrl)}`,
    redirectUri: callbackUrl,
    state: 'state-value-1234567890',
    codeVerifier: 'v'.repeat(64),
  })),
  exchangeAppAuthCode: (...args: unknown[]) => exchangeAppAuthCode(...args),
}))

import { beginBrowserAppAuth, completeBrowserAppAuth } from './browser-app-code.ts'

const key = 'auth:state-value-1234567890'

describe('browser app auth', () => {
  beforeEach(() => {
    storage.clear()
    exchangeAppAuthCode.mockReset()
  })

  it('stores PKCE state and completes the exchange across tabs', async () => {
    const url = await beginBrowserAppAuth({
      callbackUrl: 'https://app.example/admin',
      team: 'demo',
      storageKey: 'auth',
    })

    expect(url).toContain('https://joai.ai/login')
    expect(JSON.parse(storage.get(key) ?? '{}')).toEqual({
      redirectUri: 'https://app.example/admin',
      state: 'state-value-1234567890',
      codeVerifier: 'v'.repeat(64),
    })

    exchangeAppAuthCode.mockResolvedValue({ ok: true, data: { token: 'session-token' } })

    await expect(
      completeBrowserAppAuth({
        url: 'https://app.example/admin?code=one-time&state=state-value-1234567890',
        storageKey: 'auth',
      }),
    ).resolves.toBe('session-token')

    expect(storage.has(key)).toBe(false)
    expect(exchangeAppAuthCode).toHaveBeenCalledWith({
      code: 'one-time',
      redirectUri: 'https://app.example/admin',
      codeVerifier: 'v'.repeat(64),
      env: undefined,
    })
  })

  it('keeps the PKCE state when the token endpoint cannot be reached', async () => {
    await beginBrowserAppAuth({ callbackUrl: 'https://app.example/admin', storageKey: 'auth' })
    exchangeAppAuthCode.mockRejectedValue(new Error('network'))

    await expect(
      completeBrowserAppAuth({
        url: 'https://app.example/admin?code=one-time&state=state-value-1234567890',
        storageKey: 'auth',
      }),
    ).rejects.toThrow('network')

    expect(storage.has(key)).toBe(true)
  })

  it('rejects malformed stored state and missing windows', async () => {
    storage.set(key, '{not-json')

    await expect(
      completeBrowserAppAuth({
        url: 'https://app.example/admin?code=one-time&state=state-value-1234567890',
        storageKey: 'auth',
      }),
    ).rejects.toThrow('Invalid app auth state.')

    Reflect.deleteProperty(globalThis, 'window')
    await expect(
      beginBrowserAppAuth({ callbackUrl: 'https://app.example/admin', storageKey: 'auth' }),
    ).rejects.toThrow('Local storage is unavailable.')

    Object.defineProperty(globalThis, 'window', {
      configurable: true,
      value: {
        localStorage: {
          getItem: (key: string) => storage.get(key) ?? null,
          setItem: (key: string, value: string) => storage.set(key, value),
          removeItem: (key: string) => storage.delete(key),
        },
      },
    })
  })

  it('rejects state mismatches and missing callbacks', async () => {
    await expect(
      completeBrowserAppAuth({ url: 'https://app.example/admin', storageKey: 'auth' }),
    ).resolves.toBeNull()

    storage.set(key, JSON.stringify({ redirectUri: 'https://app.example/admin', state: 'expected', codeVerifier: 'v'.repeat(64) }))

    await expect(
      completeBrowserAppAuth({
        url: 'https://app.example/admin?code=one-time&state=state-value-1234567890',
        storageKey: 'auth',
      }),
    ).rejects.toThrow('Invalid app auth state.')
  })
})
