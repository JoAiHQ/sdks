export type CreateBffFetchOptions = {
  apiBaseUrl: string
  basePath: string
}

/**
 * Creates a fetch wrapper that rewrites the public API to a same-origin BFF path.
 * The BFF is responsible for attaching credentials; browser code never holds the bearer.
 */
export const createBffFetch = ({ apiBaseUrl, basePath }: CreateBffFetchOptions): typeof fetch => {
  const apiOrigin = new URL(apiBaseUrl).origin

  return (input, init) => {
    if (typeof window === 'undefined') return fetch(input, init)

    const url = new URL(input instanceof Request ? input.url : input.toString())
    if (url.origin !== apiOrigin || !url.pathname.startsWith('/v1/')) {
      return fetch(input, init)
    }

    const target = new URL(`${basePath}${url.pathname}${url.search}`, window.location.origin)
    const request = input instanceof Request
      ? new Request(target, input)
      : target

    return fetch(request, { ...init, credentials: 'same-origin' })
  }
}
