import {
  createRecentlyViewedStorage,
  getRecentlyViewedSlugs,
  trackRecentlyViewed,
} from './recentlyViewed'

describe('recently viewed storage', () => {
  const store = new Map<string, string>()

  beforeEach(() => {
    store.clear()
    Object.defineProperty(global, 'localStorage', {
      configurable: true,
      value: {
        getItem: (key: string) => store.get(key) ?? null,
        setItem: (key: string, value: string) => store.set(key, value),
        removeItem: (key: string) => store.delete(key),
      },
    })
  })

  it('tracks newest first, moves duplicates forward, and caps length', () => {
    const storage = createRecentlyViewedStorage({ namespace: 'bakery', maxItems: 6 })

    storage.track('a')
    storage.track('b')
    storage.track('c')
    storage.track('a')
    expect(storage.getSlugs()).toEqual(['a', 'c', 'b'])

    for (const slug of ['d', 'e', 'f', 'g']) {
      storage.track(slug)
    }
    expect(storage.getSlugs()).toEqual(['g', 'f', 'e', 'd', 'a', 'c'])
  })

  it('defaults to a max of 12 items', () => {
    const storage = createRecentlyViewedStorage({ namespace: 'bakery' })
    for (let i = 1; i <= 15; i++) {
      storage.track(`p${i}`)
    }
    expect(storage.getSlugs()).toHaveLength(12)
    expect(storage.getSlugs()[0]).toBe('p15')
    expect(storage.getSlugs()[11]).toBe('p4')
  })

  it('scopes storage by namespace under joai:recently-viewed:*', () => {
    trackRecentlyViewed('shop-a', 'bread')
    trackRecentlyViewed('shop-b', 'cake')

    expect(getRecentlyViewedSlugs('shop-a')).toEqual(['bread'])
    expect(getRecentlyViewedSlugs('shop-b')).toEqual(['cake'])
    expect(store.get('joai:recently-viewed:shop-a')).toBe(JSON.stringify(['bread']))
    expect(store.get('joai:recently-viewed:shop-b')).toBe(JSON.stringify(['cake']))
  })

  it('ignores blank slugs and clears storage', () => {
    const storage = createRecentlyViewedStorage({ namespace: 'bakery' })
    storage.track('  ')
    storage.track('bread')
    expect(storage.getSlugs()).toEqual(['bread'])
    storage.clear()
    expect(storage.getSlugs()).toEqual([])
  })

  it('tolerates corrupt JSON and non-array payloads', () => {
    store.set('joai:recently-viewed:bakery', '{not-json')
    expect(getRecentlyViewedSlugs('bakery')).toEqual([])

    store.set('joai:recently-viewed:bakery', JSON.stringify({ slug: 'bread' }))
    expect(getRecentlyViewedSlugs('bakery')).toEqual([])

    store.set('joai:recently-viewed:bakery', JSON.stringify(['bread', 1, '', null, 'cake']))
    expect(getRecentlyViewedSlugs('bakery')).toEqual(['bread', 'cake'])
  })

  it('no-ops when localStorage is unavailable', () => {
    Object.defineProperty(global, 'localStorage', {
      configurable: true,
      value: undefined,
    })

    expect(() => trackRecentlyViewed('bakery', 'bread')).not.toThrow()
    expect(getRecentlyViewedSlugs('bakery')).toEqual([])
  })

  it('no-ops when localStorage throws (private mode / quota)', () => {
    Object.defineProperty(global, 'localStorage', {
      configurable: true,
      value: {
        getItem: () => {
          throw new Error('blocked')
        },
        setItem: () => {
          throw new Error('quota')
        },
        removeItem: () => {
          throw new Error('blocked')
        },
      },
    })

    const storage = createRecentlyViewedStorage({ namespace: 'bakery' })
    expect(() => storage.track('bread')).not.toThrow()
    expect(storage.getSlugs()).toEqual([])
    expect(() => storage.clear()).not.toThrow()
  })
})
