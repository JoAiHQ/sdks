import type { IHttpService } from '@joai/core'
import { MeetingsResource } from './meetings'
import { AppointmentsResource } from './appointments'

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
    patch: (url: string, payload?: unknown) => {
      calls.push(['patch', url, payload])
      return Promise.resolve({ ok: true, data: payload })
    },
    delete: (url: string) => {
      calls.push(['delete', url])
      return Promise.resolve({ ok: true, data: null })
    },
  } as unknown as IHttpService

  return { http, calls }
}

describe('MeetingsResource.cancel', () => {
  it('posts an empty body when no reason is provided', async () => {
    const { http, calls } = createHttp()
    const meetings = new MeetingsResource(http, { team: 'acme' } as any)

    await meetings.cancel('ABC123')

    expect(calls).toEqual([['post', 'meetings/cancel/ABC123', {}]])
  })

  it('posts the optional cancellation reason', async () => {
    const { http, calls } = createHttp()
    const meetings = new MeetingsResource(http, { team: 'acme' } as any)

    await meetings.cancel('ABC123', { reason: 'Customer unavailable' })

    expect(calls).toEqual([['post', 'meetings/cancel/ABC123', { reason: 'Customer unavailable' }]])
  })
})

describe('AppointmentsResource.cancel', () => {
  it('posts an empty body when no reason is provided', async () => {
    const { http, calls } = createHttp()
    const appointments = new AppointmentsResource(http, { team: 'acme' } as any)

    await appointments.cancel('agent-1', 'meeting-1')

    expect(calls).toEqual([['post', 'agents/agent-1/appointments/meeting-1/cancel', {}]])
  })

  it('posts the optional cancellation reason', async () => {
    const { http, calls } = createHttp()
    const appointments = new AppointmentsResource(http, { team: 'acme' } as any)

    await appointments.cancel('agent-1', 'meeting-1', { reason: 'patient_requested' })

    expect(calls).toEqual([
      ['post', 'agents/agent-1/appointments/meeting-1/cancel', { reason: 'patient_requested' }],
    ])
  })
})

describe('AppointmentsResource.reschedule', () => {
  it('includes the optional note in the reschedule request', async () => {
    const { http, calls } = createHttp()
    const appointments = new AppointmentsResource(http, { team: 'acme' } as any)

    await appointments.reschedule('agent-1', 'meeting-1', {
      scheduledAt: '2026-12-16T14:00:00Z',
      timezone: 'Europe/Vienna',
      note: 'Sorry for the short-notice change',
    })

    expect(calls).toEqual([
      [
        'post',
        'agents/agent-1/appointments/meeting-1/reschedule',
        {
          scheduledAt: '2026-12-16T14:00:00Z',
          timezone: 'Europe/Vienna',
          note: 'Sorry for the short-notice change',
        },
      ],
    ])
  })
})

describe('AppointmentsResource time blocks', () => {
  it('lists time blocks for the team range and staff member', async () => {
    const { http, calls } = createHttp()
    const appointments = new AppointmentsResource(http, { team: 'acme' } as any)

    await appointments.listTimeBlocks({ from: '2026-12-14T00:00:00Z', to: '2026-12-21T00:00:00Z', staffId: 'staff-1' })

    expect(calls).toEqual([
      ['get', 'teams/acme/appointments/time-blocks?from=2026-12-14T00%3A00%3A00Z&to=2026-12-21T00%3A00%3A00Z&staffId=staff-1'],
    ])
  })

  it('creates and deletes a time block', async () => {
    const { http, calls } = createHttp()
    const appointments = new AppointmentsResource(http, { team: 'acme' } as any)

    await appointments.createTimeBlock({
      staffId: 'staff-1',
      title: 'Pause',
      startAt: '2026-12-15T11:00:00Z',
      endAt: '2026-12-15T12:00:00Z',
      timezone: 'Europe/Vienna',
    })
    await appointments.updateTimeBlock('local-1', {
      startAt: '2026-12-16T11:00:00Z',
      endAt: '2026-12-16T12:00:00Z',
      timezone: 'Europe/Vienna',
    })
    await appointments.deleteTimeBlock('local-1')

    expect(calls).toEqual([
      [
        'post',
        'teams/acme/appointments/time-blocks',
        {
          staffId: 'staff-1',
          title: 'Pause',
          startAt: '2026-12-15T11:00:00Z',
          endAt: '2026-12-15T12:00:00Z',
          timezone: 'Europe/Vienna',
        },
      ],
      [
        'patch',
        'teams/acme/appointments/time-blocks/local-1',
        {
          startAt: '2026-12-16T11:00:00Z',
          endAt: '2026-12-16T12:00:00Z',
          timezone: 'Europe/Vienna',
        },
      ],
      ['delete', 'teams/acme/appointments/time-blocks/local-1'],
    ])
  })
})
