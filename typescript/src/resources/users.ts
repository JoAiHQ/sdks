import type { IHttpService, JsonValue, UserSettings, UserPrivate, Affiliate, AffiliateTier, User } from '@joai/core'

export type DeleteUserParams = { type: 'contact'; team: string }

export class UsersResource {
  constructor(private readonly http: IHttpService) { }

  getPreference(key: keyof UserSettings) {
    return this.http.get<{ key: typeof key; value: JsonValue }>(`me/preferences/${key}`)
  }

  updatePreference(key: keyof UserSettings, value: JsonValue) {

    return this.http.put<UserPrivate>(`me/preferences/${key}`, { value })
  }

  getMe() {
    return this.http.get<UserPrivate>('me')
  }

  updateMe(name: string, timezone: string) {
    return this.http.post<UserPrivate>('me/update', { name, timezone })
  }

  updateEmail(email: string) {
    return this.http.post<UserPrivate>('me/update-email', { email })
  }

  resendEmailVerification() {
    return this.http.post<UserPrivate>('me/resend-email-verification')
  }

  delete(params?: DeleteUserParams) {
    if (!params) return this.http.delete<void>('me')
    const query = new URLSearchParams({ type: params.type, team: params.team })
    return this.http.delete<void>(`me?${query.toString()}`)
  }

  disconnectSocial(provider: string) {
    return this.http.delete<UserPrivate>(`me/socials/${provider}`)
  }

  getAffiliate(code: string) {
    return this.http.get<Affiliate>(`affiliates/${code}`)
  }

  getAffiliateTiers() {
    return this.http.get<AffiliateTier[]>('affiliates/tiers')
  }

  storeAffiliate(name: string, email: string, application: string) {
    return this.http.post<void>('affiliates', { name, email, application })
  }
}
