import type { IHttpService } from '@joai/core'

export type StaffShiftStatus = 'scheduled' | 'cancelled'
export type StaffTimeEntryType = 'clock_in' | 'clock_out' | 'break_start' | 'break_end'
export type StaffAbsenceStatus = 'pending' | 'approved' | 'rejected' | 'cancelled'
export type StaffCorrectionStatus = 'pending' | 'approved' | 'rejected' | 'cancelled'

export type StaffShift = {
  id: string
  teamId?: string
  userId: string
  staffName?: string | null
  userName?: string | null
  placeId?: string | null
  placeName?: string | null
  open?: boolean
  startsAt: string
  endsAt: string
  note?: string | null
  status: StaffShiftStatus
  createdAt: string
  updatedAt: string
}

export type StaffTimeEntry = {
  id: string
  userId: string
  staffName?: string | null
  userName?: string | null
  placeId?: string | null
  placeName?: string | null
  type: StaffTimeEntryType
  occurredAt: string
  clientUuid?: string | null
  source?: string | null
  note?: string | null
  createdAt: string
}

export type StaffAbsenceType = {
  id: string
  slug: string
  name: string
  color?: string | null
  requiresDocument: boolean
  active: boolean
  sort: number
}

export type StaffAbsence = {
  id: string
  userId: string
  staffName?: string | null
  userName?: string | null
  absenceTypeId: string
  absenceType?: StaffAbsenceType | null
  startsOn: string
  endsOn: string
  startHalfDay: boolean
  endHalfDay: boolean
  status: StaffAbsenceStatus
  note?: string | null
  managerComment?: string | null
  documentUrl?: string | null
  hasDocument?: boolean
  decidedAt?: string | null
  createdAt: string
  updatedAt: string
}

export type StaffLeaveBalance = {
  id?: string
  userId?: string
  name?: string | null
  staffName?: string | null
  userName?: string | null
  absenceTypeId?: string | null
  absenceTypeSlug?: string | null
  absenceTypeName?: string | null
  year: number
  entitlement: number
  carryover: number
  used: number
  remaining: number
  carryoverExpiresOn?: string | null
  carryoverExpired?: number
  types?: StaffLeaveBalance[]
  balances?: StaffLeaveBalance[]
}

export type StaffTimeCorrection = {
  id: string
  userId: string
  staffName?: string | null
  userName?: string | null
  entryId?: string | null
  requestedType?: StaffTimeEntryType | null
  requestedOccurredAt?: string | null
  requestedPlaceId?: string | null
  requestedPlaceName?: string | null
  reason: string
  status: StaffCorrectionStatus
  managerComment?: string | null
  decidedAt?: string | null
  createdAt: string
  updatedAt: string
}

export type StaffSettings = {
  annualVacationDays: number
  workdays: number[]
  holidays: string[]
  country?: string | null
  timezone?: string | null
  roundingMinutes?: number
  weeklyOvertimeThresholdMinutes?: number
  carryoverExpiry?: string | null
}

export type StaffTimeEntryInput = {
  type: StaffTimeEntryType
  occurredAt?: string
  clientUuid?: string
  note?: string
  placeId?: string | null
}

export type StaffTimesheetRollup = {
  key: string
  from: string
  to: string
  workedMinutes: number
  breakMinutes: number
  entriesCount: number
  scheduledMinutes: number
  varianceMinutes: number
  overtimeMinutes: number
  absenceDays: number
  holidayDays: number
}

export type StaffTimesheetMember = {
  userId: string
  name?: string | null
  staffName?: string | null
  userName?: string | null
  workedMinutes: number
  breakMinutes: number
  entriesCount?: number
  entries?: number
  scheduledMinutes?: number
  varianceMinutes?: number
  overtimeMinutes?: number
  roundingMinutes?: number
  absenceDays?: number
  holidayDays?: number
  rollups?: {
    daily?: StaffTimesheetRollup[]
    weekly?: StaffTimesheetRollup[]
    monthly?: StaffTimesheetRollup[]
  }
}

