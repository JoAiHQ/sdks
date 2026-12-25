import { KvResource } from './kv'

describe('KvResource', () => {
  it('uses field consistently across KV operations', () => {
    const http = { get: jest.fn(), post: jest.fn(), delete: jest.fn() }
    const kv = new KvResource(http as any)

    kv.entries({ field: 'flora-bar', page: 2, perPage: 1 })
    kv.setEntry({ field: 'flora-bar', value: 'open' })
    kv.appendEntry({ field: 'running-logs', value: '5km' })
    kv.toggle('flora-bar')
    kv.delete('flora:bar')

    expect(http.get).toHaveBeenCalledWith('kv/entries?field=flora-bar&page=2&perPage=1')
    expect(http.post).toHaveBeenNthCalledWith(1, 'kv/entries', { field: 'flora-bar', value: 'open' })
    expect(http.post).toHaveBeenNthCalledWith(2, 'kv/entries/append', { field: 'running-logs', value: '5km' })
    expect(http.post).toHaveBeenNthCalledWith(3, 'kv/toggle', { field: 'flora-bar' })
    expect(http.delete).toHaveBeenCalledWith('kv/flora%3Abar')
  })
})
