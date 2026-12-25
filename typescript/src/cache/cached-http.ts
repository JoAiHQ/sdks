import type { IAppResponse, IHttpService, IRequestOptions, JsonValue } from '@joai/core'
import { MemoryCache } from './memory-cache.ts'

type TtlMap = Record<string, number>
type CacheListener = (prefix: string) => void

const DEFAULT_TTL = 15_000
const DEFAULTS: TtlMap = {
  blueprints: 300_000,
  flows: 300_000,
  'billing/catalog': 300_000,
  skills: 300_000,
  sites: 300_000,
  stores: 30_000,
  contacts: 30_000,
  items: 30_000,
  goals: 30_000,
  memories: 30_000,
  reminders: 30_000,
  services: 30_000,
  documents: 30_000,
  media: 300_000,
  teams: 60_000,
  ingestions: 30_000,
  agents: 10_000,
  rooms: 10_000,
}

const RELATED_PREFIXES: Record<string, string[]> = {
  content: ['contents'],
  contents: ['content'],
  returns: ['orders'],
  orders: ['returns'],
}

type CacheStore = {
  cache: MemoryCache
  inflight: Map<string, Promise<IAppResponse<JsonValue>>>
  prefixVersions: Map<string, number>
  listeners: Set<CacheListener>
  version: number
}

// Shared across non-shared instances so a mutation anywhere still invalidates other clients.
const legacyPrefixVersions = new Map<string, number>()
const sharedStores = new Map<string, CacheStore>()

const createStore = (): CacheStore => ({
  cache: new MemoryCache(),
  inflight: new Map(),
  prefixVersions: new Map(),
  listeners: new Set(),
  version: 0,
})

const getSharedStore = (namespace: string): CacheStore => {
  const existing = sharedStores.get(namespace)
  if (existing) return existing
  const store = createStore()
  sharedStores.set(namespace, store)
  return store
}

function getTtl(url: string, ttlMap: TtlMap, defaultTtl: number): number {
  for (const [prefix, ttl] of Object.entries(ttlMap)) {
    if (url.startsWith(prefix) || url.startsWith(`/${prefix}`)) return ttl
  }
  return defaultTtl
}

function getUrlPrefix(url: string): string {
  const clean = url.startsWith('/') ? url.slice(1) : url
  const end = clean.search(/[/?]/)
  return end > 0 ? clean.slice(0, end) : clean
}

function getHeadersKey(options?: IRequestOptions): string {
  if (!options?.headers) return ''
  const entries = Object.entries(options.headers).sort(([a], [b]) => a.localeCompare(b))
  return `|${JSON.stringify(entries)}`
}

export class CachedHttpService implements IHttpService {
  readonly baseUrl: string
  readonly authToken: string | null
  private store: CacheStore
  private cache: MemoryCache
  private prefixVersions: Map<string, number>
  private ttlMap: TtlMap
  private defaultTtl: number

  constructor(
    private inner: IHttpService,
    overrides?: TtlMap,
    defaultTtl?: number,
    namespace?: string,
  ) {
    this.baseUrl = inner.baseUrl
    this.authToken = inner.authToken
    this.ttlMap = { ...DEFAULTS, ...overrides }
    this.defaultTtl = defaultTtl ?? DEFAULT_TTL
    this.store = namespace ? getSharedStore(namespace) : createStore()
    this.cache = this.store.cache
    this.prefixVersions = namespace ? this.store.prefixVersions : legacyPrefixVersions
  }

  get onNetworkError() {
    return this.inner.onNetworkError
  }
  set onNetworkError(fn: (error: Error) => void) {
    this.inner.onNetworkError = fn
  }

  get onUnauthorized() {
    return this.inner.onUnauthorized
  }
  set onUnauthorized(fn: (response: IAppResponse<JsonValue>) => void) {
    this.inner.onUnauthorized = fn
  }

  get onSuccessfulResponse() {
    return this.inner.onSuccessfulResponse
  }
  set onSuccessfulResponse(fn: (response: IAppResponse<JsonValue>) => void) {
    this.inner.onSuccessfulResponse = fn
  }

