import type { DiscoverPlace, DiscoverPlacesParams, IHttpService, Place, PlaceImportInput, PlaceInput, PlaceListParams, PlaceProvider, PlaceProviderSearchResult, PlaceSearchParams, PlaceUpdateInput } from '@joai/core'

export class PlacesResource {
  constructor(private readonly http: IHttpService) {}

  /** List places. Team members with view access also receive hidden and scheduled places. */
  list(params?: PlaceListParams) {
    const query = new URLSearchParams()
    if (params?.team) query.set('team', params.team)
    if (params?.city) query.set('city', params.city)
    if (params?.tag) query.set('tag', params.tag)
    if (params?.search) query.set('search', params.search)
    if (params?.limit) query.set('limit', String(params.limit))
    if (params?.page) query.set('page', String(params.page))
    const qs = query.toString()
    return this.http.get<Place[]>(`places${qs ? '?' + qs : ''}`)
  }

  /** Public consumer discovery directory of bookable places of public teams. */
  discover(params?: DiscoverPlacesParams) {
    const query = new URLSearchParams()
    if (params?.city) query.set('city', params.city)
    if (params?.category) query.set('category', params.category)
    if (params?.cuisine) query.set('cuisine', params.cuisine)
    if (params?.tag) query.set('tag', params.tag)
    if (params?.search) query.set('search', params.search)
    if (params?.limit) query.set('limit', String(params.limit))
    if (params?.page) query.set('page', String(params.page))
    const qs = query.toString()
    return this.http.get<DiscoverPlace[]>(`discover/places${qs ? '?' + qs : ''}`)
  }

  /** One published place by slug. Pass `team` when several teams share the slug. */
  get(slug: string, params?: { team?: string }) {
    const query = params?.team ? `?team=${encodeURIComponent(params.team)}` : ''
    return this.http.get<Place>(`places/${encodeURIComponent(slug)}${query}`)
  }

  /** Team managers: providers that can be searched for import. */
  providers() {
    return this.http.get<PlaceProvider[]>('places/providers')
  }

  /** Team managers: search an external provider for a place to import. */
  search(params: PlaceSearchParams) {
    const query = new URLSearchParams({
      team: params.team,
      provider: params.provider,
      query: params.query,
    })
    if (params.language) query.set('language', params.language)
    if (params.region) query.set('region', params.region)
    if (params.limit) query.set('limit', String(params.limit))
    return this.http.get<PlaceProviderSearchResult[]>(`places/search?${query.toString()}`)
  }

  /** Team managers: import a provider place into the team's Places catalogue. */
  import(data: PlaceImportInput) {
    return this.http.post<Place>('places/import', data)
  }

  /** Team managers: create a place in the team's locale. */
  create(data: PlaceInput) {
    return this.http.post<Place>('places', data)
  }

  update(id: string, data: PlaceUpdateInput) {
    return this.http.patch<Place>(`places/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`places/${id}`)
  }
}
