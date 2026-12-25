import type {
  AiCostsResponse,
  IHttpService,
  JsonValue,
  PlanFeature,
  Team,
  TeamAccessConfig,
  TeamCategory,
  TeamFeature,
  TeamFeatureUsage,
  TeamMember,
  TeamMeta,
  TeamPrivate,
  TeamUsage,
  TranslatableValue,
  UserRole,
} from '@joai/core'

export type TeamInviteInfo = { slug: string; name: string }

export type TeamMutationPayload = {
  name?: string
  slug?: string
  description?: TranslatableValue | null
  tagline?: TranslatableValue | null
  category?: TeamCategory
  public?: boolean
  tags?: string[]
  features?: TeamFeature[]
  meta?: Partial<TeamMeta>
  settings?: Record<string, JsonValue>
  emails?: { email: string; role: UserRole }[]
  website?: string | null
  phone?: string | null
  email?: string | null
  address?: string | null
  location?: string | null
  logoMediaId?: string | null
  coverMediaId?: string | null
  place?: string | null
}

export class TeamsResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: { tags?: string }) {
    const qs = params?.tags ? `?tags=${encodeURIComponent(params.tags)}` : ''
    return this.http.get<Team[]>(`teams${qs}`)
  }

  get(slug: string, params?: { with?: ('sites')[] }) {
    const withParam = params?.with?.length ? `?${new URLSearchParams({ with: params.with.join(',') })}` : ''
    return this.http.get<Team>(`teams/${encodeURIComponent(slug)}${withParam}`)
  }

  create(data: TeamMutationPayload & { name: string }) {
    return this.http.post<TeamPrivate>('teams', data)
  }

  delete(teamSlug: string) {
    return this.http.delete<void>(`teams/${teamSlug}`)
  }

  update(teamSlug: string, data: TeamMutationPayload) {
    return this.http.patch<TeamPrivate>(`teams/${teamSlug}`, data)
  }

  updateDescription(teamSlug: string, description: TranslatableValue | null) {
    return this.http.patch<TeamPrivate>(`teams/${teamSlug}`, { description })
  }

  updateTagline(teamSlug: string, tagline: TranslatableValue | null) {
    return this.http.patch<TeamPrivate>(`teams/${teamSlug}`, { tagline })
  }

  invite(teamSlug: string, payload: { email: string; role: UserRole }) {
    return this.http.post<void>(`teams/${teamSlug}/invitations`, payload)
  }

  inviteMember(teamSlug: string, email: string, role: UserRole) {
    return this.http.post<void>(`teams/${teamSlug}/members/invite`, { email, role })
  }

  removeMember(teamSlug: string, memberId: string) {
    return this.http.post<void>(`teams/${teamSlug}/members/remove`, { member: memberId })
  }

  updateMemberRole(teamSlug: string, memberId: string, role: UserRole) {
    return this.http.post<void>(`teams/${teamSlug}/members/role`, { member: memberId, role })
  }

  listMembers(teamSlug: string) {
    return this.http.get<TeamMember[]>(`teams/${teamSlug}/members`)
  }

  updateLogo(teamSlug: string, logo: string[]) {
    return this.http.post<TeamPrivate>(`teams/${teamSlug}/logo`, { logo })
  }

  updateCover(teamSlug: string, cover: string[]) {
    return this.http.post<TeamPrivate>(`teams/${teamSlug}/cover`, { cover })
  }

  updateSetting(teamSlug: string, key: string, value: boolean | string | number | object | null) {
    return this.http.put<TeamPrivate>(`teams/${teamSlug}/settings/${key}`, { value })
  }

  listPrivate() {
    return this.http.get<TeamPrivate[]>('teams?me=true')
  }

  accessConfig() {
    return this.http.get<TeamAccessConfig>('teams/access-config')
  }

  getInviteByToken(token: string) {
    return this.http.get<TeamInviteInfo>(`teams/invite/${token}`)
  }

  acceptInvite(slug: string) {
    return this.http.post<void>(`teams/${slug}/members/accept`)
  }

  usage(teamSlug: string) {
    return this.http.get<TeamUsage>(`teams/${teamSlug}/usage`)
  }

  featureUsage(teamSlug: string, feature: PlanFeature) {
    return this.http.get<TeamFeatureUsage>(`teams/${teamSlug}/usage/${feature}`)
  }

  aiCosts(teamSlug: string, page = 1) {
    return this.http.get<AiCostsResponse>(`teams/${teamSlug}/usage/ai-costs?page=${page}`)
  }

  topupFinalize(tx: string) {
    return this.http.post<void>('teams/finalize/topup', { tx })
  }
}
