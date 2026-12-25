import { createCipheriv, createDecipheriv, randomBytes } from 'node:crypto'

export type BffSessionCookieOptions = {
  cookieName: string
  markerCookieName?: string
  maxAge: number
  path: string
  sameSite: 'lax' | 'strict' | 'none'
  secure: boolean
  secret: string
}

export type BffSessionCookie = {
  httpOnly: boolean
  maxAge: number
  path: string
  sameSite: 'lax' | 'strict' | 'none'
  secure: boolean
}

export type BffSessionCodec = {
  readonly cookieName: string
  readonly cookieOptions: BffSessionCookie
  readonly markerCookieName?: string
  readonly markerCookieOptions?: BffSessionCookie
  clearCookies(): string[]
  readToken(request: Request): string | null
  seal(token: string): string
  setMarkerCookie(): string | null
  setSessionCookie(token: string): string
  unseal(value: string | undefined): string | null
}

const serialize = (
  name: string,
  value: string,
  options: Required<Pick<BffSessionCookieOptions, 'maxAge' | 'path' | 'sameSite' | 'secure'>>,
  httpOnly: boolean,
): string =>
  [
    `${name}=${encodeURIComponent(value)}`,
    `Path=${options.path}`,
    `Max-Age=${options.maxAge}`,
    `SameSite=${options.sameSite}`,
    options.secure ? 'Secure' : null,
    httpOnly ? 'HttpOnly' : null,
  ]
    .filter(Boolean)
    .join('; ')

const readCookie = (request: Request, name: string): string | undefined => {
  const cookie = request.headers.get('cookie')
  if (!cookie) return undefined

  for (const part of cookie.split(';')) {
    const [key, ...value] = part.trim().split('=')
    if (key === name) return decodeURIComponent(value.join('='))
  }

  return undefined
}

export const createBffSessionCodec = ({
  cookieName,
  markerCookieName,
  maxAge,
  path,
  sameSite,
  secure,
  secret,
}: BffSessionCookieOptions): BffSessionCodec => {
  const key = Buffer.from(secret, 'base64')
  if (key.length !== 32) throw new Error('BFF session secret must be a base64-encoded 32-byte key')

  const options = { maxAge, path, sameSite, secure }

  const seal = (token: string): string => {
    const iv = randomBytes(12)
    const cipher = createCipheriv('aes-256-gcm', key, iv)
    const encrypted = Buffer.concat([cipher.update(token, 'utf8'), cipher.final()])
    return Buffer.concat([iv, cipher.getAuthTag(), encrypted]).toString('base64url')
  }

  const unseal = (value: string | undefined): string | null => {
    if (!value) return null

    try {
      const payload = Buffer.from(value, 'base64url')
      if (payload.length <= 28) return null

      const decipher = createDecipheriv('aes-256-gcm', key, payload.subarray(0, 12))
      decipher.setAuthTag(payload.subarray(12, 28))
      return Buffer.concat([decipher.update(payload.subarray(28)), decipher.final()]).toString('utf8')
    } catch {
      return null
    }
  }

  const clearSession = serialize(cookieName, '', { ...options, maxAge: 0 }, true)
  const clearMarker = markerCookieName ? serialize(markerCookieName, '', { ...options, maxAge: 0 }, false) : null

  return {
    cookieName,
    cookieOptions: { ...options, httpOnly: true },
    markerCookieName,
    markerCookieOptions: markerCookieName ? { ...options, httpOnly: false } : undefined,
    clearCookies: () => [clearSession, clearMarker].filter((value): value is string => Boolean(value)),
    readToken: (request) => unseal(readCookie(request, cookieName)),
    seal,
    setMarkerCookie: () => (markerCookieName ? serialize(markerCookieName, '1', options, false) : null),
    setSessionCookie: (token) => serialize(cookieName, seal(token), options, true),
    unseal,
  }
}
