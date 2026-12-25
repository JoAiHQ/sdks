import { CouponsResource } from './coupons'

describe('CouponsResource.issueCodes', () => {
  it('passes exact or relative expiry options through', () => {
    const http = { post: jest.fn() }
    const coupons = new CouponsResource(http as any)

    coupons.issueCodes('cp_1', 'team-a', {
      expiresAt: '2026-07-01T18:00:00+02:00',
      validForMinutes: 240,
    })

    expect(http.post).toHaveBeenCalledWith(
      'coupons/cp_1/codes',
      { expiresAt: '2026-07-01T18:00:00+02:00', validForMinutes: 240 },
      { headers: { 'X-Team': 'team-a' } }
    )
  })
})
