import { ContentResource } from './content'

describe('ContentResource', () => {
  it('uses the authenticated collection endpoints and preserves concurrency fields', () => {
    const http = { get: jest.fn(), post: jest.fn(), patch: jest.fn() }
    const content = new ContentResource(http as any)

    content.list('cornelia & team')
    content.create({
      team: 'cornelia',
      name: 'Website',
      slug: 'cornelia-website',
      definition: { fields: [{ key: 'hero.title', type: 'text' }] },
    })
    content.get('content-id')
    content.patch('content-id', { expectedVersion: 3, origin: 'inlineEditor', publish: true, patches: [{ key: 'hero.title', value: 'Updated' }] })
    content.publish('content-id', 4)
    content.rollback('content-id', 'version-id', 4)
    content.versions('content-id')

    expect(http.get).toHaveBeenNthCalledWith(1, 'contents?team=cornelia%20%26%20team')
    expect(http.get).toHaveBeenNthCalledWith(2, 'contents/content-id')
    expect(http.get).toHaveBeenNthCalledWith(3, 'contents/content-id/versions')
    expect(http.post).toHaveBeenNthCalledWith(1, 'contents', expect.objectContaining({ team: 'cornelia' }))
    expect(http.patch).toHaveBeenCalledWith('contents/content-id', expect.objectContaining({ expectedVersion: 3, origin: 'inlineEditor', publish: true }))
    expect(http.post).toHaveBeenNthCalledWith(2, 'contents/content-id/publish', { expectedVersion: 4 })
    expect(http.post).toHaveBeenNthCalledWith(3, 'contents/content-id/rollback/version-id', { expectedVersion: 4 })
  })

  it('uses the public content endpoint with an encoded slug', () => {
    const http = { get: jest.fn() }
    const content = new ContentResource(http as any)

    content.getPublic('cornelia website')

    expect(http.get).toHaveBeenCalledWith('content/cornelia%20website')
  })
})
