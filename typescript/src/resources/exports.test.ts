import type { IHttpService } from '@joai/core'
import { ExportsResource } from './exports.ts'

it('loads one export through the SDK http layer', async () => {
  const response = { ok: true, data: { uuid: 'exp-1' } }
  const get = jest.fn().mockResolvedValue(response)
  const resource = new ExportsResource({ get } as unknown as IHttpService)

  const result = await resource.get('exp-1')

  expect(get).toHaveBeenCalledWith('exports/exp-1')
  expect(result).toBe(response)
})

it('downloads a catalog export through the SDK http layer', async () => {
  const response = { ok: true, data: new Blob(['x']) }
  const download = jest.fn().mockResolvedValue(response)
  const resource = new ExportsResource({ download } as unknown as IHttpService)

  const result = await resource.catalog({
    resource: 'orders',
    format: 'xlsx',
    filters: { from: '2026-10-01' },
  })

  expect(download).toHaveBeenCalledWith('exports/catalog', {
    resource: 'orders',
    format: 'xlsx',
    filters: { from: '2026-10-01' },
  })
  expect(result).toBe(response)
})
