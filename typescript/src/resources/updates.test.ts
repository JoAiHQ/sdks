import { UpdatesResource } from './updates'

describe('UpdatesResource', () => {
  it('gets an update by id', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.get('summer-deal')
    expect(http.get).toHaveBeenCalledWith('updates/summer-deal')
  })

  it('gets an update with team query for public show', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.get('summer-deal', { team: 'acme' })
    expect(http.get).toHaveBeenCalledWith('updates/summer-deal?team=acme')
  })

  it('gets a shared update by preview token', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.getShared('a/b')
    expect(http.get).toHaveBeenCalledWith('updates/shared/a%2Fb')
  })

  it('lists job updates', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.list({ type: 'job', team: 'redl' })
    expect(http.get).toHaveBeenCalledWith('updates?team=redl&type=job')
  })

  it('lists updates with endsAfter and endsBefore filters', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.list({ endsAfter: '2026-01-01T00:00:00Z', endsBefore: '2026-02-01T00:00:00Z' })
    expect(http.get).toHaveBeenCalledWith(
      'updates?filter%5Bends_after%5D=2026-01-01T00%3A00%3A00Z&filter%5Bends_before%5D=2026-02-01T00%3A00%3A00Z'
    )
  })

  it('omits endsAfter and endsBefore when not provided', () => {
    const http = { get: jest.fn() }
    const updates = new UpdatesResource(http as any)
    updates.list({ team: 'acme' })
    expect(http.get).toHaveBeenCalledWith('updates?team=acme')
  })
})
