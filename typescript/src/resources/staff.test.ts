import type { IHttpService } from '@joai/core'
import { StaffResource } from './staff.ts'

const ok = (data: unknown = {}) => Promise.resolve({ ok: true, data, body: {}, errors: {}, paymentRequired: false, noContent: false, original: { status: 200 } } as any)

const mockHttp = () => ({
  get: jest.fn(() => ok()),
  post: jest.fn(() => ok()),
  put: jest.fn(() => ok()),
  patch: jest.fn(() => ok()),
  delete: jest.fn(() => ok()),
  download: jest.fn(() => ok()),
}) as unknown as IHttpService & Record<string, jest.Mock>

describe('StaffResource', () => {
  it('calls manager staff endpoints', async () => {
    const http = mockHttp()
    const staff = new StaffResource(http)

    await staff.listShifts('studio', { from: '2026-12-25', to: '2026-12-31', userId: 'u1' })
    expect(http.get).toHaveBeenCalledWith('teams/studio/staff/shifts?from=2026-12-25&to=2026-12-31&userId=u1')

    await staff.createShift('studio', { userId: 'u1', startsAt: '2026-12-25T09:00:00+01:00', endsAt: '2026-12-25T17:00:00+01:00' })
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/shifts', {
      userId: 'u1',
      startsAt: '2026-12-25T09:00:00+01:00',
      endsAt: '2026-12-25T17:00:00+01:00',
    })

    await staff.approveAbsence('studio', 'a 1', 'ok')
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/absences/a%201/approve', { comment: 'ok' })

    await staff.updateTimeEntry('studio', 'e1', { type: 'clock_out' })
    expect(http.patch).toHaveBeenCalledWith('teams/studio/staff/time-entries/e1', { type: 'clock_out' })
  })

  it('calls staff self-service endpoints', async () => {
    const http = mockHttp()
    const staff = new StaffResource(http)

    await staff.meToday({ date: '2026-12-25' })
    expect(http.get).toHaveBeenCalledWith('staff/me/today?date=2026-12-25')

    await staff.meClock({ type: 'clock_in', clientUuid: 'local-1' })
    expect(http.post).toHaveBeenCalledWith('staff/me/time-entries', { type: 'clock_in', clientUuid: 'local-1' })

    await staff.meRequestAbsence({ absenceTypeSlug: 'vacation', startsOn: '2026-12-27', endsOn: '2026-12-28' })
    expect(http.post).toHaveBeenCalledWith('staff/me/absences', {
      absenceTypeSlug: 'vacation',
      startsOn: '2026-12-27',
      endsOn: '2026-12-28',
    })

    await staff.meCancelAbsence('ab-1')
    expect(http.delete).toHaveBeenCalledWith('staff/me/absences/ab-1')
  })
})
