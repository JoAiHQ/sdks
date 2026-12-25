import { AuthResource } from './auth'

describe('AuthResource', () => {
  it('requests an email magic link without a team by default', () => {
    const http = { post: jest.fn() }
    const auth = new AuthResource(http as any)

    auth.requestEmail('jane@example.com', 'https://example.com/home')

    expect(http.post).toHaveBeenCalledWith('auth/email/request', {
      email: 'jane@example.com',
      redirect: 'https://example.com/home',
    })
  })

  it('requests a team-branded email magic link for a team slug', () => {
    const http = { post: jest.fn() }
    const auth = new AuthResource(http as any)

    auth.requestEmail('jane@example.com', 'https://example.com/home', { team: 'acme' })

    expect(http.post).toHaveBeenCalledWith('auth/email/request', {
      email: 'jane@example.com',
      redirect: 'https://example.com/home',
      team: 'acme',
    })
  })

  it('confirms a sign-in code', () => {
    const http = { post: jest.fn() }
    const auth = new AuthResource(http as any)

    auth.confirmCode({ code: '123456', email: 'jane@example.com', team: 'cafe' })

    expect(http.post).toHaveBeenCalledWith('auth/confirm-code', { code: '123456', email: 'jane@example.com', team: 'cafe' })
  })

  it('exchanges an app authorization code with PKCE', () => {
    const http = { post: jest.fn() }
    const auth = new AuthResource(http as any)

    auth.exchangeAppAuthCode('one-time', 'https://app.example/callback', 'v'.repeat(64))

    expect(http.post).toHaveBeenCalledWith('auth/app/token', {
      code: 'one-time',
      redirect_uri: 'https://app.example/callback',
      code_verifier: 'v'.repeat(64),
    })
  })

  it('confirms a sign-in code as newsletter signup with the consent details', () => {
    const http = { post: jest.fn() }
    const auth = new AuthResource(http as any)

    auth.confirmCode({ code: '123456', email: 'jane@example.com', team: 'cafe', marketingConsent: true, locale: 'de', sourceUrl: 'https://example.com/newsletter' })

    expect(http.post).toHaveBeenCalledWith('auth/confirm-code', {
      code: '123456',
      email: 'jane@example.com',
      team: 'cafe',
      marketingConsent: true,
      locale: 'de',
      sourceUrl: 'https://example.com/newsletter',
    })
  })
})