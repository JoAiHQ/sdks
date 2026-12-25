import { ContactsResource } from './contacts'

describe('ContactsResource', () => {
  it('lists contacts by ids in one request', () => {
    const http = { get: jest.fn() }
    const contacts = new ContactsResource(http as any)

    void contacts.list({ ids: ['contact-1', 'contact-2'], perPage: 100 })

    expect(http.get).toHaveBeenCalledWith('contacts?filter%5Bids%5D=contact-1%2Ccontact-2&perPage=100')
  })
})
