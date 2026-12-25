import { formatPickupSlotLabel } from './pickupSlotLabel'

describe('formatPickupSlotLabel', () => {
  it('formats an ISO slot with a 24h clock', () => {
    const label = formatPickupSlotLabel('2026-09-28T07:00:00.000Z', 'de-AT', 'Europe/Vienna')
    expect(label).toContain('28')
    expect(label).toContain('09')
    expect(label).not.toMatch(/AM|PM/i)
  })
})
