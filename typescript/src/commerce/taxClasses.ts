import type { IHttpService, TaxClass } from '@joai/core'

export type TaxClassInput = {
  name: string
  rate: number
  isDefault?: boolean
  position?: number
}

export class TaxClassesResource {
  constructor(private readonly http: IHttpService) {}

  list(team: string) {
    return this.http.get<TaxClass[]>(`teams/${team}/tax-classes`)
  }

  create(team: string, data: TaxClassInput) {
    return this.http.post<TaxClass>(`teams/${team}/tax-classes`, data)
  }

  update(team: string, taxClassId: string, data: TaxClassInput) {
    return this.http.patch<TaxClass>(`teams/${team}/tax-classes/${taxClassId}`, data)
  }

  delete(team: string, taxClassId: string) {
    return this.http.delete<void>(`teams/${team}/tax-classes/${taxClassId}`)
  }
}
