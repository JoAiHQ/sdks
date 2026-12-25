import type { IHttpService } from '@joai/core'
import type { Inquiry, InquiryType } from '@joai/core'

export class InquiriesResource {
  constructor(private readonly http: IHttpService) {}

  create(content: string, type: InquiryType, message?: string) {
    return this.http.post<Inquiry>('inquiries', { content, type, message })
  }
}
