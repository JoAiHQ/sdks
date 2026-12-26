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

    await staff.cancelAbsence('studio', 'ab-1')
    expect(http.delete).toHaveBeenCalledWith('teams/studio/staff/absences/ab-1')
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
  it('calls workforce management endpoints', async () => {
    const http = mockHttp()
    const staff = new StaffResource(http)

    await staff.createShiftsBulk('studio', {
      userId: 'u1',
      startsAt: '2026-12-28T09:00:00Z',
      endsAt: '2026-12-28T17:00:00Z',
      weekdays: [1, 3],
      until: '2027-01-31',
    })
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/shifts/bulk', {
      userId: 'u1',
      startsAt: '2026-12-28T09:00:00Z',
      endsAt: '2026-12-28T17:00:00Z',
      weekdays: [1, 3],
      until: '2027-01-31',
    })

    await staff.listShiftTemplates('studio')
    expect(http.get).toHaveBeenCalledWith('teams/studio/staff/shift-templates')
    await staff.applyShiftTemplate('studio', 'tpl 1', { userId: 'u1', from: '2027-01-01', to: '2027-01-31' })
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/shift-templates/tpl%201/apply', {
      userId: 'u1',
      from: '2027-01-01',
      to: '2027-01-31',
    })

    await staff.approveShiftSwap('studio', 'swap-1', 'ok')
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/shift-swaps/swap-1/approve', { comment: 'ok' })
    await staff.rejectShiftSwap('studio', 'swap-1')
    expect(http.post).toHaveBeenCalledWith('teams/studio/staff/shift-swaps/swap-1/reject', { comment: undefined })

    await staff.timesheet('studio', { from: '2026-12-01', to: '2026-12-31', placeId: 'p1' })
    expect(http.get).toHaveBeenCalledWith('teams/studio/staff/timesheets?from=2026-12-01&to=2026-12-31&placeId=p1')
    await staff.exportTimesheet('studio', { kind: 'absences' })
    expect(http.download).toHaveBeenCalledWith('teams/studio/staff/timesheets/export?kind=absences')
    await staff.listLeaveBalances('studio', { year: 2026, absenceTypeSlug: 'sick-leave' })
    expect(http.get).toHaveBeenCalledWith('teams/studio/staff/leave-balances?year=2026&absenceTypeSlug=sick-leave')
  })

  it('calls staff self-service workforce endpoints', async () => {
    const http = mockHttp()
    const staff = new StaffResource(http)

    await staff.meClock({ type: 'clock_in', clientUuid: 'local-2', placeId: 'p1' })
    expect(http.post).toHaveBeenCalledWith('staff/me/time-entries', { type: 'clock_in', clientUuid: 'local-2', placeId: 'p1' })
    await staff.meCancelTimeCorrection('c1')
    expect(http.delete).toHaveBeenCalledWith('staff/me/time-corrections/c1')

    await staff.meOpenShifts({ from: '2026-12-25', to: '2027-01-01' })
    expect(http.get).toHaveBeenCalledWith('staff/me/open-shifts?from=2026-12-25&to=2027-01-01')
    await staff.meClaimOpenShift('s1')
    expect(http.post).toHaveBeenCalledWith('staff/me/open-shifts/s1/claim', {})

    await staff.meShiftSwaps({ status: 'pending' })
    expect(http.get).toHaveBeenCalledWith('staff/me/shift-swaps?status=pending')
    await staff.meRequestShiftSwap({ shiftId: 's1', targetUserId: 'u2' })
    expect(http.post).toHaveBeenCalledWith('staff/me/shift-swaps', { shiftId: 's1', targetUserId: 'u2' })
    await staff.meCancelShiftSwap('sw1')
    expect(http.delete).toHaveBeenCalledWith('staff/me/shift-swaps/sw1')
  })
})
