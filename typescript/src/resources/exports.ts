import type { IHttpService, ProjectExport } from '@joai/core'

export type CatalogExportResource = 'products' | 'services' | 'orders'
export type CatalogExportFormat = 'csv' | 'xlsx' | 'json'

export type CatalogExportRequest = {
  resource: CatalogExportResource
  format: CatalogExportFormat
  filters?: Record<string, string | number | boolean>
}

/** Binary catalog export download. The filename is available on `response.original.headers`. */
export class ExportsResource {
  constructor(private readonly http: IHttpService) {}

  get(uuid: string) {
    return this.http.get<ProjectExport>(`exports/${uuid}`)
  }

  catalog(input: CatalogExportRequest) {
    return this.http.download<Blob>('exports/catalog', input)
  }
}
