import type { AppEnv } from '@joai/core'
import {
  completePortalSession,
  getAuthFragmentToken,
  isAllowedRedirectUrl,
  isPortalCallbackUrl,
  openPortalSession,
  sanitizePortalCallbackUrl,
} from './portal'

describe('portal session helpers', () => {
  it('reads auth tokens only from the URL fragment', () => {
    expect(getAuthFragmentToken('https://api.joai.ai/v1/auth/callback#token=secret')).toBe('secret')
    expect(getAuthFragmentToken('https://api.joai.ai/v1/auth/callback?token=secret')).toBeNull()
  })

  it('accepts only the API callback endpoint with a fragment token', () => {
    expect(isPortalCallbackUrl('https://api.joai.ai/v1/auth/callback#token=secret')).toBe(true)
    expect(isPortalCallbackUrl('https://evil.example/v1/auth/callback#token=secret')).toBe(false)
    expect(isPortalCallbackUrl('https://api.joai.ai/v1/auth/callback?token=secret')).toBe(false)
  })

  it('sanitizes callback URLs before exchange', () => {
    expect(sanitizePortalCallbackUrl('https://api.joai.ai/v1/auth/callback#token=secret')).toBe(
      'https://api.joai.ai/v1/auth/callback#token=secret',
    )
    expect(sanitizePortalCallbackUrl('https://evil.example/v1/auth/callback#token=secret')).toBeNull()
  })

  it('restricts redirects to allowed origins', () => {
    expect(isAllowedRedirectUrl('https://store.joai.ai/de/demo', ['https://store.joai.ai'])).toBe(true)
    expect(isAllowedRedirectUrl('https://evil.example/de/demo', ['https://store.joai.ai'])).toBe(false)
  })

  it('exchanges the fragment token through the callback endpoint', async () => {
    const fetcher = jest.fn().mockResolvedValue({ ok: false, type: 'opaqueredirect' })

    await expect(
      completePortalSession('https://api.joai.ai/v1/auth/callback#token=secret', fetcher),
    ).resolves.toBe(true)

    expect(fetcher).toHaveBeenCalledWith('https://api.joai.ai/v1/auth/callback', {
      method: 'POST',
      headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
      body: JSON.stringify({ token: 'secret' }),
      credentials: 'include',
      redirect: 'manual',
    })
  })

  it('opens a portal session by navigating to the API callback page', async () => {
    const assign = jest.fn()
    Object.defineProperty(global, 'window', {
      configurable: true,
      value: { location: { assign } },
    })

    const opened = await openPortalSession({
      client: {
        auth: {
          createPortalSession: async () => ({
            ok: true,
            data: { url: 'https://api.joai.ai/v1/auth/callback#token=secret' },
          } as never),
        },
      },
      redirect: 'https://store.joai.ai/de/demo/orders/order-1',
      allowedOrigins: ['https://store.joai.ai'],
      env: 'mainnet' as AppEnv,
    })

    expect(opened).toBe(true)
    expect(assign).toHaveBeenCalledWith('https://api.joai.ai/v1/auth/callback#token=secret')
  })

  it('does not fetch-exchange when opening a portal session', async () => {
    const assign = jest.fn()
    const fetcher = jest.fn()
    Object.defineProperty(global, 'window', {
      configurable: true,
      value: { location: { assign } },
    })

    await openPortalSession({
      client: {
        auth: {
          createPortalSession: async () => ({
            ok: true,
            data: { url: 'https://api.joai.ai/v1/auth/callback#token=secret' },
          } as never),
        },
      },
      redirect: 'https://store.joai.ai/de/demo/orders/order-1',
      allowedOrigins: ['https://store.joai.ai'],
      env: 'mainnet' as AppEnv,
      fetcher,
    })

    expect(fetcher).not.toHaveBeenCalled()
    expect(assign).toHaveBeenCalledWith('https://api.joai.ai/v1/auth/callback#token=secret')
  })

  it('rejects open when the redirect origin is not allowed', async () => {
    await expect(
      openPortalSession({
        client: {
          auth: {
            createPortalSession: async () => {
              throw new Error('should not create')
            },
          },
        },
        redirect: 'https://evil.example/orders/1',
        allowedOrigins: ['https://store.joai.ai'],
        env: 'mainnet' as AppEnv,
      }),
    ).resolves.toBe(false)
  })

  it('rejects open when portal session creation fails', async () => {
    const assign = jest.fn()
    Object.defineProperty(global, 'window', {
      configurable: true,
      value: { location: { assign } },
    })

    await expect(
      openPortalSession({
        client: {
          auth: {
            createPortalSession: async () => ({ ok: false, data: null } as never),
          },
        },
        redirect: 'https://store.joai.ai/de/demo/orders/order-1',
        allowedOrigins: ['https://store.joai.ai'],
        env: 'mainnet' as AppEnv,
      }),
    ).resolves.toBe(false)

    expect(assign).not.toHaveBeenCalled()
  })

  it('passes the callback url to onNavigate', async () => {
    const onNavigate = jest.fn()

    await expect(
      openPortalSession({
        client: {
          auth: {
            createPortalSession: async () => ({
              ok: true,
              data: { url: 'https://api.joai.ai/v1/auth/callback#token=secret' },
            } as never),
          },
        },
        redirect: 'https://store.joai.ai/de/demo/orders/order-1',
        allowedOrigins: ['https://store.joai.ai'],
        env: 'mainnet' as AppEnv,
        onNavigate,
      }),
    ).resolves.toBe(true)

    expect(onNavigate).toHaveBeenCalledWith('https://api.joai.ai/v1/auth/callback#token=secret')
  })
})
