import type { CartItem, Product } from '@joai/core'
import {
  cartItemBasePrice,
  cartItemUnitPrice,
  findVolumePrice,
  lowestVolumePrice,
  sortVolumePrices,
  volumeSavingPercent,
  volumeTierRange,
  volumeUnitPrice,
} from './volumePricing'

const tiers = [
  { id: 2, minQty: 10, unitPrice: 800 },
  { id: 1, minQty: 5, unitPrice: 1000 },
]

const cartItem = (overrides: Partial<CartItem> = {}): CartItem =>
  ({
    id: 'v1',
    name: { de: 'Test' },
    price: 1200,
    quantity: 1,
    type: 'product',
    sku: null,
    badge: null,
    media: [],
    ...overrides,
  } as CartItem)

const product = (volumePrices = tiers): Product =>
  ({
    slug: 'test',
    name: { de: 'Test' },
    volumePrices,
    variations: [{ id: 'v1', name: { de: 'Test' }, price: 1200 }],
  } as unknown as Product)

describe('sortVolumePrices', () => {
  it('sorts by minimum quantity without mutating the input', () => {
    const input = [...tiers]
    expect(sortVolumePrices(input).map((price) => price.minQty)).toEqual([5, 10])
    expect(input.map((price) => price.minQty)).toEqual([10, 5])
  })

  it('drops invalid tiers and handles missing data', () => {
    expect(
      sortVolumePrices([
        { id: 1, minQty: 0, unitPrice: 100 },
        { id: 2, minQty: -1, unitPrice: 100 },
        { id: 3, minQty: 5, unitPrice: -1 },
        { id: 4, minQty: Number.NaN, unitPrice: 100 },
        { id: 5, minQty: 5, unitPrice: Number.NaN },
        { id: 6, minQty: 5, unitPrice: 1000 },
      ])
    ).toEqual([{ id: 6, minQty: 5, unitPrice: 1000 }])
    expect(sortVolumePrices(null)).toEqual([])
    expect(sortVolumePrices(undefined)).toEqual([])
  })
})

describe('findVolumePrice', () => {
  it('applies the highest reached tier from unsorted input', () => {
    expect(findVolumePrice(tiers, 1)).toBeNull()
    expect(findVolumePrice(tiers, 4)).toBeNull()
    expect(findVolumePrice(tiers, 5)?.unitPrice).toBe(1000)
    expect(findVolumePrice(tiers, 9)?.unitPrice).toBe(1000)
    expect(findVolumePrice(tiers, 10)?.unitPrice).toBe(800)
    expect(findVolumePrice(tiers, 100)?.unitPrice).toBe(800)
  })

  it('returns no tier for empty, zero or negative quantities', () => {
    expect(findVolumePrice([], 10)).toBeNull()
    expect(findVolumePrice(undefined, 10)).toBeNull()
    expect(findVolumePrice(tiers, 0)).toBeNull()
    expect(findVolumePrice(tiers, -5)).toBeNull()
  })
})

describe('volumeUnitPrice', () => {
  it('falls back to the base price below the first tier', () => {
    expect(volumeUnitPrice(1200, tiers, 1)).toBe(1200)
    expect(volumeUnitPrice(1200, [], 1)).toBe(1200)
    expect(volumeUnitPrice(1200, tiers, 5)).toBe(1000)
    expect(volumeUnitPrice(1200, tiers, 10)).toBe(800)
  })

  it('uses the tier price even without a base price', () => {
    expect(volumeUnitPrice(undefined, tiers, 5)).toBe(1000)
    expect(volumeUnitPrice(null, tiers, 5)).toBe(1000)
    expect(volumeUnitPrice(undefined, tiers, 1)).toBeUndefined()
    expect(volumeUnitPrice(undefined, null, 1)).toBeUndefined()
  })
})

describe('volumeSavingPercent', () => {
  it('computes the rounded discount per reached tier', () => {
    expect(volumeSavingPercent(1200, tiers, 1)).toBe(0)
    expect(volumeSavingPercent(1200, tiers, 5)).toBe(17)
    expect(volumeSavingPercent(1200, tiers, 10)).toBe(33)
  })

  it('never reports a discount without a saving', () => {
    expect(volumeSavingPercent(1200, [{ id: 1, minQty: 5, unitPrice: 1200 }], 5)).toBe(0)
    expect(volumeSavingPercent(1200, [{ id: 1, minQty: 5, unitPrice: 1500 }], 5)).toBe(0)
    expect(volumeSavingPercent(0, tiers, 5)).toBe(0)
    expect(volumeSavingPercent(undefined, tiers, 5)).toBe(0)
    expect(volumeSavingPercent(1200, [], 5)).toBe(0)
  })
})

describe('lowestVolumePrice', () => {
  it('returns the cheapest reachable tier, never above the base price', () => {
    expect(lowestVolumePrice(1200, tiers)).toBe(800)
    expect(lowestVolumePrice(900, tiers)).toBe(800)
    expect(lowestVolumePrice(700, tiers)).toBe(700)
  })

  it('handles products without tiers or base price', () => {
    expect(lowestVolumePrice(1200, [])).toBe(1200)
    expect(lowestVolumePrice(1200, null)).toBe(1200)
    expect(lowestVolumePrice(undefined, tiers)).toBe(800)
    expect(lowestVolumePrice(null, [])).toBeUndefined()
  })
})

describe('volumeTierRange', () => {
  it('closes ranges at the next tier and keeps the last one open-ended', () => {
    expect(volumeTierRange(tiers, 0)).toEqual({ minQty: 5, maxQty: 9 })
    expect(volumeTierRange(tiers, 1)).toEqual({ minQty: 10, maxQty: null })
  })

  it('returns null for indexes outside the sorted tiers', () => {
    expect(volumeTierRange(tiers, -1)).toBeNull()
    expect(volumeTierRange(tiers, 2)).toBeNull()
    expect(volumeTierRange([], 0)).toBeNull()
  })
})

describe('cartItemUnitPrice', () => {
  it('re-prices a line from the saved tier snapshot', () => {
    expect(cartItemUnitPrice(cartItem({ product: product(), quantity: 1 }))).toBe(1200)
    expect(cartItemUnitPrice(cartItem({ product: product(), quantity: 5 }))).toBe(1000)
    expect(cartItemUnitPrice(cartItem({ product: product(), quantity: 10 }))).toBe(800)
  })

  it('keeps the line price when the snapshot has no tiers', () => {
    expect(cartItemUnitPrice(cartItem({ product: product([]), quantity: 10 }))).toBe(1200)
    expect(cartItemUnitPrice(cartItem({ product: null, price: 700, quantity: 10 }))).toBe(700)
    expect(cartItemUnitPrice(cartItem({ quantity: 10 }))).toBe(1200)
  })

  it('prefers the variation price over the line price', () => {
    const snapshot = {
      ...product(),
      variations: [{ id: 'v1', name: { de: 'Test' }, price: 1500 }],
    } as unknown as Product
    expect(cartItemUnitPrice(cartItem({ product: snapshot, price: 1200, quantity: 1 }))).toBe(1500)
    expect(cartItemBasePrice(cartItem({ product: snapshot, price: 1200 }))).toBe(1500)
  })

  it('reports the undiscounted line price for strikethrough display', () => {
    expect(cartItemBasePrice(cartItem({ product: product(), price: 999 }))).toBe(1200)
    expect(cartItemBasePrice(cartItem({ product: null, price: 999 }))).toBe(999)
  })
})
