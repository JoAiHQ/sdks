import type { IAppResponse } from '@joai/core'
import { MemoryCache } from './memory-cache'

const response = <T>(data: T) => ({ ok: true, data }) as IAppResponse<T>

describe('MemoryCache', () => {
  it('caps the number of entries', () => {
    const cache = new MemoryCache()
    for (let index = 0; index <= 1000; index += 1) cache.set(`key-${index}`, response(index), 60_000)

    expect(cache.get('key-0')).toBeUndefined()
    expect(cache.get('key-1000')).toMatchObject({ data: 1000 })
  })

  it('drops expired entries', () => {
    const cache = new MemoryCache()
    cache.set('key', response('value'), -1)

    expect(cache.get('key')).toBeUndefined()
  })
})
