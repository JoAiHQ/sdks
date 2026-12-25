import type { IAppResponse, JsonValue } from '@joai/core'

const MAX_ENTRIES = 1000

type CacheEntry = {
  data: IAppResponse<JsonValue>
  expiresAt: number
}

export class MemoryCache {
  private store = new Map<string, CacheEntry>()

  get(key: string) {
    const entry = this.store.get(key)
    if (!entry) return undefined
    if (Date.now() > entry.expiresAt) {
      this.store.delete(key)
      return undefined
    }
    return entry.data
  }

  set(key: string, data: IAppResponse<JsonValue>, ttl: number) {
    this.store.set(key, { data, expiresAt: Date.now() + ttl })
    if (this.store.size > MAX_ENTRIES) this.prune()
  }

  clear() {
    this.store.clear()
  }

  bust(prefix: string) {
    for (const key of this.store.keys()) {
      if (key.startsWith(prefix) || key.startsWith(`/${prefix}`)) this.store.delete(key)
    }
  }

  private prune() {
    const now = Date.now()
    for (const [key, entry] of this.store) {
      if (now > entry.expiresAt) this.store.delete(key)
    }
    while (this.store.size > MAX_ENTRIES) {
      const oldest = this.store.keys().next().value
      if (oldest === undefined) break
      this.store.delete(oldest)
    }
  }
}
