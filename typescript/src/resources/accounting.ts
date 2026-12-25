import type { IHttpService } from '@joai/core'

export type LedgerAccountType = 'asset' | 'liability' | 'equity' | 'revenue' | 'expense'

export type LedgerAccountRole = 'bank' | 'cash' | 'receivable' | 'payable' | 'input_vat' | 'output_vat' | 'private'

export type LedgerAccount = {
  id: string
  code: string
  name: string
  type: LedgerAccountType
  role: LedgerAccountRole | null
  defaultTaxCodeId: string | null
  archivedAt: string | null
}

export type LedgerTaxCodeKind = 'standard' | 'reverse_charge' | 'exempt' | 'none' | 'acquisition'

export type LedgerTaxCode = {
  id: string
  code: string
  rate: number
  kind: LedgerTaxCodeKind
  vatReportFields: Record<string, boolean | 'input' | 'output'>
  system: boolean
}

export type LedgerEntrySourceType = 'order' | 'manual' | 'reversal' | 'depreciation' | 'disposal'

export type AccountingSource = 'user' | 'agent' | 'import' | 'automation'

export type LedgerEntryLine = {
  id: number
  accountId: string
  accountCode: string | null
  accountName: string | null
  debit: number
  credit: number
  taxCodeId: string | null
  taxCode: string | null
  taxBase: number
  taxAmount: number
  contactId: string | null
  currency: string
  originalAmount: number
  exchangeRate: number
  position: number
}

export type LedgerEntry = {
  id: string
  fiscalYear: number
  number: number
  bookedAt: string
  documentDate: string | null
  text: string
  documentMediaId: string | null
  sourceType: LedgerEntrySourceType
  sourceId: string | null
  reversesEntryId: string | null
  createdBy: string | null
  source: AccountingSource
  approvalReference: string | null
  createdAt: string | null
  lines: LedgerEntryLine[]
}

export type LedgerEntryListParams = {
  from?: string
  to?: string
  sourceType?: LedgerEntrySourceType
  sourceId?: string
  accountId?: string
  page?: number
  perPage?: number
}

export type LedgerVatSummaryField = {
  base: number
  tax: number
}

export type LedgerVatSummaryTaxCode = {
  code: string
  rate: number
  kind: LedgerTaxCodeKind
  base: number
  tax: number
}

export type LedgerVatSummary = {
  from: string
  to: string
  fields: Record<string, LedgerVatSummaryField>
  taxCodes: LedgerVatSummaryTaxCode[]
}


export type BankAccountProvider = 'manual' | 'csv' | 'n26' | 'erste_george' | 'raiffeisen' | 'bawag'

export type BankTransactionStatus = 'open' | 'matched' | 'booked' | 'ignored'

export type BankAccount = {
  id: string
  name: string
  iban: string
  bic: string | null
  currency: string
  provider: BankAccountProvider
  openingBalance: number
  openingBalanceDate: string | null
  ledgerAccountId: string
  ledgerAccountCode: string | null
  importMapping: Record<string, string> | null
  createdAt: string | null
}

export type BankTransaction = {
  id: string
  bankAccountId: string
  bankAccountName: string | null
  bookedAt: string
  valueDate: string | null
  amount: number
  currency: string
  counterpartyName: string | null
  counterpartyIban: string | null
  reference: string | null
  endToEndId: string | null
  externalId: string
  status: BankTransactionStatus
  rawPayload: Record<string, unknown> | null
  createdAt: string | null
}

export type BankImport = {
  id: string
  bankAccountId: string
  source: string
  fileName: string | null
  importedCount: number
  skippedCount: number
  duplicateCount: number
  createdBy: string | null
  createdAt: string | null
}

export type BankImporter = {
  key: string
  name: string
  file: boolean
  live: boolean
}

export type BankTransactionListParams = {
  bankAccountId?: string
  status?: BankTransactionStatus
  from?: string
  to?: string
  search?: string
  page?: number
  perPage?: number
}

export type BankImportRow = {
  bookedAt: string
  valueDate: string | null
  amount: number
  currency: string
  counterpartyName: string | null
  counterpartyIban: string | null
  reference: string | null
  endToEndId: string | null
  externalId: string | null
  rawPayload: Record<string, unknown> | null
}

