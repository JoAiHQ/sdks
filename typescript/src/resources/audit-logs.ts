import type { IHttpService } from '@joai/core'

export type AuditLogEvent = {
  id: number
  correlationId: string
  action: string
  event: string
  subjectType: string | null
  subjectId: string | null
  userId: number | null
  userName: string | null
  agentId: string | null
  approvedByUserId: number | null
  approvedByUserName: string | null
  approvalId: string | null
  warpExecutionId: string | null
  source: string
  metadata: Record<string, unknown> | null
  ip: string | null
  userAgent: string | null
  createdAt: string
}

export type AuditLogListParams = {
  action?: string
  event?: string
  source?: string
  userId?: number
  agentId?: string
  from?: string
  to?: string
  page?: number
  perPage?: number
}

export class AuditLogsResource {
  constructor(private readonly http: IHttpService) {}

  list(params: AuditLogListParams = {}) {
    const query = new URLSearchParams()
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined && value !== '') query.set(key, String(value))
    }
    const qs = query.toString()
    return this.http.get<AuditLogEvent[]>(`audit-logs${qs ? `?${qs}` : ''}`)
  }
}
