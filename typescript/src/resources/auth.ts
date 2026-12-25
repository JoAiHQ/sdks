import type { AuthUser, IHttpService, IAppResponse, UserPrivate, SocialAuthProvider } from '@joai/core'

type NativeSocialAuthProvider = Extract<SocialAuthProvider, 'apple' | 'google'>

export type AuthSendCodeRequest = {
  /** Required when the account is new or only has a placeholder name; omit when JoAi already has a usable name. */
  name?: string
  phone?: string
  email: string
  team?: string
  table?: string
}

export type AuthConfirmCodeRequest = {
  code: string
  phone?: string
  email?: string
  team?: string
  table?: string
  /** Newsletter signup: the confirmed code also records a confirmed marketing consent on the user's contact of `team` (required then). */
  marketingConsent?: boolean
  /** Language of the consent record, e.g. `de`. */
  locale?: string
  /** Page the signup happened on, kept as consent evidence. */
  sourceUrl?: string
}

export type AuthConfirmCodeResponse = {
  authUrl: string
}

export type AuthNativeSessionResponse = {
  token: string
  user: AuthUser
  team: { slug: string; name: string } | null
  contact: AuthUser | null
  table: string | null
}

export type AuthLoginResponse = {
  user: UserPrivate | null
  token: string | null
}

export type AuthApiTokenResponse = {
  plainTextToken: string
}

export type AuthPortalSessionResponse = {
  url: string
}

export type AuthAppTokenResponse = {
  token: string
}

export class AuthResource {
  constructor(private http: IHttpService) {}

  sendCode(data: AuthSendCodeRequest): Promise<IAppResponse<void>> {
    return this.http.post<void>('auth/send-code', data)
  }

  confirmCode(data: AuthConfirmCodeRequest): Promise<IAppResponse<AuthConfirmCodeResponse>> {
    return this.http.post<AuthConfirmCodeResponse>('auth/confirm-code', data)
  }

  /** Requests a magic link. `options.team` is the team slug used to brand the email. */
  requestEmail(email: string, redirect?: string, options?: { team?: string }): Promise<IAppResponse<AuthLoginResponse>> {
    return this.http.post<AuthLoginResponse>('auth/email/request', { email, redirect, ...(options?.team ? { team: options.team } : {}) })
  }

  loginWithSocialAccessToken(provider: NativeSocialAuthProvider, accessToken: string): Promise<IAppResponse<AuthLoginResponse>> {
    return this.http.post<AuthLoginResponse>(`auth/social/${provider}/login`, { accessToken })
  }

  exchangeNativeSession(token: string): Promise<IAppResponse<AuthNativeSessionResponse>> {
    return this.http.post<AuthNativeSessionResponse>('auth/verify', { token })
  }

  exchangeAppAuthCode(code: string, redirectUri: string, codeVerifier: string): Promise<IAppResponse<AuthAppTokenResponse>> {
    return this.http.post<AuthAppTokenResponse>('auth/app/token', { code, redirect_uri: redirectUri, code_verifier: codeVerifier })
  }

  me(): Promise<IAppResponse<AuthUser>> {
    return this.http.get<AuthUser>('auth/me')
  }

  logout(): Promise<IAppResponse<void>> {
    return this.http.post<void>('auth/logout')
  }

  createApiToken(): Promise<IAppResponse<AuthApiTokenResponse>> {
    return this.http.post<AuthApiTokenResponse>('auth/api-tokens')
  }

  createPortalSession(redirect: string): Promise<IAppResponse<AuthPortalSessionResponse>> {
    return this.http.post<AuthPortalSessionResponse>('auth/portal-sessions', { redirect })
  }

  verifyWallet(accessToken: string, withMobileApiToken?: boolean): Promise<IAppResponse<UserPrivate>> {
    return this.http.post<UserPrivate>('auth/wallet/verify', { accessToken, withMobileApiToken })
  }
}
