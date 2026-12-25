import { ContactStagesResource } from './contact-stages'

describe('ContactStagesResource', () => {
  it('lists, creates and updates stages', () => {
    const http = { get: jest.fn(), post: jest.fn(), put: jest.fn() }
    const stages = new ContactStagesResource(http as any)

    stages.list()
    stages.create({ key: 'outreached', name: 'Outreached' })
    stages.update('outreached', { name: 'Onboarding', position: 20 })

    expect(http.get).toHaveBeenCalledWith('contacts/stages')
    expect(http.post).toHaveBeenCalledWith('contacts/stages', { key: 'outreached', name: 'Outreached' })
    expect(http.put).toHaveBeenCalledWith('contacts/stages/outreached', { name: 'Onboarding', position: 20 })
  })

  it('moves a contact onto a stage and clears it', () => {
    const http = { put: jest.fn() }
    const stages = new ContactStagesResource(http as any)

    stages.setForContact('contact-1', { key: 'onboarded', reason: 'listing live' })
    stages.setForContact('contact-1', { key: null })

    expect(http.put).toHaveBeenNthCalledWith(1, 'contacts/contact-1/stage', { key: 'onboarded', reason: 'listing live' })
    expect(http.put).toHaveBeenNthCalledWith(2, 'contacts/contact-1/stage', { key: null })
  })


})
