import type { ContentValue, Element, ElementPreview, ElementSpec, ElementType, ElementVariation, IHttpService, TemplateMode, TemplateOverrides, TemplateSpec } from '@joai/core'

export type ElementRenderPayload = { values?: Record<string, ContentValue>; mode?: TemplateMode }
export type ElementRenderResult = { imageBase64: string; mimeType: string }

export class ElementsResource {
  constructor(private readonly http: IHttpService) {}

  generateSpec(team: string, payload: { description?: string | null; imageUrl?: string | null; imageDataUrl?: string | null; type?: ElementType | null }) {
    return this.http.post<ElementSpec | TemplateSpec>(`teams/${team}/elements/generate-spec`, payload)
  }

  list(team: string) {
    return this.http.get<Element[]>(`teams/${team}/elements`)
  }

  get(team: string, elementId: string) {
    return this.http.get<Element>(`teams/${team}/elements/${elementId}`)
  }

  create(team: string, payload: { name: string; type: string; description?: string | null; spec?: ElementSpec | TemplateSpec | null; preview?: ElementPreview | null; media?: string[] }) {
    return this.http.post<Element>(`teams/${team}/elements`, payload)
  }

  update(team: string, elementId: string, payload: { name?: string; type?: string; description?: string | null; spec?: ElementSpec | TemplateSpec | null; preview?: ElementPreview | null; media?: string[] }) {
    return this.http.put<Element>(`teams/${team}/elements/${elementId}`, payload)
  }

  delete(team: string, elementId: string) {
    return this.http.delete<void>(`teams/${team}/elements/${elementId}`)
  }

  generateVariation(team: string, elementId: string, payload?: { label?: string | null; overrides?: ElementSpec | TemplateOverrides | null; aspectRatio?: string | null; mode?: TemplateMode }) {
    return this.http.post<ElementVariation>(`teams/${team}/elements/${elementId}/generate-variation`, payload ?? {})
  }

  updateVariation(team: string, elementId: string, variationId: string, payload: { label?: string | null; overrides?: ElementSpec | TemplateOverrides | null; model?: string | null; aspectRatio?: string | null; mode?: TemplateMode; preview?: ElementPreview | null }) {
    return this.http.put<ElementVariation>(`teams/${team}/elements/${elementId}/variations/${variationId}`, payload)
  }

  render(team: string, elementId: string, payload: ElementRenderPayload) {
    return this.http.post<ElementRenderResult>(`teams/${team}/elements/${elementId}/render`, payload)
  }

  renderVariation(team: string, elementId: string, variationId: string, payload: ElementRenderPayload) {
    return this.http.post<ElementRenderResult>(`teams/${team}/elements/${elementId}/variations/${variationId}/render`, payload)
  }

  deleteVariation(team: string, elementId: string, variationId: string) {
    return this.http.delete<void>(`teams/${team}/elements/${elementId}/variations/${variationId}`)
  }

  regenerateVariation(team: string, elementId: string, variationId: string) {
    return this.http.post<{ status: string }>(`teams/${team}/elements/${elementId}/variations/${variationId}/regenerate`, {})
  }

  reorderVariations(team: string, elementId: string, orderedIds: string[]) {
    return this.http.put<void>(`teams/${team}/elements/${elementId}/variations/reorder`, { orderedIds })
  }

  setVariationPrimaryImage(team: string, elementId: string, variationId: string, mediaId: string) {
    return this.http.put<ElementVariation>(`teams/${team}/elements/${elementId}/variations/${variationId}/primary/${mediaId}`, {})
  }
}
