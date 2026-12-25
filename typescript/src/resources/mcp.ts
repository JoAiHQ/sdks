import type { IHttpService, McpToolCall } from '@joai/core'

export class McpResource {
  constructor(private readonly http: IHttpService) {}

  listToolCalls(agent: string, page = 1, integration?: string) {
    return this.http.get<McpToolCall[]>(`mcp/tool-calls?agent=${agent}&page=${page}${integration ? `&integration=${integration}` : ''}`)
  }
}
