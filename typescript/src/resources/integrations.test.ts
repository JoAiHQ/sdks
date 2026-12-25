import { IntegrationsResource } from './integrations'

describe('IntegrationsResource', () => {
  it('starts a calendar oauth connection through the authenticated api', () => {
    const http = { post: jest.fn() }
    const integrations = new IntegrationsResource(http as any)

    integrations.connectCalendar('agent-1', 'google')

    expect(http.post).toHaveBeenCalledWith('integrations/calendar/agent-1/connect/google')
  })
})
