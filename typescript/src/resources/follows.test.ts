import { FollowsResource } from './follows'

describe('FollowsResource', () => {
  it('lists follows', () => {
    const http = { get: jest.fn() }
    new FollowsResource(http as any).list()
    expect(http.get).toHaveBeenCalledWith('follows')
  })

  it('lists follows filtered by type with pagination', () => {
    const http = { get: jest.fn() }
    new FollowsResource(http as any).list({ type: 'team', perPage: 20, page: 2 })
    expect(http.get).toHaveBeenCalledWith('follows?type=team&perPage=20&page=2')
  })

  it('lists follows of a team', () => {
    const http = { get: jest.fn() }
    new FollowsResource(http as any).list({ team: 'acme' })
    expect(http.get).toHaveBeenCalledWith('follows?team=acme')
  })

  it('creates a follow', () => {
    const http = { post: jest.fn() }
    new FollowsResource(http as any).create({ type: 'team', followable: 'acme' })
    expect(http.post).toHaveBeenCalledWith('follows', { type: 'team', followable: 'acme' })
  })

  it('deletes a follow', () => {
    const http = { delete: jest.fn() }
    new FollowsResource(http as any).delete({ type: 'team', followable: 'acme corp' })
    expect(http.delete).toHaveBeenCalledWith('follows?type=team&followable=acme+corp')
  })
})
