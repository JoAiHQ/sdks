import type { CartItem, VolumePrice } from '@joai/core'

export type VolumeTierRange = {
  minQty: number
  maxQty: number | null
}

const isUsableVolumePrice = (price: VolumePrice) =>
  Number.isFinite(price.minQty) && price.minQty >= 1 && Number.isFinite(price.unitPrice) && price.unitPrice >= 0

/** Quantity tiers sorted ascending; invalid API rows are dropped. */
export const sortVolumePrices = (prices?: readonly VolumePrice[] | null): VolumePrice[] =>
  [...(prices ?? [])].filter(isUsableVolumePrice).sort((a, b) => a.minQty - b.minQty)

/** Highest quantity tier reached by `quantity`; null below the first tier. */
export const findVolumePrice = (prices: readonly VolumePrice[] | null | undefined, quantity: number): VolumePrice | null => {
  const sorted = sortVolumePrices(prices)
  for (let index = sorted.length - 1; index >= 0; index -= 1) {
    if (quantity >= sorted[index].minQty) return sorted[index]
  }
  return null
}

/** Unit price after the quantity discount, falling back to the base price. */
export const volumeUnitPrice = (
  basePrice: number | null | undefined,
  prices: readonly VolumePrice[] | null | undefined,
  quantity: number
): number | undefined => findVolumePrice(prices, quantity)?.unitPrice ?? basePrice ?? undefined

/** Rounded discount percentage for the active tier, 0 when there is none. */
export const volumeSavingPercent = (
  basePrice: number | null | undefined,
  prices: readonly VolumePrice[] | null | undefined,
  quantity: number
): number => {
  const unitPrice = volumeUnitPrice(basePrice, prices, quantity)
  if (!basePrice || unitPrice === undefined || unitPrice >= basePrice) return 0
  return Math.round((1 - unitPrice / basePrice) * 100)
}

/** Lowest price a product can reach through its quantity tiers. */
export const lowestVolumePrice = (basePrice: number | null | undefined, prices?: readonly VolumePrice[] | null): number | undefined => {
  const sorted = sortVolumePrices(prices)
  if (!sorted.length) return basePrice ?? undefined
  const lowest = Math.min(...sorted.map((price) => price.unitPrice))
  return basePrice == null ? lowest : Math.min(basePrice, lowest)
}

/** Minimum/maximum quantity covered by the tier at `index`; maxQty null means open-ended. */
export const volumeTierRange = (prices: readonly VolumePrice[] | null | undefined, index: number): VolumeTierRange | null => {
  const sorted = sortVolumePrices(prices)
  const tier = sorted[index]
  if (!tier) return null
  return { minQty: tier.minQty, maxQty: sorted[index + 1] ? sorted[index + 1].minQty - 1 : null }
}

/** Price of the cart line's variation before any quantity discount. */
export const cartItemBasePrice = (item: Pick<CartItem, 'id' | 'price' | 'product'>): number =>
  item.product?.variations?.find((variation) => variation.id === item.id)?.price ?? item.price

/**
 * Unit price for a cart line, using the tiers saved on its product snapshot.
 * Lines without tier data keep the price they were added with.
 */
export const cartItemUnitPrice = (item: Pick<CartItem, 'id' | 'quantity' | 'price' | 'product'>): number =>
  findVolumePrice(item.product?.volumePrices, item.quantity)?.unitPrice ?? cartItemBasePrice(item)
