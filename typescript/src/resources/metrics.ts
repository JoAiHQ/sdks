import type { IHttpService, MetricSource, MetricsResult } from '@joai/core'

export type MetricsQuery = {
  source: MetricSource
  resource: string
  from: string
  to: string
}

export class MetricsResource {
  constructor(private readonly http: IHttpService) {}

  query(params: MetricsQuery) {
    const query = new URLSearchParams(params)
    return this.http.get<MetricsResult>(`metrics?${query}`)
  }
}
