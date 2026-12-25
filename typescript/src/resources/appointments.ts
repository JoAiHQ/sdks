import {
  WEEKDAYS,
  type AppointmentAvailability,
  type AppointmentBooking,
  type AdTrackingPayload,
  type AppointmentPolicy,
  type AppointmentPolicyUpsert,
  type AppointmentRequest,
  type AppointmentStaff,
  type AppointmentTimeBlock,
  type BookingLayout,
  type BookingReport,
  type BookingResourceShape,
  type BookingResourceBlock,
  type ResourceBoardData,
  type WaitlistEntry,
  type WaitlistOffer,
  type Weekday,
  type IHttpService,
} from '@joai/core'
import type { JoAiClientConfig } from '../client'
import type { Configuration } from '@joai/core'

export type OpeningHoursEntry = { days: string; time: string }

export type OpeningHoursFormatOptions = {
  locale?: string
  dayFormat?: 'narrow' | 'short' | 'long'
  dayLabels?: Partial<Record<Weekday, string>>
  dayRangeSeparator?: string
  dayListSeparator?: string
  lastDayListSeparator?: string
  timeRangeSeparator?: string
}

type OpeningHoursRange = string | { start: string; end: string }
type OpeningHoursAvailability = Partial<Record<Weekday | string, OpeningHoursRange[] | null | undefined>> | null | undefined

const WEEKDAY_DATES = ['2024-01-01', '2024-01-02', '2024-01-03', '2024-01-04', '2024-01-05', '2024-01-06', '2024-01-07'] as const

const formatTimeRange = (range: OpeningHoursRange, separator: string) => {
  if (typeof range === 'string') return range.replace(/\s*-\s*/, ` ${separator} `)
  return `${range.start} ${separator} ${range.end}`
}

const labelForDay = (day: Weekday, options: Required<Pick<OpeningHoursFormatOptions, 'locale' | 'dayFormat'>> & Pick<OpeningHoursFormatOptions, 'dayLabels'>) => {
  if (options.dayLabels?.[day]) return options.dayLabels[day]
  const date = new Date(`${WEEKDAY_DATES[WEEKDAYS.indexOf(day)]}T12:00:00Z`)
  return new Intl.DateTimeFormat(options.locale, { weekday: options.dayFormat, timeZone: 'UTC' }).format(date).replace(/\.$/, '')
}

const formatDayIndexes = (indexes: number[], options: Required<OpeningHoursFormatOptions>) => {
  const ranges: string[] = []
  let start = indexes[0]
  let previous = indexes[0]

  for (const index of indexes.slice(1)) {
    if (index === previous + 1) {
      previous = index
      continue
    }

    ranges.push(start === previous
      ? labelForDay(WEEKDAYS[start], options)
      : `${labelForDay(WEEKDAYS[start], options)} ${options.dayRangeSeparator} ${labelForDay(WEEKDAYS[previous], options)}`)
    start = index
    previous = index
  }

  ranges.push(start === previous
    ? labelForDay(WEEKDAYS[start], options)
    : `${labelForDay(WEEKDAYS[start], options)} ${options.dayRangeSeparator} ${labelForDay(WEEKDAYS[previous], options)}`)

  if (ranges.length <= 1) return ranges[0] ?? ''
  return `${ranges.slice(0, -1).join(options.dayListSeparator)}${options.lastDayListSeparator}${ranges.at(-1)}`
}

export const formatOpeningHours = (availability: OpeningHoursAvailability, options: OpeningHoursFormatOptions = {}): OpeningHoursEntry[] => {
  if (!availability) return []

  const resolvedOptions: Required<OpeningHoursFormatOptions> = {
    locale: options.locale ?? 'en',
    dayFormat: options.dayFormat ?? 'short',
    dayLabels: options.dayLabels ?? {},
    dayRangeSeparator: options.dayRangeSeparator ?? '–',
    dayListSeparator: options.dayListSeparator ?? ', ',
    lastDayListSeparator: options.lastDayListSeparator ?? ' & ',
    timeRangeSeparator: options.timeRangeSeparator ?? '–',
  }

  const lines: { dayIndexes: number[]; time: string }[] = []

  for (const [dayIndex, day] of WEEKDAYS.entries()) {
    const ranges = availability[day]
    if (!ranges?.length) continue

    for (const range of ranges) {
      const time = formatTimeRange(range, resolvedOptions.timeRangeSeparator)
      const existing = lines.find((line) => line.time === time)
      if (existing) existing.dayIndexes.push(dayIndex)
      else lines.push({ dayIndexes: [dayIndex], time })
    }
  }

  return lines.map((line) => ({
    days: formatDayIndexes(line.dayIndexes, resolvedOptions),
    time: line.time,
  }))
}

export type AppointmentAvailabilityParams = {
  windowStart: string
  windowEnd: string
  durationMinutes: number
  timezone?: string
  limit?: number
  serviceSlug?: string
  quantity?: number
  place?: string
}

