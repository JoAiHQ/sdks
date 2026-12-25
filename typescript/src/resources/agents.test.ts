import { AgentsResource } from './agents'
import { UserRoles } from '@joai/core'

describe('AgentsResource.execute', () => {
  it('sends the requested team as X-Team', () => {
    const http = { post: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.execute('agent-1', { sender: 'user-1', room: 'room-1', message: 'hello' }, { team: 'acme' })

    expect(http.post).toHaveBeenCalledWith('agents/agent-1/execute', expect.any(Object), { headers: { 'X-Team': 'acme' } })
  })

  it('omits the team override when none is requested', () => {
    const http = { post: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.execute('agent-1', { sender: 'user-1', room: 'room-1', message: 'hello' })

    expect(http.post).toHaveBeenCalledWith('agents/agent-1/execute', expect.any(Object), undefined)
  })
})


describe('AgentsResource credentials', () => {
  it('verifies the wallet password server-side', () => {
    const http = { post: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.verifyPassword('agent-1', 'secret')

    expect(http.post).toHaveBeenCalledWith('agents/agent-1/password/verify', { password: 'secret' })
  })

  it('fetches the agent wallet key on demand', () => {
    const http = { get: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.walletKey('agent-1')

    expect(http.get).toHaveBeenCalledWith('agents/agent-1/wallet-key')
  })
})

describe('AgentsResource voice', () => {
  it('deletes the cloned voice', () => {
    const http = { delete: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.deleteVoice('agent-1')

    expect(http.delete).toHaveBeenCalledWith('agents/agent-1/voice/clone')
  })
})


describe('AgentsResource brand settings', () => {
  it('fetches settings for a brand', () => {
    const http = { get: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.getSettings('agent-1', 'hollabrunn-digital')

    expect(http.get).toHaveBeenCalledWith('agents/agent-1/settings?brand=hollabrunn-digital')
  })

  it('fetches one encoded setting for a brand', () => {
    const http = { get: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.getSetting('agent-1', 'social/theme', 'city app')

    expect(http.get).toHaveBeenCalledWith('agents/agent-1/settings/social%2Ftheme?brand=city+app')
  })

  it('upserts a brand-scoped setting', () => {
    const http = { post: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.upsertSetting('agent-1', 'hollabrunn-digital', 'theme', 'dark')

    expect(http.post).toHaveBeenCalledWith('agents/agent-1/settings', {
      brand: 'hollabrunn-digital',
      key: 'theme',
      value: 'dark',
    })
  })
})

describe('AgentsResource teams', () => {
  it('lists granted teams', () => {
    const http = { get: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.listTeams('agent-1')

    expect(http.get).toHaveBeenCalledWith('agents/agent-1/teams')
  })

  it('grants a team by slug', () => {
    const http = { post: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.grantTeam('agent-1', 'acme', UserRoles.Admin)

    expect(http.post).toHaveBeenCalledWith('agents/agent-1/teams', { team: 'acme', role: 'admin' })
  })

  it('revokes an encoded team slug', () => {
    const http = { delete: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.revokeTeam('agent-1', 'acme/club')

    expect(http.delete).toHaveBeenCalledWith('agents/agent-1/teams/acme%2Fclub')
  })
})

describe('AgentsResource path encoding', () => {
  it('encodes agent ids', () => {
    const http = { get: jest.fn() }
    const agents = new AgentsResource(http as any)

    agents.get('agent/../secret')

    expect(http.get).toHaveBeenCalledWith('agents/agent%2F..%2Fsecret')
  })
})
