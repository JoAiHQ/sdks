import { EventSeriesResource } from './event-series'

describe('EventSeriesResource', () => {
  it('lists the current team series', () => {
    const http = { get: jest.fn() }
    const series = new EventSeriesResource(http as any)

    series.list()

    expect(http.get).toHaveBeenCalledWith('event-series')
  })

  it('lists public series for a team', () => {
    const http = { get: jest.fn() }
    const series = new EventSeriesResource(http as any)

    series.publicList('cafe jordan')

    expect(http.get).toHaveBeenCalledWith('teams/cafe%20jordan/event-series')
  })

  it('gets a series by id', () => {
    const http = { get: jest.fn() }
    const series = new EventSeriesResource(http as any)

    series.get('abc123')

    expect(http.get).toHaveBeenCalledWith('event-series/abc123')
  })

  it('creates a series with a weekly rule', () => {
    const http = { post: jest.fn() }
    const series = new EventSeriesResource(http as any)

    const payload = {
      title: 'Oldies Night',
      timezone: 'Europe/Vienna',
      startsOn: '2026-11-02',
      durationMinutes: 240,
      rule: { kind: 'weekly' as const, weekday: 1, time: '20:00', interval: 1 },
    }

    series.create(payload)

    expect(http.post).toHaveBeenCalledWith('event-series', payload)
  })

  it('clears the rule by sending null', () => {
    const http = { patch: jest.fn() }
    const series = new EventSeriesResource(http as any)

    series.update('abc123', { rule: null })

    expect(http.patch).toHaveBeenCalledWith('event-series/abc123', { rule: null })
  })

  it('deletes a series', () => {
    const http = { delete: jest.fn() }
    const series = new EventSeriesResource(http as any)

    series.delete('abc123')

    expect(http.delete).toHaveBeenCalledWith('event-series/abc123')
  })
})
