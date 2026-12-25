import type { Contact, ContactStage, ContactStagePayload, ContactStageSetPayload, IHttpService } from '@joai/core'

export class ContactStagesResource {
  constructor(private readonly http: IHttpService) {}

  list() {
    return this.http.get<ContactStage[]>('contacts/stages')
  }

  create(payload: ContactStagePayload) {
    return this.http.post<ContactStage>('contacts/stages', payload)
  }

  update(key: string, payload: Omit<ContactStagePayload, 'key'>) {
    return this.http.put<ContactStage>(`contacts/stages/${encodeURIComponent(key)}`, payload)
  }

  setForContact(contactId: string, payload: ContactStageSetPayload) {
    return this.http.put<Contact>(`contacts/${encodeURIComponent(contactId)}/stage`, payload)
  }
}
