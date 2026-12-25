import type { Address, AddressCreatePayload, AddressType, AddressUpdatePayload, IAppResponse, IHttpService } from '@joai/core'

type AddressQuery = {
  contact?: string
  team?: string
  type?: AddressType
}

export class AddressesResource {
  constructor(private readonly http: IHttpService) {}

  list(params?: AddressQuery) {
    return this.http.get<Address[]>(`addresses${query(params)}`)
  }

  get(params?: Omit<AddressQuery, 'type'>) {
    return this.list({ ...params, type: 'billing' }).then((response) => ({
      ...response,
      data: response.ok ? response.data[0] ?? null : null,
    })) as Promise<IAppResponse<Address | null>>
  }

  create(data: AddressCreatePayload) {
    return this.http.post<Address>('addresses', data)
  }

  update(id: string, data: AddressUpdatePayload) {
    return this.http.patch<Address>(`addresses/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`addresses/${id}`)
  }
}

const query = (params?: AddressQuery) => {
  const search = new URLSearchParams()
  if (params?.contact) search.set('contact', params.contact)
  if (params?.team) search.set('team', params.team)
  if (params?.type) search.set('type', params.type)
  const value = search.toString()
  return value ? `?${value}` : ''
}