export type BankImportIssue = {
  code: string
  message: string
  line?: number
}

export type BankImportPreview = {
  source: string
  headers: string[]
  rows: BankImportRow[]
  errors: BankImportIssue[]
  warnings: BankImportIssue[]
  skipped: number
  requiresMapping: boolean
}

export type BankImportResult = {
  import: BankImport
  errors: BankImportIssue[]
  warnings: BankImportIssue[]
}

export type CreateBankAccountInput = {
  name: string
  iban: string
  bic?: string | null
  currency: string
  ledgerAccountId: string
  provider?: BankAccountProvider
  openingBalance?: number
  openingBalanceDate?: string | null
  importMapping?: Record<string, string> | null
}

export type UpdateBankAccountInput = Partial<CreateBankAccountInput>

export type FixedAssetStatus = 'active' | 'disposed'

export type DepreciationMethod = 'linear' | 'none'

export type DepreciationRowStatus = 'planned' | 'booked'

export type DepreciationRunStatus = 'booked' | 'reversed'

export type FixedAssetScheduleRow = {
  fiscalYear: number
  amount: number
  months: number | null
  cumulative: number
  bookValue: number
  status: DepreciationRowStatus
  bookedAt: string | null
  runId: string | null
  ledgerEntryId: string | null
}

export type FixedAsset = {
  id: string
  number: string
  name: string
  category: string
  categoryLabel: string
  status: FixedAssetStatus
  acquiredOn: string
  cost: number
  residualValue: number
  currency: string
  usefulLifeMonths: number
  depreciationMethod: DepreciationMethod
  assetAccountId: string | null
  assetAccountCode: string | null
  assetAccountName: string | null
  depreciationAccountId: string | null
  depreciationAccountCode: string | null
  depreciationAccountName: string | null
  accumulatedDepreciationAccountId: string | null
  acquisitionLedgerEntryId: string | null
  documentMediaId: string | null
  vendorContactId: string | null
  vendorName: string | null
  openingBookValue: number | null
  depreciationStartsOn: string | null
  remainingLifeMonths: number | null
  disposedOn: string | null
  disposalProceeds: number | null
  disposalLedgerEntryId: string | null
  notes: string | null
  createdBy: string | null
  createdAt: string | null
  updatedAt: string | null
  fiscalYear: number
  bookValue: number
  cumulativeDepreciation: number
  annualDepreciation: number
  depreciationStatus: DepreciationRowStatus | null
  canEdit: boolean
  canDispose: boolean
  warnings: string[]
  schedule: FixedAssetScheduleRow[]
}

export type FixedAssetListParams = {
  fiscalYear?: number
  category?: string
  status?: FixedAssetStatus
  search?: string
  page?: number
  perPage?: number
}

export type FixedAssetAccountOption = {
  id: string
  code: string
  name: string
  type: LedgerAccountType
  role: LedgerAccountRole | null
}

export type FixedAssetCategoryOption = {
  key: string
  label: string
  assetAccountId: string | null
  assetAccountCode: string | null
  depreciationAccountId: string | null
  depreciationAccountCode: string | null
  usefulLifeMonths: number
  depreciationMethod: DepreciationMethod
}

export type FixedAssetOptions = {
  categories: FixedAssetCategoryOption[]
  gwgThreshold: number
  prorateMonths: boolean
  defaultCurrency: string
  fiscalYear: number
  assetAccounts: FixedAssetAccountOption[]
  depreciationAccounts: FixedAssetAccountOption[]
  depositAccounts: FixedAssetAccountOption[]
}

export type CreateFixedAssetInput = {
  name: string
  category: string
  acquiredOn: string
  cost: number
  number?: string | null
  residualValue?: number | null
  currency?: string
  usefulLifeMonths?: number | null
  depreciationMethod?: DepreciationMethod
  assetAccountId?: string | null
  depreciationAccountId?: string | null
  accumulatedDepreciationAccountId?: string | null
  acquisitionLedgerEntryId?: string | null
  documentMediaId?: string | null
  vendorContactId?: string | null
  vendorName?: string | null
  openingBookValue?: number | null
  depreciationStartsOn?: string | null
  remainingLifeMonths?: number | null
  notes?: string | null
}

