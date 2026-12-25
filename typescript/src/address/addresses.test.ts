import { AddressesResource } from './index'

describe('addresses resource', () => {
  const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
  const addresses = new AddressesResource(http as any)

  beforeEach(() => jest.clearAllMocks())

  it('lists billing addresses for a team', () => {
    addresses.list({ type: 'billing', team: 'shop' })

    expect(http.get).toHaveBeenCalledWith('addresses?team=shop&type=billing')
  })
})
