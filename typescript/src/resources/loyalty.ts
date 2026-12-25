import type { IHttpService } from '@joai/core'
import type { JsonValue, LoyaltyProgram, LoyaltyReward, LoyaltyTier, LoyaltyPromotion, LoyaltyAccount, LoyaltyTransaction, EarnResponse, StampResponse, RedeemResponse, ProgramSettings, LoyaltyMember, PaginatedResponse, Pass, LoyaltyCollectPointInput, LoyaltyCollectResponse, LoyaltyJoinResponse, LoyaltyWalletAccount } from '@joai/core'

export class LoyaltyResource {
  constructor(private readonly http: IHttpService) {}

  /**
   * Program of a team. Without `team` (staff, X-Team set): every collect point; daily ones include `codeToday` and
   * `codeValidUntil` for signed-in team members (never for agent auth keys). With `team`: public / customer view, active
   * points only and never today's code; a customer token adds `collected`, `collectedAt` and `nextAvailableAt`.
   */
  getProgram(params?: { team?: string }) {
    const query = params?.team ? `?team=${encodeURIComponent(params.team)}` : ''
    return this.http.get<LoyaltyProgram>(`loyalty/program${query}`)
  }

  /** Customer: join a team's program with the signed-in user's own contact. Idempotent. */
  join(params: { team: string }) {
    return this.http.post<LoyaltyJoinResponse>('loyalty/join', { team: params.team })
  }

  /** Customer: all loyalty accounts of the signed-in user across teams. */
  getWallet() {
    return this.http.get<LoyaltyWalletAccount[]>('loyalty/wallet')
  }

  /** Customer: the signed-in user's own transactions on a team's program. */
  getWalletHistory(params: { team: string; page?: number }) {
    const query = params.page ? `?page=${params.page}` : ''
    return this.http.get<LoyaltyTransaction[]>(`loyalty/wallet/${encodeURIComponent(params.team)}/history${query}`)
  }

  /** Customer: collect at a collect point. Joins the program if needed; replays return `already: true`. */
  collect(params: { team: string; key: string; code?: string }) {
    return this.http.post<LoyaltyCollectResponse>('loyalty/collect', params)
  }

  /** Staff: replace collect points, or atomically add new keys; identical protected route points may be retried. */
  updateProgram(data: { name?: string; settings?: ProgramSettings & ({ collect_points?: LoyaltyCollectPointInput[]; collectPointsAdd?: never } | { collect_points?: never; collectPointsAdd?: LoyaltyCollectPointInput[] }) }) {
    return this.http.patch<LoyaltyProgram & { collectPointsAddVerified?: true }>('loyalty/program', data)
  }

  getRewards() {
    return this.http.get<LoyaltyReward[]>('loyalty/rewards')
  }

  createReward(data: { type: string; name: string; pointsCost: number; config?: JsonValue; sortOrder?: number }) {
    return this.http.post<LoyaltyReward>('loyalty/rewards', data)
  }

  updateReward(id: string, data: { type?: string; name?: string; pointsCost?: number; config?: JsonValue; sortOrder?: number }) {
    return this.http.patch<LoyaltyReward>(`loyalty/rewards/${id}`, data)
  }

  deleteReward(id: string) {
    return this.http.delete<void>(`loyalty/rewards/${id}`)
  }

  getTiers() {
    return this.http.get<LoyaltyTier[]>('loyalty/tiers')
  }

  createTier(data: { name: string; minPoints: number; pointsMultiplier: number; color?: string; benefits?: { type: string; label: string }[] }) {
    return this.http.post<LoyaltyTier>('loyalty/tiers', data)
  }

  updateTier(id: string, data: { name?: string; minPoints?: number; pointsMultiplier?: number; color?: string; benefits?: { type: string; label: string }[] }) {
    return this.http.patch<LoyaltyTier>(`loyalty/tiers/${id}`, data)
  }

  deleteTier(id: string) {
    return this.http.delete<void>(`loyalty/tiers/${id}`)
  }

  getPromotions() {
    return this.http.get<LoyaltyPromotion[]>('loyalty/promotions')
  }

  createPromotion(data: { name: string; type: string; value: number; startsAt: string; endsAt: string; minSpendCents?: number }) {
    return this.http.post<LoyaltyPromotion>('loyalty/promotions', data)
  }

  updatePromotion(id: string, data: { name?: string; value?: number; startsAt?: string; endsAt?: string; active?: boolean }) {
    return this.http.patch<LoyaltyPromotion>(`loyalty/promotions/${id}`, data)
  }

  deletePromotion(id: string) {
    return this.http.delete<void>(`loyalty/promotions/${id}`)
  }

  enroll(contactId: string) {
    return this.http.post<LoyaltyAccount>('loyalty/enroll', { contactId })
  }

  getAccount(contactId: string) {
    return this.http.get<LoyaltyAccount | null>(`loyalty/accounts/${contactId}`)
  }

  stamp(contactId: string) {
    return this.http.post<StampResponse>('loyalty/stamp', { contactId })
  }

  earn(contactId: string, context?: { spendCents?: number; items?: { id: string; category?: string }[]; category?: string }) {
    return this.http.post<EarnResponse>('loyalty/earn', { contactId, ...context })
  }

  redeem(contactId: string, rewardId: string) {
    return this.http.post<RedeemResponse>('loyalty/redeem', { contactId, rewardId })
  }

  adjustPoints(contactId: string, points: number, reason: string) {
    return this.http.post<LoyaltyAccount>('loyalty/adjust', { contactId, points, reason })
  }

  getTransactionHistory(contactId: string) {
    return this.http.get<LoyaltyTransaction[]>(`loyalty/accounts/${contactId}/history`)
  }

  listMembers() {
    return this.http.get<PaginatedResponse<LoyaltyMember>>('loyalty/members')
  }

  getPass(contact: string) {
    return this.http.get<Pass>(`pass/${contact}`)
  }

  generatePass(contact: string, platform: 'apple' | 'google') {
    return this.http.post<{ url: string | null }>(`pass/${contact}/generate`, { platform })
  }
}
