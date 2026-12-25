import type { FulfillmentMethod, HashidInput } from '@joai/core'

export type GuestOrderAccess = {
  orderId: string
  accessToken: string | null
}

export type GuestCheckoutDraft<TCart = unknown> = {
  cart: TCart
  fulfillmentMethod: FulfillmentMethod
  shippingRateId: HashidInput | null
  fulfillmentLocationId: string | null
  couponCode?: string | null
  /** Pickup appointment start (ISO-8601), required for pickup confirm. */
  scheduledAt?: string | null
  /** Bookable service slug when the shop has more than one. */
  serviceSlug?: string | null
}

export type GuestCommerceStorageOptions = {
  namespace: string
  maxOrders?: number
}

const orderAccessPrefix = 'joai:order-access:'
const checkoutKey = (namespace: string) => `joai:guest-checkout:${namespace}`
const ordersKey = (namespace: string) => `joai:guest-orders:${namespace}`
const orderAccessKey = (namespace: string, orderId: string) =>
  `${orderAccessPrefix}${namespace}:${orderId}`
const pendingOrderReturnKey = (namespace: string) => `joai:guest-pending-order-return:${namespace}`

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

const parseGuestOrderAccess = (entry: unknown): GuestOrderAccess | null => {
  if (!entry || typeof entry !== 'object') return null

  const record = entry as { orderId?: unknown; accessToken?: unknown }
  if (typeof record.orderId !== 'string') return null
  if (record.accessToken !== null && typeof record.accessToken !== 'string') return null

  return { orderId: record.orderId, accessToken: record.accessToken ?? null }
}

const readOrderList = (namespace: string): GuestOrderAccess[] => {
  try {
    const saved = JSON.parse(safeGet(ordersKey(namespace)) || '[]')
    if (!Array.isArray(saved)) return []

    return saved
      .map(parseGuestOrderAccess)
      .filter((entry): entry is GuestOrderAccess => entry !== null)
  } catch {
    return []
  }
}

export function buildGuestOrderReturnUrl(
  ordersPageUrl: string,
  orderId: string,
  accessToken: string,
): string {
  try {
    const url = new URL(ordersPageUrl)
    if (url.protocol !== 'http:' && url.protocol !== 'https:') {
      return ordersPageUrl
    }
    url.searchParams.set('order', orderId)
    url.searchParams.set('orderAccessToken', accessToken)
    return url.toString()
  } catch {
    return ordersPageUrl
  }
}

export function readGuestOrderReturnAccess(
  search: string | URLSearchParams,
): GuestOrderAccess | null {
  const query = typeof search === 'string' ? new URLSearchParams(search) : search
  const orderId = query.get('order')
  const accessToken = query.get('orderAccessToken')
  if (!orderId || !accessToken) {
    return null
  }
  return { orderId, accessToken }
}

export function stripGuestOrderReturnToken(
  pathname: string,
  search: string | URLSearchParams,
): string {
  const query = new URLSearchParams(typeof search === 'string' ? search : search.toString())
  query.delete('orderAccessToken')
  const next = query.toString()
  return `${pathname}${next ? `?${next}` : ''}`
}

const absoluteOrdersPageUrl = (ordersPage: string): string => {
  if (/^https?:\/\//i.test(ordersPage)) {
    return ordersPage
  }
  const origin = typeof window !== 'undefined' ? window.location.origin : 'http://localhost'
  return new URL(ordersPage, origin).toString()
}

export type GuestCommerceStorage = ReturnType<typeof createGuestCommerceStorage>

export function createGuestCommerceStorage(options: GuestCommerceStorageOptions) {
  const maxOrders = options.maxOrders ?? 10

  const storage = {
    saveCheckoutDraft<TCart>(draft: GuestCheckoutDraft<TCart>): void {
      safeSet(checkoutKey(options.namespace), JSON.stringify(draft))
    },

    readCheckoutDraft<TCart>(fallback: GuestCheckoutDraft<TCart>): GuestCheckoutDraft<TCart> {
      try {
        const saved = JSON.parse(safeGet(checkoutKey(options.namespace)) || '') as Partial<GuestCheckoutDraft<TCart>>

        return {
          ...fallback,
          ...saved,
          cart: Array.isArray(saved.cart) ? saved.cart : fallback.cart,
        }
      } catch {
        return fallback
      }
    },

    saveOrderAccess({ orderId, accessToken }: GuestOrderAccess): void {
      const key = orderAccessKey(options.namespace, orderId)
      // Never overwrite a known token with null (idempotent replay / network retry).
      const resolvedToken = accessToken || safeGet(key)
      if (resolvedToken) {
        safeSet(key, resolvedToken)
      }

      const orders = readOrderList(options.namespace).filter((entry) => entry.orderId !== orderId)
      orders.unshift({ orderId, accessToken: resolvedToken })
      const kept = orders.slice(0, maxOrders)
      for (const dropped of orders.slice(maxOrders)) {
        safeRemove(orderAccessKey(options.namespace, dropped.orderId))
      }

      safeSet(ordersKey(options.namespace), JSON.stringify(kept))
    },

    readOrderAccess(orderId: string): string | null {
      return safeGet(orderAccessKey(options.namespace, orderId))
    },

    listOrderAccess(): GuestOrderAccess[] {
      return readOrderList(options.namespace).map((entry) => ({
        orderId: entry.orderId,
        accessToken: entry.accessToken || safeGet(orderAccessKey(options.namespace, entry.orderId)),
      }))
    },

    /** Remember the order being paid so a gateway return without `?order=` can reopen it. */
    savePendingOrderReturn(orderId: string): void {
      safeSet(pendingOrderReturnKey(options.namespace), orderId)
    },

    readPendingOrderReturn(): string | null {
      return safeGet(pendingOrderReturnKey(options.namespace))
    },

    clearPendingOrderReturn(): void {
      safeRemove(pendingOrderReturnKey(options.namespace))
    },

    /** Absolute shop URL from a path or full URL (e.g. orders page). */
    shopUrl(ordersPage: string): string {
      return absoluteOrdersPageUrl(ordersPage)
    },

    /** Thank-you → shop handoff URL with capability token query params. */
    orderReturnUrl(ordersPage: string, orderId: string, accessToken: string): string {
      return buildGuestOrderReturnUrl(absoluteOrdersPageUrl(ordersPage), orderId, accessToken)
    },

    /** Persist `order` + `orderAccessToken` from the shop handoff query, then strip the token. */
    claimOrderReturn(): GuestOrderAccess | null {
      if (typeof window === 'undefined') {
        return null
      }

      const access = readGuestOrderReturnAccess(window.location.search)
      if (!access?.accessToken) {
        return null
      }

      storage.saveOrderAccess(access)
      window.history.replaceState(
        {},
        '',
        stripGuestOrderReturnToken(window.location.pathname, window.location.search),
      )
      return access
    },
  }

  return storage
}
