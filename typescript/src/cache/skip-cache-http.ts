import type { IAppResponse, IHttpService, IRequestOptions } from '@joai/core'

/** Reads bypass the GET cache; writes and callbacks go through the wrapped service so they still invalidate it. */
export class SkipCacheHttpService implements IHttpService {
  constructor(private readonly inner: IHttpService) {}

  get baseUrl() {
    return this.inner.baseUrl
  }

  get authToken() {
    return this.inner.authToken
  }

  get onNetworkError() {
    return this.inner.onNetworkError
  }
  set onNetworkError(fn: (error: Error) => void) {
    this.inner.onNetworkError = fn
  }

  get onUnauthorized() {
    return this.inner.onUnauthorized
  }
  set onUnauthorized(fn: (response: IAppResponse<any>) => void) {
    this.inner.onUnauthorized = fn
  }

  get onSuccessfulResponse() {
    return this.inner.onSuccessfulResponse
  }
  set onSuccessfulResponse(fn: (response: IAppResponse<any>) => void) {
    this.inner.onSuccessfulResponse = fn
  }

  get onMaintenanceMode() {
    return this.inner.onMaintenanceMode
  }
  set onMaintenanceMode(fn: (response: IAppResponse<any>) => void) {
    this.inner.onMaintenanceMode = fn
  }

  get onTooManyRequests() {
    return this.inner.onTooManyRequests
  }
  set onTooManyRequests(fn: (response: IAppResponse<any>) => void) {
    this.inner.onTooManyRequests = fn
  }

  get<T>(url: string, options?: IRequestOptions) {
    return this.inner.get<T>(url, { ...options, skipCache: true })
  }

  post<T>(url: string, data?: any, options?: IRequestOptions) {
    return this.inner.post<T>(url, data, options)
  }

  put<T>(url: string, data?: any, options?: IRequestOptions) {
    return this.inner.put<T>(url, data, options)
  }

  patch<T>(url: string, data?: any, options?: IRequestOptions) {
    return this.inner.patch<T>(url, data, options)
  }

  delete<T>(url: string, options?: IRequestOptions) {
    return this.inner.delete<T>(url, options)
  }

  download<T = Blob>(url: string, data?: any, options?: IRequestOptions) {
    return this.inner.download<T>(url, data, options)
  }
}