export type UpdateFixedAssetInput = Partial<CreateFixedAssetInput>

export type DepreciationPreviewRow = {
  assetId: string
  number: string
  name: string
  category: string
  categoryLabel: string
  amount: number
  months: number | null
  cumulative: number
  bookValue: number
  status: DepreciationRowStatus
}

export type DepreciationPreviewBlocker = {
  code: string
  assetId?: string
  number?: string
  message: string
}

export type DepreciationRunSummary = {
  id: string
  fiscalYear: number
  sequence: number
  total: number
  status: DepreciationRunStatus
  ledgerEntryId: string | null
  bookedAt: string | null
}

export type DepreciationPreview = {
  fiscalYear: number
  rows: DepreciationPreviewRow[]
  total: number
  blockers: DepreciationPreviewBlocker[]
  run: DepreciationRunSummary | null
}

export type DepreciationRunRow = {
  assetId: string
  number: string
  name: string
  category: string
  amount: number
}

export type DepreciationRun = {
  id: string
  fiscalYear: number
  sequence: number
  total: number
  status: DepreciationRunStatus
  ledgerEntryId: string | null
  bookedAt: string | null
  createdAt: string | null
  rows: DepreciationRunRow[]
  entry?: LedgerEntry
}

export type DepreciationReopenResult = {
  run: DepreciationRun
  reversal: LedgerEntry
}

export type DisposalPreviewLine = {
  accountId: string
  accountCode: string
  accountName: string
  debit: number
  credit: number
  position: number
  taxCodeId?: string
  taxBase?: number
  taxAmount?: number
}

export type DisposalPreviewBlocker = {
  code: string
  message: string
}

export type DisposalPreview = {
  assetId: string
  disposedOn: string
  proceeds: number
  vat: number
  netProceeds: number
  bookValue: number
  finalDepreciation: number
  gainLoss: number
  currency: string
  taxCodeId: string | null
  taxCode: string | null
  lines: DisposalPreviewLine[]
  blockers: DisposalPreviewBlocker[]
  ready: boolean
}

export type DisposeFixedAssetInput = {
  disposedOn: string
  proceeds?: number
  taxCodeId?: string | null
  depositAccountId?: string | null
  approvalReference?: string
}

export type DisposeFixedAssetResult = {
  asset: FixedAsset
  entry: LedgerEntry | null
}

export type AssetRegisterMovements = {
  openingCost: number
  additions: number
  disposals: number
  closingCost: number
  openingCumulative: number
  depreciation: number
  disposalCumulative: number
  closingCumulative: number
  openingBookValue: number
  closingBookValue: number
}

export type AssetRegisterCategoryRow = AssetRegisterMovements & {
  key: string
  label: string
}

export type AssetRegisterAssetRow = AssetRegisterMovements & {
  assetId: string
  number: string
  name: string
  category: string
  categoryLabel: string
  acquiredOn: string
  disposedOn: string | null
  status: FixedAssetStatus
  cost: number
  residualValue: number
  usefulLifeMonths: number
  remainingLifeMonths: number | null
  depreciationMethod: DepreciationMethod
  disposalProceeds: number | null
  accountId: string | null
  accountCode: string | null
}

export type AssetRegisterReconciliationAccount = {
  accountId: string
  code: string
  name: string
  register: number
  ledger: number
  matches: boolean
}

export type AssetRegister = {
  fiscalYear: number
  from: string
  to: string
  currency: string
  categories: AssetRegisterCategoryRow[]
  assets: AssetRegisterAssetRow[]
  totals: AssetRegisterMovements
  reconciliation: {
    accounts: AssetRegisterReconciliationAccount[]
    depreciation: { register: number; ledger: number; matches: boolean }
    matches: boolean
  }
}

export type FixedAssetImportRow = {
  line: number
  number: string
  name: string
  category: string
  categoryLabel: string
  acquiredOn: string | null
  cost: number
  residualValue: number
  currency: string
  usefulLifeMonths: number
  depreciationMethod: DepreciationMethod
  depreciationStartsOn: string | null
  openingBookValue: number | null
  remainingLifeMonths: number | null
  vendorName: string | null
  notes: string | null
  valid: boolean
  duplicate: boolean
  errors: string[]
}

