import { InstallsResource } from './installs'

describe('InstallsResource', () => {
  it('lists installs', () => {
    const http = { get: jest.fn() }
    const installs = new InstallsResource(http as any)

    installs.list({ pushStatus: 'subscribed', perPage: 50, q: 'ada' })

    expect(http.get).toHaveBeenCalledWith('installs?pushStatus=subscribed&perPage=50&q=ada')
  })

  it('registers an install', () => {
    const http = { post: jest.fn() }
    const installs = new InstallsResource(http as any)

    installs.register({
      pushProvider: 'onesignal',
      pushProviderRef: 'sub-1',
      platform: 'ios',
      appBundleId: 'digital.hollabrunn.app',
    })

    expect(http.post).toHaveBeenCalledWith('installs', {
      pushProvider: 'onesignal',
      pushProviderRef: 'sub-1',
      platform: 'ios',
      appBundleId: 'digital.hollabrunn.app',
    })
  })

  it('claims an install', () => {
    const http = { post: jest.fn() }
    const installs = new InstallsResource(http as any)

    installs.claim({ pushProvider: 'onesignal', pushProviderRef: 'sub-1' })

    expect(http.post).toHaveBeenCalledWith('installs/claim', {
      pushProvider: 'onesignal',
      pushProviderRef: 'sub-1',
    })
  })

  it('opts out an install', () => {
    const http = { post: jest.fn() }
    const installs = new InstallsResource(http as any)

    installs.optOut({
      pushProvider: 'onesignal',
      pushProviderRef: 'sub-1',
      pushStatus: 'opted_out',
    })

    expect(http.post).toHaveBeenCalledWith('installs/opt-out', {
      pushProvider: 'onesignal',
      pushProviderRef: 'sub-1',
      pushStatus: 'opted_out',
    })
  })
})
