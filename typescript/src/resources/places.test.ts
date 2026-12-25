import { PlacesResource } from './places'

describe('PlacesResource', () => {
  it('lists places with filters', () => {
    const http = { get: jest.fn() }
    const places = new PlacesResource(http as any)

    places.list({ team: 'hollabrunn digital', city: 'Hollabrunn', tag: 'poi', search: 'Haupt platz', limit: 25, page: 2 })

    expect(http.get).toHaveBeenCalledWith(
      'places?team=hollabrunn+digital&city=Hollabrunn&tag=poi&search=Haupt+platz&limit=25&page=2'
    )
  })

  it('discovers bookable places with consumer filters', () => {
    const http = { get: jest.fn() }
    const places = new PlacesResource(http as any)

    places.discover({ city: 'Hollabrunn', category: 'food-drink', cuisine: 'italian', tag: 'terrace', search: 'Cafe', limit: 12, page: 2 })

    expect(http.get).toHaveBeenCalledWith(
      'discover/places?city=Hollabrunn&category=food-drink&cuisine=italian&tag=terrace&search=Cafe&limit=12&page=2',
    )
    places.discover()
    expect(http.get).toHaveBeenLastCalledWith('discover/places')
  })

  it('gets a place by slug with team disambiguation', () => {
    const http = { get: jest.fn() }
    const places = new PlacesResource(http as any)

    places.get('haupt platz', { team: 'cafe & bar' })

    expect(http.get).toHaveBeenCalledWith('places/haupt%20platz?team=cafe%20%26%20bar')
  })

  it('creates a place with cover media and updates place media', () => {
    const http = { post: jest.fn(), patch: jest.fn() }
    const places = new PlacesResource(http as any)

    places.create({
      team: 'cafe',
      slug: 'hauptplatz',
      name: 'Hauptplatz',
      lat: 48.56,
      lng: 16.08,
      cover: ['media-1'],
      gallery: ['media-2', 'media-3'],
    })
    places.update('place-1', { name: 'Hauptplatz Hollabrunn', public: false, gallery: [] })

    expect(http.post).toHaveBeenCalledWith('places', {
      team: 'cafe',
      slug: 'hauptplatz',
      name: 'Hauptplatz',
      lat: 48.56,
      lng: 16.08,
      cover: ['media-1'],
      gallery: ['media-2', 'media-3'],
    })
    expect(http.patch).toHaveBeenCalledWith('places/place-1', { name: 'Hauptplatz Hollabrunn', public: false, gallery: [] })
  })


  it('lists providers and searches them for import', () => {
    const http = { get: jest.fn() }
    const places = new PlacesResource(http as any)

    places.providers()
    places.search({ team: 'cafe', provider: 'google', query: 'Hauptplatz', language: 'de', region: 'AT', limit: 5 })

    expect(http.get).toHaveBeenNthCalledWith(1, 'places/providers')
    expect(http.get).toHaveBeenNthCalledWith(2, 'places/search?team=cafe&provider=google&query=Hauptplatz&language=de&region=AT&limit=5')
  })

  it('imports a provider place', () => {
    const http = { post: jest.fn() }
    const places = new PlacesResource(http as any)

    places.import({ team: 'cafe', provider: 'google', sourceId: 'place-1' })

    expect(http.post).toHaveBeenCalledWith('places/import', { team: 'cafe', provider: 'google', sourceId: 'place-1' })
  })

  it('deletes a place', () => {
    const http = { delete: jest.fn() }
    const places = new PlacesResource(http as any)

    places.delete('place-1')

    expect(http.delete).toHaveBeenCalledWith('places/place-1')
  })
})
