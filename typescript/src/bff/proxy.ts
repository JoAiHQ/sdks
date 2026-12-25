import { resolveRequestOrigin } from './origin.ts'
import type { BffSessionCodec } from './session.ts'

export type BffProxyRoute = {
  method: string
  path: RegExp
}

export type BffProxyOptions = {
  apiBaseUrl: string
  fetcher?: typeof fetch
  forwardHeaders?: string[]
  routes: BffProxyRoute[]
  session: BffSessionCodec
}

const DEFAULT_HEADERS = ['accept', 'accept-language', 'content-type', 'x-team']

const sameOrigin = (request: Request): boolean => {
  const requestOrigin = request.headers.get('origin')
  return Boolean(requestOrigin) && requestOrigin === resolveRequestOrigin(request)
}

/**
 * Generic same-origin BFF proxy. Apps provide the route allowlist and a session codec.
 */
export const handleBffProxy = async (
  request: Request,
  path: string[],
  method: string,
  { apiBaseUrl, fetcher = fetch, forwardHeaders = DEFAULT_HEADERS, routes, session }: BffProxyOptions,
): Promise<Response> => {
  const normalized = path.join('/')

  if (path.includes('..') || !routes.some((route) => route.method === method && route.path.test(normalized))) {
    return new Response(null, { status: 404 })
  }

  if (method !== 'GET' && !sameOrigin(request)) return new Response(null, { status: 403 })

  const token = session.readToken(request)
  const headers = new Headers()

  for (const name of forwardHeaders) {
    const value = request.headers.get(name)
    if (value) headers.set(name, value)
  }
  if (token) headers.set('authorization', `Bearer ${token}`)

  const upstreamUrl = new URL(`${apiBaseUrl.replace(/\/$/, '')}/${normalized}`)
  upstreamUrl.search = new URL(request.url).search
  const body = ['GET', 'HEAD'].includes(method) ? undefined : await request.arrayBuffer()

  let response: Response
  try {
    response = await fetcher(upstreamUrl, {
      method,
      headers,
      body: body?.byteLength ? body : undefined,
      cache: 'no-store',
      redirect: 'manual',
    })
  } catch {
    return new Response(null, { status: 502 })
  }

  const responseHeaders = new Headers({ 'cache-control': 'no-store' })
  for (const name of ['content-type', 'etag', 'last-modified']) {
    const value = response.headers.get(name)
    if (value) responseHeaders.set(name, value)
  }

  if (response.status === 401 || normalized === 'v1/auth/logout') {
    for (const cookie of session.clearCookies()) responseHeaders.append('set-cookie', cookie)
  }

  return new Response(response.body, { status: response.status, headers: responseHeaders })
}
