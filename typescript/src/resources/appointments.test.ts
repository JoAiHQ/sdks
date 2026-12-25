import type { IHttpService } from '@joai/core'
import { AppointmentsResource, formatOpeningHours } from './appointments'

describe('formatOpeningHours', () => {
  it('groups consecutive days with the same hours', () => {
    const hours = formatOpeningHours({
      monday: [{ start: '09:00', end: '19:00' }],
      tuesday: [{ start: '09:00', end: '19:00' }],
      wednesday: [{ start: '09:00', end: '19:00' }],
      thursday: [{ start: '09:00', end: '19:00' }],
      friday: [{ start: '09:00', end: '19:00' }],
      saturday: [{ start: '09:00', end: '17:00' }],
    }, { locale: 'de-AT' })

    expect(hours).toEqual([
      { days: 'Mo – Fr', time: '09:00 – 19:00' },
      { days: 'Sa', time: '09:00 – 17:00' },
    ])
  })

  it('formats day labels in English', () => {
    const hours = formatOpeningHours({
      monday: [{ start: '09:00', end: '17:00' }],
      tuesday: [{ start: '09:00', end: '17:00' }],
      wednesday: [{ start: '09:00', end: '17:00' }],
    }, { locale: 'en-US' })

    expect(hours).toEqual([{ days: 'Mon – Wed', time: '09:00 – 17:00' }])
  })

  it('supports custom day labels and separators', () => {
    const hours = formatOpeningHours({
      monday: ['09:00-12:00'],
      wednesday: ['09:00-12:00'],
      friday: ['09:00-12:00'],
    }, {
      dayLabels: { monday: 'M', wednesday: 'W', friday: 'F' },
      dayListSeparator: ' / ',
      lastDayListSeparator: ' + ',
      timeRangeSeparator: 'to',
    })

    expect(hours).toEqual([{ days: 'M / W + F', time: '09:00 to 12:00' }])
  })

  it('keeps multiple ranges per day', () => {
    const hours = formatOpeningHours({
      monday: [{ start: '09:00', end: '12:00' }, { start: '14:00', end: '18:00' }],
      tuesday: [{ start: '09:00', end: '12:00' }],
    }, { locale: 'en-US' })

    expect(hours).toEqual([
      { days: 'Mon – Tue', time: '09:00 – 12:00' },
      { days: 'Mon', time: '14:00 – 18:00' },
    ])
  })

  it('returns no entries for empty availability', () => {
    expect(formatOpeningHours(null)).toEqual([])
    expect(formatOpeningHours({})).toEqual([])
  })
})

describe('AppointmentsResource staff booking', () => {
  const createHttp = () => {
    const calls: Array<[string, string, unknown?]> = []
    const http = {
      get: (url: string) => {
        calls.push(['get', url])
        return Promise.resolve({ ok: true, data: [] })
      },
      post: (url: string, payload?: unknown) => {
        calls.push(['post', url, payload])
        return Promise.resolve({ ok: true, data: payload })
      },
    } as unknown as IHttpService

    return { http, calls }
  }

  it('lists active staff members', async () => {
    const { http, calls } = createHttp()
    const resource = new AppointmentsResource(http, { team: 'salon' })

    await resource.listStaff()

    expect(calls).toEqual([['get', 'teams/salon/appointments/staff']])
  })

  it('checks staff availability and books as staff', async () => {
    const { http, calls } = createHttp()
    const resource = new AppointmentsResource(http, { team: 'salon' })

    await resource.checkStaffAvailability('staff-1', {
      windowStart: '2026-10-26T09:00:00+01:00',
      windowEnd: '2026-10-26T12:00:00+01:00',
      durationMinutes: 45,
      serviceSlug: 'haircut',
      limit: 20,
    })
    await resource.bookAsStaff('staff-1', {
      title: 'Haircut',
      scheduledAt: '2026-10-26T10:00:00+01:00',
      contactIds: ['contact-1'],
      serviceSlug: 'haircut',
    })

    expect(calls).toEqual([
      [
        'post',
        'teams/salon/appointments/availability',
        {
          staffId: 'staff-1',
          windowStart: '2026-10-26T09:00:00+01:00',
          windowEnd: '2026-10-26T12:00:00+01:00',
          durationMinutes: 45,
          serviceSlug: 'haircut',
          limit: 20,
        },
      ],
      [
        'post',
        'teams/salon/appointments/book',
        {
          staffId: 'staff-1',
          title: 'Haircut',
          scheduledAt: '2026-10-26T10:00:00+01:00',
          contactIds: ['contact-1'],
          serviceSlug: 'haircut',
        },
      ],
    ])
  })
})

