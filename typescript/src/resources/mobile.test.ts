import { MobileResource } from './mobile'

describe('MobileResource', () => {
  it('lists devices', () => {
    const http = { get: jest.fn() }
    const mobile = new MobileResource(http as any)

    mobile.listDevices()

    expect(http.get).toHaveBeenCalledWith('mobile/devices')
  })

  it('registers a push device', () => {
    const http = { post: jest.fn() }
    const mobile = new MobileResource(http as any)
    const payload = {
      token: 'apns-token',
      provider: 'apns' as const,
      platform: 'ios' as const,
      app: 'staff' as const,
      pushEnabled: true,
      deviceId: 'device-1',
      locale: 'de',
      appVersion: '0.1.0',
      deviceModel: 'iPhone17,1',
      osVersion: '26.0',
    }

    mobile.registerDevice(payload)

    expect(http.post).toHaveBeenCalledWith('mobile/devices', payload)
  })

  it('unregisters by token and deletes by id', () => {
    const http = { post: jest.fn(), delete: jest.fn() }
    const mobile = new MobileResource(http as any)

    mobile.unregisterDevice('fcm-token')
    mobile.deleteDevice('dev 1')

    expect(http.post).toHaveBeenCalledWith('mobile/devices/unregister', { token: 'fcm-token' })
    expect(http.delete).toHaveBeenCalledWith('mobile/devices/dev%201')
  })
})
