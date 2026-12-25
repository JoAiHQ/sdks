import type { IHttpService } from '@joai/core'
import { BatchesResource } from './batches.ts'
import { CheckoutResource } from './checkout.ts'
import { FulfillmentsResource } from './fulfillments.ts'
import { ReturnsResource } from './returns.ts'
import { ShippingResource } from './shipping.ts'
import { TaxClassesResource } from './taxClasses.ts'

export { BatchesResource } from './batches.ts'
export type { BundleContentInput, ProductBatchFilters, ProductBatchInput } from './batches.ts'
export { CheckoutResource } from './checkout.ts'
export { FulfillmentsResource } from './fulfillments.ts'
export type { FulfillmentLineInput, FulfillmentUpdateInput } from './fulfillments.ts'
export { ReturnsResource } from './returns.ts'
export { ShippingResource } from './shipping.ts'
export type { FulfillmentLocationInput, ShippingRateInput, ShippingZoneInput } from './shipping.ts'
export { TaxClassesResource } from './taxClasses.ts'
export type { TaxClassInput } from './taxClasses.ts'
export { createGuestCommerceStorage, buildGuestOrderReturnUrl, readGuestOrderReturnAccess, stripGuestOrderReturnToken } from './guest.ts'
export type { GuestCheckoutDraft, GuestCommerceStorage, GuestCommerceStorageOptions, GuestOrderAccess } from './guest.ts'
export {
  createRecentlyViewedStorage,
  getRecentlyViewedSlugs,
  trackRecentlyViewed,
} from './recentlyViewed.ts'
export type { RecentlyViewedStorage, RecentlyViewedStorageOptions } from './recentlyViewed.ts'
export type { GuestBuyer, PlaceCheckoutOrderRequest } from './checkout.ts'
export {
  GuestCheckoutError,
  assertGuestCheckoutReady,
  assertGuestPickupSlotReady,
  buildGuestCheckoutSnapshotRequest,
  createEmptyGuestCheckoutState,
  createGuestCheckoutSnapshot,
  isGuestCheckoutError,
  placeGuestCheckoutOrder,
  toGuestCheckoutDraft,
} from './guestCheckout.ts'
export type {
  CreateEmptyGuestCheckoutOptions,
  GuestCheckoutCartItem,
  GuestCheckoutClient,
  GuestCheckoutErrorCode,
  GuestCheckoutSnapshotResult,
  GuestCheckoutState,
  PlaceGuestCheckoutOrderResult,
} from './guestCheckout.ts'
export {
  GuestCouponError,
  guestCartAmounts,
  guestCouponMessageFromErrors,
  isGuestCouponError,
  revalidateGuestCoupon,
  validateGuestCoupon,
} from './guestCoupon.ts'
export type {
  GuestCartAmounts,
  GuestCouponClient,
  GuestCouponErrorCode,
  GuestCouponPreview,
  RevalidateGuestCouponResult,
} from './guestCoupon.ts'
export { formatPickupSlotLabel } from './pickupSlotLabel.ts'
export {
  cartItemBasePrice,
  cartItemUnitPrice,
  findVolumePrice,
  lowestVolumePrice,
  sortVolumePrices,
  volumeSavingPercent,
  volumeTierRange,
  volumeUnitPrice,
} from './volumePricing.ts'
export type { VolumeTierRange } from './volumePricing.ts'

export class CommerceResource {
  readonly checkout: CheckoutResource
  readonly shipping: ShippingResource
  readonly taxClasses: TaxClassesResource
  readonly fulfillments: FulfillmentsResource
  readonly returns: ReturnsResource
  readonly batches: BatchesResource

  constructor(http: IHttpService) {
    this.checkout = new CheckoutResource(http)
    this.shipping = new ShippingResource(http)
    this.taxClasses = new TaxClassesResource(http)
    this.fulfillments = new FulfillmentsResource(http)
    this.returns = new ReturnsResource(http)
    this.batches = new BatchesResource(http)
  }
}