describe('booking resources', () => {
  const createBookingHttp = () => {
    const calls: unknown[][] = []
    const http = {
      get: (url: string) => {
        calls.push(['get', url])
        return Promise.resolve({ ok: true, data: {} })
      },
      post: (url: string, data?: unknown) => {
        calls.push(['post', url, data])
        return Promise.resolve({ ok: true, data: {} })
      },
      put: (url: string, data?: unknown) => {
        calls.push(['put', url, data])
        return Promise.resolve({ ok: true, data: {} })
      },
      patch: (url: string, data?: unknown) => {
        calls.push(['patch', url, data])
        return Promise.resolve({ ok: true, data: {} })
      },
      delete: (url: string) => {
        calls.push(['delete', url])
        return Promise.resolve({ ok: true, data: {} })
      },
    }
    return { http, calls }
  }

  it('reads and syncs the booking layout and spatial map', async () => {
    const { http, calls } = createBookingHttp()
    const resource = new AppointmentsResource(http as any, { team: 'studio' })

    await resource.getBookingLayout('main')
    await resource.syncBookingLayout({
      place: 'main',
      areas: [{ clientKey: 'room', name: 'Room', level: 1, x: 0, y: 0, width: 1, height: 1 }],
      resources: [{ label: 'R1', kind: 'room', shape: 'booth', rotation: 45, areaKey: 'room', maxCapacity: 4, x: 0.1, y: 0.1, width: 0.2, height: 0.2 }],
    })

    expect(calls).toEqual([
      ['get', 'teams/studio/appointments/resources?place=main'],
      [
        'put',
        'teams/studio/appointments/resources',
        {
          place: 'main',
          areas: [{ clientKey: 'room', name: 'Room', level: 1, x: 0, y: 0, width: 1, height: 1 }],
          resources: [{ label: 'R1', kind: 'room', shape: 'booth', rotation: 45, areaKey: 'room', maxCapacity: 4, x: 0.1, y: 0.1, width: 0.2, height: 0.2 }],
        },
      ],
    ])
  })

  it('loads the resource board and mutates bookings and waitlist entries', async () => {
    const { http, calls } = createBookingHttp()
    const resource = new AppointmentsResource(http as any, { team: 'studio' })

    await resource.getResourceBoard('2026-12-20', 'main')
    await resource.getBookingReport('2026-12-01', '2026-12-31', 'main')
    await resource.getResourceBlocks('main')
    await resource.createResourceBlock({ place: 'main', resourceId: 'room-1', startsAt: '2026-12-20T09:00:00Z', endsAt: '2026-12-20T10:00:00Z' })
    await resource.deleteResourceBlock('block-1', 'main')
    await resource.createBooking({ place: 'main', guestName: 'Anna', groupSize: 2, scheduledAt: '2026-12-20T18:00:00+01:00' })
    await resource.updateBookingStatus('meeting-1', 'arrived')
    await resource.assignBookingResources('meeting-1', ['resource-1'])
    await resource.joinWaitlist('agent-1', { place: 'main', guestName: 'Ben', guestPhone: '+43', groupSize: 2, preferredDate: '2026-12-20' })
    await resource.getWaitlistEntry('agent-1', 'entry-1', 'token-1')
    await resource.acceptWaitlistOffer('agent-1', 'entry-1', 'token-1')
    await resource.declineWaitlistOffer('agent-1', 'entry-1', 'token-1')
    await resource.cancelWaitlistEntry('agent-1', 'entry-1', 'token-1')
    await resource.updateWaitlistEntry('entry-1', { status: 'cancelled' })
    await resource.convertWaitlistEntry('entry-1')

    expect(calls).toEqual([
      ['get', 'teams/studio/appointments/board?date=2026-12-20&place=main'],
      ['get', 'teams/studio/appointments/report?from=2026-12-01&to=2026-12-31&place=main'],
      ['get', 'teams/studio/appointments/resource-blocks?place=main'],
      [
        'post',
        'teams/studio/appointments/resource-blocks',
        { place: 'main', resourceId: 'room-1', startsAt: '2026-12-20T09:00:00Z', endsAt: '2026-12-20T10:00:00Z' },
      ],
      ['delete', 'teams/studio/appointments/resource-blocks/block-1?place=main'],
      ['post', 'teams/studio/appointments/bookings', { place: 'main', guestName: 'Anna', groupSize: 2, scheduledAt: '2026-12-20T18:00:00+01:00' }],
      ['patch', 'teams/studio/appointments/bookings/meeting-1/status', { status: 'arrived' }],
      ['patch', 'teams/studio/appointments/bookings/meeting-1/resources', { resourceIds: ['resource-1'] }],
      ['post', 'agents/agent-1/appointments/waitlist', { place: 'main', guestName: 'Ben', guestPhone: '+43', groupSize: 2, preferredDate: '2026-12-20' }],
      ['get', 'agents/agent-1/appointments/waitlist/entry-1?token=token-1'],
      ['post', 'agents/agent-1/appointments/waitlist/entry-1/accept', { token: 'token-1' }],
      ['post', 'agents/agent-1/appointments/waitlist/entry-1/decline', { token: 'token-1' }],
      ['post', 'agents/agent-1/appointments/waitlist/entry-1/cancel', { token: 'token-1' }],
      ['patch', 'teams/studio/appointments/waitlist/entry-1', { status: 'cancelled' }],
      ['post', 'teams/studio/appointments/waitlist/entry-1/convert', {}],
    ])
  })
})
