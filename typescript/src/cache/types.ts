export interface CacheConfig {
  enabled?: boolean
  /** Share the cache across client instances with the same auth/team/env namespace. */
  shared?: boolean
  defaultTtl?: number
  overrides?: Record<string, number>
}
