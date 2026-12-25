import type {
  EventSeries,
  EventSeriesCreatePayload,
  EventSeriesUpdatePayload,
  IHttpService,
} from '@joai/core'

export class EventSeriesResource {
  constructor(private readonly http: IHttpService) {}

  /** Series of the current team (authenticated). */
  list() {
    return this.http.get<EventSeries[]>('event-series')
  }

  /** Public series of a public team; internal series are omitted by the API. */
  publicList(team: string) {
    return this.http.get<EventSeries[]>(`teams/${encodeURIComponent(team)}/event-series`)
  }

  get(id: string) {
    return this.http.get<EventSeries>(`event-series/${id}`)
  }

  create(payload: EventSeriesCreatePayload) {
    return this.http.post<EventSeries>('event-series', payload)
  }

  /** Partial update. Pass `rule: null` to clear the rule and keep explicit dates only. */
  update(id: string, payload: EventSeriesUpdatePayload) {
    return this.http.patch<EventSeries>(`event-series/${id}`, payload)
  }

  delete(id: string) {
    return this.http.delete<void>(`event-series/${id}`)
  }
}
