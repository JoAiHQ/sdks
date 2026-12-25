import type { IHttpService } from '@joai/core'

export type MobileDeviceApp = 'staff' | 'fit'
export type MobilePlatform = 'ios' | 'android'
export type MobilePushProvider = 'apns' | 'fcm'

export type MobileDevice = {
  id: string
  app: MobileDeviceApp
  platform: MobilePlatform
  provider: MobilePushProvider
  pushEnabled: boolean
  deviceId?: string | null
  locale?: string | null
  appVersion?: string | null
  deviceModel?: string | null
  osVersion?: string | null
  lastSeenAt?: string | null
  createdAt?: string | null
  updatedAt?: string | null
}

export type MobileDeviceRegisterPayload = {
  token: string
  provider: MobilePushProvider
  platform: MobilePlatform
  app: MobileDeviceApp
  pushEnabled?: boolean
  deviceId?: string
  locale?: string
  appVersion?: string
  deviceModel?: string
  osVersion?: string
}

/** Native app push device registration for the signed-in user's current team. */
export class MobileResource {
  constructor(private readonly http: IHttpService) {}

  listDevices() {
    return this.http.get<MobileDevice[]>('mobile/devices')
  }

  registerDevice(data: MobileDeviceRegisterPayload) {
    return this.http.post<MobileDevice>('mobile/devices', data)
  }

  unregisterDevice(token: string) {
    return this.http.post<void>('mobile/devices/unregister', { token })
  }

  deleteDevice(id: string) {
    return this.http.delete<void>(`mobile/devices/${encodeURIComponent(id)}`)
  }
}
