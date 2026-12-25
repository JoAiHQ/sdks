export type RecentlyViewedStorageOptions = {
  /** Team slug or shop id — scopes storage per storefront. */
  namespace: string
  maxItems?: number
}

export type RecentlyViewedStorage = {
  track: (slug: string) => void
  getSlugs: () => string[]
  clear: () => void
}

const DEFAULT_MAX_ITEMS = 12

const storageKey = (namespace: string) => `joai:recently-viewed:${namespace}`

const safeGet = (key: string): string | null => {
  if (typeof localStorage === 'undefined') return null
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}

const safeSet = (key: string, value: string): void => {
  if (typeof localStorage === 'undefined') return
  try {
    localStorage.setItem(key, value)
  } catch {
    // Ignore storage failures in private browsing or quota errors.
  }
}

const safeRemove = (key: string): void => {
  if (typeof localStorage === 'undefined') return
  try {
    localStorage.removeItem(key)
  } catch {
    // Ignore storage failures in private browsing.
  }
}

const parseSlugs = (raw: string | null): string[] => {
  if (!raw) return []
  try {
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    return parsed.filter((item): item is string => typeof item === 'string' && item.length > 0)
  } catch {
    return []
  }
}

/**
 * Persist recently viewed product slugs in localStorage (no PII).
 * Newest first; duplicates move to the front; capped by maxItems.
 */
export function createRecentlyViewedStorage(
  options: RecentlyViewedStorageOptions,
): RecentlyViewedStorage {
  const key = storageKey(options.namespace)
  const maxItems = options.maxItems ?? DEFAULT_MAX_ITEMS

  return {
    track(slug: string) {
      const normalized = slug.trim()
      if (!normalized) return
      const updated = [normalized, ...parseSlugs(safeGet(key)).filter((item) => item !== normalized)].slice(
        0,
        maxItems,
      )
      safeSet(key, JSON.stringify(updated))
    },
    getSlugs() {
      return parseSlugs(safeGet(key))
    },
    clear() {
      safeRemove(key)
    },
  }
}

export function trackRecentlyViewed(namespace: string, slug: string, maxItems?: number): void {
  createRecentlyViewedStorage({ namespace, maxItems }).track(slug)
}

export function getRecentlyViewedSlugs(namespace: string): string[] {
  return createRecentlyViewedStorage({ namespace }).getSlugs()
}
