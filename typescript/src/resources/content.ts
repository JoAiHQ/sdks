import type { Content, ContentVersion, CreateContentInput, PatchContentInput } from '@joai/core'
import type { IHttpService } from '@joai/core'

export class ContentResource {
  public constructor(private readonly http: IHttpService) {}

  list(team: string) {
    return this.http.get<Content[]>(`contents?team=${encodeURIComponent(team)}`)
  }

  create(input: CreateContentInput) {
    return this.http.post<Content>('contents', input)
  }

  get(contentId: string) {
    return this.http.get<Content>(`contents/${contentId}`)
  }

  patch(contentId: string, input: PatchContentInput) {
    return this.http.patch<ContentVersion>(`contents/${contentId}`, input)
  }

  preview(contentId: string) {
    return this.http.get<ContentVersion>(`contents/${contentId}/preview`)
  }

  publish(contentId: string, expectedVersion: number) {
    return this.http.post<ContentVersion>(`contents/${contentId}/publish`, { expectedVersion })
  }

  rollback(contentId: string, versionId: string, expectedVersion: number) {
    return this.http.post<ContentVersion>(`contents/${contentId}/rollback/${versionId}`, { expectedVersion })
  }

  versions(contentId: string) {
    return this.http.get<ContentVersion[]>(`contents/${contentId}/versions`)
  }

  getPublic(slug: string) {
    return this.http.get<Content>(`content/${encodeURIComponent(slug)}`)
  }
}
