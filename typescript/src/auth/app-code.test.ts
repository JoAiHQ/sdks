import { createHash } from 'node:crypto'
import { createAppAuthRequest } from './app-code.ts'

jest.mock('../client.ts', () => ({ createClient: jest.fn() }))

describe('createAppAuthRequest', () => {
  it('creates a PKCE login URL and canonical redirect URI', async () => {
    const request = await createAppAuthRequest({
      callbackUrl: 'https://app.example/api/auth/callback?return=%2Fhome',
      env: 'mainnet',
      team: 'demo',
    })

    const login = new URL(request.url)
    expect(login.origin).toBe('https://joai.ai')
    expect(login.pathname).toBe('/login')
    expect(login.searchParams.get('team')).toBe('demo')

    const callback = new URL(login.searchParams.get('redirect') ?? '')
    expect(callback.origin).toBe('https://app.example')
    expect(callback.pathname).toBe('/api/auth/callback')
    expect(callback.searchParams.get('return')).toBe('/home')
    expect(callback.searchParams.get('joai_auth')).toBe('code')
    expect(callback.searchParams.get('state')).toBe(request.state)
    expect(callback.searchParams.get('code_challenge_method')).toBe('S256')
    expect(request.redirectUri).toBe('https://app.example/api/auth/callback?return=%2Fhome')

    const challenge = createHash('sha256')
      .update(request.codeVerifier)
      .digest('base64url')
    expect(callback.searchParams.get('code_challenge')).toBe(challenge)
  })

  it('does not accept caller-provided control params', async () => {
    const request = await createAppAuthRequest({
      callbackUrl:
        'https://app.example/api/auth/callback?joai_auth=code&state=stale&code_challenge=stale&code=old',
    })

    expect(request.redirectUri).toBe('https://app.example/api/auth/callback')
  })
})
