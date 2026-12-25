import type { AgentPrivate, BrandBackend, BrandSourceConfig, IHttpService, JsonValue, Link, PublicFormResults, TranslatableValue, WarpBackend, WarpBackendStatus, WarpExecutionBackend, WarpUploadBackend } from '@joai/core'
import type { WarpLocale, WarpText } from '@joai/warps'

export type BackendWarpBrand = { slug: string; name: string; description?: WarpText | null; logo?: string | null; isPublic?: boolean }

type WarpDefinition = Record<string, JsonValue>

type BackendWarpCreateResponse = Pick<BackendWarp, 'id' | 'url' | 'definition' | 'brand'>
type BackendWarpUpdateResponse = Pick<BackendWarp, 'id'>

export type BackendWarp = {
  id: string
  hash: string
  title: string
  url: string
  definition: WarpDefinition
  brand: BackendWarpBrand | null
  agent?: AgentPrivate | null
  link?: Link | null
}

export type WarpExecutionContext<C extends Record<string, unknown> = Record<string, never>> = {
  locale?: string
  sourceUrl?: string
  ipAddress?: string
  userAgent?: string
} & C

export class WarpsResource {
  constructor(private readonly http: IHttpService) {}

  list(options?: { brand?: string; creator?: string; primaryAddress?: string; status?: WarpBackendStatus; form?: boolean; store?: boolean; page?: number; perPage?: number }) {
    const params = new URLSearchParams()
    if (options?.brand) params.set('brand', options.brand)
    if (options?.creator) params.set('creator', options.creator)
    if (options?.primaryAddress) params.set('primaryAddress', options.primaryAddress)
    if (options?.status) params.set('status', options.status)
    if (options?.form !== undefined) params.set('form', options.form ? '1' : '0')
    if (options?.store !== undefined) params.set('store', options.store ? '1' : '0')
    if (options?.page) params.set('page', options.page.toString())
    if (options?.perPage) params.set('perPage', options.perPage.toString())
    const qs = params.toString()
    return this.http.get<WarpBackend[]>(`warps${qs ? '?' + qs : ''}`)
  }

  show(identifier: string) {
    return this.http.get<WarpBackend>(`warps/${identifier}`)
  }

  create(data: { brand?: string | null; definition: WarpDefinition; title?: TranslatableValue; description?: TranslatableValue | null; extras?: Record<string, any> | null; notify?: string[] | null; public?: boolean; form?: boolean; store?: boolean; agent?: string | null; optIn?: boolean | null }) {
    return this.http.post<BackendWarpCreateResponse>('warps', data)
  }

  update(identifier: string, data: { name?: string; title?: TranslatableValue; description?: TranslatableValue | null; definition?: WarpDefinition; extras?: Record<string, any> | null; notify?: string[] | null; form?: boolean; store?: boolean; agent?: string | null; public?: boolean; optIn?: boolean | null }) {
    return this.http.patch<BackendWarpUpdateResponse>(`warps/${identifier}`, data)
  }

  destroy(identifier: string) {
    return this.http.delete<void>(`warps/${identifier}`)
  }

  execute<C extends Record<string, unknown> = Record<string, never>>(identifier: string, inputs: string[], room?: string, context?: WarpExecutionContext<C>) {
    return this.http.post<WarpExecutionBackend>(`warps/${identifier}/execute`, { inputs, ...(room ? { room } : {}), ...(context ? { context } : {}) })
  }

  upload(identifier: string, field: string, file: File, locale?: string) {
    const formData = new FormData()
    formData.append('field', field)
    formData.append('file', file, file.name)
    if (locale) formData.append('locale', locale)
    return this.http.post<WarpUploadBackend>(`warps/${identifier}/uploads`, formData, { isJson: false })
  }

  executions(identifier: string, page = 1, perPage = 20) {
    return this.http.get<WarpExecutionBackend[]>(`warps/${identifier}/executions?page=${page}&perPage=${perPage}`)
  }

  clearExecutions(identifier: string) {
    return this.http.delete<void>(`warps/${identifier}/executions`)
  }

  clearExecution(identifier: string, executionId: string) {
    return this.http.delete<void>(`warps/${identifier}/executions/${executionId}`)
  }