export type StaffTimesheet = {
  from: string
  to: string
  entries: StaffTimeEntry[]
  staff?: StaffTimesheetMember[]
  members?: StaffTimesheetMember[]
  summary?: {
    workedMinutes: number
    breakMinutes: number
    entries?: number
    entriesCount?: number
  }
  workedMinutes?: number
  breakMinutes?: number
  entriesCount?: number
  scheduledMinutes?: number
  varianceMinutes?: number
  overtimeMinutes?: number
  absenceDays?: number
  holidayDays?: number
  rollups?: {
    daily?: StaffTimesheetRollup[]
    weekly?: StaffTimesheetRollup[]
    monthly?: StaffTimesheetRollup[]
  }
}

export type StaffShiftTemplate = {
  id: string
  name: string
  placeId?: string | null
  placeName?: string | null
  startTime: string
  endTime: string
  weekdays: number[]
  note?: string | null
  active: boolean
  createdAt?: string
  updatedAt?: string
}

export type StaffShiftSwapStatus = 'pending' | 'approved' | 'rejected' | 'cancelled'

export type StaffShiftSwap = {
  id: string
  shiftId?: string | null
  offeredShiftId?: string | null
  requestedBy: string
  requesterName?: string | null
  targetUserId?: string | null
  targetName?: string | null
  status: StaffShiftSwapStatus
  note?: string | null
  managerComment?: string | null
  decidedBy?: string | null
  decidedAt?: string | null
  shift?: StaffShift | null
  offeredShift?: StaffShift | null
  createdAt?: string
  updatedAt?: string
}

export type StaffShiftBulkResult = {
  created: StaffShift[]
  skipped: Array<{ startsAt: string; endsAt: string; reason: string }>
}

export type StaffToday = {
  date?: string
  timezone?: string
  team: { slug: string; name: string; timezone?: string }
  user?: { id: string; name?: string | null }
  profile?: { id: string; name?: string | null; email?: string | null; role?: string | null }
  role?: string | null
  currentShift?: StaffShift | null
  nextShift?: StaffShift | null
  clockState: 'clocked_out' | 'clocked_in' | 'on_break'
  clockedIn?: boolean
  onBreak?: boolean
  currentEntry?: StaffTimeEntry | null
  latestEntry?: StaffTimeEntry | null
  since?: string | null
  workedMinutes?: number
  pendingAbsencesCount?: number
  pendingCorrectionsCount?: number
  pendingAbsences: StaffAbsence[]
  pendingCorrections: StaffTimeCorrection[]
  leaveBalance?: StaffLeaveBalance
  balances?: StaffLeaveBalance[]
  settings: StaffSettings
}

const withTeam = (team: string) => `teams/${encodeURIComponent(team)}`

const query = (params: Record<string, string | number | boolean | undefined | null>) => {
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== '') search.set(key, String(value))
  }
  const value = search.toString()
  return value ? `?${value}` : ''
}

export class StaffResource {
  constructor(private readonly http: IHttpService) {}

  // Staff self-service

  meToday(params?: { date?: string }) {
    return this.http.get<StaffToday>(`staff/me/today${query({ date: params?.date })}`)
  }

  meProfile() {
    return this.http.get<{ user: { id: string; name?: string | null; email?: string | null }; team: { slug: string; name: string; timezone?: string }; role?: string | null }>('staff/me/profile')
  }

  meShifts(params?: { from?: string; to?: string }) {
    return this.http.get<StaffShift[]>(`staff/me/shifts${query({ from: params?.from, to: params?.to })}`)
  }

  meTimesheet(params?: { from?: string; to?: string; placeId?: string }) {
    return this.http.get<StaffTimesheet>(`staff/me/timesheet${query({ from: params?.from, to: params?.to, placeId: params?.placeId })}`)
  }

