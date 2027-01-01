import type {
  Document,
  DocumentSigner,
  DocumentSignerRole,
  IHttpService,
  PublicDocumentSigningState,
  WalletSignatureProof,
  WalletSigningChallenge,
  WalletSigningChallengeInput,
} from '@joai/core'

export type DocumentSignerInput = {
  name: string
  email: string
  role?: DocumentSignerRole
  title?: string | null
  signingOrder?: number
  walletRequired?: boolean
  walletChain?: string
  walletAddress?: string
}

export type DocumentSigningSendInput = {
  sourceMediaId?: string
  signers?: DocumentSignerInput[]
  internalSignerId?: string
  typedSignature?: string
  signatureImage?: string
}

export type DocumentSignatureInput = {
  typedSignature?: string
  signatureImage?: string
  wallet?: WalletSignatureProof
  consent: boolean
}

export type PublicDocumentSignatureInput = DocumentSignatureInput & {
  otp?: string
}

export type DocumentSigningLinkResult = {
  url: string
}

export type DocumentSigningOtpResult = {
  sent: boolean
}

export class DocumentsResource {
  constructor(private readonly http: IHttpService) {}

  list(agent: string, params?: { search?: string; archived?: boolean }) {
    const query = new URLSearchParams()
    if (params?.search) query.set('search', params.search)
    if (params?.archived) query.set('archived', '1')
    const qs = query.toString()
    return this.http.get<Document[]>(`agents/${agent}/documents${qs ? `?${qs}` : ''}`)
  }

  create(agent: string, data: { title: string; content: string; blueprint?: string }) {
    return this.http.post<Document>(`agents/${agent}/documents`, data)
  }

  get(id: string) {
    return this.http.get<Document>(`documents/${id}`)
  }

  getShared(slug: string, password?: string) {
    const query = password ? `?password=${encodeURIComponent(password)}` : ''
    return this.http.get<Document>(`documents/shared/${encodeURIComponent(slug)}${query}`)
  }

  update(
    id: string,
    data: {
      title?: string
      content?: string
      public?: boolean
      archived?: boolean
      password?: string | null
      clearPassword?: boolean
      meta?: Record<string, unknown>
    },
  ) {
    return this.http.put<Document>(`documents/${id}`, data)
  }

  delete(id: string) {
    return this.http.delete<void>(`documents/${id}`)
  }

  trainFromUrl(agent: string, url: string) {
    return this.http.post<Document>('documents/training/url', { agent, url })
  }

  uploadFile(agentUuid: string, name: string, document: string[]) {
    return this.http.post<Document>('documents/upload', { agent: agentUuid, name, document })
  }

  getSigning(id: string) {
    return this.http.get<Document>(`documents/${id}/signing`)
  }

  attachSigningSource(id: string, mediaId: string) {
    return this.http.post<Document>(`documents/${id}/signing/source`, { mediaId })
  }

  addSigner(id: string, data: DocumentSignerInput) {
    return this.http.post<Document>(`documents/${id}/signing/signers`, data)
  }

  getSigner(id: string, signerId: string) {
    return this.http.get<DocumentSigner>(`documents/${id}/signing/signers/${signerId}`)
  }

  sendForSigning(id: string, data: DocumentSigningSendInput = {}) {
    return this.http.post<Document>(`documents/${id}/signing/send`, data)
  }

  signInternal(id: string, signerId: string, data: DocumentSignatureInput) {
    return this.http.post<Document>(`documents/${id}/signing/signers/${signerId}/sign`, data)
  }

  createWalletChallenge(id: string, signerId: string, data: WalletSigningChallengeInput) {
    return this.http.post<WalletSigningChallenge>(`documents/${id}/signing/signers/${signerId}/wallet/challenge`, data)
  }

  rotateSignerLink(id: string, signerId: string) {
    return this.http.post<DocumentSigningLinkResult>(`documents/${id}/signing/signers/${signerId}/link`, {})
  }

  voidSigning(id: string) {
    return this.http.post<Document>(`documents/${id}/signing/void`, {})
  }

  getSigningState(token: string) {
    return this.http.get<PublicDocumentSigningState>(`documents/signing/${encodeURIComponent(token)}`)
  }

  requestSigningOtp(token: string) {
    return this.http.post<DocumentSigningOtpResult>(`documents/signing/${encodeURIComponent(token)}/otp`, {})
  }

  requestPublicWalletChallenge(token: string, data: WalletSigningChallengeInput) {
    return this.http.post<WalletSigningChallenge>(`documents/signing/${encodeURIComponent(token)}/wallet/challenge`, data)
  }

  signPublic(token: string, data: PublicDocumentSignatureInput) {
    return this.http.post<PublicDocumentSigningState>(`documents/signing/${encodeURIComponent(token)}/sign`, data)
  }
}
