import type { IHttpService } from '@joai/core'
import { AccountingResource } from './accounting.ts'

it('lists ledger entries with period and account filters', async () => {
  const response = { ok: true, data: [], meta: { currentPage: 1, lastPage: 1, total: 0 } }
  const get = jest.fn().mockResolvedValue(response)
  const resource = new AccountingResource({ get } as unknown as IHttpService)

  const result = await resource.entries('acme', {
    from: '2026-07-01',
    to: '2026-09-30',
    accountId: 'ba-account',
    page: 2,
    perPage: 10,
  })

  expect(get).toHaveBeenCalledWith(
    'teams/acme/ledger-entries?from=2026-07-01&to=2026-09-30&accountId=ba-account&page=2&perPage=10',
  )
  expect(result).toBe(response)
})

it('loads accounts, tax codes and the VAT summary', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: [] })
  const resource = new AccountingResource({ get } as unknown as IHttpService)

  await resource.accounts('acme', true)
  await resource.taxCodes('acme')
  await resource.vatSummary('acme', '2026-07-01', '2026-09-30')

  expect(get).toHaveBeenNthCalledWith(1, 'teams/acme/ledger-accounts?includeArchived=1')
  expect(get).toHaveBeenNthCalledWith(2, 'teams/acme/tax-codes')
  expect(get).toHaveBeenNthCalledWith(3, 'teams/acme/vat-summary?from=2026-07-01&to=2026-09-30')
})

it('lists and filters bank transactions', async () => {
  const response = { ok: true, data: [], meta: { currentPage: 1, lastPage: 1, total: 0 } }
  const get = jest.fn().mockResolvedValue(response)
  const resource = new AccountingResource({ get } as unknown as IHttpService)

  const result = await resource.bankTransactions('acme', {
    bankAccountId: 'bank-1',
    status: 'open',
    from: '2026-07-01',
    to: '2026-09-30',
    search: 'rent',
    page: 2,
  })

  expect(get).toHaveBeenCalledWith(
    'teams/acme/bank-transactions?bankAccountId=bank-1&status=open&from=2026-07-01&to=2026-09-30&search=rent&page=2',
  )
  expect(result).toBe(response)
})

it('posts bank import multipart data', async () => {
  const response = { ok: true, data: { source: 'n26', headers: [], rows: [], errors: [], warnings: [], skipped: 0, requiresMapping: false } }
  const post = jest.fn().mockResolvedValue(response)
  const resource = new AccountingResource({ post } as unknown as IHttpService)
  const form = new FormData()

  const result = await resource.previewBankImport('acme', 'bank-1', form)

  expect(post).toHaveBeenCalledWith('teams/acme/bank-accounts/bank-1/imports/preview', form, { isJson: false })
  expect(result).toBe(response)
})

it('lists, loads and creates fixed assets', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: [] })
  const post = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const patch = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const resource = new AccountingResource({ get, post, patch } as unknown as IHttpService)

  await resource.fixedAssets('acme', { fiscalYear: 2026, category: 'hardware', status: 'active', search: 'mac', page: 2, perPage: 10 })
  await resource.fixedAssetOptions('acme')
  await resource.fixedAsset('acme', 'asset-1', 2026)
  await resource.createFixedAsset('acme', { name: 'MacBook', category: 'hardware', acquiredOn: '2026-03-15', cost: 240000 })
  await resource.updateFixedAsset('acme', 'asset-1', { name: 'MacBook Air' })

  expect(get).toHaveBeenNthCalledWith(1, 'teams/acme/fixed-assets?fiscalYear=2026&category=hardware&status=active&search=mac&page=2&perPage=10')
  expect(get).toHaveBeenNthCalledWith(2, 'teams/acme/fixed-assets/options')
  expect(get).toHaveBeenNthCalledWith(3, 'teams/acme/fixed-assets/asset-1?fiscalYear=2026')
  expect(post).toHaveBeenCalledWith('teams/acme/fixed-assets', { name: 'MacBook', category: 'hardware', acquiredOn: '2026-03-15', cost: 240000 })
  expect(patch).toHaveBeenCalledWith('teams/acme/fixed-assets/asset-1', { name: 'MacBook Air' })
})

it('previews, books and reopens depreciation', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const post = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const resource = new AccountingResource({ get, post } as unknown as IHttpService)

  await resource.depreciationPreview('acme', 2026)
  await resource.bookDepreciation('acme', { fiscalYear: 2026, approvalReference: 'approval-1' })
  await resource.reopenDepreciation('acme', { fiscalYear: 2026 })

  expect(get).toHaveBeenCalledWith('teams/acme/depreciation-runs/preview?fiscalYear=2026')
  expect(post).toHaveBeenNthCalledWith(1, 'teams/acme/depreciation-runs', { fiscalYear: 2026, approvalReference: 'approval-1' })
  expect(post).toHaveBeenNthCalledWith(2, 'teams/acme/depreciation-runs/reopen', { fiscalYear: 2026 })
})

it('previews disposals, loads the register and posts CSV imports', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const post = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const resource = new AccountingResource({ get, post } as unknown as IHttpService)
  const form = new FormData()

  await resource.disposalPreview('acme', 'asset-1', { disposedOn: '2026-09-20', proceeds: 240000 })
  await resource.disposeFixedAsset('acme', 'asset-1', { disposedOn: '2026-09-20', proceeds: 240000, depositAccountId: 'ba-1' })
  await resource.assetRegister('acme', 2026)
  await resource.previewFixedAssetImport('acme', form)
  await resource.importFixedAssets('acme', form)

  expect(post).toHaveBeenNthCalledWith(1, 'teams/acme/fixed-assets/asset-1/disposal-preview', { disposedOn: '2026-09-20', proceeds: 240000 })
  expect(post).toHaveBeenNthCalledWith(2, 'teams/acme/fixed-assets/asset-1/dispose', { disposedOn: '2026-09-20', proceeds: 240000, depositAccountId: 'ba-1' })
  expect(get).toHaveBeenCalledWith('teams/acme/asset-register?fiscalYear=2026')
  expect(post).toHaveBeenNthCalledWith(3, 'teams/acme/fixed-assets/import/preview', form, { isJson: false })
  expect(post).toHaveBeenNthCalledWith(4, 'teams/acme/fixed-assets/import', form, { isJson: false })
})
