import type { AppEnv, IAppResponse } from '@joai/core'
import { getApiBaseUrl } from '@joai/core'
import type { AuthPortalSessionResponse } from '../resources/auth.ts'

export const getAuthFragmentToken = (url: string): string | null => {
  try {
    return new URLSearchParams(new URL(url).hash.slice(1)).get('token')
  } catch {
    return null
  }
}

export const isPortalCallbackUrl = (url: string, env: AppEnv = 'mainnet'): boolean => {
  try {
    const callbackUrl = new URL(url)
    const apiCallback = new URL('/v1/auth/callback', getApiBaseUrl(env))

    return (
      callbackUrl.origin === apiCallback.origin &&
      callbackUrl.pathname === apiCallback.pathname &&
      !callbackUrl.search &&
      Boolean(getAuthFragmentToken(url))
    )
  } catch {
    return false
  }
}

export const sanitizePortalCallbackUrl = (
  url: string | null | undefined,
  env: AppEnv = 'mainnet',
): string | null => (url && isPortalCallbackUrl(url, env) ? url : null)

export const isAllowedRedirectUrl = (redirect: string, allowedOrigins: string[]): boolean => {
  try {
    return allowedOrigins.includes(new URL(redirect).origin)
  } catch {
    return false
  }
}

export const completePortalSession = async (
  callbackUrl: string,
  fetcher: typeof fetch = fetch,
): Promise<boolean> => {
  const token = getAuthFragmentToken(callbackUrl)
  if (!token) return false

  try {
    const callback = new URL(callbackUrl)
    const response = await fetcher(`${callback.origin}${callback.pathname}`, {
      method: 'POST',
      headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
      body: JSON.stringify({ token }),
      credentials: 'include',
      redirect: 'manual',
    })

    return response.ok || response.type === 'opaqueredirect'
  } catch {
    return false
  }
}

type PortalClient = {
  auth: {
    createPortalSession: (redirect: string) => Promise<IAppResponse<AuthPortalSessionResponse>>
  }
}

export type OpenPortalSessionOptions = {
  client: PortalClient
  redirect: string
  allowedOrigins: string[]
  env?: AppEnv
  /** @deprecated Unused — exchange happens via same-origin blade form after navigation. */
  fetcher?: typeof fetch
  /** Receives the API callback URL (with fragment token), not the final portal redirect. */
  onNavigate?: (callbackUrl: string) => void
}

export const openPortalSession = async ({
  client,
  redirect,
  allowedOrigins,
  env = 'mainnet',
  onNavigate,
}: OpenPortalSessionOptions): Promise<boolean> => {
  if (!isAllowedRedirectUrl(redirect, allowedOrigins)) return false

  const response = await client.auth.createPortalSession(redirect)
  const callbackUrl = sanitizePortalCallbackUrl(response.ok ? response.data?.url : null, env)
  if (!callbackUrl) return false
  if (!isAllowedRedirectUrl(redirect, allowedOrigins)) return false

  // Navigate to the API callback page so the same-origin blade form can POST with CSRF,
  // then redirect to `redirect`. Avoids cross-origin fetch 419 from custom storefronts.
  if (onNavigate) {
    onNavigate(callbackUrl)
    return true
  }

  if (typeof window !== 'undefined') {
    window.location.assign(callbackUrl)
    return true
  }

  return false
}
