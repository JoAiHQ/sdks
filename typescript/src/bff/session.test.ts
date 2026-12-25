import { createBffSessionCodec } from './session.ts'

const secret = Buffer.alloc(32, 7).toString('base64')

describe('createBffSessionCodec', () => {
  it('seals and reads a session token from a request cookie', () => {
    const session = createBffSessionCodec({
      secret,
      cookieName: 'joai_session',
      markerCookieName: 'joai_marker',
      maxAge: 3600,
      path: '/',
      sameSite: 'lax',
      secure: true,
    })
    const token = 'shopper-token'
    const cookie = session.setSessionCookie(token)

    expect(cookie).toContain('HttpOnly')
    expect(cookie).not.toContain(token)
    expect(session.readToken(new Request('https://app.example', { headers: { cookie } }))).toBe(token)
    expect(session.setMarkerCookie()).toContain('joai_marker=1')
    expect(session.clearCookies()).toHaveLength(2)
  })

  it('rejects a malformed cookie', () => {
    const session = createBffSessionCodec({
      secret,
      cookieName: 'joai_session',
      maxAge: 3600,
      path: '/',
      sameSite: 'lax',
      secure: true,
    })

    expect(session.readToken(new Request('https://app.example', { headers: { cookie: 'joai_session=nope' } }))).toBeNull()
  })
})