export type FixedAssetImportPreview = {
  rows: FixedAssetImportRow[]
  total: number
  validCount: number
  duplicateCount: number
  errorCount: number
}

export type FixedAssetImportResult = {
  imported: number
  skipped: number
  assets: FixedAsset[]
}

export class AccountingResource {
  constructor(private readonly http: IHttpService) {}

  accounts(teamSlug: string, includeArchived = false) {
    const query = includeArchived ? '?includeArchived=1' : ''
    return this.http.get<LedgerAccount[]>(`teams/${encodeURIComponent(teamSlug)}/ledger-accounts${query}`)
  }

  taxCodes(teamSlug: string) {
    return this.http.get<LedgerTaxCode[]>(`teams/${encodeURIComponent(teamSlug)}/tax-codes`)
  }

  entries(teamSlug: string, params: LedgerEntryListParams = {}) {
    const query = new URLSearchParams()
    if (params.from) query.set('from', params.from)
    if (params.to) query.set('to', params.to)
    if (params.sourceType) query.set('sourceType', params.sourceType)
    if (params.sourceId) query.set('sourceId', params.sourceId)
    if (params.accountId) query.set('accountId', params.accountId)
    if (params.page) query.set('page', String(params.page))
    if (params.perPage) query.set('perPage', String(params.perPage))
    const suffix = query.size ? `?${query.toString()}` : ''
    return this.http.get<LedgerEntry[]>(`teams/${encodeURIComponent(teamSlug)}/ledger-entries${suffix}`)
  }

  entry(teamSlug: string, entryId: string) {
    return this.http.get<LedgerEntry>(`teams/${encodeURIComponent(teamSlug)}/ledger-entries/${encodeURIComponent(entryId)}`)
  }

  vatSummary(teamSlug: string, from: string, to: string) {
    const query = new URLSearchParams({ from, to })
    return this.http.get<LedgerVatSummary>(`teams/${encodeURIComponent(teamSlug)}/vat-summary?${query.toString()}`)
  }
  bankAccounts(teamSlug: string) {
    return this.http.get<BankAccount[]>(`teams/${encodeURIComponent(teamSlug)}/bank-accounts`)
  }

  createBankAccount(teamSlug: string, data: CreateBankAccountInput) {
    return this.http.post<BankAccount>(`teams/${encodeURIComponent(teamSlug)}/bank-accounts`, data)
  }

  updateBankAccount(teamSlug: string, accountId: string, data: UpdateBankAccountInput) {
    return this.http.patch<BankAccount>(`teams/${encodeURIComponent(teamSlug)}/bank-accounts/${encodeURIComponent(accountId)}`, data)
  }

  bankTransactions(teamSlug: string, params: BankTransactionListParams = {}) {
    const query = new URLSearchParams()
    if (params.bankAccountId) query.set('bankAccountId', params.bankAccountId)
    if (params.status) query.set('status', params.status)
    if (params.from) query.set('from', params.from)
    if (params.to) query.set('to', params.to)
    if (params.search) query.set('search', params.search)
    if (params.page) query.set('page', String(params.page))
    if (params.perPage) query.set('perPage', String(params.perPage))
    const suffix = query.size ? `?${query.toString()}` : ''
    return this.http.get<BankTransaction[]>(`teams/${encodeURIComponent(teamSlug)}/bank-transactions${suffix}`)
  }

  bankTransaction(teamSlug: string, transactionId: string) {
    return this.http.get<BankTransaction>(`teams/${encodeURIComponent(teamSlug)}/bank-transactions/${encodeURIComponent(transactionId)}`)
  }

  ignoreBankTransaction(teamSlug: string, transactionId: string) {
    return this.http.post<BankTransaction>(`teams/${encodeURIComponent(teamSlug)}/bank-transactions/${encodeURIComponent(transactionId)}/ignore`, {})
  }

  bankImporters(teamSlug: string) {
    return this.http.get<BankImporter[]>(`teams/${encodeURIComponent(teamSlug)}/bank-importers`)
  }

