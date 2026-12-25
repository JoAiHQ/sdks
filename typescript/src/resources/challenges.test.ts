import { describe, expect, it } from '@jest/globals'
import { ChallengesResource } from './challenges'

describe('ChallengesResource', () => {
    it('lists, loads and authors challenges', () => {
        const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn(), delete: jest.fn() }
        const challenges = new ChallengesResource(http as any)
        const definition = {
            content: { type: 'quiz' as const, prompt: 'Q', choices: ['A', 'B'] },
            evaluation: { policy: 'choice' as const, answer: 0 },
        }

        challenges.list({ team: 'city', status: 'published' })
        challenges.get('challenge/1')
        challenges.create({ team: 'city', slug: 'tower', ...definition })
        challenges.update('challenge/1', definition)
        challenges.publish('challenge/1')
        challenges.archive('challenge/1')
        challenges.delete('challenge/1')

        expect(http.get).toHaveBeenCalledWith('challenges?team=city&status=published')
        expect(http.get).toHaveBeenCalledWith('challenges/challenge%2F1')
        expect(http.post).toHaveBeenCalledWith('challenges', { team: 'city', slug: 'tower', ...definition })
        expect(http.patch).toHaveBeenCalledWith('challenges/challenge%2F1', definition)
        expect(http.post).toHaveBeenCalledWith('challenges/challenge%2F1/publish', {})
        expect(http.post).toHaveBeenCalledWith('challenges/challenge%2F1/archive', {})
        expect(http.delete).toHaveBeenCalledWith('challenges/challenge%2F1')
    })

    it('starts and submits a participation', () => {
        const http = { get: jest.fn(), post: jest.fn() }
        const challenges = new ChallengesResource(http as any)

        challenges.start('challenge/1', { context: 'context/1' })
        challenges.submit('participation/1', { payload: { answer: 0 }, idempotencyKey: 'once' })
        challenges.submissions('participation/1')
        challenges.currentParticipation('challenge/1', 'context/1', 'contact/1')

        expect(http.post).toHaveBeenCalledWith('challenges/challenge%2F1/participations', { context: 'context/1' })
        expect(http.post).toHaveBeenCalledWith('challenge-participations/participation%2F1/submissions', { payload: { answer: 0 }, idempotencyKey: 'once' })
        expect(http.get).toHaveBeenCalledWith('challenge-participations/participation%2F1/submissions')
        expect(http.get).toHaveBeenCalledWith('challenges/challenge%2F1/participations/current?context=context%2F1&contactId=contact%2F1')
    })

    it('ensures and completes a context', () => {
        const http = { get: jest.fn(), post: jest.fn() }
        const challenges = new ChallengesResource(http as any)

        challenges.ensureContext({ team: 'city', type: 'route', key: 'route:1:place:1', challenges: [{ challengeId: 'challenge/1' }] })
        challenges.completeContext('context/1', { contact: 'contact/1', location: { lat: 48.5, lng: 16.0 } })

        expect(http.post).toHaveBeenCalledWith('challenge-contexts', { team: 'city', type: 'route', key: 'route:1:place:1', challenges: [{ challengeId: 'challenge/1' }] })
        expect(http.post).toHaveBeenCalledWith('challenge-contexts/context%2F1/complete', { contact: 'contact/1', location: { lat: 48.5, lng: 16.0 } })
    })
})
