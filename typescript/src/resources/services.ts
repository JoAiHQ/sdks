import type { IHttpService, PriceDisplay, Service, TranslatableValue } from '@joai/core'

export type ServicesListParams = {
  includePrivate?: boolean
  page?: number
  perPage?: number
  search?: string
  tags?: string
  bookable?: boolean
  all?: boolean
}

export class ServicesResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: ServicesListParams) {
    let url = 'services'
    const search = new URLSearchParams()
    if (params?.includePrivate) search.set('includePrivate', '1')
    if (params?.all) search.set('all', '1')
    else {
      if (params?.page) search.set('page', String(params.page))
      if (params?.perPage) search.set('perPage', String(params.perPage))
    }
    if (params?.search) search.set('search', params.search)
    if (params?.tags) search.set('tags', params.tags)
    if (params?.bookable != null) search.set('bookable', params.bookable ? '1' : '0')
    if (search.size) url += `?${search.toString()}`
    return this.http.get<Service[]>(url)
  }

  listAll(params?: Omit<ServicesListParams, 'page' | 'perPage' | 'all'>) {
    return this.list({ ...params, all: true })
  }

  get(slug: string) {
    return this.http.get<Service>(`services/${slug}`)
  }

  store(team: string, data: {
    name: TranslatableValue
    price: number
    priceDisplay?: PriceDisplay
    durationMinutes: number | null
    description?: TranslatableValue | null
    digital?: boolean
    public?: boolean
    bookable?: boolean
    taxClassId?: string | null
    pricingModel?: string
    settings?: Record<string, unknown> | null
    order?: number | null
  }) {
    return this.http.post<Service>('services', { team, ...data })
  }

  update(id: string, data: Partial<Pick<Service, 'name' | 'price' | 'priceDisplay' | 'description' | 'active' | 'digital' | 'public' | 'bookable' | 'taxClassId' | 'order'>> & {
    durationMinutes?: number | null
    settings?: Record<string, unknown> | null
  }) {
    return this.http.put<Service>(`services/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`services/${id}`)
  }
}
