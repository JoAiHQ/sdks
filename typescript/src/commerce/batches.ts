import type {
  BatchImportResult,
  BatchImportRow,
  BatchRecallRow,
  BundleFulfillmentMode,
  IHttpService,
  ProductBatch,
  StockPool,
} from '@joai/core'

export type ProductBatchFilters = {
  sku?: string
  search?: string
  status?: 'active' | 'blocked'
  stockPool?: StockPool
  fulfillmentLocationId?: number
  needsReview?: boolean
  includeArchived?: boolean
}

export type ProductBatchInput = {
  variationId?: string
  sku?: string
  code: string
  bestBefore?: string | null
  producedAt?: string | null
  quantity: number
  stockPool?: StockPool
  fulfillmentLocationId?: number | null
  note?: string | null
  externalSku?: string | null
  externalLocation?: string | null
  idempotencyKey?: string
}

export type BundleContentInput = {
  mode: BundleFulfillmentMode | null
  selectionMin?: number | null
  selectionMax?: number | null
  sameLot?: boolean
  items?: {
    componentVariationId: string
    quantity?: number
    selectionGroup?: string | null
    priceDelta?: number
    autoIncluded?: boolean
    digital?: boolean
  }[]
}

export class BatchesResource {
  constructor(private readonly http: IHttpService) {}

  list(params: ProductBatchFilters = {}) {
    const search = new URLSearchParams()
    if (params.sku) search.set('sku', params.sku)
    if (params.search) search.set('search', params.search)
    if (params.status) search.set('status', params.status)
    if (params.stockPool) search.set('stockPool', params.stockPool)
    if (params.fulfillmentLocationId) search.set('fulfillmentLocationId', String(params.fulfillmentLocationId))
    if (params.needsReview !== undefined) search.set('needsReview', params.needsReview ? '1' : '0')
    if (params.includeArchived) search.set('includeArchived', '1')
    const query = search.toString()
    return this.http.get<ProductBatch[]>(query ? `batches?${query}` : 'batches')
  }

  get(id: number) {
    return this.http.get<ProductBatch>(`batches/${id}`)
  }

  receive(data: ProductBatchInput) {
    return this.http.post<ProductBatch>('batches/receive', data)
  }

  import(rows: BatchImportRow[]) {
    return this.http.post<BatchImportResult>('batches/import', { rows })
  }

  adjust(id: number, data: { quantity?: number; bestBefore?: string; reason: string }) {
    return this.http.post<ProductBatch>(`batches/${id}/adjust`, data)
  }

  transfer(id: number, data: { stockPool?: StockPool; fulfillmentLocationId?: number | null; reason: string }) {
    return this.http.post<ProductBatch>(`batches/${id}/transfer`, data)
  }

  block(id: number, data: { blocked: boolean; reason: string }) {
    return this.http.post<ProductBatch>(`batches/${id}/block`, data)
  }

  recall(params: { batchId?: number; lotCode?: string; sku?: string }) {
    const search = new URLSearchParams()
    if (params.batchId) search.set('batchId', String(params.batchId))
    if (params.lotCode) search.set('lotCode', params.lotCode)
    if (params.sku) search.set('sku', params.sku)
    return this.http.get<BatchRecallRow[]>(`batches/recall?${search.toString()}`)
  }

  assemble(data: ProductBatchInput & { inputs: { batchId: number; quantity: number }[] }) {
    return this.http.post<ProductBatch>('batches/assemble', data)
  }

  updateBundle(variationId: string, data: BundleContentInput) {
    return this.http.put(`products/variations/${variationId}/bundle`, data)
  }
}
