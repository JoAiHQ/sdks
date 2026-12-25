import type { AppEnv, IAppResponse } from '@joai/core'
import { createAppAuthRequest } from './app-code.ts'
import { exchangeAppAuthCode } from './app-code.ts'
import type { AuthAppTokenResponse } from '../resources/auth.ts'

export const DEFAULT_BROWSER_APP_AUTH_STORAGE_KEY = 'joai:app-auth'

type BrowserAppAuthState = {
  redirectUri: string
  state: string
  codeVerifier: string
}

export type BeginBrowserAppAuthOptions = {
  callbackUrl: string
  env?: AppEnv
  team?: string
  brand?: string
  storageKey?: string
}

export type CompleteBrowserAppAuthOptions = {
  url: string
  env?: AppEnv
  storageKey?: string
}

const storage = (): Storage | null => {
  if (typeof window === 'undefined') return null
  try {
    return window.localStorage
  } catch {
    return null
  }
}

const stateKey = (storageKey: string, state: string): string => `${storageKey}:${state}`

const readState = (key: string): BrowserAppAuthState | null => {
  try {
    const raw = storage()?.getItem(key)
    if (!raw) return null

    const parsed = JSON.parse(raw) as Partial<BrowserAppAuthState>
    if (!parsed.redirectUri || !parsed.state || !parsed.codeVerifier) return null
    return parsed as BrowserAppAuthState
  } catch {
    return null
  }
}

/** Starts a browser app authorization-code flow and persists the PKCE secret in localStorage. */
export const beginBrowserAppAuth = async ({
  callbackUrl,
  env,
  team,
  brand,
  storageKey = DEFAULT_BROWSER_APP_AUTH_STORAGE_KEY,
}: BeginBrowserAppAuthOptions): Promise<string> => {
  const auth = await createAppAuthRequest({ callbackUrl, env, team, brand })
  const target = storage()

  if (!target) throw new Error('Local storage is unavailable.')
  target.setItem(
    stateKey(storageKey, auth.state),
    JSON.stringify({ redirectUri: auth.redirectUri, state: auth.state, codeVerifier: auth.codeVerifier }),
  )

  return auth.url
}

/** Completes a browser app authorization-code flow and returns the exchanged bearer token. */
export const completeBrowserAppAuth = async ({
  url,
  env,
  storageKey = DEFAULT_BROWSER_APP_AUTH_STORAGE_KEY,
}: CompleteBrowserAppAuthOptions): Promise<string | null> => {
  const parsed = new URL(url)
  const code = parsed.searchParams.get('code')
  if (!code) return null

  const state = parsed.searchParams.get('state')
  if (!state) throw new Error('Invalid app auth state.')

  const key = stateKey(storageKey, state)
  const stored = readState(key)

  if (!stored || state !== stored.state) {
    storage()?.removeItem(key)
    throw new Error('Invalid app auth state.')
  }

  const response: IAppResponse<AuthAppTokenResponse> = await exchangeAppAuthCode({
    code,
    redirectUri: stored.redirectUri,
    codeVerifier: stored.codeVerifier,
    env,
  })

  storage()?.removeItem(key)

  if (!response.ok || !response.data?.token) {
    throw new Error('App auth code exchange failed.')
  }

  return response.data.token
}