  bankImports(teamSlug: string, params: { bankAccountId?: string; page?: number; perPage?: number } = {}) {
    const query = new URLSearchParams()
    if (params.bankAccountId) query.set('bankAccountId', params.bankAccountId)
    if (params.page) query.set('page', String(params.page))
    if (params.perPage) query.set('perPage', String(params.perPage))
    const suffix = query.size ? `?${query.toString()}` : ''
    return this.http.get<BankImport[]>(`teams/${encodeURIComponent(teamSlug)}/bank-imports${suffix}`)
  }

  previewBankImport(teamSlug: string, accountId: string, data: FormData) {
    return this.http.post<BankImportPreview>(`teams/${encodeURIComponent(teamSlug)}/bank-accounts/${encodeURIComponent(accountId)}/imports/preview`, data, { isJson: false })
  }

  importBankTransactions(teamSlug: string, accountId: string, data: FormData) {
    return this.http.post<BankImportResult>(`teams/${encodeURIComponent(teamSlug)}/bank-accounts/${encodeURIComponent(accountId)}/imports`, data, { isJson: false })
  }

  fixedAssets(teamSlug: string, params: FixedAssetListParams = {}) {
    const query = new URLSearchParams()
    if (params.fiscalYear) query.set('fiscalYear', String(params.fiscalYear))
    if (params.category) query.set('category', params.category)
    if (params.status) query.set('status', params.status)
    if (params.search) query.set('search', params.search)
    if (params.page) query.set('page', String(params.page))
    if (params.perPage) query.set('perPage', String(params.perPage))
    const suffix = query.size ? `?${query.toString()}` : ''
    return this.http.get<FixedAsset[]>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets${suffix}`)
  }

  fixedAssetOptions(teamSlug: string) {
    return this.http.get<FixedAssetOptions>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/options`)
  }

  fixedAsset(teamSlug: string, assetId: string, fiscalYear?: number) {
    const suffix = fiscalYear ? `?fiscalYear=${fiscalYear}` : ''
    return this.http.get<FixedAsset>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/${encodeURIComponent(assetId)}${suffix}`)
  }

  createFixedAsset(teamSlug: string, data: CreateFixedAssetInput) {
    return this.http.post<FixedAsset>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets`, data)
  }

  updateFixedAsset(teamSlug: string, assetId: string, data: UpdateFixedAssetInput) {
    return this.http.patch<FixedAsset>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/${encodeURIComponent(assetId)}`, data)
  }

  depreciationPreview(teamSlug: string, fiscalYear: number) {
    return this.http.get<DepreciationPreview>(`teams/${encodeURIComponent(teamSlug)}/depreciation-runs/preview?fiscalYear=${fiscalYear}`)
  }

  bookDepreciation(teamSlug: string, data: { fiscalYear: number; approvalReference?: string }) {
    return this.http.post<DepreciationRun>(`teams/${encodeURIComponent(teamSlug)}/depreciation-runs`, data)
  }

  reopenDepreciation(teamSlug: string, data: { fiscalYear: number; approvalReference?: string }) {
    return this.http.post<DepreciationReopenResult>(`teams/${encodeURIComponent(teamSlug)}/depreciation-runs/reopen`, data)
  }

  disposalPreview(teamSlug: string, assetId: string, data: { disposedOn: string; proceeds?: number; taxCodeId?: string | null; depositAccountId?: string | null }) {
    return this.http.post<DisposalPreview>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/${encodeURIComponent(assetId)}/disposal-preview`, data)
  }

  disposeFixedAsset(teamSlug: string, assetId: string, data: DisposeFixedAssetInput) {
    return this.http.post<DisposeFixedAssetResult>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/${encodeURIComponent(assetId)}/dispose`, data)
  }

  assetRegister(teamSlug: string, fiscalYear: number) {
    return this.http.get<AssetRegister>(`teams/${encodeURIComponent(teamSlug)}/asset-register?fiscalYear=${fiscalYear}`)
  }

  previewFixedAssetImport(teamSlug: string, data: FormData) {
    return this.http.post<FixedAssetImportPreview>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/import/preview`, data, { isJson: false })
  }

  importFixedAssets(teamSlug: string, data: FormData) {
    return this.http.post<FixedAssetImportResult>(`teams/${encodeURIComponent(teamSlug)}/fixed-assets/import`, data, { isJson: false })
  }
}