  meClock(input: StaffTimeEntryInput) {
    return this.http.post<StaffTimeEntry>('staff/me/time-entries', input)
  }

  meRequestCorrection(data: { entryId?: string; requestedType?: StaffTimeEntryType; requestedOccurredAt?: string; placeId?: string; requestedPlaceId?: string; reason: string }) {
    return this.http.post<StaffTimeCorrection>('staff/me/time-corrections', data)
  }

  meCancelTimeCorrection(id: string) {
    return this.http.delete<void>(`staff/me/time-corrections/${encodeURIComponent(id)}`)
  }

  meAbsences(params?: { year?: number }) {
    return this.http.get<StaffAbsence[]>(`staff/me/absences${query({ year: params?.year })}`)
  }

  meRequestAbsence(data: {
    absenceTypeId?: string
    absenceTypeSlug?: string
    slug?: string
    startsOn: string
    endsOn: string
    startHalfDay?: boolean
    endHalfDay?: boolean
    note?: string
    documentUrl?: string
    document?: File | Blob
  }) {
    const { document, ...fields } = data
    if (!document) {
      return this.http.post<StaffAbsence>('staff/me/absences', fields)
    }
    const form = new FormData()
    for (const [key, value] of Object.entries(fields)) {
      if (value !== undefined && value !== null) form.append(key, String(value))
    }
    form.append('document', document)
    return this.http.post<StaffAbsence>('staff/me/absences', form, { isJson: false })
  }

  meUploadAbsenceDocument(id: string, document: File | Blob) {
    const form = new FormData()
    form.append('document', document)
    return this.http.post<StaffAbsence>(`staff/me/absences/${encodeURIComponent(id)}/document`, form, { isJson: false })
  }

  meAbsenceDocument(id: string) {
    return this.http.download<Blob>(`staff/me/absences/${encodeURIComponent(id)}/document`)
  }

  meCancelAbsence(id: string) {
    return this.http.delete<void>(`staff/me/absences/${encodeURIComponent(id)}`)
  }

  meLeaveBalances(params?: { year?: number }) {
    return this.http.get<StaffLeaveBalance & { balances?: StaffLeaveBalance[] }>(`staff/me/leave-balances${query({ year: params?.year })}`)
  }

  meAbsenceTypes() {
    return this.http.get<StaffAbsenceType[]>('staff/me/absence-types')
  }

  meOpenShifts(params?: { from?: string; to?: string }) {
    return this.http.get<StaffShift[]>(`staff/me/open-shifts${query({ from: params?.from, to: params?.to })}`)
  }

  meClaimOpenShift(id: string) {
    return this.http.post<StaffShift>(`staff/me/open-shifts/${encodeURIComponent(id)}/claim`, {})
  }

  meShiftSwaps(params?: { status?: StaffShiftSwapStatus }) {
    return this.http.get<StaffShiftSwap[]>(`staff/me/shift-swaps${query({ status: params?.status })}`)
  }

  meRequestShiftSwap(data: { shiftId: string; targetUserId?: string; offeredShiftId?: string; note?: string }) {
    return this.http.post<StaffShiftSwap>('staff/me/shift-swaps', data)
  }

  meCancelShiftSwap(id: string) {
    return this.http.delete<void>(`staff/me/shift-swaps/${encodeURIComponent(id)}`)
  }

  // Manager / owner

  listShifts(team: string, params?: { from?: string; to?: string; userId?: string; status?: StaffShiftStatus }) {
    return this.http.get<StaffShift[]>(`${withTeam(team)}/staff/shifts${query({ from: params?.from, to: params?.to, userId: params?.userId, status: params?.status })}`)
  }

  createShift(team: string, data: { userId?: string | null; open?: boolean; startsAt: string; endsAt: string; placeId?: string | null; note?: string | null }) {
    return this.http.post<StaffShift>(`${withTeam(team)}/staff/shifts`, data)
  }

