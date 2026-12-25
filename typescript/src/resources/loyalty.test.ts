import { LoyaltyResource } from './loyalty'

describe('LoyaltyResource', () => {
  it('gets the current team program', () => {
    const http = { get: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.getProgram()

    expect(http.get).toHaveBeenCalledWith('loyalty/program')
  })

  it('gets a team program through the shared endpoint', () => {
    const http = { get: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.getProgram({ team: 'cafe & bar' })

    expect(http.get).toHaveBeenCalledWith('loyalty/program?team=cafe%20%26%20bar')
  })

  it('stamps a loyalty member', () => {
    const http = { post: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.stamp('contact-42')

    expect(http.post).toHaveBeenCalledWith('loyalty/stamp', { contactId: 'contact-42' })
  })

  it('joins a team program as customer', () => {
    const http = { post: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.join({ team: 'cafe' })

    expect(http.post).toHaveBeenCalledWith('loyalty/join', { team: 'cafe' })
  })

  it('gets the staff program of the current team', () => {
    const http = { get: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.getProgram()

    expect(http.get).toHaveBeenCalledWith('loyalty/program')
  })

  it('gets the public program of a team', () => {
    const http = { get: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.getProgram({ team: 'cafe & bar' })

    expect(http.get).toHaveBeenCalledWith('loyalty/program?team=cafe%20%26%20bar')
  })

  it('gets the customer wallet and own history', () => {
    const http = { get: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.getWallet()
    loyalty.getWalletHistory({ team: 'cafe & bar', page: 2 })

    expect(http.get).toHaveBeenNthCalledWith(1, 'loyalty/wallet')
    expect(http.get).toHaveBeenNthCalledWith(2, 'loyalty/wallet/cafe%20%26%20bar/history?page=2')
  })

  it('collects at a collect point without sending points', () => {
    const http = { post: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)

    loyalty.collect({ team: 'cafe', key: 'door-7', code: 'secret' })

    expect(http.post).toHaveBeenCalledWith('loyalty/collect', { team: 'cafe', key: 'door-7', code: 'secret' })
  })

  it('manages collect points through the program update', () => {
    const http = { patch: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)
    const collectPoint = { key: 'door-7', name: 'Door 7', source: 'advent-door', points: 1, code: 'secret-7' }

    loyalty.updateProgram({ name: 'Advent', settings: { collect_points: [collectPoint] } })

    expect(http.patch).toHaveBeenCalledWith('loyalty/program', { name: 'Advent', settings: { collect_points: [collectPoint] } })
  })

  it('sends codeRotation on collect points through the program update', () => {
    const http = { patch: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)
    const collectPoint = {
      key: 'checkpoint-hauptplatz',
      name: 'Hauptplatz',
      source: 'checkpoint',
      points: 1,
      limit: 'daily' as const,
      codeRotation: 'daily' as const,
    }

    loyalty.updateProgram({ settings: { collect_points: [collectPoint] } })

    expect(http.patch).toHaveBeenCalledWith('loyalty/program', { settings: { collect_points: [collectPoint] } })
  })

  it('adds collect points without sending a replacement list', () => {
    const http = { patch: jest.fn() }
    const loyalty = new LoyaltyResource(http as any)
    const point = { key: 'route.walk.place.square', name: 'Square', source: 'route-place', points: 1, code: 'a'.repeat(64) }
    loyalty.updateProgram({ settings: { collectPointsAdd: [point] } })
    expect(http.patch).toHaveBeenCalledWith('loyalty/program', { settings: { collectPointsAdd: [point] } })
  })
})
