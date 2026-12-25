import type { FulfillmentLocation, HashidInput, IHttpService, ShippingRate, ShippingZone } from '@joai/core'

export type ShippingZoneInput = {
  name: string
  countries: string[]
  postalCodeRules?: string[] | null
  active?: boolean
  position?: number
}

export type ShippingRateInput = {
  name: string
  price: number
  freeShippingThreshold?: number | null
  minOrderValue?: number | null
  maxOrderValue?: number | null
  minWeight?: number | null
  maxWeight?: number | null
  estimatedMinDays?: number | null
  estimatedMaxDays?: number | null
  active?: boolean
  position?: number
}

export type FulfillmentLocationInput = {
  name: string
  addressId?: string | null
  instructions?: string | null
  active?: boolean
}

export class ShippingResource {
  constructor(private readonly http: IHttpService) {}

  zones(team: string) {
    return this.http.get<ShippingZone[]>(`teams/${team}/shipping-zones`)
  }

  createZone(team: string, data: ShippingZoneInput) {
    return this.http.post<ShippingZone>(`teams/${team}/shipping-zones`, data)
  }

  updateZone(team: string, zoneId: HashidInput, data: ShippingZoneInput) {
    return this.http.patch<ShippingZone>(`teams/${team}/shipping-zones/${zoneId}`, data)
  }

  deleteZone(team: string, zoneId: HashidInput) {
    return this.http.delete<void>(`teams/${team}/shipping-zones/${zoneId}`)
  }

  createRate(team: string, zoneId: HashidInput, data: ShippingRateInput) {
    return this.http.post<ShippingRate>(`teams/${team}/shipping-zones/${zoneId}/rates`, data)
  }

  updateRate(team: string, zoneId: HashidInput, rateId: HashidInput, data: ShippingRateInput) {
    return this.http.patch<ShippingRate>(`teams/${team}/shipping-zones/${zoneId}/rates/${rateId}`, data)
  }

  deleteRate(team: string, zoneId: HashidInput, rateId: HashidInput) {
    return this.http.delete<void>(`teams/${team}/shipping-zones/${zoneId}/rates/${rateId}`)
  }

  locations(team: string) {
    return this.http.get<FulfillmentLocation[]>(`teams/${team}/fulfillment-locations`)
  }

  createLocation(team: string, data: FulfillmentLocationInput) {
    return this.http.post<FulfillmentLocation>(`teams/${team}/fulfillment-locations`, data)
  }

  updateLocation(team: string, locationId: string, data: FulfillmentLocationInput) {
    return this.http.patch<FulfillmentLocation>(`teams/${team}/fulfillment-locations/${locationId}`, data)
  }

  deleteLocation(team: string, locationId: string) {
    return this.http.delete<void>(`teams/${team}/fulfillment-locations/${locationId}`)
  }
}
