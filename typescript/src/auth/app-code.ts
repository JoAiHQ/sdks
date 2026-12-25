import { getLoginUrl, type AppEnv, type IAppResponse } from '@joai/core'
import { createClient } from '../client.ts'
import type { AuthAppTokenResponse } from '../resources/auth.ts'

export type AppAuthRequest = {
  /** JoAi login URL to navigate to. */
  url: string
  /** Canonical callback URL that must be sent to the token exchange. */
  redirectUri: string
  state: string
  codeVerifier: string
}

export type CreateAppAuthRequestOptions = {
  callbackUrl: string
  env?: AppEnv
  team?: string
  brand?: string
}

export type ExchangeAppAuthCodeOptions = {
  code: string
  redirectUri: string
  codeVerifier: string
  env?: AppEnv
}

const CONTROL_PARAMS = ['code', 'state', 'joai_auth', 'code_challenge', 'code_challenge_method']

const base64Url = (bytes: Uint8Array): string => {
  let binary = ''
  for (const byte of bytes) binary += String.fromCharCode(byte)
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

const random = (bytes: number): Uint8Array => crypto.getRandomValues(new Uint8Array(bytes))

const sha256 = async (value: string): Promise<Uint8Array> =>
  new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(value) as BufferSource))

/**
 * Creates a PKCE authorization-code request for a browser app with a server-side callback.
 * The callback origin must be a registered JoAi app origin.
 */
export const createAppAuthRequest = async ({
  callbackUrl,
  env = 'mainnet',
  team,
  brand,
}: CreateAppAuthRequestOptions): Promise<AppAuthRequest> => {
  const callback = new URL(callbackUrl)
  callback.hash = ''
  for (const param of CONTROL_PARAMS) callback.searchParams.delete(param)

  const redirectUri = callback.toString()
  const state = base64Url(random(24))
  const codeVerifier = base64Url(random(48))
  const codeChallenge = base64Url(await sha256(codeVerifier))

  callback.searchParams.set('joai_auth', 'code')
  callback.searchParams.set('state', state)
  callback.searchParams.set('code_challenge', codeChallenge)
  callback.searchParams.set('code_challenge_method', 'S256')

  return {
    url: getLoginUrl(env, callback.toString(), team ? { team, brand } : undefined),
    redirectUri,
    state,
    codeVerifier,
  }
}

/** Exchanges a one-time app authorization code for a bearer token. */
export const exchangeAppAuthCode = ({
  code,
  redirectUri,
  codeVerifier,
  env = 'mainnet',
}: ExchangeAppAuthCodeOptions): Promise<IAppResponse<AuthAppTokenResponse>> =>
  createClient({ env, cache: { enabled: false }, credentials: 'omit' }).auth.exchangeAppAuthCode(code, redirectUri, codeVerifier)
