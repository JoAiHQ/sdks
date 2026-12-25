import type {
    ChallengeCompletion,
    ChallengeContext,
    ChallengeContextInput,
    ChallengeDefinition,
    ChallengeListParams,
    ChallengeParticipation,
    ChallengeRecord,
    ChallengeSubmission,
    ChallengeSubmissionListParams,
    IHttpService,
} from '@joai/core'

export class ChallengesResource {
    constructor(private readonly http: IHttpService) {}

    list(params: ChallengeListParams = {}) {
        return this.http.get<ChallengeRecord[]>(`challenges${query(params)}`)
    }

    get(id: string) {
        return this.http.get<ChallengeRecord>(`challenges/${encodeURIComponent(id)}`)
    }

    create(data: { team: string; slug?: string; content: ChallengeDefinition['content']; evaluation: ChallengeDefinition['evaluation']; settings?: Record<string, unknown> }) {
        return this.http.post<ChallengeRecord>('challenges', data)
    }

    update(id: string, data: { content: ChallengeDefinition['content']; evaluation: ChallengeDefinition['evaluation']; settings?: Record<string, unknown> }) {
        return this.http.patch<ChallengeRecord>(`challenges/${encodeURIComponent(id)}`, data)
    }

    delete(id: string) {
        return this.http.delete<void>(`challenges/${encodeURIComponent(id)}`)
    }

    publish(id: string) {
        return this.http.post<ChallengeRecord>(`challenges/${encodeURIComponent(id)}/publish`, {})
    }

    archive(id: string) {
        return this.http.post<ChallengeRecord>(`challenges/${encodeURIComponent(id)}/archive`, {})
    }

    currentParticipation(id: string, context?: string | null, contactId?: string | null) {
        const params = new URLSearchParams()
        if (context) params.set('context', context)
        if (contactId) params.set('contactId', contactId)
        const suffix = params.size > 0 ? `?${params.toString()}` : ''
        return this.http.get<ChallengeParticipation>(`challenges/${encodeURIComponent(id)}/participations/current${suffix}`)
    }

    start(id: string, data: { context?: string | null; contactId?: string | null } = {}) {
        return this.http.post<ChallengeParticipation>(`challenges/${encodeURIComponent(id)}/participations`, data)
    }

    submit(participationId: string, data: { payload: Record<string, unknown>; idempotencyKey?: string | null }) {
        return this.http.post<ChallengeSubmission>(`challenge-participations/${encodeURIComponent(participationId)}/submissions`, data)
    }

    submissions(participationId: string) {
        return this.http.get<ChallengeSubmission[]>(`challenge-participations/${encodeURIComponent(participationId)}/submissions`)
    }

    listSubmissions(challengeId: string, params: ChallengeSubmissionListParams = {}) {
        return this.http.get<ChallengeSubmission[]>(`challenges/${encodeURIComponent(challengeId)}/submissions${query(params)}`)
    }

    getSubmission(id: string) {
        return this.http.get<ChallengeSubmission>(`challenge-submissions/${encodeURIComponent(id)}`)
    }

    reviewSubmission(id: string, data: { decision: 'approved' | 'rejected'; note?: string | null }) {
        return this.http.post<ChallengeSubmission>(`challenge-submissions/${encodeURIComponent(id)}/review`, data)
    }

    ensureContext(input: ChallengeContextInput) {
        return this.http.post<ChallengeContext>('challenge-contexts', input)
    }

    getContext(id: string) {
        return this.http.get<ChallengeContext>(`challenge-contexts/${encodeURIComponent(id)}`)
    }

    completeContext(id: string, data: { contact: string; location?: Record<string, number> | null }) {
        return this.http.post<ChallengeCompletion>(`challenge-contexts/${encodeURIComponent(id)}/complete`, data)
    }
}

function query(params: Record<string, unknown>): string {
    const entries = Object.entries(params).filter(([, value]) => value !== undefined && value !== null && value !== '')
    return entries.length > 0 ? `?${new URLSearchParams(entries.map(([key, value]) => [key, String(value)])).toString()}` : ''
}