  createShiftsBulk(team: string, data: { userId?: string | null; open?: boolean; startsAt: string; endsAt: string; placeId?: string | null; weekdays?: number[]; until?: string; count?: number; note?: string | null }) {
    return this.http.post<StaffShiftBulkResult>(`${withTeam(team)}/staff/shifts/bulk`, data)
  }

  updateShift(team: string, id: string, data: { userId?: string | null; open?: boolean; startsAt?: string; endsAt?: string; placeId?: string | null; note?: string | null; status?: StaffShiftStatus }) {
    return this.http.patch<StaffShift>(`${withTeam(team)}/staff/shifts/${encodeURIComponent(id)}`, data)
  }

  deleteShift(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/shifts/${encodeURIComponent(id)}`)
  }

  listShiftTemplates(team: string) {
    return this.http.get<StaffShiftTemplate[]>(`${withTeam(team)}/staff/shift-templates`)
  }

  createShiftTemplate(team: string, data: { name: string; placeId?: string | null; startTime: string; endTime: string; weekdays: number[]; note?: string | null; active?: boolean }) {
    return this.http.post<StaffShiftTemplate>(`${withTeam(team)}/staff/shift-templates`, data)
  }

  updateShiftTemplate(team: string, id: string, data: Partial<{ name: string; placeId: string | null; startTime: string; endTime: string; weekdays: number[]; note: string | null; active: boolean }>) {
    return this.http.patch<StaffShiftTemplate>(`${withTeam(team)}/staff/shift-templates/${encodeURIComponent(id)}`, data)
  }

  deleteShiftTemplate(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/shift-templates/${encodeURIComponent(id)}`)
  }

  applyShiftTemplate(team: string, id: string, data: { userId?: string; userIds?: string[]; from: string; to: string; placeId?: string | null }) {
    return this.http.post<StaffShiftBulkResult>(`${withTeam(team)}/staff/shift-templates/${encodeURIComponent(id)}/apply`, data)
  }

  listShiftSwaps(team: string, params?: { status?: StaffShiftSwapStatus }) {
    return this.http.get<StaffShiftSwap[]>(`${withTeam(team)}/staff/shift-swaps${query({ status: params?.status })}`)
  }

  approveShiftSwap(team: string, id: string, comment?: string) {
    return this.http.post<StaffShiftSwap>(`${withTeam(team)}/staff/shift-swaps/${encodeURIComponent(id)}/approve`, comment ? { comment } : {})
  }

  rejectShiftSwap(team: string, id: string, comment?: string) {
    return this.http.post<StaffShiftSwap>(`${withTeam(team)}/staff/shift-swaps/${encodeURIComponent(id)}/reject`, { comment })
  }

  listTimeEntries(team: string, params?: { from?: string; to?: string; userId?: string; placeId?: string }) {
    return this.http.get<StaffTimeEntry[]>(`${withTeam(team)}/staff/time-entries${query({ from: params?.from, to: params?.to, userId: params?.userId, placeId: params?.placeId })}`)
  }

  updateTimeEntry(team: string, id: string, data: { type?: StaffTimeEntryType; occurredAt?: string; placeId?: string | null; note?: string | null }) {
    return this.http.patch<StaffTimeEntry>(`${withTeam(team)}/staff/time-entries/${encodeURIComponent(id)}`, data)
  }

  deleteTimeEntry(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/time-entries/${encodeURIComponent(id)}`)
  }

  timesheet(team: string, params?: { from?: string; to?: string; userId?: string; placeId?: string }) {
    return this.http.get<StaffTimesheet>(`${withTeam(team)}/staff/timesheets${query({ from: params?.from, to: params?.to, userId: params?.userId, placeId: params?.placeId })}`)
  }

  exportTimesheet(team: string, params?: { from?: string; to?: string; userId?: string; placeId?: string; kind?: 'timesheets' | 'absences' | 'holidays' }) {
    return this.http.download<Blob>(`${withTeam(team)}/staff/timesheets/export${query({ from: params?.from, to: params?.to, userId: params?.userId, placeId: params?.placeId, kind: params?.kind })}`)
  }

  listAbsenceTypes(team: string) {
    return this.http.get<StaffAbsenceType[]>(`${withTeam(team)}/staff/absence-types`)
  }

  createAbsenceType(team: string, data: { slug: string; name: string; color?: string | null; requiresDocument?: boolean; active?: boolean; sort?: number }) {
    return this.http.post<StaffAbsenceType>(`${withTeam(team)}/staff/absence-types`, data)
  }

  updateAbsenceType(team: string, id: string, data: Partial<{ slug: string; name: string; color?: string | null; requiresDocument: boolean; active: boolean; sort: number }>) {
    return this.http.patch<StaffAbsenceType>(`${withTeam(team)}/staff/absence-types/${encodeURIComponent(id)}`, data)
  }

  deleteAbsenceType(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/absence-types/${encodeURIComponent(id)}`)
  }

  listAbsences(team: string, params?: { status?: StaffAbsenceStatus; from?: string; to?: string; userId?: string }) {
    return this.http.get<StaffAbsence[]>(`${withTeam(team)}/staff/absences${query({ status: params?.status, from: params?.from, to: params?.to, userId: params?.userId })}`)
  }

  approveAbsence(team: string, id: string, comment?: string) {
    return this.http.post<StaffAbsence>(`${withTeam(team)}/staff/absences/${encodeURIComponent(id)}/approve`, comment ? { comment } : {})
  }

  rejectAbsence(team: string, id: string, comment?: string) {
    return this.http.post<StaffAbsence>(`${withTeam(team)}/staff/absences/${encodeURIComponent(id)}/reject`, { comment })
  }

  cancelAbsence(team: string, id: string) {
    return this.http.delete<StaffAbsence>(`${withTeam(team)}/staff/absences/${encodeURIComponent(id)}`)
  }

  listTimeCorrections(team: string, params?: { status?: StaffCorrectionStatus; userId?: string }) {
    return this.http.get<StaffTimeCorrection[]>(`${withTeam(team)}/staff/time-corrections${query({ status: params?.status, userId: params?.userId })}`)
  }

  approveTimeCorrection(team: string, id: string, comment?: string) {
    return this.http.post<StaffTimeCorrection>(`${withTeam(team)}/staff/time-corrections/${encodeURIComponent(id)}/approve`, comment ? { comment } : {})
  }

  rejectTimeCorrection(team: string, id: string, comment?: string) {
    return this.http.post<StaffTimeCorrection>(`${withTeam(team)}/staff/time-corrections/${encodeURIComponent(id)}/reject`, { comment })
  }

  settings(team: string) {
    return this.http.get<StaffSettings>(`${withTeam(team)}/staff/settings`)
  }

  updateSettings(team: string, data: Partial<StaffSettings>) {
    return this.http.patch<StaffSettings>(`${withTeam(team)}/staff/settings`, data)
  }

  listLeaveBalances(team: string, params?: { year?: number; absenceTypeId?: string; absenceTypeSlug?: string }) {
    return this.http.get<StaffLeaveBalance[]>(`${withTeam(team)}/staff/leave-balances${query({ year: params?.year, absenceTypeId: params?.absenceTypeId, absenceTypeSlug: params?.absenceTypeSlug })}`)
  }

  updateLeaveBalance(team: string, memberId: string, data: { year: number; absenceTypeId?: string; absenceTypeSlug?: string; entitlement?: number; carryover?: number }) {
    return this.http.put<StaffLeaveBalance>(`${withTeam(team)}/staff/members/${encodeURIComponent(memberId)}/leave-balance`, data)
  }
}
