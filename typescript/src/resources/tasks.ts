import type { IHttpService } from '@joai/core'
import type { Task } from '@joai/core'

export class TasksResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, page = 1) {
    return this.http.get<Task[]>(`tasks?agent=${agent}&page=${page}`)
  }

  create(agent: string, room: string, warp: string, options: {
    cronExpression?: string
    inputs?: string[]
    maxRuns?: number | null
    startsAt?: string | null
    endsAt?: string | null
  } = {}) {
    return this.http.post<Task>('tasks', {
      agent,
      room,
      warp,
      cron_expression: options.cronExpression,
      inputs: options.inputs,
      max_runs: options.maxRuns,
      starts_at: options.startsAt,
      ends_at: options.endsAt,
    })
  }

  delete(id: string) {
    return this.http.delete<void>(`tasks/${id}`)
  }

  toggle(id: string) {
    return this.http.post<Task>(`tasks/${id}/toggle`)
  }
}