  results(identifier: string) {
    return this.http.get<PublicFormResults>(`warps/${identifier}/results`)
  }

  ensureLink(identifier: string) {
    return this.http.post<Link>(`warps/${identifier}/link`, {})
  }

  install(identifier: string) {
    return this.http.post<{ identifier: string }>(`warps/${identifier}/install`, {})
  }

  sync(tx: string) {
    return this.http.post<void>('warps/sync/alias', { tx })
  }

  // Brands
  listBrands(locale: WarpLocale, options?: { chain?: string | string[] }) {
    const params = new URLSearchParams()
    params.set('locale', locale)
    if (options?.chain) {
      const chainValue = Array.isArray(options.chain) ? options.chain.join(',') : options.chain
      params.set('chain', chainValue)
    }
    return this.http.get<BrandBackend[]>(`brands?${params.toString()}`)
  }

  getBrand(slug: string, locale: WarpLocale) {
    return this.http.get<BrandBackend>(`brands/${slug}?with=warps,external&locale=${locale}`)
  }

  lookupBrand(hash: string, locale: WarpLocale) {
    return this.http.get<BrandBackend>(`brands/lookup?hash=${hash}&locale=${locale}`)
  }

  listPopularBrands(locale: WarpLocale) {
    return this.http.get<BrandBackend[]>(`brands/popular?locale=${locale}`)
  }

  previewBrandInvite(code: string) {
    return this.http.get<{ name: string; description: string; logo: string; colors: string }>(`brands/preview?code=${code}`)
  }

  joinBrand(inviteCode: string, teamSlug: string) {
    return this.http.post<BrandBackend>('brands/join', { invite_code: inviteCode, team_slug: teamSlug })
  }

  // Team brands
  listTeamBrands(teamSlug: string) {
    return this.http.get<BrandBackend[]>(`teams/${teamSlug}/brands`)
  }

  getTeamBrand(teamSlug: string, brandSlug: string) {
    return this.http.get<BrandBackend>(`teams/${teamSlug}/brands/${brandSlug}?with=warps,external`)
  }

  createTeamBrand(teamSlug: string, data: { name: string; description?: string; public?: boolean; source?: BrandSourceConfig | null }) {
    return this.http.post<BrandBackend>(`teams/${teamSlug}/brands`, data)
  }

  updateTeamBrand(teamSlug: string, brandSlug: string, data: { name?: string; description?: string; public?: boolean; logo?: string[] | null; source?: BrandSourceConfig | null }) {
    return this.http.put<BrandBackend>(`teams/${teamSlug}/brands/${brandSlug}`, data)
  }

  deleteTeamBrand(teamSlug: string, brandSlug: string) {
    return this.http.delete<void>(`teams/${teamSlug}/brands/${brandSlug}`)
  }

  regenerateBrandInvite(teamSlug: string, brandSlug: string) {
    return this.http.post<{ invite_code: string }>(`teams/${teamSlug}/brands/${brandSlug}/regenerate-invite`, {})
  }

  // Brand warps
  createBrandWarp(teamSlug: string, brandSlug: string, data: { name: string; title: Record<string, string>; description?: Record<string, string>; definition: Record<string, any>; extras?: Record<string, any>; agent?: string | null; form?: boolean; store?: boolean }) {
    return this.http.post<WarpBackend>(`teams/${teamSlug}/brands/${brandSlug}/warps`, data)
  }

  updateBrandWarp(teamSlug: string, brandSlug: string, warpHash: string, data: { name?: string; definition?: Record<string, any>; extras?: Record<string, any>; agent?: string | null; form?: boolean; store?: boolean }) {
    return this.http.put<WarpBackend>(`teams/${teamSlug}/brands/${brandSlug}/warps/${warpHash}`, data)
  }

  deleteBrandWarp(teamSlug: string, brandSlug: string, warpHash: string) {
    return this.http.delete<void>(`teams/${teamSlug}/brands/${brandSlug}/warps/${warpHash}`)
  }

  // Schema
  fetchSourceSchemaFromUrl(url: string) {
    return this.http.post<any>('schema/fetch-url', { url })
  }
}