export type AppointmentBookData = {
  title: string
  scheduledAt: string
  description?: string
  conferenceProvider?: string
  timezone?: string
  attendeeEmail?: string
  attendeeName?: string
  contactIds?: string[]
  attendees?: { email: string; name?: string }[]
  serviceSlug?: string
  appointmentRequestId?: string
  configuration?: Configuration
  quantity?: number
  couponCode?: string
  place?: string
  preferredResourceId?: string
  adTracking?: AdTrackingPayload
}

const placeQuery = (place?: string | null) => place ? `?place=${encodeURIComponent(place)}` : ''

export class AppointmentsResource {
  constructor(
    private readonly http: IHttpService,
    private readonly config: JoAiClientConfig,
  ) {}

  getPolicy(place?: string) {
    return this.http.get<AppointmentPolicy | null>(`teams/${this.config.team}/appointments/policy${placeQuery(place)}`)
  }

  upsertPolicy(data: AppointmentPolicyUpsert) {
    return this.http.put<AppointmentPolicy>(`teams/${this.config.team}/appointments/policy`, data)
  }

  syncPolicyFromPlace(place?: string) {
    return this.http.post<AppointmentPolicy | null>(`teams/${this.config.team}/appointments/policy/sync-place`, place ? { place } : {})
  }

  checkAvailability(agentUuid: string, params: AppointmentAvailabilityParams) {
    return this.http.post<AppointmentAvailability>(`agents/${agentUuid}/appointments/availability`, params)
  }

  listStaff() {
    return this.http.get<AppointmentStaff[]>(`teams/${this.config.team}/appointments/staff`)
  }

  checkStaffAvailability(staffId: string, params: AppointmentAvailabilityParams) {
    return this.http.post<AppointmentAvailability>(`teams/${this.config.team}/appointments/availability`, { staffId, ...params })
  }

  book(agentUuid: string, data: AppointmentBookData) {
    return this.http.post<AppointmentBooking>(`agents/${agentUuid}/appointments/book`, data)
  }

  bookAsStaff(staffId: string, data: AppointmentBookData) {
    return this.http.post<AppointmentBooking>(`teams/${this.config.team}/appointments/book`, { staffId, ...data })
  }

  reschedule(agentUuid: string, meetingId: string, data: {
    scheduledAt: string
    timezone?: string
    note?: string
  }) {
    return this.http.post<AppointmentBooking>(`agents/${agentUuid}/appointments/${meetingId}/reschedule`, data)
  }

  cancel(agentUuid: string, meetingId: string, data?: { reason?: string }) {
    return this.http.post<AppointmentBooking>(`agents/${agentUuid}/appointments/${meetingId}/cancel`, data ?? {})
  }

  listRequests(agentUuid?: string) {
    const params = agentUuid ? `?agent=${encodeURIComponent(agentUuid)}` : ''
    return this.http.get<AppointmentRequest[]>(`teams/${this.config.team}/appointment-requests${params}`)
  }

  listTimeBlocks(params: { from: string; to: string; staffId?: string }) {
    const query = new URLSearchParams({ from: params.from, to: params.to })
    if (params.staffId) query.set('staffId', params.staffId)
    return this.http.get<AppointmentTimeBlock[]>(`teams/${this.config.team}/appointments/time-blocks?${query.toString()}`)
  }

  createTimeBlock(data: {
    staffId: string
    title: string
    startAt: string
    endAt: string
    timezone?: string
    notes?: string
  }) {
    return this.http.post<AppointmentTimeBlock>(`teams/${this.config.team}/appointments/time-blocks`, data)
  }

  updateTimeBlock(externalId: string, data: {
    startAt: string
    endAt: string
    timezone?: string
    title?: string
    notes?: string | null
  }) {
    return this.http.patch<AppointmentTimeBlock>(
      `teams/${this.config.team}/appointments/time-blocks/${encodeURIComponent(externalId)}`,
      data,
    )
  }

  deleteTimeBlock(externalId: string) {
    return this.http.delete<{ deleted: boolean }>(
      `teams/${this.config.team}/appointments/time-blocks/${encodeURIComponent(externalId)}`,
    )
  }

  createRequest(agentUuid: string, data: {
    title: string
    requesterName?: string
    requesterEmail?: string
    timezone?: string
    durationMinutes?: number
    notes?: string
    windowStart?: string
    windowEnd?: string
    preferredWindows?: { start: string; end: string }[]
    serviceSlug?: string
    configuration?: Configuration
    place?: string
  }) {
    return this.http.post<AppointmentRequest>(`agents/${agentUuid}/appointment-requests`, data)
  }

  updateRequest(agentUuid: string, requestId: string, data: {
    status?: string
    notes?: string
    failureReason?: string
    configuration?: Configuration
  }) {
    return this.http.put<AppointmentRequest>(`agents/${agentUuid}/appointment-requests/${requestId}`, data)
  }

  getBookingLayout(place?: string) {
    return this.http.get<BookingLayout>(`teams/${this.config.team}/appointments/resources${placeQuery(place)}`)
  }

