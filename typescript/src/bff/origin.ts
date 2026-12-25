const firstHeaderValue = (request: Request, name: string): string | null => {
  const value = request.headers?.get(name)
  return value?.split(',')[0]?.trim() || null
}

/**
 * Resolve the public request origin, preferring proxy headers over the internal
 * URL the server sees behind nginx/Cloudflare.
 */
export const resolveRequestOrigin = (request: Request): string => {
  const url = new URL(request.url)
  const host = firstHeaderValue(request, 'x-forwarded-host') ?? firstHeaderValue(request, 'host')
  if (!host) return url.origin

  const protocol = firstHeaderValue(request, 'x-forwarded-proto') ?? url.protocol.replace(':', '')
  return `${protocol}://${host}`
}
