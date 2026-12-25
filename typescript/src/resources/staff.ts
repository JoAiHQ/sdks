import type { IHttpService } from '@joai/core'

export type StaffShiftStatus = 'scheduled' | 'cancelled'
export type StaffTimeEntryType = 'clock_in' | 'clock_out' | 'break_start' | 'break_end'
export type StaffAbsenceStatus = 'pending' | 'approved' | 'rejected' | 'cancelled'
export type StaffCorrectionStatus = 'pending' | 'approved' | 'rejected'

export type StaffShift = {
  id: string
  teamId?: string
  userId: string
  staffName?: string | null
  userName?: string | null
  placeId?: string | null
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
  year: number
  entitlement: number
  carryover: number
  used: number
  remaining: number
}

export type StaffTimeCorrection = {
  id: string
  userId: string
  staffName?: string | null
  userName?: string | null
  entryId?: string | null
  requestedType?: StaffTimeEntryType | null
  requestedOccurredAt?: string | null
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
}

export type StaffTimeEntryInput = {
  type: StaffTimeEntryType
  occurredAt?: string
  clientUuid?: string
  note?: string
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

  meTimesheet(params?: { from?: string; to?: string }) {
    return this.http.get<StaffTimesheet>(`staff/me/timesheet${query({ from: params?.from, to: params?.to })}`)
  }

  meClock(input: StaffTimeEntryInput) {
    return this.http.post<StaffTimeEntry>('staff/me/time-entries', input)
  }

  meRequestCorrection(data: { entryId?: string; requestedType?: StaffTimeEntryType; requestedOccurredAt?: string; reason: string }) {
    return this.http.post<StaffTimeCorrection>('staff/me/time-corrections', data)
  }

  meAbsences(params?: { year?: number }) {
    return this.http.get<StaffAbsence[]>(`staff/me/absences${query({ year: params?.year })}`)
  }

  meRequestAbsence(data: {
    absenceTypeId?: string
    absenceTypeSlug?: string
    startsOn: string
    endsOn: string
    startHalfDay?: boolean
    endHalfDay?: boolean
    note?: string
    documentUrl?: string
  }) {
    return this.http.post<StaffAbsence>('staff/me/absences', data)
  }

  meCancelAbsence(id: string) {
    return this.http.delete<void>(`staff/me/absences/${encodeURIComponent(id)}`)
  }

  meLeaveBalances(params?: { year?: number }) {
    return this.http.get<StaffLeaveBalance[]>(`staff/me/leave-balances${query({ year: params?.year })}`)
  }

  meAbsenceTypes() {
    return this.http.get<StaffAbsenceType[]>('staff/me/absence-types')
  }

  // Manager / owner

  listShifts(team: string, params?: { from?: string; to?: string; userId?: string }) {
    return this.http.get<StaffShift[]>(`${withTeam(team)}/staff/shifts${query({ from: params?.from, to: params?.to, userId: params?.userId })}`)
  }

  createShift(team: string, data: { userId: string; startsAt: string; endsAt: string; placeId?: string | null; note?: string | null }) {
    return this.http.post<StaffShift>(`${withTeam(team)}/staff/shifts`, data)
  }

  updateShift(team: string, id: string, data: { userId?: string; startsAt?: string; endsAt?: string; placeId?: string | null; note?: string | null; status?: StaffShiftStatus }) {
    return this.http.patch<StaffShift>(`${withTeam(team)}/staff/shifts/${encodeURIComponent(id)}`, data)
  }

  deleteShift(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/shifts/${encodeURIComponent(id)}`)
  }

  listTimeEntries(team: string, params?: { from?: string; to?: string; userId?: string }) {
    return this.http.get<StaffTimeEntry[]>(`${withTeam(team)}/staff/time-entries${query({ from: params?.from, to: params?.to, userId: params?.userId })}`)
  }

  updateTimeEntry(team: string, id: string, data: { type?: StaffTimeEntryType; occurredAt?: string; note?: string | null }) {
    return this.http.patch<StaffTimeEntry>(`${withTeam(team)}/staff/time-entries/${encodeURIComponent(id)}`, data)
  }

  deleteTimeEntry(team: string, id: string) {
    return this.http.delete<void>(`${withTeam(team)}/staff/time-entries/${encodeURIComponent(id)}`)
  }

  timesheet(team: string, params?: { from?: string; to?: string; userId?: string }) {
    return this.http.get<StaffTimesheet>(`${withTeam(team)}/staff/timesheets${query({ from: params?.from, to: params?.to, userId: params?.userId })}`)
  }

  exportTimesheet(team: string, params?: { from?: string; to?: string; userId?: string }) {
    return this.http.download<Blob>(`${withTeam(team)}/staff/timesheets/export${query({ from: params?.from, to: params?.to, userId: params?.userId })}`)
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

  listLeaveBalances(team: string, params?: { year?: number }) {
    return this.http.get<StaffLeaveBalance[]>(`${withTeam(team)}/staff/leave-balances${query({ year: params?.year })}`)
  }

  updateLeaveBalance(team: string, memberId: string, data: { year: number; entitlement?: number; carryover?: number }) {
    return this.http.put<StaffLeaveBalance>(`${withTeam(team)}/staff/members/${encodeURIComponent(memberId)}/leave-balance`, data)
  }
}
