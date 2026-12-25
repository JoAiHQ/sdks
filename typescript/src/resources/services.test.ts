import { ServicesResource } from './services'

describe('ServicesResource', () => {
  it('lists services through the scoped client', () => {
    const http = { get: jest.fn() }
    const services = new ServicesResource(http as any)

    services.list()

    expect(http.get).toHaveBeenCalledWith('services')
  })

  it('lists services with pagination and search', () => {
    const http = { get: jest.fn() }
    const services = new ServicesResource(http as any)

    services.list({ includePrivate: true, page: 1, perPage: 20, search: 'cut' })

    expect(http.get).toHaveBeenCalledWith('services?includePrivate=1&page=1&perPage=20&search=cut')
  })

  it('lists the full service catalog in one request', () => {
    const http = { get: jest.fn() }
    const services = new ServicesResource(http as any)

    services.listAll({ includePrivate: true })

    expect(http.get).toHaveBeenCalledWith('services?includePrivate=1&all=1')
  })
})
