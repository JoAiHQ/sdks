import type { IHttpService, Tag, TagType } from '@joai/core'

export class TagsResource {
  constructor(private readonly http: IHttpService) {}

  list(type?: TagType) {
    const qs = type ? `?type=${type}` : ''
    return this.http.get<Tag[]>(`tags${qs}`)
  }

  create(name: string, type?: TagType) {
    return this.http.post<Tag[]>('tags', { name, type })
  }
}
