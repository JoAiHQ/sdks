import { RoutesResource } from './routes'

describe('RoutesResource', () => {
  it('lists public and managed routes', () => {
    const http = { get: jest.fn() }
    const routes = new RoutesResource(http as any)

    routes.list({ team: 'city', city: 'Hollabrunn', tag: 'walk', search: 'Keller', limit: 10 })

    expect(http.get).toHaveBeenCalledWith('routes?team=city&city=Hollabrunn&tag=walk&search=Keller&limit=10')
  })

  it('gets, creates, updates and deletes a route', () => {
    const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
    const routes = new RoutesResource(http as any)

    routes.get('kellergassen', { team: 'city & co' })
    routes.create({ team: 'city', slug: 'kellergassen', name: 'Kellergassen' })
    routes.update('route-1', { name: 'New name', public: false })
    routes.delete('route-1')

    expect(http.get).toHaveBeenCalledWith('routes/kellergassen?team=city%20%26%20co')
    expect(http.post).toHaveBeenCalledWith('routes', { team: 'city', slug: 'kellergassen', name: 'Kellergassen' })
    expect(http.patch).toHaveBeenCalledWith('routes/route-1', { name: 'New name', public: false })
    expect(http.delete).toHaveBeenCalledWith('routes/route-1')
  })

  it('replaces the ordered places through update', () => {
    const http = { patch: jest.fn() }
    const routes = new RoutesResource(http as any)

    routes.update('route-1', {
      expectedUpdatedAt: '2026-12-12T10:00:00+00:00',
      places: [
        { placeId: 'place-2', challenges: ['challenge-1'] },
        { placeId: 'place-1', legMode: 'walk' },
      ],
    })

    expect(http.patch).toHaveBeenCalledWith('routes/route-1', {
      expectedUpdatedAt: '2026-12-12T10:00:00+00:00',
      places: [
        { placeId: 'place-2', challenges: ['challenge-1'] },
        { placeId: 'place-1', legMode: 'walk' },
      ],
    })
  })
})
