import { BatchesResource } from './batches'

describe('batch resource', () => {
  it('preserves receipt retry keys and explicit assembly inputs', () => {
    const http = { post: jest.fn(), get: jest.fn(), put: jest.fn() }
    const batches = new BatchesResource(http as any)
    const receipt = { sku: 'FLOUR', code: 'LOT-1', quantity: 5, idempotencyKey: 'receipt-1' }
    const assembly = {
      variationId: 'pack', code: 'PACK-1', quantity: 2,
      inputs: [{ batchId: 10, quantity: 2 }, { batchId: 11, quantity: 4 }],
    }

    batches.receive(receipt)
    batches.assemble(assembly)
    batches.adjust(10, { bestBefore: '2027-01-15', reason: 'Verified label' })

    expect(http.post).toHaveBeenNthCalledWith(1, 'batches/receive', receipt)
    expect(http.post).toHaveBeenNthCalledWith(2, 'batches/assemble', assembly)
    expect(http.post).toHaveBeenNthCalledWith(3, 'batches/10/adjust', { bestBefore: '2027-01-15', reason: 'Verified label' })
  })
})
