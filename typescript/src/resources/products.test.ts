import { ProductsResource } from './products'

describe('ProductsResource', () => {
  it('lists products through the scoped client', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.list()

    expect(http.get).toHaveBeenCalledWith('products')
  })

  it('lists products with pagination and filters', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.list({ includePrivate: true, page: 2, perPage: 20, search: 'bread', category: 'Brot' })

    expect(http.get).toHaveBeenCalledWith('products?includePrivate=1&page=2&perPage=20&search=bread&category=Brot')
  })

  it('lists products with labels, price, availability, sort and locale filters', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.list({
      labels: ['vegan', 'laktosefrei'],
      minPrice: 300,
      maxPrice: 1000,
      available: true,
      sort: 'price_asc',
      locale: 'de',
    })

    expect(http.get).toHaveBeenCalledWith(
      'products?label=vegan%2Claktosefrei&minPrice=300&maxPrice=1000&available=1&sort=price_asc&locale=de'
    )
  })

  it('serializes ordered sort specs with field defaults', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.list({
      sort: [
        { field: 'availability' },
        { field: 'name', direction: 'desc' },
        { field: 'price', direction: 'asc' },
      ],
    })

    expect(http.get).toHaveBeenCalledWith('products?sort=availability%3Adesc%2Cname%3Adesc%2Cprice%3Aasc')
  })

  it('lists products by stock and active status', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.list({ stock: 'low_stock', active: false })

    expect(http.get).toHaveBeenCalledWith('products?active=0&stock=low_stock')
  })

  it('loads product facets', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.facets({ team: 'shop' })

    expect(http.get).toHaveBeenCalledWith('products/facets?team=shop')
  })

  it('lists the full product catalog in one request', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.listAll({ includePrivate: true })

    expect(http.get).toHaveBeenCalledWith('products?includePrivate=1&all=1')
  })

  it('loads a single product variation', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.getVariation('Aa72oBNxoyLb')

    expect(http.get).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb')
  })

  it('loads product categories', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.categories()

    expect(http.get).toHaveBeenCalledWith('products/categories')
  })

  it('passes a barcode when creating and updating a variation', () => {
    const http = { post: jest.fn(), put: jest.fn() }
    const products = new ProductsResource(http as any)
    const create = { name: { en: 'Large' }, sku: 'lg-001', barcode: '1234567890123', price: 2500 }
    const update = { barcode: '1234567890124' }

    products.createVariation('bread', create)
    products.updateVariation('Aa72oBNxoyLb', update)

    expect(http.post).toHaveBeenCalledWith('products/bread/variations', create)
    expect(http.put).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb', update)
  })

  it('clears a variation barcode with null', () => {
    const http = { put: jest.fn() }
    const products = new ProductsResource(http as any)

    products.updateVariation('v1', { barcode: null })

    expect(http.put).toHaveBeenCalledWith('products/variations/v1', { barcode: null })
  })

  it('looks up a variation by barcode and external reference', () => {
    const http = { get: jest.fn() }
    const products = new ProductsResource(http as any)

    products.lookupVariation({ barcode: '1234567890123' })
    products.lookupVariation({ source: 'erp', externalId: 'ART-42' })

    expect(http.get).toHaveBeenCalledWith('products/variations/lookup?barcode=1234567890123')
    expect(http.get).toHaveBeenCalledWith('products/variations/lookup?source=erp&externalId=ART-42')
  })

  it('manages variation external references', () => {
    const http = { get: jest.fn(), post: jest.fn(), put: jest.fn(), delete: jest.fn() }
    const products = new ProductsResource(http as any)

    products.listVariationExternalReferences('Aa72oBNxoyLb')
    products.createVariationExternalReference('Aa72oBNxoyLb', { source: 'pos', externalId: 'ART-42' })
    products.updateVariationExternalReference('Aa72oBNxoyLb', 'ref-1', { externalId: 'ART-43' })
    products.deleteVariationExternalReference('Aa72oBNxoyLb', 'ref-1')

    expect(http.get).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb/external-references')
    expect(http.post).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb/external-references', { source: 'pos', externalId: 'ART-42' })
    expect(http.put).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb/external-references/ref-1', { externalId: 'ART-43' })
    expect(http.delete).toHaveBeenCalledWith('products/variations/Aa72oBNxoyLb/external-references/ref-1')
  })
})
