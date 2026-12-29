import { ProposalsResource } from './proposals'

describe('ProposalsResource', () => {
  it('relies on the client team scope while composing and listing proposals', () => {
    const http = { get: jest.fn(), post: jest.fn() }
    const proposals = new ProposalsResource(http as any)
    const input = { contactId: 'contact-1', title: 'Proposal', items: [{ id: 'service-1', type: 'service' as const }] }

    proposals.list()
    proposals.list({ page: 2, perPage: 25, includeArchived: true })
    proposals.create(input)

    expect(http.get).toHaveBeenCalledWith('proposals')
    expect(http.get).toHaveBeenCalledWith('proposals?page=2&perPage=25&includeArchived=true')
    expect(http.post).toHaveBeenCalledWith('proposals', input)
  })

  it('loads proposal stats and a single proposal through the client scope', () => {
    const http = { get: jest.fn() }
    const proposals = new ProposalsResource(http as any)

    proposals.stats()
    proposals.get('proposal-1')

    expect(http.get).toHaveBeenCalledWith('proposals/stats')
    expect(http.get).toHaveBeenCalledWith('proposals/proposal-1')
  })

  it('updates a proposal through the client scope', () => {
    const http = { put: jest.fn() }
    const proposals = new ProposalsResource(http as any)
    const input = { title: 'Renamed proposal', objective: null }

    proposals.update('proposal-1', input)

    expect(http.put).toHaveBeenCalledWith('proposals/proposal-1', input)
  })

  it('passes paymentMilestones when creating and updating proposals', () => {
    const http = { post: jest.fn(), put: jest.fn() }
    const proposals = new ProposalsResource(http as any)
    const paymentMilestones = [
      { label: 'Anzahlung', percentageBasisPoints: 3000, trigger: 'on_acceptance' as const, dueDays: 14 },
      { label: 'Montage', percentageBasisPoints: 7000, trigger: 'manual' as const, dueDays: 14 },
    ]

    proposals.create({
      contactId: 'contact-1',
      title: 'Proposal',
      items: [{ id: 'service-1', type: 'service' }],
      paymentMilestones,
    })
    proposals.update('proposal-1', { paymentMilestones })

    expect(http.post).toHaveBeenCalledWith(
      'proposals',
      expect.objectContaining({ paymentMilestones })
    )
    expect(http.put).toHaveBeenCalledWith('proposals/proposal-1', { paymentMilestones })
  })

  it('updates proposal lifecycle and items through the client scope', () => {
    const http = { put: jest.fn(), post: jest.fn(), delete: jest.fn() }
    const proposals = new ProposalsResource(http as any)
    const items = [{ id: 'service-1', type: 'service' as const, price: 120000 }]

    proposals.delete('proposal-1')
    proposals.archive('proposal-1')
    proposals.publish('proposal-1')
    proposals.setItems('proposal-1', items)
    proposals.addItem('proposal-1', items[0])
    proposals.updateItem('proposal-1', 'item-1', { required: true, price: null })
    proposals.removeItem('proposal-1', 'item-1')

    expect(http.delete).toHaveBeenCalledWith('proposals/proposal-1')
    expect(http.post).toHaveBeenCalledWith('proposals/proposal-1/archive')
    expect(http.post).toHaveBeenCalledWith('proposals/proposal-1/publish')
    expect(http.put).toHaveBeenCalledWith('proposals/proposal-1/items', { items })
    expect(http.post).toHaveBeenCalledWith('proposals/proposal-1/items', items[0])
    expect(http.put).toHaveBeenCalledWith('proposals/proposal-1/items/item-1', { required: true, price: null })
    expect(http.delete).toHaveBeenCalledWith('proposals/proposal-1/items/item-1')
  })

  it('keeps a proposal access code in the request header', () => {
    const http = { get: jest.fn(), post: jest.fn() }
    const proposals = new ProposalsResource(http as any)

    proposals.getShared('custom-scope', 'access-code')
    proposals.pricing('custom-scope', 'access-code', ['item-1'])
    proposals.confirm('custom-scope', 'access-code', ['item-1'])

    expect(http.get).toHaveBeenCalledWith('proposals/shared/custom-scope', { headers: { 'X-Proposal-Password': 'access-code' } })
    expect(http.post).toHaveBeenCalledWith(
      'proposals/shared/custom-scope/pricing',
      { itemIds: ['item-1'] },
      { headers: { 'X-Proposal-Password': 'access-code' } }
    )
    expect(http.post).toHaveBeenCalledWith(
      'proposals/shared/custom-scope/confirm',
      { itemIds: ['item-1'] },
      { headers: { 'X-Proposal-Password': 'access-code' } }
    )
  })
})

describe('ProposalsResource analytics', () => {
  it('loads team proposal view analytics', () => {
    const http = { get: jest.fn() }
    const proposals = new ProposalsResource(http as any)

    proposals.analytics()
    proposals.analytics({ range: 90 })

    expect(http.get).toHaveBeenCalledWith('proposals/analytics')
    expect(http.get).toHaveBeenCalledWith('proposals/analytics?range=90')
  })
})