  syncBookingLayout(data: {
    place?: string | null
    areas: {
      id?: string | null
      clientKey?: string
      name: string
      sort?: number
      level?: number | null
      active?: boolean
      x?: number | null
      y?: number | null
      width?: number | null
      height?: number | null
    }[]
    resources: {
      id?: string | null
      label: string
      kind?: string
      shape?: BookingResourceShape | null
      rotation?: number | null
      areaId?: string | null
      areaKey?: string | null
      userId?: string | null
      minCapacity?: number
      maxCapacity: number
      combinable?: boolean
      joinGroup?: string | null
      active?: boolean
      sort?: number
      x?: number | null
      y?: number | null
      width?: number | null
      height?: number | null
    }[]
  }) {
    return this.http.put<BookingLayout>(`teams/${this.config.team}/appointments/resources`, data)
  }

  getResourceBoard(date?: string, place?: string) {
    const params = new URLSearchParams()
    if (date) params.set('date', date)
    if (place) params.set('place', place)
    const query = params.toString()
    return this.http.get<ResourceBoardData>(`teams/${this.config.team}/appointments/board${query ? `?${query}` : ''}`)
  }

  getBookingReport(from?: string, to?: string, place?: string) {
    const params = new URLSearchParams()
    if (from) params.set('from', from)
    if (to) params.set('to', to)
    if (place) params.set('place', place)
    const query = params.toString()
    return this.http.get<BookingReport>(`teams/${this.config.team}/appointments/report${query ? `?${query}` : ''}`)
  }

  getResourceBlocks(place?: string) {
    return this.http.get<BookingResourceBlock[]>(`teams/${this.config.team}/appointments/resource-blocks${placeQuery(place)}`)
  }

  createResourceBlock(data: {
    place?: string | null
    areaId?: string | null
    resourceId?: string | null
    startsAt: string
    endsAt: string
    timezone?: string
    reason?: string
  }) {
    return this.http.post<BookingResourceBlock>(`teams/${this.config.team}/appointments/resource-blocks`, data)
  }

  deleteResourceBlock(blockId: string, place?: string) {
    return this.http.delete<{ deleted: boolean }>(`teams/${this.config.team}/appointments/resource-blocks/${blockId}${placeQuery(place)}`)
  }

  createBooking(data: {
    place?: string | null
    guestName: string
    guestEmail?: string
    guestPhone?: string
    groupSize: number
    scheduledAt: string
    timezone?: string
    notes?: string
    resourceId?: string
  }) {
    return this.http.post<AppointmentBooking>(`teams/${this.config.team}/appointments/bookings`, data)
  }

  updateBookingDetails(meetingId: string, data: {
    guestName: string
    guestEmail?: string | null
    guestPhone?: string | null
    groupSize: number
    notes?: string | null
  }) {
    return this.http.patch<AppointmentBooking>(`teams/${this.config.team}/appointments/bookings/${meetingId}/details`, data)
  }

  updateBookingStatus(meetingId: string, status: string) {
    return this.http.patch<AppointmentBooking>(`teams/${this.config.team}/appointments/bookings/${meetingId}/status`, { status })
  }

  assignBookingResources(meetingId: string, resourceIds: string[]) {
    return this.http.patch<AppointmentBooking>(`teams/${this.config.team}/appointments/bookings/${meetingId}/resources`, { resourceIds })
  }

  completeBookingForm(meetingId: string, formId: string) {
    return this.http.patch<AppointmentBooking>(`teams/${this.config.team}/appointments/bookings/${meetingId}/forms/${formId}`, {})
  }

  joinWaitlist(agentUuid: string, data: {
    place?: string
    guestName: string
    guestEmail?: string
    guestPhone?: string
    groupSize: number
    preferredDate: string
    preferredFrom?: string
    notes?: string
    timezone?: string
  }) {
    return this.http.post<WaitlistEntry>(`agents/${agentUuid}/appointments/waitlist`, data)
  }

  updateWaitlistEntry(entryId: string, data: { status: string }) {
    return this.http.patch<WaitlistEntry>(`teams/${this.config.team}/appointments/waitlist/${entryId}`, data)
  }

  convertWaitlistEntry(entryId: string, data: { scheduledAt?: string; timezone?: string } = {}) {
    return this.http.post<AppointmentBooking>(`teams/${this.config.team}/appointments/waitlist/${entryId}/convert`, data)
  }

  getWaitlistEntry(agentUuid: string, entryId: string, token: string) {
    return this.http.get<WaitlistOffer>(`agents/${agentUuid}/appointments/waitlist/${entryId}?token=${encodeURIComponent(token)}`)
  }

  acceptWaitlistOffer(agentUuid: string, entryId: string, token: string) {
    return this.http.post<AppointmentBooking>(`agents/${agentUuid}/appointments/waitlist/${entryId}/accept`, { token })
  }

  declineWaitlistOffer(agentUuid: string, entryId: string, token: string) {
    return this.http.post<WaitlistEntry>(`agents/${agentUuid}/appointments/waitlist/${entryId}/decline`, { token })
  }

  cancelWaitlistEntry(agentUuid: string, entryId: string, token: string) {
    return this.http.post<WaitlistOffer>(`agents/${agentUuid}/appointments/waitlist/${entryId}/cancel`, { token })
  }
}
