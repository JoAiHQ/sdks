import type { IHttpService, PriceDisplay, ProductDetailSection, ProductRelation, ProductVariationExternalReference, ProductVariationExternalSource, TranslatableValue, VolumePrice } from '@joai/core'
import type { Product } from '@joai/core'
import type { ProductVariation } from '@joai/core'

export { type Product, type ProductVariation }

export type ProductsSortField = 'featured' | 'name' | 'price' | 'availability'

export type ProductsSortDirection = 'asc' | 'desc'

export type ProductSortSpec = {
  field: ProductsSortField
  direction?: ProductsSortDirection
}

export const defaultProductSortDirections: Record<ProductsSortField, ProductsSortDirection> = {
  featured: 'desc',
  name: 'asc',
  price: 'asc',
  availability: 'desc',
}

export type ProductsSortValue = 'featured' | 'price_asc' | 'price_desc' | 'name'

export type ProductsSort = ProductsSortValue | ProductSortSpec[]

const serializeProductSort = (sort: ProductsSort) =>
  Array.isArray(sort)
    ? sort.map(({ field, direction }) => `${field}:${direction ?? defaultProductSortDirections[field]}`).join(',')
    : sort

export type ProductStockStatus = 'out_of_stock' | 'low_stock' | 'in_stock' | 'unlimited'

export type ProductsListParams = {
  includePrivate?: boolean
  team?: string
  page?: number
  perPage?: number
  search?: string
  category?: string
  labels?: string[]
  minPrice?: number
  maxPrice?: number
  available?: boolean
  active?: boolean
  stock?: ProductStockStatus
  sort?: ProductsSort
  locale?: string
  all?: boolean
}

export type ProductCategories = {
  categories: string[]
  hasUntagged: boolean
}

export type ProductFacets = {
  categories: string[]
  tags: string[]
  priceMin: number | null
  priceMax: number | null
  total: number
}

export class ProductsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: ProductsListParams) {
    let url = 'products'
    const search = this.query(params)
    if (search.size) url += `?${search.toString()}`
    return this.http.get<Product[]>(url)
  }

  listAll(params?: Omit<ProductsListParams, 'page' | 'perPage' | 'all'>) {
    return this.list({ ...params, all: true })
  }

  facets(params?: { team?: string }) {
    let url = 'products/facets'
    if (params?.team) url += `?team=${encodeURIComponent(params.team)}`
    return this.http.get<ProductFacets>(url)
  }

  private query(params?: ProductsListParams) {
    const search = new URLSearchParams()
    if (params?.includePrivate) search.set('includePrivate', '1')
    if (params?.team) search.set('team', params.team)
    if (params?.all) search.set('all', '1')
    else {
      if (params?.page) search.set('page', String(params.page))
      if (params?.perPage) search.set('perPage', String(params.perPage))
    }
    if (params?.search) search.set('search', params.search)
    if (params?.category) search.set('category', params.category)
    if (params?.labels?.length) search.set('label', params.labels.join(','))
    if (params?.minPrice !== undefined) search.set('minPrice', String(params.minPrice))
    if (params?.maxPrice !== undefined) search.set('maxPrice', String(params.maxPrice))
    if (params?.available !== undefined) search.set('available', params.available ? '1' : '0')
    if (params?.active !== undefined) search.set('active', params.active ? '1' : '0')
    if (params?.stock) search.set('stock', params.stock)
    if (params?.sort) search.set('sort', serializeProductSort(params.sort))
    if (params?.locale) search.set('locale', params.locale)
    return search
  }

  categories(params?: { team?: string }) {
    let url = 'products/categories'
    if (params?.team) url += `?team=${encodeURIComponent(params.team)}`
    return this.http.get<ProductCategories>(url)
  }

  get(id: string) {
    return this.http.get<Product>(`products/${id}`)
  }

  getVariation(id: string) {
    return this.http.get<ProductVariation>(`products/variations/${id}`)
  }

  create(
    data: {
      name: TranslatableValue
      price?: number
      priceDisplay?: PriceDisplay
      unit?: TranslatableValue
      tags?: string[]
      description?: TranslatableValue | null
      virtual?: boolean
      public?: boolean
      taxClassId?: string | null
      stock?: number | null
      meta?: { details?: ProductDetailSection[]; perishable?: boolean }
    },
    teamSlug?: string
  ) {
    const url = teamSlug ? `products?team=${teamSlug}` : 'products'
    return this.http.post<Product>(url, data)
  }

  update(
    id: string,
    data: {
      name?: TranslatableValue
      priceDisplay?: PriceDisplay
      unit?: TranslatableValue | null
      tags?: string[] | null
      description?: TranslatableValue | null
      settings?: Record<string, unknown> | null
      meta?: { details?: ProductDetailSection[]; perishable?: boolean }
      active?: boolean
      public?: boolean
      virtual?: boolean
      taxClassId?: string | null
      media?: string[]
    }
  ) {
    return this.http.put<Product>(`products/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`products/${id}`)
  }

  createVariation(productSlug: string, data: { name: TranslatableValue; sku: string; barcode?: string; price: number; type?: string }) {
    return this.http.post<ProductVariation>(`products/${productSlug}/variations`, data)
  }

  updateVariation(
    variationId: string,
    data: {
      name?: TranslatableValue
      barcode?: string | null
      price?: number
      active?: boolean
      hidden?: boolean
      type?: string
      settings?: Record<string, unknown> | null
      media?: string[]
      preview?: string[]
      stock?: number | null
      batchTracked?: boolean
      weight?: number | null
    }
  ) {
    return this.http.put<ProductVariation>(`products/variations/${variationId}`, data)
  }

  lookupVariation(params: { barcode?: string; source?: ProductVariationExternalSource; externalId?: string }) {
    const search = new URLSearchParams()
    if (params.barcode) search.set('barcode', params.barcode)
    if (params.source) search.set('source', params.source)
    if (params.externalId) search.set('externalId', params.externalId)
    return this.http.get<ProductVariation>(`products/variations/lookup?${search.toString()}`)
  }

  listVariationExternalReferences(variationId: string) {
    return this.http.get<ProductVariationExternalReference[]>(`products/variations/${variationId}/external-references`)
  }

  createVariationExternalReference(variationId: string, data: { source: ProductVariationExternalSource; externalId: string }) {
    return this.http.post<ProductVariationExternalReference>(`products/variations/${variationId}/external-references`, data)
  }

  updateVariationExternalReference(
    variationId: string,
    referenceId: string,
    data: { source?: ProductVariationExternalSource; externalId?: string }
  ) {
    return this.http.put<ProductVariationExternalReference>(`products/variations/${variationId}/external-references/${referenceId}`, data)
  }

  deleteVariationExternalReference(variationId: string, referenceId: string) {
    return this.http.delete<void>(`products/variations/${variationId}/external-references/${referenceId}`)
  }

  sortVariations(ids: string[]) {
    return this.http.post('products/variations/sort', { ids })
  }

  deleteVariation(variationId: string) {
    return this.http.delete(`products/variations/${variationId}`)
  }

  createRelation(productSlug: string, data: { relatedProductId: string; type?: string }) {
    return this.http.post<ProductRelation>(`products/${productSlug}/relations`, data)
  }

  deleteRelation(productSlug: string, relatedProductId: string) {
    return this.http.delete(`products/${productSlug}/relations?relatedProductId=${relatedProductId}`)
  }

  updateVolumePrices(productSlug: string, data: { min_qty: number; unit_price: number }[]) {
    return this.http.put<VolumePrice[]>(`products/${productSlug}/volume-prices`, { prices: data })
  }
}
