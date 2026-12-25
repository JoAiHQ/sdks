import type { IHttpService } from '@joai/core'
import { AuditLogsResource } from './audit-logs.ts'

it('lists audit logs with query filters', async () => {
  const response = { ok: true, data: [] }
  const get = jest.fn().mockResolvedValue(response)
  const resource = new AuditLogsResource({ get } as unknown as IHttpService)

  const result = await resource.list({ event: 'executed', perPage: 100 })

  expect(get).toHaveBeenCalledWith('audit-logs?event=executed&perPage=100')
  expect(result).toBe(response)
})