  get onMaintenanceMode() {
    return this.inner.onMaintenanceMode
  }
  set onMaintenanceMode(fn: (response: IAppResponse<JsonValue>) => void) {
    this.inner.onMaintenanceMode = fn
  }

  get onTooManyRequests() {
    return this.inner.onTooManyRequests
  }
  set onTooManyRequests(fn: (response: IAppResponse<JsonValue>) => void) {
    this.inner.onTooManyRequests = fn
  }

  clearCache() {
    this.store.version++
    this.cache.clear()
    this.store.inflight.clear()
  }

  subscribeCacheInvalidation(listener: CacheListener) {
    this.store.listeners.add(listener)
    return () => {
      this.store.listeners.delete(listener)
    }
  }

  async get<T>(url: string, options?: IRequestOptions): Promise<IAppResponse<T>> {
    if (options?.skipCache || options?.withCartToken) {
      return this.inner.get<T>(url, options)
    }

    const keyBase = `${url}${getHeadersKey(options)}`
    const version = this.prefixVersions.get(getUrlPrefix(url)) ?? 0
    const key = `${keyBase}#${version}`

    const cached = this.cache.get(key)
    if (cached !== undefined) return cached as IAppResponse<T>

    const canDedupe = !options?.signal
    const inflight = canDedupe ? this.store.inflight.get(key) : undefined
    if (inflight) return inflight as Promise<IAppResponse<T>>

    this.cache.bust(`${keyBase}#`)

    const storeVersion = this.store.version
    const request = this.inner.get<T>(url, options).then((response) => {
      if (response.ok && storeVersion === this.store.version) {
        this.cache.set(key, response as IAppResponse<JsonValue>, getTtl(url, this.ttlMap, this.defaultTtl))
      }
      return response
    })

    if (!canDedupe) return request

    const tracked = request as Promise<IAppResponse<JsonValue>>
    this.store.inflight.set(key, tracked)
    const settle = () => {
      if (this.store.inflight.get(key) === tracked) this.store.inflight.delete(key)
    }
    request.then(settle, settle)
    return request
  }

  async post<T>(url: string, data?: JsonValue | FormData, options?: IRequestOptions): Promise<IAppResponse<T>> {
    return this.mutate(getUrlPrefix(url), () => this.inner.post<T>(url, data, options))
  }

  async put<T>(url: string, data?: JsonValue | FormData, options?: IRequestOptions): Promise<IAppResponse<T>> {
    return this.mutate(getUrlPrefix(url), () => this.inner.put<T>(url, data, options))
  }

  async patch<T>(url: string, data?: JsonValue | FormData, options?: IRequestOptions): Promise<IAppResponse<T>> {
    return this.mutate(getUrlPrefix(url), () => this.inner.patch<T>(url, data, options))
  }

  async delete<T>(url: string, options?: IRequestOptions): Promise<IAppResponse<T>> {
    return this.mutate(getUrlPrefix(url), () => this.inner.delete<T>(url, options))
  }

  async download<T = Blob>(url: string, data?: any, options?: IRequestOptions): Promise<IAppResponse<T>> {
    return this.inner.download<T>(url, data, options)
  }

  private async mutate<T>(prefix: string, request: () => Promise<IAppResponse<T>>): Promise<IAppResponse<T>> {
    this.bust(prefix, false)
    try {
      return await request()
    } finally {
      this.bust(prefix)
    }
  }

  private bust(prefix: string, notify = true): void {
    this.store.version++
    this.cache.bust(prefix)
    this.prefixVersions.set(prefix, (this.prefixVersions.get(prefix) ?? 0) + 1)

    const relatedPrefixes = RELATED_PREFIXES[prefix] ?? []
    for (const relatedPrefix of relatedPrefixes) {
      this.cache.bust(relatedPrefix)
      this.prefixVersions.set(relatedPrefix, (this.prefixVersions.get(relatedPrefix) ?? 0) + 1)
    }

    if (!notify) return
    for (const listener of this.store.listeners) {
      listener(prefix)
      for (const relatedPrefix of relatedPrefixes) listener(relatedPrefix)
    }
  }
}
