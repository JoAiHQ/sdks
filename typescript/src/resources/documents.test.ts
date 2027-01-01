import type { IHttpService } from '@joai/core'
import { DocumentsResource } from './documents.ts'

function resource(overrides: Partial<IHttpService>) {
  return new DocumentsResource({ ...overrides } as unknown as IHttpService)
}

it('drives the team signing workflow through the document resource', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const post = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const documents = resource({ get, post })

  await documents.getSigning('doc_1')
  await documents.attachSigningSource('doc_1', 'media_1')
  await documents.addSigner('doc_1', { name: 'Anna', email: 'anna@example.test', role: 'external', title: 'Schriftführerin', signingOrder: 2 })
  await documents.getSigner('doc_1', 'signer_1')
  await documents.sendForSigning('doc_1', {
    sourceMediaId: 'media_1',
    signers: [{ name: 'Anna', email: 'anna@example.test', role: 'external' }],
    internalSignerId: 'signer_0',
    typedSignature: 'Maria',
  })
  await documents.signInternal('doc_1', 'signer_0', { typedSignature: 'Maria', consent: true })
  await documents.createWalletChallenge('doc_1', 'signer_0', { chain: 'ethereum', address: '0xabc' })
  await documents.rotateSignerLink('doc_1', 'signer_1')
  await documents.voidSigning('doc_1')

  expect(get).toHaveBeenNthCalledWith(1, 'documents/doc_1/signing')
  expect(post).toHaveBeenNthCalledWith(1, 'documents/doc_1/signing/source', { mediaId: 'media_1' })
  expect(post).toHaveBeenNthCalledWith(2, 'documents/doc_1/signing/signers', {
    name: 'Anna',
    email: 'anna@example.test',
    role: 'external',
    title: 'Schriftführerin',
    signingOrder: 2,
  })
  expect(get).toHaveBeenNthCalledWith(2, 'documents/doc_1/signing/signers/signer_1')
  expect(post).toHaveBeenNthCalledWith(3, 'documents/doc_1/signing/send', {
    sourceMediaId: 'media_1',
    signers: [{ name: 'Anna', email: 'anna@example.test', role: 'external' }],
    internalSignerId: 'signer_0',
    typedSignature: 'Maria',
  })
  expect(post).toHaveBeenNthCalledWith(4, 'documents/doc_1/signing/signers/signer_0/sign', { typedSignature: 'Maria', consent: true })
  expect(post).toHaveBeenNthCalledWith(5, 'documents/doc_1/signing/signers/signer_0/wallet/challenge', { chain: 'ethereum', address: '0xabc' })
  expect(post).toHaveBeenNthCalledWith(6, 'documents/doc_1/signing/signers/signer_1/link', {})
  expect(post).toHaveBeenNthCalledWith(7, 'documents/doc_1/signing/void', {})
})

it('defaults the send body and drives the public signing endpoints', async () => {
  const get = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const post = jest.fn().mockResolvedValue({ ok: true, data: {} })
  const documents = resource({ get, post })

  await documents.sendForSigning('doc_1')
  await documents.getSigningState('token/with space')
  await documents.requestSigningOtp('token/with space')
  await documents.requestPublicWalletChallenge('token/with space', { chain: 'solana', address: 'abc' })
  await documents.signPublic('token/with space', {
    otp: '123456',
    typedSignature: 'Anna',
    wallet: { chain: 'solana', address: 'abc', signature: 'sig', challengeId: 'challenge' },
    consent: true,
  })

  expect(post).toHaveBeenNthCalledWith(1, 'documents/doc_1/signing/send', {})
  expect(get).toHaveBeenCalledWith('documents/signing/token%2Fwith%20space')
  expect(post).toHaveBeenNthCalledWith(2, 'documents/signing/token%2Fwith%20space/otp', {})
  expect(post).toHaveBeenNthCalledWith(3, 'documents/signing/token%2Fwith%20space/wallet/challenge', {
    chain: 'solana',
    address: 'abc',
  })
  expect(post).toHaveBeenNthCalledWith(4, 'documents/signing/token%2Fwith%20space/sign', {
    otp: '123456',
    typedSignature: 'Anna',
    wallet: { chain: 'solana', address: 'abc', signature: 'sig', challengeId: 'challenge' },
    consent: true,
  })
})
