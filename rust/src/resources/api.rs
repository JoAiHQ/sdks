//! Resource structs and methods mirroring the TypeScript SDK surface.
#![allow(
    clippy::too_many_arguments,
    clippy::unused_async,
    clippy::useless_vec,
    clippy::needless_borrow,
    clippy::redundant_closure,
    unused_variables
)]

use crate::Result;
use crate::resources::{Resource, enc_value, render_json, render_url, value_string};
use crate::types::*;
use serde_json::{Value, json};

#[derive(Clone)]
pub struct AccountingResource(pub Resource);

impl AccountingResource {
    pub async fn accounts(
        &self,
        team_slug: Value,
        include_archived: Option<Value>,
    ) -> Result<Vec<LedgerAccount>> {
        let url = render_url(
            "teams/__a0__/ledger-accounts?includeArchived=1",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn asset_register(
        &self,
        team_slug: Value,
        fiscal_year: Value,
    ) -> Result<AssetRegister> {
        let url = render_url(
            "teams/__a0__/asset-register?fiscalYear=__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(fiscal_year.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn bank_accounts(&self, team_slug: Value) -> Result<Vec<BankAccount>> {
        let url = render_url(
            "teams/__a0__/bank-accounts",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn bank_importers(&self, team_slug: Value) -> Result<Vec<BankImporter>> {
        let url = render_url(
            "teams/__a0__/bank-importers",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn bank_imports(
        &self,
        team_slug: Value,
        params: Option<Value>,
    ) -> Result<Vec<BankImport>> {
        let url = render_url(
            "teams/__a0__/bank-imports?bankAccountId=__a1_bankAccountId__&page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_bankAccountId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("bankAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn bank_transaction(
        &self,
        team_slug: Value,
        transaction_id: Value,
    ) -> Result<BankTransaction> {
        let url = render_url(
            "teams/__a0__/bank-transactions/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(transaction_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn bank_transactions(
        &self,
        team_slug: Value,
        params: Option<Value>,
    ) -> Result<Vec<BankTransaction>> {
        let url = render_url(
            "teams/__a0__/bank-transactions?bankAccountId=__a1_bankAccountId__&status=__a1_status__&from=__a1_from__&to=__a1_to__&search=__a1_search__&page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_bankAccountId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("bankAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn book_depreciation(
        &self,
        team_slug: Value,
        data: Value,
    ) -> Result<DepreciationRun> {
        let url = render_url(
            "teams/__a0__/depreciation-runs",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_fiscalYear__",
                    value_string(
                        &(data.clone())
                            .get("fiscalYear")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_approvalReference__",
                    value_string(
                        &(data.clone())
                            .get("approvalReference")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"fiscalYear\":\"__a1_fiscalYear__\",\"approvalReference\":\"__a1_approvalReference__\"}").unwrap_or(Value::Null), &[("__a1_fiscalYear__", (data.clone()).get("fiscalYear").cloned().unwrap_or(Value::Null)), ("__a1_approvalReference__", (data.clone()).get("approvalReference").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_bank_account(&self, team_slug: Value, data: Value) -> Result<BankAccount> {
        let url = render_url(
            "teams/__a0__/bank-accounts",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_iban__",
                    value_string(&(data.clone()).get("iban").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_bic__",
                    value_string(&(data.clone()).get("bic").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_currency__",
                    value_string(
                        &(data.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_ledgerAccountId__",
                    value_string(
                        &(data.clone())
                            .get("ledgerAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_provider__",
                    value_string(
                        &(data.clone())
                            .get("provider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_openingBalance__",
                    value_string(
                        &(data.clone())
                            .get("openingBalance")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_openingBalanceDate__",
                    value_string(
                        &(data.clone())
                            .get("openingBalanceDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_importMapping__",
                    value_string(
                        &(data.clone())
                            .get("importMapping")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"iban\":\"__a1_iban__\",\"bic\":\"__a1_bic__\",\"currency\":\"__a1_currency__\",\"ledgerAccountId\":\"__a1_ledgerAccountId__\",\"provider\":\"__a1_provider__\",\"openingBalance\":\"__a1_openingBalance__\",\"openingBalanceDate\":\"__a1_openingBalanceDate__\",\"importMapping\":\"__a1_importMapping__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_iban__", (data.clone()).get("iban").cloned().unwrap_or(Value::Null)), ("__a1_bic__", (data.clone()).get("bic").cloned().unwrap_or(Value::Null)), ("__a1_currency__", (data.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a1_ledgerAccountId__", (data.clone()).get("ledgerAccountId").cloned().unwrap_or(Value::Null)), ("__a1_provider__", (data.clone()).get("provider").cloned().unwrap_or(Value::Null)), ("__a1_openingBalance__", (data.clone()).get("openingBalance").cloned().unwrap_or(Value::Null)), ("__a1_openingBalanceDate__", (data.clone()).get("openingBalanceDate").cloned().unwrap_or(Value::Null)), ("__a1_importMapping__", (data.clone()).get("importMapping").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_fixed_asset(&self, team_slug: Value, data: Value) -> Result<FixedAsset> {
        let url = render_url(
            "teams/__a0__/fixed-assets",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_category__",
                    value_string(
                        &(data.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_acquiredOn__",
                    value_string(
                        &(data.clone())
                            .get("acquiredOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_cost__",
                    value_string(&(data.clone()).get("cost").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_number__",
                    value_string(&(data.clone()).get("number").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_residualValue__",
                    value_string(
                        &(data.clone())
                            .get("residualValue")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_currency__",
                    value_string(
                        &(data.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_usefulLifeMonths__",
                    value_string(
                        &(data.clone())
                            .get("usefulLifeMonths")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_depreciationMethod__",
                    value_string(
                        &(data.clone())
                            .get("depreciationMethod")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_assetAccountId__",
                    value_string(
                        &(data.clone())
                            .get("assetAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_depreciationAccountId__",
                    value_string(
                        &(data.clone())
                            .get("depreciationAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_accumulatedDepreciationAccountId__",
                    value_string(
                        &(data.clone())
                            .get("accumulatedDepreciationAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_acquisitionLedgerEntryId__",
                    value_string(
                        &(data.clone())
                            .get("acquisitionLedgerEntryId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_documentMediaId__",
                    value_string(
                        &(data.clone())
                            .get("documentMediaId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_vendorContactId__",
                    value_string(
                        &(data.clone())
                            .get("vendorContactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_vendorName__",
                    value_string(
                        &(data.clone())
                            .get("vendorName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_openingBookValue__",
                    value_string(
                        &(data.clone())
                            .get("openingBookValue")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_depreciationStartsOn__",
                    value_string(
                        &(data.clone())
                            .get("depreciationStartsOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_remainingLifeMonths__",
                    value_string(
                        &(data.clone())
                            .get("remainingLifeMonths")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"category\":\"__a1_category__\",\"acquiredOn\":\"__a1_acquiredOn__\",\"cost\":\"__a1_cost__\",\"number\":\"__a1_number__\",\"residualValue\":\"__a1_residualValue__\",\"currency\":\"__a1_currency__\",\"usefulLifeMonths\":\"__a1_usefulLifeMonths__\",\"depreciationMethod\":\"__a1_depreciationMethod__\",\"assetAccountId\":\"__a1_assetAccountId__\",\"depreciationAccountId\":\"__a1_depreciationAccountId__\",\"accumulatedDepreciationAccountId\":\"__a1_accumulatedDepreciationAccountId__\",\"acquisitionLedgerEntryId\":\"__a1_acquisitionLedgerEntryId__\",\"documentMediaId\":\"__a1_documentMediaId__\",\"vendorContactId\":\"__a1_vendorContactId__\",\"vendorName\":\"__a1_vendorName__\",\"openingBookValue\":\"__a1_openingBookValue__\",\"depreciationStartsOn\":\"__a1_depreciationStartsOn__\",\"remainingLifeMonths\":\"__a1_remainingLifeMonths__\",\"notes\":\"__a1_notes__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_category__", (data.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a1_acquiredOn__", (data.clone()).get("acquiredOn").cloned().unwrap_or(Value::Null)), ("__a1_cost__", (data.clone()).get("cost").cloned().unwrap_or(Value::Null)), ("__a1_number__", (data.clone()).get("number").cloned().unwrap_or(Value::Null)), ("__a1_residualValue__", (data.clone()).get("residualValue").cloned().unwrap_or(Value::Null)), ("__a1_currency__", (data.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a1_usefulLifeMonths__", (data.clone()).get("usefulLifeMonths").cloned().unwrap_or(Value::Null)), ("__a1_depreciationMethod__", (data.clone()).get("depreciationMethod").cloned().unwrap_or(Value::Null)), ("__a1_assetAccountId__", (data.clone()).get("assetAccountId").cloned().unwrap_or(Value::Null)), ("__a1_depreciationAccountId__", (data.clone()).get("depreciationAccountId").cloned().unwrap_or(Value::Null)), ("__a1_accumulatedDepreciationAccountId__", (data.clone()).get("accumulatedDepreciationAccountId").cloned().unwrap_or(Value::Null)), ("__a1_acquisitionLedgerEntryId__", (data.clone()).get("acquisitionLedgerEntryId").cloned().unwrap_or(Value::Null)), ("__a1_documentMediaId__", (data.clone()).get("documentMediaId").cloned().unwrap_or(Value::Null)), ("__a1_vendorContactId__", (data.clone()).get("vendorContactId").cloned().unwrap_or(Value::Null)), ("__a1_vendorName__", (data.clone()).get("vendorName").cloned().unwrap_or(Value::Null)), ("__a1_openingBookValue__", (data.clone()).get("openingBookValue").cloned().unwrap_or(Value::Null)), ("__a1_depreciationStartsOn__", (data.clone()).get("depreciationStartsOn").cloned().unwrap_or(Value::Null)), ("__a1_remainingLifeMonths__", (data.clone()).get("remainingLifeMonths").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn depreciation_preview(
        &self,
        team_slug: Value,
        fiscal_year: Value,
    ) -> Result<DepreciationPreview> {
        let url = render_url(
            "teams/__a0__/depreciation-runs/preview?fiscalYear=__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(fiscal_year.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn disposal_preview(
        &self,
        team_slug: Value,
        asset_id: Value,
        data: Value,
    ) -> Result<DisposalPreview> {
        let url = render_url(
            "teams/__a0__/fixed-assets/__a1__/disposal-preview",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(asset_id.clone()))),
                (
                    "__a2_disposedOn__",
                    value_string(
                        &(data.clone())
                            .get("disposedOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_proceeds__",
                    value_string(
                        &(data.clone())
                            .get("proceeds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_taxCodeId__",
                    value_string(
                        &(data.clone())
                            .get("taxCodeId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_depositAccountId__",
                    value_string(
                        &(data.clone())
                            .get("depositAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"disposedOn\":\"__a2_disposedOn__\",\"proceeds\":\"__a2_proceeds__\",\"taxCodeId\":\"__a2_taxCodeId__\",\"depositAccountId\":\"__a2_depositAccountId__\"}").unwrap_or(Value::Null), &[("__a2_disposedOn__", (data.clone()).get("disposedOn").cloned().unwrap_or(Value::Null)), ("__a2_proceeds__", (data.clone()).get("proceeds").cloned().unwrap_or(Value::Null)), ("__a2_taxCodeId__", (data.clone()).get("taxCodeId").cloned().unwrap_or(Value::Null)), ("__a2_depositAccountId__", (data.clone()).get("depositAccountId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn dispose_fixed_asset(
        &self,
        team_slug: Value,
        asset_id: Value,
        data: Value,
    ) -> Result<DisposeFixedAssetResult> {
        let url = render_url(
            "teams/__a0__/fixed-assets/__a1__/dispose",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(asset_id.clone()))),
                (
                    "__a2_disposedOn__",
                    value_string(
                        &(data.clone())
                            .get("disposedOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_proceeds__",
                    value_string(
                        &(data.clone())
                            .get("proceeds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_taxCodeId__",
                    value_string(
                        &(data.clone())
                            .get("taxCodeId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_depositAccountId__",
                    value_string(
                        &(data.clone())
                            .get("depositAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_approvalReference__",
                    value_string(
                        &(data.clone())
                            .get("approvalReference")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"disposedOn\":\"__a2_disposedOn__\",\"proceeds\":\"__a2_proceeds__\",\"taxCodeId\":\"__a2_taxCodeId__\",\"depositAccountId\":\"__a2_depositAccountId__\",\"approvalReference\":\"__a2_approvalReference__\"}").unwrap_or(Value::Null), &[("__a2_disposedOn__", (data.clone()).get("disposedOn").cloned().unwrap_or(Value::Null)), ("__a2_proceeds__", (data.clone()).get("proceeds").cloned().unwrap_or(Value::Null)), ("__a2_taxCodeId__", (data.clone()).get("taxCodeId").cloned().unwrap_or(Value::Null)), ("__a2_depositAccountId__", (data.clone()).get("depositAccountId").cloned().unwrap_or(Value::Null)), ("__a2_approvalReference__", (data.clone()).get("approvalReference").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn entries(
        &self,
        team_slug: Value,
        params: Option<Value>,
    ) -> Result<Vec<LedgerEntry>> {
        let url = render_url(
            "teams/__a0__/ledger-entries?from=__a1_from__&to=__a1_to__&sourceType=__a1_sourceType__&sourceId=__a1_sourceId__&accountId=__a1_accountId__&page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_sourceType__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("sourceType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_sourceId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("sourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_accountId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("accountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn entry(&self, team_slug: Value, entry_id: Value) -> Result<LedgerEntry> {
        let url = render_url(
            "teams/__a0__/ledger-entries/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(entry_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn fixed_asset(
        &self,
        team_slug: Value,
        asset_id: Value,
        fiscal_year: Option<Value>,
    ) -> Result<FixedAsset> {
        let url = render_url(
            "teams/__a0__/fixed-assets/__a1__?fiscalYear=__a2__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(asset_id.clone()))),
                (
                    "__a2__",
                    value_string(&(fiscal_year.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn fixed_asset_options(&self, team_slug: Value) -> Result<FixedAssetOptions> {
        let url = render_url(
            "teams/__a0__/fixed-assets/options",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn fixed_assets(
        &self,
        team_slug: Value,
        params: Option<Value>,
    ) -> Result<Vec<FixedAsset>> {
        let url = render_url(
            "teams/__a0__/fixed-assets?fiscalYear=__a1_fiscalYear__&category=__a1_category__&status=__a1_status__&search=__a1_search__&page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_fiscalYear__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("fiscalYear")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_category__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn ignore_bank_transaction(
        &self,
        team_slug: Value,
        transaction_id: Value,
    ) -> Result<BankTransaction> {
        let url = render_url(
            "teams/__a0__/bank-transactions/__a1__/ignore",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(transaction_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn import_bank_transactions(
        &self,
        team_slug: Value,
        account_id: Value,
        data: Value,
    ) -> Result<BankImportResult> {
        let url = render_url(
            "teams/__a0__/bank-accounts/__a1__/imports",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(account_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("[object Object]").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn import_fixed_assets(
        &self,
        team_slug: Value,
        data: Value,
    ) -> Result<FixedAssetImportResult> {
        let url = render_url(
            "teams/__a0__/fixed-assets/import",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("[object Object]").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn preview_bank_import(
        &self,
        team_slug: Value,
        account_id: Value,
        data: Value,
    ) -> Result<BankImportPreview> {
        let url = render_url(
            "teams/__a0__/bank-accounts/__a1__/imports/preview",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(account_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("[object Object]").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn preview_fixed_asset_import(
        &self,
        team_slug: Value,
        data: Value,
    ) -> Result<FixedAssetImportPreview> {
        let url = render_url(
            "teams/__a0__/fixed-assets/import/preview",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("[object Object]").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn reopen_depreciation(
        &self,
        team_slug: Value,
        data: Value,
    ) -> Result<DepreciationReopenResult> {
        let url = render_url(
            "teams/__a0__/depreciation-runs/reopen",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_fiscalYear__",
                    value_string(
                        &(data.clone())
                            .get("fiscalYear")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_approvalReference__",
                    value_string(
                        &(data.clone())
                            .get("approvalReference")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"fiscalYear\":\"__a1_fiscalYear__\",\"approvalReference\":\"__a1_approvalReference__\"}").unwrap_or(Value::Null), &[("__a1_fiscalYear__", (data.clone()).get("fiscalYear").cloned().unwrap_or(Value::Null)), ("__a1_approvalReference__", (data.clone()).get("approvalReference").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn tax_codes(&self, team_slug: Value) -> Result<Vec<LedgerTaxCode>> {
        let url = render_url(
            "teams/__a0__/tax-codes",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update_bank_account(
        &self,
        team_slug: Value,
        account_id: Value,
        data: Value,
    ) -> Result<BankAccount> {
        let url = render_url(
            "teams/__a0__/bank-accounts/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(account_id.clone()))),
                (
                    "__a2_fiscalYear__",
                    value_string(
                        &(data.clone())
                            .get("fiscalYear")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_months__",
                    value_string(&(data.clone()).get("months").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_cumulative__",
                    value_string(
                        &(data.clone())
                            .get("cumulative")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_bookValue__",
                    value_string(
                        &(data.clone())
                            .get("bookValue")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_bookedAt__",
                    value_string(
                        &(data.clone())
                            .get("bookedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_runId__",
                    value_string(&(data.clone()).get("runId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_ledgerEntryId__",
                    value_string(
                        &(data.clone())
                            .get("ledgerEntryId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"fiscalYear\":\"__a2_fiscalYear__\",\"amount\":\"__a2_amount__\",\"months\":\"__a2_months__\",\"cumulative\":\"__a2_cumulative__\",\"bookValue\":\"__a2_bookValue__\",\"status\":\"__a2_status__\",\"bookedAt\":\"__a2_bookedAt__\",\"runId\":\"__a2_runId__\",\"ledgerEntryId\":\"__a2_ledgerEntryId__\"}").unwrap_or(Value::Null), &[("__a2_fiscalYear__", (data.clone()).get("fiscalYear").cloned().unwrap_or(Value::Null)), ("__a2_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a2_months__", (data.clone()).get("months").cloned().unwrap_or(Value::Null)), ("__a2_cumulative__", (data.clone()).get("cumulative").cloned().unwrap_or(Value::Null)), ("__a2_bookValue__", (data.clone()).get("bookValue").cloned().unwrap_or(Value::Null)), ("__a2_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a2_bookedAt__", (data.clone()).get("bookedAt").cloned().unwrap_or(Value::Null)), ("__a2_runId__", (data.clone()).get("runId").cloned().unwrap_or(Value::Null)), ("__a2_ledgerEntryId__", (data.clone()).get("ledgerEntryId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_fixed_asset(
        &self,
        team_slug: Value,
        asset_id: Value,
        data: Value,
    ) -> Result<FixedAsset> {
        let url = render_url(
            "teams/__a0__/fixed-assets/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(asset_id.clone()))),
                (
                    "__a2_assetId__",
                    value_string(
                        &(data.clone())
                            .get("assetId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_number__",
                    value_string(&(data.clone()).get("number").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_category__",
                    value_string(
                        &(data.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_categoryLabel__",
                    value_string(
                        &(data.clone())
                            .get("categoryLabel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_months__",
                    value_string(&(data.clone()).get("months").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_cumulative__",
                    value_string(
                        &(data.clone())
                            .get("cumulative")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_bookValue__",
                    value_string(
                        &(data.clone())
                            .get("bookValue")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"assetId\":\"__a2_assetId__\",\"number\":\"__a2_number__\",\"name\":\"__a2_name__\",\"category\":\"__a2_category__\",\"categoryLabel\":\"__a2_categoryLabel__\",\"amount\":\"__a2_amount__\",\"months\":\"__a2_months__\",\"cumulative\":\"__a2_cumulative__\",\"bookValue\":\"__a2_bookValue__\",\"status\":\"__a2_status__\"}").unwrap_or(Value::Null), &[("__a2_assetId__", (data.clone()).get("assetId").cloned().unwrap_or(Value::Null)), ("__a2_number__", (data.clone()).get("number").cloned().unwrap_or(Value::Null)), ("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_category__", (data.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a2_categoryLabel__", (data.clone()).get("categoryLabel").cloned().unwrap_or(Value::Null)), ("__a2_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a2_months__", (data.clone()).get("months").cloned().unwrap_or(Value::Null)), ("__a2_cumulative__", (data.clone()).get("cumulative").cloned().unwrap_or(Value::Null)), ("__a2_bookValue__", (data.clone()).get("bookValue").cloned().unwrap_or(Value::Null)), ("__a2_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn vat_summary(
        &self,
        team_slug: Value,
        from: Value,
        to: Value,
    ) -> Result<LedgerVatSummary> {
        let url = render_url(
            "teams/__a0__/vat-summary?from=__a1__&to=__a2__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(from.clone()))),
                ("__a2__", value_string(&(to.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct AdsResource(pub Resource);

impl AdsResource {
    pub async fn accounts(&self) -> Result<Vec<AdAccount>> {
        let url = "ads/accounts";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn actions(&self, params: Option<Value>) -> Result<Vec<AdAction>> {
        let url = render_url(
            "ads/actions?experimentId=__a0_experimentId__&type=__a0_type__&status=__a0_status__",
            &[
                (
                    "__a0_experimentId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("experimentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn add_audience_members(&self, id: Value, members: Value) -> Result<AdAudience> {
        let url = render_url(
            "ads/audiences/__a0__/members",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(members.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"members\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (members.clone()))],
                )),
            )
            .await
    }
    pub async fn audience(&self, id: Value) -> Result<AdAudience> {
        let url = render_url(
            "ads/audiences/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn audiences(&self) -> Result<Vec<AdAudience>> {
        let url = "ads/audiences";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn campaign(&self, id: Value) -> Result<AdCampaign> {
        let url = render_url(
            "ads/campaigns/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn campaigns(&self, params: Option<Value>) -> Result<Vec<AdCampaign>> {
        let url = render_url(
            "ads/campaigns?status=__a0_status__",
            &[(
                "__a0_status__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("status")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create_account(&self, payload: Value) -> Result<AdAccount> {
        let url = render_url(
            "ads/accounts",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_platform__",
                    value_string(
                        &(payload.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_externalAccountId__",
                    value_string(
                        &(payload.clone())
                            .get("externalAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_currency__",
                    value_string(
                        &(payload.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(payload.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_credentials__",
                    value_string(
                        &(payload.clone())
                            .get("credentials")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_capabilities__",
                    value_string(
                        &(payload.clone())
                            .get("capabilities")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"platform\":\"__a0_platform__\",\"externalAccountId\":\"__a0_externalAccountId__\",\"currency\":\"__a0_currency__\",\"timezone\":\"__a0_timezone__\",\"credentials\":\"__a0_credentials__\",\"capabilities\":\"__a0_capabilities__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_platform__", (payload.clone()).get("platform").cloned().unwrap_or(Value::Null)), ("__a0_externalAccountId__", (payload.clone()).get("externalAccountId").cloned().unwrap_or(Value::Null)), ("__a0_currency__", (payload.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (payload.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_credentials__", (payload.clone()).get("credentials").cloned().unwrap_or(Value::Null)), ("__a0_capabilities__", (payload.clone()).get("capabilities").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_audience(&self, payload: Value) -> Result<AdAudience> {
        let url = render_url(
            "ads/audiences",
            &[
                (
                    "__a0_adAccountId__",
                    value_string(
                        &(payload.clone())
                            .get("adAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_source__",
                    value_string(
                        &(payload.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_retentionDays__",
                    value_string(
                        &(payload.clone())
                            .get("retentionDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_refreshIntervalHours__",
                    value_string(
                        &(payload.clone())
                            .get("refreshIntervalHours")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"adAccountId\":\"__a0_adAccountId__\",\"name\":\"__a0_name__\",\"type\":\"__a0_type__\",\"source\":\"__a0_source__\",\"retentionDays\":\"__a0_retentionDays__\",\"refreshIntervalHours\":\"__a0_refreshIntervalHours__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_adAccountId__", (payload.clone()).get("adAccountId").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_source__", (payload.clone()).get("source").cloned().unwrap_or(Value::Null)), ("__a0_retentionDays__", (payload.clone()).get("retentionDays").cloned().unwrap_or(Value::Null)), ("__a0_refreshIntervalHours__", (payload.clone()).get("refreshIntervalHours").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_campaign(&self, payload: Value) -> Result<AdCampaign> {
        let url = render_url(
            "ads/campaigns",
            &[
                (
                    "__a0_accountId__",
                    value_string(
                        &(payload.clone())
                            .get("accountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_market__",
                    value_string(
                        &(payload.clone())
                            .get("market")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_objective__",
                    value_string(
                        &(payload.clone())
                            .get("objective")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_conversionEvent__",
                    value_string(
                        &(payload.clone())
                            .get("conversionEvent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_dailyBudgetCents__",
                    value_string(
                        &(payload.clone())
                            .get("dailyBudgetCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_monthlyBudgetCents__",
                    value_string(
                        &(payload.clone())
                            .get("monthlyBudgetCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_targetCpaCents__",
                    value_string(
                        &(payload.clone())
                            .get("targetCpaCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_targetRoas__",
                    value_string(
                        &(payload.clone())
                            .get("targetRoas")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_currency__",
                    value_string(
                        &(payload.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_entryUrl__",
                    value_string(
                        &(payload.clone())
                            .get("entryUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_awarenessStage__",
                    value_string(
                        &(payload.clone())
                            .get("awarenessStage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_startsAt__",
                    value_string(
                        &(payload.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endsAt__",
                    value_string(
                        &(payload.clone())
                            .get("endsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"accountId\":\"__a0_accountId__\",\"name\":\"__a0_name__\",\"market\":\"__a0_market__\",\"language\":\"__a0_language__\",\"objective\":\"__a0_objective__\",\"conversionEvent\":\"__a0_conversionEvent__\",\"dailyBudgetCents\":\"__a0_dailyBudgetCents__\",\"monthlyBudgetCents\":\"__a0_monthlyBudgetCents__\",\"targetCpaCents\":\"__a0_targetCpaCents__\",\"targetRoas\":\"__a0_targetRoas__\",\"currency\":\"__a0_currency__\",\"entryUrl\":\"__a0_entryUrl__\",\"awarenessStage\":\"__a0_awarenessStage__\",\"startsAt\":\"__a0_startsAt__\",\"endsAt\":\"__a0_endsAt__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_accountId__", (payload.clone()).get("accountId").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_market__", (payload.clone()).get("market").cloned().unwrap_or(Value::Null)), ("__a0_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a0_objective__", (payload.clone()).get("objective").cloned().unwrap_or(Value::Null)), ("__a0_conversionEvent__", (payload.clone()).get("conversionEvent").cloned().unwrap_or(Value::Null)), ("__a0_dailyBudgetCents__", (payload.clone()).get("dailyBudgetCents").cloned().unwrap_or(Value::Null)), ("__a0_monthlyBudgetCents__", (payload.clone()).get("monthlyBudgetCents").cloned().unwrap_or(Value::Null)), ("__a0_targetCpaCents__", (payload.clone()).get("targetCpaCents").cloned().unwrap_or(Value::Null)), ("__a0_targetRoas__", (payload.clone()).get("targetRoas").cloned().unwrap_or(Value::Null)), ("__a0_currency__", (payload.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a0_entryUrl__", (payload.clone()).get("entryUrl").cloned().unwrap_or(Value::Null)), ("__a0_awarenessStage__", (payload.clone()).get("awarenessStage").cloned().unwrap_or(Value::Null)), ("__a0_startsAt__", (payload.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a0_endsAt__", (payload.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_creative(&self, payload: Value) -> Result<AdCreative> {
        let url = render_url(
            "ads/creatives",
            &[
                (
                    "__a0_concept__",
                    value_string(
                        &(payload.clone())
                            .get("concept")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_hook__",
                    value_string(
                        &(payload.clone())
                            .get("hook")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_headline__",
                    value_string(
                        &(payload.clone())
                            .get("headline")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_primaryText__",
                    value_string(
                        &(payload.clone())
                            .get("primaryText")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_callToAction__",
                    value_string(
                        &(payload.clone())
                            .get("callToAction")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_destinationUrl__",
                    value_string(
                        &(payload.clone())
                            .get("destinationUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_awarenessStage__",
                    value_string(
                        &(payload.clone())
                            .get("awarenessStage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_format__",
                    value_string(
                        &(payload.clone())
                            .get("format")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_claimsSource__",
                    value_string(
                        &(payload.clone())
                            .get("claimsSource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"concept\":\"__a0_concept__\",\"hook\":\"__a0_hook__\",\"headline\":\"__a0_headline__\",\"primaryText\":\"__a0_primaryText__\",\"description\":\"__a0_description__\",\"callToAction\":\"__a0_callToAction__\",\"destinationUrl\":\"__a0_destinationUrl__\",\"awarenessStage\":\"__a0_awarenessStage__\",\"format\":\"__a0_format__\",\"claimsSource\":\"__a0_claimsSource__\",\"status\":\"__a0_status__\",\"media\":\"__a0_media__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_concept__", (payload.clone()).get("concept").cloned().unwrap_or(Value::Null)), ("__a0_hook__", (payload.clone()).get("hook").cloned().unwrap_or(Value::Null)), ("__a0_headline__", (payload.clone()).get("headline").cloned().unwrap_or(Value::Null)), ("__a0_primaryText__", (payload.clone()).get("primaryText").cloned().unwrap_or(Value::Null)), ("__a0_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_callToAction__", (payload.clone()).get("callToAction").cloned().unwrap_or(Value::Null)), ("__a0_destinationUrl__", (payload.clone()).get("destinationUrl").cloned().unwrap_or(Value::Null)), ("__a0_awarenessStage__", (payload.clone()).get("awarenessStage").cloned().unwrap_or(Value::Null)), ("__a0_format__", (payload.clone()).get("format").cloned().unwrap_or(Value::Null)), ("__a0_claimsSource__", (payload.clone()).get("claimsSource").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_experiment(&self, payload: Value) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments",
            &[
                (
                    "__a0_id__",
                    value_string(&(payload.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_slug__",
                    value_string(
                        &(payload.clone())
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_email__",
                    value_string(
                        &(payload.clone())
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(payload.clone())
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(payload.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(payload.clone())
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_from__",
                    value_string(
                        &(payload.clone())
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(&(payload.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_date__",
                    value_string(
                        &(payload.clone())
                            .get("date")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(payload.clone())
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(payload.clone())
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_userId__",
                    value_string(
                        &(payload.clone())
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_value__",
                    value_string(
                        &(payload.clone())
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a0_id__\",\"name\":\"__a0_name__\",\"slug\":\"__a0_slug__\",\"email\":\"__a0_email__\",\"page\":\"__a0_page__\",\"perPage\":\"__a0_perPage__\",\"search\":\"__a0_search__\",\"type\":\"__a0_type__\",\"status\":\"__a0_status__\",\"from\":\"__a0_from__\",\"to\":\"__a0_to__\",\"date\":\"__a0_date__\",\"limit\":\"__a0_limit__\",\"team\":\"__a0_team__\",\"userId\":\"__a0_userId__\",\"agentId\":\"__a0_agentId__\",\"value\":\"__a0_value__\"}").unwrap_or(Value::Null), &[("__a0_id__", (payload.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (payload.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_email__", (payload.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_page__", (payload.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a0_perPage__", (payload.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a0_search__", (payload.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a0_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_from__", (payload.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a0_to__", (payload.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a0_date__", (payload.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a0_limit__", (payload.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a0_team__", (payload.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_userId__", (payload.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_value__", (payload.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn creative(&self, id: Value) -> Result<AdCreative> {
        let url = render_url(
            "ads/creatives/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn creatives(&self) -> Result<Vec<AdCreative>> {
        let url = "ads/creatives";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn delete_audience(&self, id: Value) -> Result<AdsDeleteAudience> {
        let url = render_url(
            "ads/audiences/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn events(&self, params: Option<Value>) -> Result<Vec<AdEvent>> {
        let url = render_url(
            "ads/events?eventName=__a0_eventName__",
            &[(
                "__a0_eventName__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("eventName")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn experiment(&self, id: Value) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn experiments(&self, params: Option<Value>) -> Result<Vec<AdExperiment>> {
        let url = render_url(
            "ads/experiments?campaignId=__a0_campaignId__&status=__a0_status__",
            &[
                (
                    "__a0_campaignId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("campaignId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn launch_experiment(&self, id: Value) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments/__a0__/launch",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn overview(&self, params: Option<Value>) -> Result<AdOverview> {
        let url = render_url(
            "ads/overview?from=__a0_from__&to=__a0_to__",
            &[
                (
                    "__a0_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pause_experiment(
        &self,
        id: Value,
        payload: Option<Value>,
    ) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments/__a0__/pause",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_reason__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"reason\":\"__a1_reason__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_reason__",
                        (payload.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn performance(&self, params: Option<Value>) -> Result<Vec<AdPerformanceRow>> {
        let url = render_url(
            "ads/performance?from=__a0_from__&to=__a0_to__&campaignId=__a0_campaignId__",
            &[
                (
                    "__a0_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_campaignId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("campaignId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn policy(&self) -> Result<AdPolicy> {
        let url = "ads/policy";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn providers(&self) -> Result<Vec<AdProviderDefinition>> {
        let url = "ads/providers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn recommendations(&self) -> Result<Vec<AdRecommendation>> {
        let url = "ads/recommendations";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn record_conversion(&self, payload: Value) -> Result<AdConversion> {
        let url = render_url(
            "ads/conversions",
            &[
                (
                    "__a0_externalRef__",
                    value_string(
                        &(payload.clone())
                            .get("externalRef")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_eventType__",
                    value_string(
                        &(payload.clone())
                            .get("eventType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_valueCents__",
                    value_string(
                        &(payload.clone())
                            .get("valueCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_currency__",
                    value_string(
                        &(payload.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_clickId__",
                    value_string(
                        &(payload.clone())
                            .get("clickId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_matchedBy__",
                    value_string(
                        &(payload.clone())
                            .get("matchedBy")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_occurredAt__",
                    value_string(
                        &(payload.clone())
                            .get("occurredAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_platform__",
                    value_string(
                        &(payload.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_adId__",
                    value_string(
                        &(payload.clone())
                            .get("adId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_experimentId__",
                    value_string(
                        &(payload.clone())
                            .get("experimentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_campaignId__",
                    value_string(
                        &(payload.clone())
                            .get("campaignId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"externalRef\":\"__a0_externalRef__\",\"eventType\":\"__a0_eventType__\",\"status\":\"__a0_status__\",\"valueCents\":\"__a0_valueCents__\",\"currency\":\"__a0_currency__\",\"clickId\":\"__a0_clickId__\",\"matchedBy\":\"__a0_matchedBy__\",\"occurredAt\":\"__a0_occurredAt__\",\"platform\":\"__a0_platform__\",\"adId\":\"__a0_adId__\",\"experimentId\":\"__a0_experimentId__\",\"campaignId\":\"__a0_campaignId__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_externalRef__", (payload.clone()).get("externalRef").cloned().unwrap_or(Value::Null)), ("__a0_eventType__", (payload.clone()).get("eventType").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_valueCents__", (payload.clone()).get("valueCents").cloned().unwrap_or(Value::Null)), ("__a0_currency__", (payload.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a0_clickId__", (payload.clone()).get("clickId").cloned().unwrap_or(Value::Null)), ("__a0_matchedBy__", (payload.clone()).get("matchedBy").cloned().unwrap_or(Value::Null)), ("__a0_occurredAt__", (payload.clone()).get("occurredAt").cloned().unwrap_or(Value::Null)), ("__a0_platform__", (payload.clone()).get("platform").cloned().unwrap_or(Value::Null)), ("__a0_adId__", (payload.clone()).get("adId").cloned().unwrap_or(Value::Null)), ("__a0_experimentId__", (payload.clone()).get("experimentId").cloned().unwrap_or(Value::Null)), ("__a0_campaignId__", (payload.clone()).get("campaignId").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn record_event(&self, payload: Value) -> Result<AdEvent> {
        let url = render_url(
            "ads/events",
            &[
                (
                    "__a0_externalId__",
                    value_string(
                        &(payload.clone())
                            .get("externalId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_eventName__",
                    value_string(
                        &(payload.clone())
                            .get("eventName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_occurredAt__",
                    value_string(
                        &(payload.clone())
                            .get("occurredAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_visitorId__",
                    value_string(
                        &(payload.clone())
                            .get("visitorId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_email__",
                    value_string(
                        &(payload.clone())
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_phone__",
                    value_string(
                        &(payload.clone())
                            .get("phone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_valueCents__",
                    value_string(
                        &(payload.clone())
                            .get("valueCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_currency__",
                    value_string(
                        &(payload.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_url__",
                    value_string(&(payload.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_referrer__",
                    value_string(
                        &(payload.clone())
                            .get("referrer")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_clickId__",
                    value_string(
                        &(payload.clone())
                            .get("clickId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_utmSource__",
                    value_string(
                        &(payload.clone())
                            .get("utmSource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_utmMedium__",
                    value_string(
                        &(payload.clone())
                            .get("utmMedium")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_utmCampaign__",
                    value_string(
                        &(payload.clone())
                            .get("utmCampaign")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_utmContent__",
                    value_string(
                        &(payload.clone())
                            .get("utmContent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_utmTerm__",
                    value_string(
                        &(payload.clone())
                            .get("utmTerm")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_campaignId__",
                    value_string(
                        &(payload.clone())
                            .get("campaignId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_experimentId__",
                    value_string(
                        &(payload.clone())
                            .get("experimentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_adId__",
                    value_string(
                        &(payload.clone())
                            .get("adId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"externalId\":\"__a0_externalId__\",\"eventName\":\"__a0_eventName__\",\"occurredAt\":\"__a0_occurredAt__\",\"visitorId\":\"__a0_visitorId__\",\"contactId\":\"__a0_contactId__\",\"email\":\"__a0_email__\",\"phone\":\"__a0_phone__\",\"valueCents\":\"__a0_valueCents__\",\"currency\":\"__a0_currency__\",\"url\":\"__a0_url__\",\"referrer\":\"__a0_referrer__\",\"clickId\":\"__a0_clickId__\",\"utmSource\":\"__a0_utmSource__\",\"utmMedium\":\"__a0_utmMedium__\",\"utmCampaign\":\"__a0_utmCampaign__\",\"utmContent\":\"__a0_utmContent__\",\"utmTerm\":\"__a0_utmTerm__\",\"campaignId\":\"__a0_campaignId__\",\"experimentId\":\"__a0_experimentId__\",\"adId\":\"__a0_adId__\",\"meta\":\"__a0_meta__\"}").unwrap_or(Value::Null), &[("__a0_externalId__", (payload.clone()).get("externalId").cloned().unwrap_or(Value::Null)), ("__a0_eventName__", (payload.clone()).get("eventName").cloned().unwrap_or(Value::Null)), ("__a0_occurredAt__", (payload.clone()).get("occurredAt").cloned().unwrap_or(Value::Null)), ("__a0_visitorId__", (payload.clone()).get("visitorId").cloned().unwrap_or(Value::Null)), ("__a0_contactId__", (payload.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_email__", (payload.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_phone__", (payload.clone()).get("phone").cloned().unwrap_or(Value::Null)), ("__a0_valueCents__", (payload.clone()).get("valueCents").cloned().unwrap_or(Value::Null)), ("__a0_currency__", (payload.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a0_url__", (payload.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a0_referrer__", (payload.clone()).get("referrer").cloned().unwrap_or(Value::Null)), ("__a0_clickId__", (payload.clone()).get("clickId").cloned().unwrap_or(Value::Null)), ("__a0_utmSource__", (payload.clone()).get("utmSource").cloned().unwrap_or(Value::Null)), ("__a0_utmMedium__", (payload.clone()).get("utmMedium").cloned().unwrap_or(Value::Null)), ("__a0_utmCampaign__", (payload.clone()).get("utmCampaign").cloned().unwrap_or(Value::Null)), ("__a0_utmContent__", (payload.clone()).get("utmContent").cloned().unwrap_or(Value::Null)), ("__a0_utmTerm__", (payload.clone()).get("utmTerm").cloned().unwrap_or(Value::Null)), ("__a0_campaignId__", (payload.clone()).get("campaignId").cloned().unwrap_or(Value::Null)), ("__a0_experimentId__", (payload.clone()).get("experimentId").cloned().unwrap_or(Value::Null)), ("__a0_adId__", (payload.clone()).get("adId").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn start_o_auth(
        &self,
        platform: Value,
        return_origin: Option<Value>,
    ) -> Result<AdsStartOAuth> {
        let url = render_url(
            "ads/oauth/[object Object]/start",
            &[(
                "__a1__",
                value_string(&(return_origin.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"returnOrigin\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (return_origin.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
    pub async fn sync_account(&self, id: Value, payload: Option<Value>) -> Result<AdsSyncAccount> {
        let url = render_url(
            "ads/accounts/__a0__/sync",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_from__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"from\":\"__a1_from__\",\"to\":\"__a1_to__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_from__",
                            (payload.clone().unwrap_or(Value::Null))
                                .get("from")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_to__",
                            (payload.clone().unwrap_or(Value::Null))
                                .get("to")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn sync_audience(&self, id: Value) -> Result<AdAudience> {
        let url = render_url(
            "ads/audiences/__a0__/sync",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update_account(&self, id: Value, payload: Value) -> Result<AdAccount> {
        let url = render_url(
            "ads/accounts/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"__a1_status__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_status__",
                        (payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn update_audience(&self, id: Value, payload: Value) -> Result<AdAudience> {
        let url = render_url(
            "ads/audiences/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_source__",
                    value_string(
                        &(payload.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"source\":\"__a1_source__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_source__",
                        (payload.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn update_campaign(&self, id: Value, payload: Value) -> Result<AdCampaign> {
        let url = render_url(
            "ads/campaigns/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"__a1_status__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_status__",
                        (payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn update_creative(&self, id: Value, payload: Value) -> Result<AdCreative> {
        let url = render_url(
            "ads/creatives/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_campaignId__",
                    value_string(
                        &(payload.clone())
                            .get("campaignId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_concept__",
                    value_string(
                        &(payload.clone())
                            .get("concept")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_hypothesis__",
                    value_string(
                        &(payload.clone())
                            .get("hypothesis")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_budgetCents__",
                    value_string(
                        &(payload.clone())
                            .get("budgetCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_targetCpaCents__",
                    value_string(
                        &(payload.clone())
                            .get("targetCpaCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_minSpendCents__",
                    value_string(
                        &(payload.clone())
                            .get("minSpendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_minConversions__",
                    value_string(
                        &(payload.clone())
                            .get("minConversions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_decisionDate__",
                    value_string(
                        &(payload.clone())
                            .get("decisionDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_startsAt__",
                    value_string(
                        &(payload.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_endsAt__",
                    value_string(
                        &(payload.clone())
                            .get("endsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_landingUrl__",
                    value_string(
                        &(payload.clone())
                            .get("landingUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_creativeIds__",
                    value_string(
                        &(payload.clone())
                            .get("creativeIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_audienceIds__",
                    value_string(
                        &(payload.clone())
                            .get("audienceIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_excludeAudienceIds__",
                    value_string(
                        &(payload.clone())
                            .get("excludeAudienceIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"campaignId\":\"__a1_campaignId__\",\"name\":\"__a1_name__\",\"concept\":\"__a1_concept__\",\"hypothesis\":\"__a1_hypothesis__\",\"budgetCents\":\"__a1_budgetCents__\",\"targetCpaCents\":\"__a1_targetCpaCents__\",\"minSpendCents\":\"__a1_minSpendCents__\",\"minConversions\":\"__a1_minConversions__\",\"decisionDate\":\"__a1_decisionDate__\",\"startsAt\":\"__a1_startsAt__\",\"endsAt\":\"__a1_endsAt__\",\"landingUrl\":\"__a1_landingUrl__\",\"creativeIds\":\"__a1_creativeIds__\",\"audienceIds\":\"__a1_audienceIds__\",\"excludeAudienceIds\":\"__a1_excludeAudienceIds__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_campaignId__", (payload.clone()).get("campaignId").cloned().unwrap_or(Value::Null)), ("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_concept__", (payload.clone()).get("concept").cloned().unwrap_or(Value::Null)), ("__a1_hypothesis__", (payload.clone()).get("hypothesis").cloned().unwrap_or(Value::Null)), ("__a1_budgetCents__", (payload.clone()).get("budgetCents").cloned().unwrap_or(Value::Null)), ("__a1_targetCpaCents__", (payload.clone()).get("targetCpaCents").cloned().unwrap_or(Value::Null)), ("__a1_minSpendCents__", (payload.clone()).get("minSpendCents").cloned().unwrap_or(Value::Null)), ("__a1_minConversions__", (payload.clone()).get("minConversions").cloned().unwrap_or(Value::Null)), ("__a1_decisionDate__", (payload.clone()).get("decisionDate").cloned().unwrap_or(Value::Null)), ("__a1_startsAt__", (payload.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a1_endsAt__", (payload.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a1_landingUrl__", (payload.clone()).get("landingUrl").cloned().unwrap_or(Value::Null)), ("__a1_creativeIds__", (payload.clone()).get("creativeIds").cloned().unwrap_or(Value::Null)), ("__a1_audienceIds__", (payload.clone()).get("audienceIds").cloned().unwrap_or(Value::Null)), ("__a1_excludeAudienceIds__", (payload.clone()).get("excludeAudienceIds").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_experiment(&self, id: Value, payload: Value) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_result__",
                    value_string(
                        &(payload.clone())
                            .get("result")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_resultReason__",
                    value_string(
                        &(payload.clone())
                            .get("resultReason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"status\":\"__a1_status__\",\"result\":\"__a1_result__\",\"resultReason\":\"__a1_resultReason__\"}").unwrap_or(Value::Null), &[("__a1_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_result__", (payload.clone()).get("result").cloned().unwrap_or(Value::Null)), ("__a1_resultReason__", (payload.clone()).get("resultReason").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_experiment_budget(
        &self,
        id: Value,
        budget_cents: Value,
    ) -> Result<AdExperiment> {
        let url = render_url(
            "ads/experiments/__a0__/budget",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(budget_cents.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"budgetCents\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (budget_cents.clone()))],
                )),
            )
            .await
    }
    pub async fn update_policy(&self, payload: Value) -> Result<AdPolicy> {
        let url = render_url(
            "ads/policy",
            &[
                (
                    "__a0_autoPilotLevel__",
                    value_string(
                        &(payload.clone())
                            .get("autoPilotLevel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_maxDailySpendCents__",
                    value_string(
                        &(payload.clone())
                            .get("maxDailySpendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_maxMonthlySpendCents__",
                    value_string(
                        &(payload.clone())
                            .get("maxMonthlySpendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_maxScaleStepPercent__",
                    value_string(
                        &(payload.clone())
                            .get("maxScaleStepPercent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_minChangeIntervalHours__",
                    value_string(
                        &(payload.clone())
                            .get("minChangeIntervalHours")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_testDays__",
                    value_string(
                        &(payload.clone())
                            .get("testDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_killGraceDays__",
                    value_string(
                        &(payload.clone())
                            .get("killGraceDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_minSpendCents__",
                    value_string(
                        &(payload.clone())
                            .get("minSpendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_minConversions__",
                    value_string(
                        &(payload.clone())
                            .get("minConversions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_bannedWords__",
                    value_string(
                        &(payload.clone())
                            .get("bannedWords")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_approverIds__",
                    value_string(
                        &(payload.clone())
                            .get("approverIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_killSwitch__",
                    value_string(
                        &(payload.clone())
                            .get("killSwitch")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"autoPilotLevel\":\"__a0_autoPilotLevel__\",\"maxDailySpendCents\":\"__a0_maxDailySpendCents__\",\"maxMonthlySpendCents\":\"__a0_maxMonthlySpendCents__\",\"maxScaleStepPercent\":\"__a0_maxScaleStepPercent__\",\"minChangeIntervalHours\":\"__a0_minChangeIntervalHours__\",\"testDays\":\"__a0_testDays__\",\"killGraceDays\":\"__a0_killGraceDays__\",\"minSpendCents\":\"__a0_minSpendCents__\",\"minConversions\":\"__a0_minConversions__\",\"bannedWords\":\"__a0_bannedWords__\",\"approverIds\":\"__a0_approverIds__\",\"killSwitch\":\"__a0_killSwitch__\"}").unwrap_or(Value::Null), &[("__a0_autoPilotLevel__", (payload.clone()).get("autoPilotLevel").cloned().unwrap_or(Value::Null)), ("__a0_maxDailySpendCents__", (payload.clone()).get("maxDailySpendCents").cloned().unwrap_or(Value::Null)), ("__a0_maxMonthlySpendCents__", (payload.clone()).get("maxMonthlySpendCents").cloned().unwrap_or(Value::Null)), ("__a0_maxScaleStepPercent__", (payload.clone()).get("maxScaleStepPercent").cloned().unwrap_or(Value::Null)), ("__a0_minChangeIntervalHours__", (payload.clone()).get("minChangeIntervalHours").cloned().unwrap_or(Value::Null)), ("__a0_testDays__", (payload.clone()).get("testDays").cloned().unwrap_or(Value::Null)), ("__a0_killGraceDays__", (payload.clone()).get("killGraceDays").cloned().unwrap_or(Value::Null)), ("__a0_minSpendCents__", (payload.clone()).get("minSpendCents").cloned().unwrap_or(Value::Null)), ("__a0_minConversions__", (payload.clone()).get("minConversions").cloned().unwrap_or(Value::Null)), ("__a0_bannedWords__", (payload.clone()).get("bannedWords").cloned().unwrap_or(Value::Null)), ("__a0_approverIds__", (payload.clone()).get("approverIds").cloned().unwrap_or(Value::Null)), ("__a0_killSwitch__", (payload.clone()).get("killSwitch").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct AgentsResource(pub Resource);

impl AgentsResource {
    pub async fn action_callback(
        &self,
        agent: Value,
        room: Value,
        action: Value,
        result: Value,
    ) -> Result<()> {
        let url = render_url(
            "agents/__a0__/action-callback",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(room.clone()))),
                ("__a2__", value_string(&(action.clone()))),
                (
                    "__a3_success__",
                    value_string(
                        &(result.clone())
                            .get("success")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_output__",
                    value_string(
                        &(result.clone())
                            .get("output")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_error__",
                    value_string(
                        &(result.clone())
                            .get("error")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_meta__",
                    value_string(&(result.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_empty("POST", &url, Some(render_json(serde_json::from_str("{\"room\":\"__a1__\",\"action\":\"__a2__\",\"result\":{\"success\":\"__a3_success__\",\"output\":\"__a3_output__\",\"error\":\"__a3_error__\",\"meta\":\"__a3_meta__\"}}").unwrap_or(Value::Null), &[("__a1__", (room.clone())), ("__a2__", (action.clone())), ("__a3_success__", (result.clone()).get("success").cloned().unwrap_or(Value::Null)), ("__a3_output__", (result.clone()).get("output").cloned().unwrap_or(Value::Null)), ("__a3_error__", (result.clone()).get("error").cloned().unwrap_or(Value::Null)), ("__a3_meta__", (result.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn clone_voice(
        &self,
        uuid: Value,
        name: Value,
        samples: Value,
        description: Option<Value>,
    ) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/voice/clone",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("POST", &url, None).await
    }
    pub async fn create(&self, params: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents",
            &[
                (
                    "__a0_team__",
                    value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(params.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_wallets__",
                    value_string(
                        &(params.clone())
                            .get("wallets")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_settings__",
                    value_string(
                        &(params.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"name\":\"__a0_name__\",\"wallets\":\"__a0_wallets__\",\"settings\":\"__a0_settings__\"}").unwrap_or(Value::Null), &[("__a0_team__", (params.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_name__", (params.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_wallets__", (params.clone()).get("wallets").cloned().unwrap_or(Value::Null)), ("__a0_settings__", (params.clone()).get("settings").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, uuid: Value) -> Result<()> {
        let url = render_url(
            "agents/__a0__",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_voice(&self, uuid: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/voice/clone",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn execute(
        &self,
        agent_uuid: Value,
        payload: Value,
        options: Option<Value>,
    ) -> Result<()> {
        let url = render_url(
            "agents/__a0__/execute",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"preferences\":{\"ghost\":false}}")
                        .unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn get(&self, uuid: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_actions(
        &self,
        uuid: Value,
        page: Option<Value>,
    ) -> Result<Vec<AgentActionHistoryEntry>> {
        let url = render_url(
            "agents/__a0__/actions?page=__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_setting(
        &self,
        uuid: Value,
        key: Value,
        brand: Value,
    ) -> Result<AgentsGetSetting> {
        let url = render_url(
            "agents/__a0__/settings/__a1__?brand=__a2__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(key.clone()))),
                ("__a2__", value_string(&(brand.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_settings(
        &self,
        uuid: Value,
        brand: Value,
    ) -> Result<std::collections::HashMap<String, serde_json::Value>> {
        let url = render_url(
            "agents/__a0__/settings?brand=__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(brand.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn grant_team(&self, uuid: Value, team: Value, role: Value) -> Result<AgentTeam> {
        let url = render_url(
            "agents/__a0__/teams",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(team.clone()))),
                (
                    "__a2_health__",
                    value_string(&(role.clone()).get("health").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_retail__",
                    value_string(&(role.clone()).get("retail").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_general__",
                    value_string(
                        &(role.clone())
                            .get("general")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a1__\",\"role\":{\"health\":\"__a2_health__\",\"retail\":\"__a2_retail__\",\"general\":\"__a2_general__\"}}").unwrap_or(Value::Null), &[("__a1__", (team.clone())), ("__a2_health__", (role.clone()).get("health").cloned().unwrap_or(Value::Null)), ("__a2_retail__", (role.clone()).get("retail").cloned().unwrap_or(Value::Null)), ("__a2_general__", (role.clone()).get("general").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, team: Option<Value>) -> Result<Vec<AgentPrivate>> {
        let url = render_url(
            "agents?team=__a0__",
            &[(
                "__a0__",
                value_string(&(team.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_teams(&self, uuid: Value) -> Result<Vec<AgentTeam>> {
        let url = render_url(
            "agents/__a0__/teams",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_trusted_actions(&self, uuid: Value) -> Result<AgentsListTrustedActions> {
        let url = render_url(
            "agents/__a0__/trusted-actions",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn move_to_team(&self, uuid: Value, team_slug: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/team",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(team_slug.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"teamSlug\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (team_slug.clone()))],
                )),
            )
            .await
    }
    pub async fn provision_phone(&self, uuid: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "integrations/__a0__/phone/provision",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn publish(&self, uuid: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/publish",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn remove_trusted_action(
        &self,
        uuid: Value,
        rule_id: Value,
    ) -> Result<AgentsRemoveTrustedAction> {
        let url = render_url(
            "agents/__a0__/trusted-actions/__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(rule_id.clone()))),
            ],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn revoke_team(&self, uuid: Value, team: Value) -> Result<()> {
        let url = render_url(
            "agents/__a0__/teams/__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(team.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn store_password(&self, uuid: Value, password: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/password",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(password.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"password\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (password.clone()))],
                )),
            )
            .await
    }
    pub async fn unpublish(&self, uuid: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/publish",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn update(
        &self,
        uuid: Value,
        name: Value,
        description: Value,
        avatar: Option<Value>,
    ) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(description.clone()))),
                (
                    "__a3__",
                    value_string(&(avatar.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1__\",\"description\":\"__a2__\",\"avatar\":[\"__a3__\"]}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (name.clone())),
                        ("__a2__", (description.clone())),
                        ("__a3__", (avatar.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn update_meta(&self, uuid: Value, key: Value, value: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/meta/__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(key.clone()))),
                ("__a2__", value_string(&(value.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"value\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (value.clone()))],
                )),
            )
            .await
    }
    pub async fn update_password(&self, uuid: Value, password: Value) -> Result<()> {
        let url = render_url(
            "agents/__a0__/password",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(password.clone()))),
            ],
        );
        self.0
            .request_empty(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"password\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (password.clone()))],
                )),
            )
            .await
    }
    pub async fn update_setting(
        &self,
        uuid: Value,
        key: Value,
        value: Value,
    ) -> Result<AgentPrivate> {
        let url = render_url(
            "agents/__a0__/settings/__a1__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(key.clone()))),
                (
                    "__a2_auto__",
                    value_string(&(value.clone()).get("auto").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_engine__",
                    value_string(
                        &(value.clone())
                            .get("engine")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"value\":{\"auto\":\"__a2_auto__\",\"engine\":\"__a2_engine__\"}}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a2_auto__",
                            (value.clone()).get("auto").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a2_engine__",
                            (value.clone())
                                .get("engine")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn upsert_setting(
        &self,
        uuid: Value,
        brand: Value,
        key: Value,
        value: Value,
    ) -> Result<AgentsUpsertSetting> {
        let url = render_url(
            "agents/__a0__/settings",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(brand.clone()))),
                ("__a2__", value_string(&(key.clone()))),
                ("__a3__", value_string(&(value.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"brand\":\"__a1__\",\"key\":\"__a2__\",\"value\":\"__a3__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (brand.clone())),
                        ("__a2__", (key.clone())),
                        ("__a3__", (value.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn verify_password(
        &self,
        uuid: Value,
        password: Value,
    ) -> Result<AgentsVerifyPassword> {
        let url = render_url(
            "agents/__a0__/password/verify",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(password.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"password\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (password.clone()))],
                )),
            )
            .await
    }
    pub async fn wallet_key(&self, uuid: Value) -> Result<AgentsWalletKey> {
        let url = render_url(
            "agents/__a0__/wallet-key",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct AlertsResource(pub Resource);

impl AlertsResource {
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("alerts/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, agent: Value, page: Option<Value>) -> Result<Vec<Alert>> {
        let url = render_url(
            "alerts?agent=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn toggle(&self, id: Value) -> Result<Alert> {
        let url = render_url(
            "alerts/__a0__/toggle",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct AnalyticsResource(pub Resource);

impl AnalyticsResource {
    pub async fn get_configuration(&self, site_key: Value) -> Result<AnalyticsConfiguration> {
        let url = render_url(
            "sites/analytics-config?key=__a0__",
            &[("__a0__", value_string(&(site_key.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn identity(&self, site_key: Value) -> Result<AnalyticsIdentity> {
        let url = render_url(
            "analytics/identity?site=__a0__",
            &[("__a0__", value_string(&(site_key.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn record_event(&self, site_id: Value, data: Value) -> Result<ContactActivity> {
        let url = render_url(
            "sites/__a0__/analytics/contact-events",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1_id__\",\"name\":\"__a1_name__\",\"slug\":\"__a1_slug__\",\"email\":\"__a1_email__\",\"page\":\"__a1_page__\",\"perPage\":\"__a1_perPage__\",\"search\":\"__a1_search__\",\"type\":\"__a1_type__\",\"status\":\"__a1_status__\",\"from\":\"__a1_from__\",\"to\":\"__a1_to__\",\"date\":\"__a1_date__\",\"limit\":\"__a1_limit__\",\"team\":\"__a1_team__\",\"userId\":\"__a1_userId__\",\"agentId\":\"__a1_agentId__\",\"value\":\"__a1_value__\"}").unwrap_or(Value::Null), &[("__a1_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a1_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a1_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a1_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a1_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a1_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a1_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn track_events(&self, events: Value) -> Result<()> {
        let url = render_url(
            "tracking/events",
            &[("__a0__", value_string(&(events.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"events\":[\"__a0__\"]}").unwrap_or(Value::Null),
                    &[("__a0__", (events.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ApiTokensResource(pub Resource);

impl ApiTokensResource {
    pub async fn create(&self, name: Value, teams: Option<Value>) -> Result<ApiToken> {
        let url = render_url(
            "api-tokens",
            &[
                ("__a0__", value_string(&(name.clone()))),
                (
                    "__a1__",
                    value_string(&(teams.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"name\":\"__a0__\",\"teams\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (name.clone())),
                        ("__a1__", (teams.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "api-tokens/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<ApiToken>> {
        let url = "api-tokens";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, teams: Value) -> Result<ApiToken> {
        let url = render_url(
            "api-tokens/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(teams.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"teams\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (teams.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct AppointmentsResource(pub Resource);

impl AppointmentsResource {
    pub async fn accept_waitlist_offer(
        &self,
        agent_uuid: Value,
        entry_id: Value,
        token: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "agents/__a0__/appointments/waitlist/__a1__/accept",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(entry_id.clone()))),
                ("__a2__", value_string(&(token.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"token\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (token.clone()))],
                )),
            )
            .await
    }
    pub async fn assign_booking_resources(
        &self,
        meeting_id: Value,
        resource_ids: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/bookings/__a0__/resources",
            &[
                ("__a0__", value_string(&(meeting_id.clone()))),
                ("__a1__", value_string(&(resource_ids.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"resourceIds\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (resource_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn book(&self, agent_uuid: Value, data: Value) -> Result<AppointmentBooking> {
        let url = render_url(
            "agents/__a0__/appointments/book",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_conferenceProvider__",
                    value_string(
                        &(data.clone())
                            .get("conferenceProvider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendeeEmail__",
                    value_string(
                        &(data.clone())
                            .get("attendeeEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendeeName__",
                    value_string(
                        &(data.clone())
                            .get("attendeeName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_contactIds__",
                    value_string(
                        &(data.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendees__",
                    value_string(
                        &(data.clone())
                            .get("attendees")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_serviceSlug__",
                    value_string(
                        &(data.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_appointmentRequestId__",
                    value_string(
                        &(data.clone())
                            .get("appointmentRequestId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_configuration__",
                    value_string(
                        &(data.clone())
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(data.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_couponCode__",
                    value_string(
                        &(data.clone())
                            .get("couponCode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_preferredResourceId__",
                    value_string(
                        &(data.clone())
                            .get("preferredResourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_adTracking__",
                    value_string(
                        &(data.clone())
                            .get("adTracking")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a1_title__\",\"scheduledAt\":\"__a1_scheduledAt__\",\"description\":\"__a1_description__\",\"conferenceProvider\":\"__a1_conferenceProvider__\",\"timezone\":\"__a1_timezone__\",\"attendeeEmail\":\"__a1_attendeeEmail__\",\"attendeeName\":\"__a1_attendeeName__\",\"contactIds\":\"__a1_contactIds__\",\"attendees\":\"__a1_attendees__\",\"serviceSlug\":\"__a1_serviceSlug__\",\"appointmentRequestId\":\"__a1_appointmentRequestId__\",\"configuration\":\"__a1_configuration__\",\"quantity\":\"__a1_quantity__\",\"couponCode\":\"__a1_couponCode__\",\"place\":\"__a1_place__\",\"preferredResourceId\":\"__a1_preferredResourceId__\",\"adTracking\":\"__a1_adTracking__\"}").unwrap_or(Value::Null), &[("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_conferenceProvider__", (data.clone()).get("conferenceProvider").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_attendeeEmail__", (data.clone()).get("attendeeEmail").cloned().unwrap_or(Value::Null)), ("__a1_attendeeName__", (data.clone()).get("attendeeName").cloned().unwrap_or(Value::Null)), ("__a1_contactIds__", (data.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a1_attendees__", (data.clone()).get("attendees").cloned().unwrap_or(Value::Null)), ("__a1_serviceSlug__", (data.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a1_appointmentRequestId__", (data.clone()).get("appointmentRequestId").cloned().unwrap_or(Value::Null)), ("__a1_configuration__", (data.clone()).get("configuration").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (data.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_couponCode__", (data.clone()).get("couponCode").cloned().unwrap_or(Value::Null)), ("__a1_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a1_preferredResourceId__", (data.clone()).get("preferredResourceId").cloned().unwrap_or(Value::Null)), ("__a1_adTracking__", (data.clone()).get("adTracking").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn book_as_staff(&self, staff_id: Value, data: Value) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/book",
            &[
                ("__a0__", value_string(&(staff_id.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_conferenceProvider__",
                    value_string(
                        &(data.clone())
                            .get("conferenceProvider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendeeEmail__",
                    value_string(
                        &(data.clone())
                            .get("attendeeEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendeeName__",
                    value_string(
                        &(data.clone())
                            .get("attendeeName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_contactIds__",
                    value_string(
                        &(data.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_attendees__",
                    value_string(
                        &(data.clone())
                            .get("attendees")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_serviceSlug__",
                    value_string(
                        &(data.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_appointmentRequestId__",
                    value_string(
                        &(data.clone())
                            .get("appointmentRequestId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_configuration__",
                    value_string(
                        &(data.clone())
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(data.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_couponCode__",
                    value_string(
                        &(data.clone())
                            .get("couponCode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_preferredResourceId__",
                    value_string(
                        &(data.clone())
                            .get("preferredResourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_adTracking__",
                    value_string(
                        &(data.clone())
                            .get("adTracking")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"staffId\":\"__a0__\",\"title\":\"__a1_title__\",\"scheduledAt\":\"__a1_scheduledAt__\",\"description\":\"__a1_description__\",\"conferenceProvider\":\"__a1_conferenceProvider__\",\"timezone\":\"__a1_timezone__\",\"attendeeEmail\":\"__a1_attendeeEmail__\",\"attendeeName\":\"__a1_attendeeName__\",\"contactIds\":\"__a1_contactIds__\",\"attendees\":\"__a1_attendees__\",\"serviceSlug\":\"__a1_serviceSlug__\",\"appointmentRequestId\":\"__a1_appointmentRequestId__\",\"configuration\":\"__a1_configuration__\",\"quantity\":\"__a1_quantity__\",\"couponCode\":\"__a1_couponCode__\",\"place\":\"__a1_place__\",\"preferredResourceId\":\"__a1_preferredResourceId__\",\"adTracking\":\"__a1_adTracking__\"}").unwrap_or(Value::Null), &[("__a0__", (staff_id.clone())), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_conferenceProvider__", (data.clone()).get("conferenceProvider").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_attendeeEmail__", (data.clone()).get("attendeeEmail").cloned().unwrap_or(Value::Null)), ("__a1_attendeeName__", (data.clone()).get("attendeeName").cloned().unwrap_or(Value::Null)), ("__a1_contactIds__", (data.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a1_attendees__", (data.clone()).get("attendees").cloned().unwrap_or(Value::Null)), ("__a1_serviceSlug__", (data.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a1_appointmentRequestId__", (data.clone()).get("appointmentRequestId").cloned().unwrap_or(Value::Null)), ("__a1_configuration__", (data.clone()).get("configuration").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (data.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_couponCode__", (data.clone()).get("couponCode").cloned().unwrap_or(Value::Null)), ("__a1_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a1_preferredResourceId__", (data.clone()).get("preferredResourceId").cloned().unwrap_or(Value::Null)), ("__a1_adTracking__", (data.clone()).get("adTracking").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn cancel(
        &self,
        agent_uuid: Value,
        meeting_id: Value,
        data: Option<Value>,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "agents/__a0__/appointments/__a1__/cancel",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(meeting_id.clone()))),
                (
                    "__a2_reason__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"reason\":\"__a2_reason__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a2_reason__",
                        (data.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn cancel_waitlist_entry(
        &self,
        agent_uuid: Value,
        entry_id: Value,
        token: Value,
    ) -> Result<WaitlistOffer> {
        let url = render_url(
            "agents/__a0__/appointments/waitlist/__a1__/cancel",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(entry_id.clone()))),
                ("__a2__", value_string(&(token.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"token\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (token.clone()))],
                )),
            )
            .await
    }
    pub async fn check_availability(
        &self,
        agent_uuid: Value,
        params: Value,
    ) -> Result<AppointmentAvailability> {
        let url = render_url(
            "agents/__a0__/appointments/availability",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                (
                    "__a1_windowStart__",
                    value_string(
                        &(params.clone())
                            .get("windowStart")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_windowEnd__",
                    value_string(
                        &(params.clone())
                            .get("windowEnd")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_durationMinutes__",
                    value_string(
                        &(params.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(params.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_limit__",
                    value_string(
                        &(params.clone())
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_serviceSlug__",
                    value_string(
                        &(params.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(params.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(
                        &(params.clone())
                            .get("place")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"windowStart\":\"__a1_windowStart__\",\"windowEnd\":\"__a1_windowEnd__\",\"durationMinutes\":\"__a1_durationMinutes__\",\"timezone\":\"__a1_timezone__\",\"limit\":\"__a1_limit__\",\"serviceSlug\":\"__a1_serviceSlug__\",\"quantity\":\"__a1_quantity__\",\"place\":\"__a1_place__\"}").unwrap_or(Value::Null), &[("__a1_windowStart__", (params.clone()).get("windowStart").cloned().unwrap_or(Value::Null)), ("__a1_windowEnd__", (params.clone()).get("windowEnd").cloned().unwrap_or(Value::Null)), ("__a1_durationMinutes__", (params.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (params.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (params.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_serviceSlug__", (params.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (params.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_place__", (params.clone()).get("place").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn check_staff_availability(
        &self,
        staff_id: Value,
        params: Value,
    ) -> Result<AppointmentAvailability> {
        let url = render_url(
            "teams/demo/appointments/availability",
            &[
                ("__a0__", value_string(&(staff_id.clone()))),
                (
                    "__a1_windowStart__",
                    value_string(
                        &(params.clone())
                            .get("windowStart")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_windowEnd__",
                    value_string(
                        &(params.clone())
                            .get("windowEnd")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_durationMinutes__",
                    value_string(
                        &(params.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(params.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_limit__",
                    value_string(
                        &(params.clone())
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_serviceSlug__",
                    value_string(
                        &(params.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(params.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(
                        &(params.clone())
                            .get("place")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"staffId\":\"__a0__\",\"windowStart\":\"__a1_windowStart__\",\"windowEnd\":\"__a1_windowEnd__\",\"durationMinutes\":\"__a1_durationMinutes__\",\"timezone\":\"__a1_timezone__\",\"limit\":\"__a1_limit__\",\"serviceSlug\":\"__a1_serviceSlug__\",\"quantity\":\"__a1_quantity__\",\"place\":\"__a1_place__\"}").unwrap_or(Value::Null), &[("__a0__", (staff_id.clone())), ("__a1_windowStart__", (params.clone()).get("windowStart").cloned().unwrap_or(Value::Null)), ("__a1_windowEnd__", (params.clone()).get("windowEnd").cloned().unwrap_or(Value::Null)), ("__a1_durationMinutes__", (params.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (params.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (params.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_serviceSlug__", (params.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (params.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_place__", (params.clone()).get("place").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn complete_booking_form(
        &self,
        meeting_id: Value,
        form_id: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/bookings/__a0__/forms/__a1__",
            &[
                ("__a0__", value_string(&(meeting_id.clone()))),
                ("__a1__", value_string(&(form_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn convert_waitlist_entry(
        &self,
        entry_id: Value,
        data: Option<Value>,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/waitlist/__a0__/convert",
            &[
                ("__a0__", value_string(&(entry_id.clone()))),
                (
                    "__a1_scheduledAt__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"scheduledAt\":\"__a1_scheduledAt__\",\"timezone\":\"__a1_timezone__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_scheduledAt__",
                            (data.clone().unwrap_or(Value::Null))
                                .get("scheduledAt")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_timezone__",
                            (data.clone().unwrap_or(Value::Null))
                                .get("timezone")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create_booking(&self, data: Value) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/bookings",
            &[
                (
                    "__a0_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_guestName__",
                    value_string(
                        &(data.clone())
                            .get("guestName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_guestEmail__",
                    value_string(
                        &(data.clone())
                            .get("guestEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_guestPhone__",
                    value_string(
                        &(data.clone())
                            .get("guestPhone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_groupSize__",
                    value_string(
                        &(data.clone())
                            .get("groupSize")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_resourceId__",
                    value_string(
                        &(data.clone())
                            .get("resourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"place\":\"__a0_place__\",\"guestName\":\"__a0_guestName__\",\"guestEmail\":\"__a0_guestEmail__\",\"guestPhone\":\"__a0_guestPhone__\",\"groupSize\":\"__a0_groupSize__\",\"scheduledAt\":\"__a0_scheduledAt__\",\"timezone\":\"__a0_timezone__\",\"notes\":\"__a0_notes__\",\"resourceId\":\"__a0_resourceId__\"}").unwrap_or(Value::Null), &[("__a0_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a0_guestName__", (data.clone()).get("guestName").cloned().unwrap_or(Value::Null)), ("__a0_guestEmail__", (data.clone()).get("guestEmail").cloned().unwrap_or(Value::Null)), ("__a0_guestPhone__", (data.clone()).get("guestPhone").cloned().unwrap_or(Value::Null)), ("__a0_groupSize__", (data.clone()).get("groupSize").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a0_resourceId__", (data.clone()).get("resourceId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_request(
        &self,
        agent_uuid: Value,
        data: Value,
    ) -> Result<AppointmentRequest> {
        let url = render_url(
            "agents/__a0__/appointment-requests",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_requesterName__",
                    value_string(
                        &(data.clone())
                            .get("requesterName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_requesterEmail__",
                    value_string(
                        &(data.clone())
                            .get("requesterEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_durationMinutes__",
                    value_string(
                        &(data.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_windowStart__",
                    value_string(
                        &(data.clone())
                            .get("windowStart")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_windowEnd__",
                    value_string(
                        &(data.clone())
                            .get("windowEnd")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preferredWindows__",
                    value_string(
                        &(data.clone())
                            .get("preferredWindows")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_end__",
                    value_string(&(data.clone()).get("end").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_serviceSlug__",
                    value_string(
                        &(data.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_configuration__",
                    value_string(
                        &(data.clone())
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a1_title__\",\"requesterName\":\"__a1_requesterName__\",\"requesterEmail\":\"__a1_requesterEmail__\",\"timezone\":\"__a1_timezone__\",\"durationMinutes\":\"__a1_durationMinutes__\",\"notes\":\"__a1_notes__\",\"windowStart\":\"__a1_windowStart__\",\"windowEnd\":\"__a1_windowEnd__\",\"preferredWindows\":\"__a1_preferredWindows__\",\"end\":\"__a1_end__\",\"serviceSlug\":\"__a1_serviceSlug__\",\"configuration\":\"__a1_configuration__\",\"place\":\"__a1_place__\"}").unwrap_or(Value::Null), &[("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_requesterName__", (data.clone()).get("requesterName").cloned().unwrap_or(Value::Null)), ("__a1_requesterEmail__", (data.clone()).get("requesterEmail").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_durationMinutes__", (data.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a1_windowStart__", (data.clone()).get("windowStart").cloned().unwrap_or(Value::Null)), ("__a1_windowEnd__", (data.clone()).get("windowEnd").cloned().unwrap_or(Value::Null)), ("__a1_preferredWindows__", (data.clone()).get("preferredWindows").cloned().unwrap_or(Value::Null)), ("__a1_end__", (data.clone()).get("end").cloned().unwrap_or(Value::Null)), ("__a1_serviceSlug__", (data.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a1_configuration__", (data.clone()).get("configuration").cloned().unwrap_or(Value::Null)), ("__a1_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_resource_block(&self, data: Value) -> Result<BookingResourceBlock> {
        let url = render_url(
            "teams/demo/appointments/resource-blocks",
            &[
                (
                    "__a0_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_areaId__",
                    value_string(&(data.clone()).get("areaId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_resourceId__",
                    value_string(
                        &(data.clone())
                            .get("resourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_startsAt__",
                    value_string(
                        &(data.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endsAt__",
                    value_string(&(data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_reason__",
                    value_string(&(data.clone()).get("reason").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"place\":\"__a0_place__\",\"areaId\":\"__a0_areaId__\",\"resourceId\":\"__a0_resourceId__\",\"startsAt\":\"__a0_startsAt__\",\"endsAt\":\"__a0_endsAt__\",\"timezone\":\"__a0_timezone__\",\"reason\":\"__a0_reason__\"}").unwrap_or(Value::Null), &[("__a0_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a0_areaId__", (data.clone()).get("areaId").cloned().unwrap_or(Value::Null)), ("__a0_resourceId__", (data.clone()).get("resourceId").cloned().unwrap_or(Value::Null)), ("__a0_startsAt__", (data.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a0_endsAt__", (data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_reason__", (data.clone()).get("reason").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_time_block(&self, data: Value) -> Result<AppointmentTimeBlock> {
        let url = render_url(
            "teams/demo/appointments/time-blocks",
            &[
                (
                    "__a0_staffId__",
                    value_string(
                        &(data.clone())
                            .get("staffId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_startAt__",
                    value_string(
                        &(data.clone())
                            .get("startAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endAt__",
                    value_string(&(data.clone()).get("endAt").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"staffId\":\"__a0_staffId__\",\"title\":\"__a0_title__\",\"startAt\":\"__a0_startAt__\",\"endAt\":\"__a0_endAt__\",\"timezone\":\"__a0_timezone__\",\"notes\":\"__a0_notes__\"}").unwrap_or(Value::Null), &[("__a0_staffId__", (data.clone()).get("staffId").cloned().unwrap_or(Value::Null)), ("__a0_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_startAt__", (data.clone()).get("startAt").cloned().unwrap_or(Value::Null)), ("__a0_endAt__", (data.clone()).get("endAt").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn decline_waitlist_offer(
        &self,
        agent_uuid: Value,
        entry_id: Value,
        token: Value,
    ) -> Result<WaitlistEntry> {
        let url = render_url(
            "agents/__a0__/appointments/waitlist/__a1__/decline",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(entry_id.clone()))),
                ("__a2__", value_string(&(token.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"token\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (token.clone()))],
                )),
            )
            .await
    }
    pub async fn delete_resource_block(
        &self,
        block_id: Value,
        place: Option<Value>,
    ) -> Result<AppointmentsDeleteResourceBlock> {
        let url = render_url(
            "teams/demo/appointments/resource-blocks/__a0__?place=__a1__",
            &[
                ("__a0__", value_string(&(block_id.clone()))),
                (
                    "__a1__",
                    value_string(&(place.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn delete_time_block(
        &self,
        external_id: Value,
    ) -> Result<AppointmentsDeleteTimeBlock> {
        let url = render_url(
            "teams/demo/appointments/time-blocks/__a0__",
            &[("__a0__", value_string(&(external_id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn get_booking_layout(&self, place: Option<Value>) -> Result<BookingLayout> {
        let url = render_url(
            "teams/demo/appointments/resources?place=__a0__",
            &[(
                "__a0__",
                value_string(&(place.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_booking_report(
        &self,
        from: Option<Value>,
        to: Option<Value>,
        place: Option<Value>,
    ) -> Result<BookingReport> {
        let url = render_url(
            "teams/demo/appointments/report?from=__a0__&to=__a1__&place=__a2__",
            &[
                (
                    "__a0__",
                    value_string(&(from.clone().unwrap_or(Value::Null))),
                ),
                ("__a1__", value_string(&(to.clone().unwrap_or(Value::Null)))),
                (
                    "__a2__",
                    value_string(&(place.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_policy(&self, place: Option<Value>) -> Result<Option<AppointmentPolicy>> {
        let url = render_url(
            "teams/demo/appointments/policy?place=__a0__",
            &[(
                "__a0__",
                value_string(&(place.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_resource_blocks(
        &self,
        place: Option<Value>,
    ) -> Result<Vec<BookingResourceBlock>> {
        let url = render_url(
            "teams/demo/appointments/resource-blocks?place=__a0__",
            &[(
                "__a0__",
                value_string(&(place.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_resource_board(
        &self,
        date: Option<Value>,
        place: Option<Value>,
    ) -> Result<ResourceBoardData> {
        let url = render_url(
            "teams/demo/appointments/board?date=__a0__&place=__a1__",
            &[
                (
                    "__a0__",
                    value_string(&(date.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a1__",
                    value_string(&(place.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_waitlist_entry(
        &self,
        agent_uuid: Value,
        entry_id: Value,
        token: Value,
    ) -> Result<WaitlistOffer> {
        let url = render_url(
            "agents/__a0__/appointments/waitlist/__a1__?token=__a2__",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(entry_id.clone()))),
                ("__a2__", value_string(&(token.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn join_waitlist(&self, agent_uuid: Value, data: Value) -> Result<WaitlistEntry> {
        let url = render_url(
            "agents/__a0__/appointments/waitlist",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                (
                    "__a1_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_guestName__",
                    value_string(
                        &(data.clone())
                            .get("guestName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_guestEmail__",
                    value_string(
                        &(data.clone())
                            .get("guestEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_guestPhone__",
                    value_string(
                        &(data.clone())
                            .get("guestPhone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_groupSize__",
                    value_string(
                        &(data.clone())
                            .get("groupSize")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preferredDate__",
                    value_string(
                        &(data.clone())
                            .get("preferredDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preferredFrom__",
                    value_string(
                        &(data.clone())
                            .get("preferredFrom")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"place\":\"__a1_place__\",\"guestName\":\"__a1_guestName__\",\"guestEmail\":\"__a1_guestEmail__\",\"guestPhone\":\"__a1_guestPhone__\",\"groupSize\":\"__a1_groupSize__\",\"preferredDate\":\"__a1_preferredDate__\",\"preferredFrom\":\"__a1_preferredFrom__\",\"notes\":\"__a1_notes__\",\"timezone\":\"__a1_timezone__\"}").unwrap_or(Value::Null), &[("__a1_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a1_guestName__", (data.clone()).get("guestName").cloned().unwrap_or(Value::Null)), ("__a1_guestEmail__", (data.clone()).get("guestEmail").cloned().unwrap_or(Value::Null)), ("__a1_guestPhone__", (data.clone()).get("guestPhone").cloned().unwrap_or(Value::Null)), ("__a1_groupSize__", (data.clone()).get("groupSize").cloned().unwrap_or(Value::Null)), ("__a1_preferredDate__", (data.clone()).get("preferredDate").cloned().unwrap_or(Value::Null)), ("__a1_preferredFrom__", (data.clone()).get("preferredFrom").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list_requests(
        &self,
        agent_uuid: Option<Value>,
    ) -> Result<Vec<AppointmentRequest>> {
        let url = render_url(
            "teams/demo/appointment-requests?agent=__a0__",
            &[(
                "__a0__",
                value_string(&(agent_uuid.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_staff(&self) -> Result<Vec<AppointmentStaff>> {
        let url = "teams/demo/appointments/staff";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_time_blocks(&self, params: Value) -> Result<Vec<AppointmentTimeBlock>> {
        let url = render_url(
            "teams/demo/appointments/time-blocks?from=__a0_from__&to=__a0_to__&staffId=__a0_staffId__",
            &[
                (
                    "__a0_from__",
                    value_string(&(params.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_to__",
                    value_string(&(params.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_staffId__",
                    value_string(
                        &(params.clone())
                            .get("staffId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn reschedule(
        &self,
        agent_uuid: Value,
        meeting_id: Value,
        data: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "agents/__a0__/appointments/__a1__/reschedule",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(meeting_id.clone()))),
                (
                    "__a2_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_note__",
                    value_string(&(data.clone()).get("note").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"scheduledAt\":\"__a2_scheduledAt__\",\"timezone\":\"__a2_timezone__\",\"note\":\"__a2_note__\"}").unwrap_or(Value::Null), &[("__a2_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a2_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a2_note__", (data.clone()).get("note").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn sync_booking_layout(&self, data: Value) -> Result<BookingLayout> {
        let url = render_url(
            "teams/demo/appointments/resources",
            &[
                (
                    "__a0_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_areas__",
                    value_string(&(data.clone()).get("areas").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_clientKey__",
                    value_string(
                        &(data.clone())
                            .get("clientKey")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_sort__",
                    value_string(&(data.clone()).get("sort").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_level__",
                    value_string(&(data.clone()).get("level").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_x__",
                    value_string(&(data.clone()).get("x").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_y__",
                    value_string(&(data.clone()).get("y").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_width__",
                    value_string(&(data.clone()).get("width").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_height__",
                    value_string(&(data.clone()).get("height").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_resources__",
                    value_string(
                        &(data.clone())
                            .get("resources")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_label__",
                    value_string(&(data.clone()).get("label").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_kind__",
                    value_string(&(data.clone()).get("kind").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_shape__",
                    value_string(&(data.clone()).get("shape").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_rotation__",
                    value_string(
                        &(data.clone())
                            .get("rotation")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_areaId__",
                    value_string(&(data.clone()).get("areaId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_areaKey__",
                    value_string(
                        &(data.clone())
                            .get("areaKey")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_minCapacity__",
                    value_string(
                        &(data.clone())
                            .get("minCapacity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_maxCapacity__",
                    value_string(
                        &(data.clone())
                            .get("maxCapacity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_combinable__",
                    value_string(
                        &(data.clone())
                            .get("combinable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_joinGroup__",
                    value_string(
                        &(data.clone())
                            .get("joinGroup")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"place\":\"__a0_place__\",\"areas\":\"__a0_areas__\",\"id\":\"__a0_id__\",\"clientKey\":\"__a0_clientKey__\",\"name\":\"__a0_name__\",\"sort\":\"__a0_sort__\",\"level\":\"__a0_level__\",\"active\":\"__a0_active__\",\"x\":\"__a0_x__\",\"y\":\"__a0_y__\",\"width\":\"__a0_width__\",\"height\":\"__a0_height__\",\"resources\":\"__a0_resources__\",\"label\":\"__a0_label__\",\"kind\":\"__a0_kind__\",\"shape\":\"__a0_shape__\",\"rotation\":\"__a0_rotation__\",\"areaId\":\"__a0_areaId__\",\"areaKey\":\"__a0_areaKey__\",\"userId\":\"__a0_userId__\",\"minCapacity\":\"__a0_minCapacity__\",\"maxCapacity\":\"__a0_maxCapacity__\",\"combinable\":\"__a0_combinable__\",\"joinGroup\":\"__a0_joinGroup__\"}").unwrap_or(Value::Null), &[("__a0_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a0_areas__", (data.clone()).get("areas").cloned().unwrap_or(Value::Null)), ("__a0_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a0_clientKey__", (data.clone()).get("clientKey").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_sort__", (data.clone()).get("sort").cloned().unwrap_or(Value::Null)), ("__a0_level__", (data.clone()).get("level").cloned().unwrap_or(Value::Null)), ("__a0_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a0_x__", (data.clone()).get("x").cloned().unwrap_or(Value::Null)), ("__a0_y__", (data.clone()).get("y").cloned().unwrap_or(Value::Null)), ("__a0_width__", (data.clone()).get("width").cloned().unwrap_or(Value::Null)), ("__a0_height__", (data.clone()).get("height").cloned().unwrap_or(Value::Null)), ("__a0_resources__", (data.clone()).get("resources").cloned().unwrap_or(Value::Null)), ("__a0_label__", (data.clone()).get("label").cloned().unwrap_or(Value::Null)), ("__a0_kind__", (data.clone()).get("kind").cloned().unwrap_or(Value::Null)), ("__a0_shape__", (data.clone()).get("shape").cloned().unwrap_or(Value::Null)), ("__a0_rotation__", (data.clone()).get("rotation").cloned().unwrap_or(Value::Null)), ("__a0_areaId__", (data.clone()).get("areaId").cloned().unwrap_or(Value::Null)), ("__a0_areaKey__", (data.clone()).get("areaKey").cloned().unwrap_or(Value::Null)), ("__a0_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a0_minCapacity__", (data.clone()).get("minCapacity").cloned().unwrap_or(Value::Null)), ("__a0_maxCapacity__", (data.clone()).get("maxCapacity").cloned().unwrap_or(Value::Null)), ("__a0_combinable__", (data.clone()).get("combinable").cloned().unwrap_or(Value::Null)), ("__a0_joinGroup__", (data.clone()).get("joinGroup").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn sync_policy_from_place(
        &self,
        place: Option<Value>,
    ) -> Result<Option<AppointmentPolicy>> {
        let url = render_url(
            "teams/demo/appointments/policy/sync-place",
            &[(
                "__a0__",
                value_string(&(place.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"place\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (place.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
    pub async fn update_booking_details(
        &self,
        meeting_id: Value,
        data: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/bookings/__a0__/details",
            &[
                ("__a0__", value_string(&(meeting_id.clone()))),
                (
                    "__a1_guestName__",
                    value_string(
                        &(data.clone())
                            .get("guestName")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_guestEmail__",
                    value_string(
                        &(data.clone())
                            .get("guestEmail")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_guestPhone__",
                    value_string(
                        &(data.clone())
                            .get("guestPhone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_groupSize__",
                    value_string(
                        &(data.clone())
                            .get("groupSize")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"guestName\":\"__a1_guestName__\",\"guestEmail\":\"__a1_guestEmail__\",\"guestPhone\":\"__a1_guestPhone__\",\"groupSize\":\"__a1_groupSize__\",\"notes\":\"__a1_notes__\"}").unwrap_or(Value::Null), &[("__a1_guestName__", (data.clone()).get("guestName").cloned().unwrap_or(Value::Null)), ("__a1_guestEmail__", (data.clone()).get("guestEmail").cloned().unwrap_or(Value::Null)), ("__a1_guestPhone__", (data.clone()).get("guestPhone").cloned().unwrap_or(Value::Null)), ("__a1_groupSize__", (data.clone()).get("groupSize").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_booking_status(
        &self,
        meeting_id: Value,
        status: Value,
    ) -> Result<AppointmentBooking> {
        let url = render_url(
            "teams/demo/appointments/bookings/__a0__/status",
            &[
                ("__a0__", value_string(&(meeting_id.clone()))),
                ("__a1__", value_string(&(status.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (status.clone()))],
                )),
            )
            .await
    }
    pub async fn update_request(
        &self,
        agent_uuid: Value,
        request_id: Value,
        data: Value,
    ) -> Result<AppointmentRequest> {
        let url = render_url(
            "agents/__a0__/appointment-requests/__a1__",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(request_id.clone()))),
                (
                    "__a2_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_failureReason__",
                    value_string(
                        &(data.clone())
                            .get("failureReason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_configuration__",
                    value_string(
                        &(data.clone())
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"status\":\"__a2_status__\",\"notes\":\"__a2_notes__\",\"failureReason\":\"__a2_failureReason__\",\"configuration\":\"__a2_configuration__\"}").unwrap_or(Value::Null), &[("__a2_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a2_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a2_failureReason__", (data.clone()).get("failureReason").cloned().unwrap_or(Value::Null)), ("__a2_configuration__", (data.clone()).get("configuration").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_time_block(
        &self,
        external_id: Value,
        data: Value,
    ) -> Result<AppointmentTimeBlock> {
        let url = render_url(
            "teams/demo/appointments/time-blocks/__a0__",
            &[
                ("__a0__", value_string(&(external_id.clone()))),
                (
                    "__a1_startAt__",
                    value_string(
                        &(data.clone())
                            .get("startAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_endAt__",
                    value_string(&(data.clone()).get("endAt").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"startAt\":\"__a1_startAt__\",\"endAt\":\"__a1_endAt__\",\"timezone\":\"__a1_timezone__\",\"title\":\"__a1_title__\",\"notes\":\"__a1_notes__\"}").unwrap_or(Value::Null), &[("__a1_startAt__", (data.clone()).get("startAt").cloned().unwrap_or(Value::Null)), ("__a1_endAt__", (data.clone()).get("endAt").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_waitlist_entry(
        &self,
        entry_id: Value,
        data: Value,
    ) -> Result<WaitlistEntry> {
        let url = render_url(
            "teams/demo/appointments/waitlist/__a0__",
            &[
                ("__a0__", value_string(&(entry_id.clone()))),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"__a1_status__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_status__",
                        (data.clone()).get("status").cloned().unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn upsert_policy(&self, data: Value) -> Result<AppointmentPolicy> {
        let url = render_url(
            "teams/demo/appointments/policy",
            &[
                (
                    "__a0_agentUuid__",
                    value_string(
                        &(data.clone())
                            .get("agentUuid")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"agentUuid\":\"__a0_agentUuid__\",\"place\":\"__a0_place__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_agentUuid__",
                            (data.clone())
                                .get("agentUuid")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_place__",
                            (data.clone()).get("place").cloned().unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ArtifactsResource(pub Resource);

impl ArtifactsResource {
    pub async fn create(&self, payload: Value) -> Result<Artifact> {
        let url = render_url(
            "artifacts",
            &[
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_summary__",
                    value_string(
                        &(payload.clone())
                            .get("summary")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_url__",
                    value_string(&(payload.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_password__",
                    value_string(
                        &(payload.clone())
                            .get("password")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_links__",
                    value_string(
                        &(payload.clone())
                            .get("links")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_extraLinkUrl__",
                    value_string(
                        &(payload.clone())
                            .get("extraLinkUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_extraLinkLabel__",
                    value_string(
                        &(payload.clone())
                            .get("extraLinkLabel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(
                        &(payload.clone())
                            .get("meta")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_orderId__",
                    value_string(
                        &(payload.clone())
                            .get("orderId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a0_title__\",\"type\":\"__a0_type__\",\"status\":\"__a0_status__\",\"summary\":\"__a0_summary__\",\"blocks\":\"__a0_blocks__\",\"url\":\"__a0_url__\",\"password\":\"__a0_password__\",\"links\":\"__a0_links__\",\"extraLinkUrl\":\"__a0_extraLinkUrl__\",\"extraLinkLabel\":\"__a0_extraLinkLabel__\",\"media\":\"__a0_media__\",\"meta\":\"__a0_meta__\",\"contactId\":\"__a0_contactId__\",\"orderId\":\"__a0_orderId__\"}").unwrap_or(Value::Null), &[("__a0_title__", (payload.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_summary__", (payload.clone()).get("summary").cloned().unwrap_or(Value::Null)), ("__a0_blocks__", (payload.clone()).get("blocks").cloned().unwrap_or(Value::Null)), ("__a0_url__", (payload.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a0_password__", (payload.clone()).get("password").cloned().unwrap_or(Value::Null)), ("__a0_links__", (payload.clone()).get("links").cloned().unwrap_or(Value::Null)), ("__a0_extraLinkUrl__", (payload.clone()).get("extraLinkUrl").cloned().unwrap_or(Value::Null)), ("__a0_extraLinkLabel__", (payload.clone()).get("extraLinkLabel").cloned().unwrap_or(Value::Null)), ("__a0_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (payload.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_contactId__", (payload.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_orderId__", (payload.clone()).get("orderId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "artifacts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn deliver(&self, payload: Value) -> Result<Vec<ArtifactDelivery>> {
        let url = render_url(
            "artifacts/deliver",
            &[
                (
                    "__a0_artifactIds__",
                    value_string(
                        &(payload.clone())
                            .get("artifactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_message__",
                    value_string(
                        &(payload.clone())
                            .get("message")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_integration__",
                    value_string(
                        &(payload.clone())
                            .get("integration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactIds__",
                    value_string(
                        &(payload.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"artifactIds\":\"__a0_artifactIds__\",\"message\":\"__a0_message__\",\"integration\":\"__a0_integration__\",\"subject\":\"__a0_subject__\",\"contactIds\":\"__a0_contactIds__\",\"agentId\":\"__a0_agentId__\"}").unwrap_or(Value::Null), &[("__a0_artifactIds__", (payload.clone()).get("artifactIds").cloned().unwrap_or(Value::Null)), ("__a0_message__", (payload.clone()).get("message").cloned().unwrap_or(Value::Null)), ("__a0_integration__", (payload.clone()).get("integration").cloned().unwrap_or(Value::Null)), ("__a0_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a0_contactIds__", (payload.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, id: Value) -> Result<Artifact> {
        let url = render_url(
            "artifacts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_shared(&self, id: Value, password: Option<Value>) -> Result<SharedArtifact> {
        let url = render_url(
            "artifacts/shared/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Artifact>> {
        let url = render_url(
            "artifacts?type=__a0_type__&status=__a0_status__&contactId=__a0_contactId__&orderId=__a0_orderId__&ids=__a0_ids__&page=__a0_page__&perPage=__a0_perPage__",
            &[
                (
                    "__a0_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_orderId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("orderId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_ids__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("ids")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn preview_delivery(&self, payload: Value) -> Result<ArtifactDeliveryPreview> {
        let url = render_url(
            "artifacts/preview-delivery",
            &[
                (
                    "__a0_artifactIds__",
                    value_string(
                        &(payload.clone())
                            .get("artifactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_message__",
                    value_string(
                        &(payload.clone())
                            .get("message")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_integration__",
                    value_string(
                        &(payload.clone())
                            .get("integration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactIds__",
                    value_string(
                        &(payload.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"artifactIds\":\"__a0_artifactIds__\",\"message\":\"__a0_message__\",\"integration\":\"__a0_integration__\",\"subject\":\"__a0_subject__\",\"contactIds\":\"__a0_contactIds__\",\"agentId\":\"__a0_agentId__\"}").unwrap_or(Value::Null), &[("__a0_artifactIds__", (payload.clone()).get("artifactIds").cloned().unwrap_or(Value::Null)), ("__a0_message__", (payload.clone()).get("message").cloned().unwrap_or(Value::Null)), ("__a0_integration__", (payload.clone()).get("integration").cloned().unwrap_or(Value::Null)), ("__a0_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a0_contactIds__", (payload.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Artifact> {
        let url = render_url(
            "artifacts/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"blocks\":\"__a1_blocks__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_blocks__",
                        (payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct AuditLogsResource(pub Resource);

impl AuditLogsResource {
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<AuditLogEvent>> {
        let url = render_url(
            "audit-logs?action=__a0_action__&event=__a0_event__&source=__a0_source__&userId=__a0_userId__&agentId=__a0_agentId__&from=__a0_from__&to=__a0_to__&page=__a0_page__&perPage=__a0_perPage__",
            &[
                (
                    "__a0_action__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("action")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_event__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("event")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_source__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_userId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct AutomationsResource(pub Resource);

impl AutomationsResource {
    pub async fn create(&self, payload: Value) -> Result<Automation> {
        let url = render_url(
            "automations",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_triggerType__",
                    value_string(
                        &(payload.clone())
                            .get("triggerType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_triggerConfig__",
                    value_string(
                        &(payload.clone())
                            .get("triggerConfig")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_actions__",
                    value_string(
                        &(payload.clone())
                            .get("actions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_enabled__",
                    value_string(
                        &(payload.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"triggerType\":\"__a0_triggerType__\",\"triggerConfig\":\"__a0_triggerConfig__\",\"actions\":\"__a0_actions__\",\"enabled\":\"__a0_enabled__\",\"agentId\":\"__a0_agentId__\"}").unwrap_or(Value::Null), &[("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_triggerType__", (payload.clone()).get("triggerType").cloned().unwrap_or(Value::Null)), ("__a0_triggerConfig__", (payload.clone()).get("triggerConfig").cloned().unwrap_or(Value::Null)), ("__a0_actions__", (payload.clone()).get("actions").cloned().unwrap_or(Value::Null)), ("__a0_enabled__", (payload.clone()).get("enabled").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "automations/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn enrollments(
        &self,
        id: Value,
        params: Option<Value>,
    ) -> Result<Vec<AutomationEnrollment>> {
        let url = render_url(
            "automations/__a0__/enrollments?page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Automation> {
        let url = render_url(
            "automations/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<Automation>> {
        let url = "automations";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn preview_audience(&self, id: Value) -> Result<AutomationAudiencePreview> {
        let url = render_url(
            "automations/__a0__/audience-preview",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn retry_enrollment(
        &self,
        id: Value,
        enrollment_id: Value,
    ) -> Result<AutomationEnrollment> {
        let url = render_url(
            "automations/__a0__/enrollments/__a1__/retry",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(enrollment_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn run(&self, id: Value, payload: Value) -> Result<AutomationEnrollment> {
        let url = render_url(
            "automations/__a0__/run",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"contactId\":\"__a1_contactId__\"}")
                        .unwrap_or(Value::Null),
                    &[(
                        "__a1_contactId__",
                        (payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn set_actions(&self, id: Value, actions: Value) -> Result<Automation> {
        let url = render_url(
            "automations/__a0__/actions",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(actions.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"actions\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (actions.clone()))],
                )),
            )
            .await
    }
    pub async fn stats(&self) -> Result<AutomationStats> {
        let url = "automations/stats";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Automation> {
        let url = render_url(
            "automations/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_triggerType__",
                    value_string(
                        &(payload.clone())
                            .get("triggerType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_triggerConfig__",
                    value_string(
                        &(payload.clone())
                            .get("triggerConfig")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_enabled__",
                    value_string(
                        &(payload.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"triggerType\":\"__a1_triggerType__\",\"triggerConfig\":\"__a1_triggerConfig__\",\"enabled\":\"__a1_enabled__\",\"agentId\":\"__a1_agentId__\"}").unwrap_or(Value::Null), &[("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_triggerType__", (payload.clone()).get("triggerType").cloned().unwrap_or(Value::Null)), ("__a1_triggerConfig__", (payload.clone()).get("triggerConfig").cloned().unwrap_or(Value::Null)), ("__a1_enabled__", (payload.clone()).get("enabled").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct BillingResource(pub Resource);

impl BillingResource {
    pub async fn cancel_subscription(&self, team_slug: Value) -> Result<()> {
        let url = render_url(
            "billing/plans/cancel",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (team_slug.clone()))],
                )),
            )
            .await
    }
    pub async fn cancel_terminal_payment_intent(
        &self,
        order_id: Value,
        provider: Value,
        payment_intent_id: Value,
    ) -> Result<()> {
        let url = render_url(
            "orders/__a0__/terminal/__a1__/cancel",
            &[
                ("__a0__", value_string(&(order_id.clone()))),
                ("__a1__", value_string(&(provider.clone()))),
                ("__a2__", value_string(&(payment_intent_id.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"paymentIntentId\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (payment_intent_id.clone()))],
                )),
            )
            .await
    }
    pub async fn capture_terminal_payment_intent(
        &self,
        order_id: Value,
        provider: Value,
        payment_intent_id: Value,
    ) -> Result<()> {
        let url = render_url(
            "orders/__a0__/terminal/__a1__/capture",
            &[
                ("__a0__", value_string(&(order_id.clone()))),
                ("__a1__", value_string(&(provider.clone()))),
                ("__a2__", value_string(&(payment_intent_id.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"paymentIntentId\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (payment_intent_id.clone()))],
                )),
            )
            .await
    }
    pub async fn checkout(&self, input: Value) -> Result<BillingCheckout> {
        let url = render_url(
            "billing/checkout",
            &[
                (
                    "__a0_provider__",
                    value_string(
                        &(input.clone())
                            .get("provider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_sku__",
                    value_string(&(input.clone()).get("sku").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_quantity__",
                    value_string(
                        &(input.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_fresh__",
                    value_string(&(input.clone()).get("fresh").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"provider\":\"__a0_provider__\",\"sku\":\"__a0_sku__\",\"quantity\":\"__a0_quantity__\",\"fresh\":\"__a0_fresh__\"}").unwrap_or(Value::Null), &[("__a0_provider__", (input.clone()).get("provider").cloned().unwrap_or(Value::Null)), ("__a0_sku__", (input.clone()).get("sku").cloned().unwrap_or(Value::Null)), ("__a0_quantity__", (input.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a0_fresh__", (input.clone()).get("fresh").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn checkout_product(&self, id: Value) -> Result<Product> {
        let url = render_url(
            "products/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn complete_pickup_order(
        &self,
        id: Value,
        payment_method: Option<Value>,
    ) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/pickup/complete",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_provider__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("provider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_connected__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("connected")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_chargesEnabled__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("chargesEnabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_payoutsEnabled__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("payoutsEnabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_detailsSubmitted__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("detailsSubmitted")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_requirements__",
                    value_string(
                        &(payment_method.clone().unwrap_or(Value::Null))
                            .get("requirements")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"paymentMethod\":{\"provider\":\"__a1_provider__\",\"connected\":\"__a1_connected__\",\"chargesEnabled\":\"__a1_chargesEnabled__\",\"payoutsEnabled\":\"__a1_payoutsEnabled__\",\"detailsSubmitted\":\"__a1_detailsSubmitted__\",\"requirements\":\"__a1_requirements__\"}}").unwrap_or(Value::Null), &[("__a1_provider__", (payment_method.clone().unwrap_or(Value::Null)).get("provider").cloned().unwrap_or(Value::Null)), ("__a1_connected__", (payment_method.clone().unwrap_or(Value::Null)).get("connected").cloned().unwrap_or(Value::Null)), ("__a1_chargesEnabled__", (payment_method.clone().unwrap_or(Value::Null)).get("chargesEnabled").cloned().unwrap_or(Value::Null)), ("__a1_payoutsEnabled__", (payment_method.clone().unwrap_or(Value::Null)).get("payoutsEnabled").cloned().unwrap_or(Value::Null)), ("__a1_detailsSubmitted__", (payment_method.clone().unwrap_or(Value::Null)).get("detailsSubmitted").cloned().unwrap_or(Value::Null)), ("__a1_requirements__", (payment_method.clone().unwrap_or(Value::Null)).get("requirements").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_payment_account_onboarding(
        &self,
        team: Value,
        provider: Value,
    ) -> Result<PaymentAccountOnboarding> {
        let url = render_url(
            "payment-accounts/__a1__/onboarding",
            &[("__a1__", value_string(&(provider.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn create_terminal_connection_token(
        &self,
        team: Value,
        provider: Value,
    ) -> Result<TerminalConnectionToken> {
        let url = render_url(
            "payment-accounts/__a1__/terminal/connection-token",
            &[("__a1__", value_string(&(provider.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn create_terminal_payment_intent(
        &self,
        order_id: Value,
        provider: Value,
    ) -> Result<TerminalPaymentIntent> {
        let url = render_url(
            "orders/__a0__/terminal/__a1__/payment-intent",
            &[
                ("__a0__", value_string(&(order_id.clone()))),
                ("__a1__", value_string(&(provider.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn delete_order(&self, id: Value) -> Result<()> {
        let url = render_url("orders/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn disconnect_payment_account(
        &self,
        team: Value,
        provider: Value,
    ) -> Result<BillingDisconnectPaymentAccount> {
        let url = render_url(
            "payment-accounts/__a1__",
            &[("__a1__", value_string(&(provider.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn orders(
        &self,
        team: Value,
        page: Option<Value>,
        filters: Option<Value>,
        per_page: Option<Value>,
    ) -> Result<Vec<Order>> {
        let _ = team;
        let page = page.filter(|value| !value.is_null()).unwrap_or(json!(1));
        let per_page = per_page
            .filter(|value| !value.is_null())
            .unwrap_or(json!(10));
        let filters = filters.unwrap_or(Value::Null);
        let mut url = format!(
            "orders?scope=team&page={}&perPage={}",
            enc_value(&value_string(&page)),
            enc_value(&value_string(&per_page))
        );
        for key in ["contactId", "couponId", "search", "approvalState"] {
            if let Some(value) = filters
                .get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            {
                url.push_str(&format!("&{key}={}", enc_value(value)));
            }
        }
        if let Some(values) = filters.get("status").and_then(Value::as_array) {
            let joined = values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(",");
            if !joined.is_empty() {
                url.push_str(&format!("&status={}", enc_value(&joined)));
            }
        }
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn order_stats(&self, team: Value) -> Result<TeamOrderStats> {
        let url = render_url(
            "orders/stats?team=__a0__",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn payment_account(&self, team: Value, provider: Value) -> Result<PaymentAccount> {
        let url = render_url(
            "payment-accounts/__a1__",
            &[("__a1__", value_string(&(provider.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pay_order(
        &self,
        id: Value,
        provider: Option<Value>,
        access_token: Option<Value>,
        expected_revision: Option<Value>,
    ) -> Result<BillingPayOrder> {
        let url = render_url(
            "orders/__a0__/pay",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(provider.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3__",
                    value_string(&(expected_revision.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"provider\":\"__a1__\",\"expectedRevision\":\"__a3__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (provider.clone().unwrap_or(Value::Null))),
                        ("__a3__", (expected_revision.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn plans(&self, r#type: Option<Value>) -> Result<Vec<Plan>> {
        let url = render_url(
            "billing/plans?type=__a0__",
            &[(
                "__a0__",
                value_string(&(r#type.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn resume_subscription(&self, team_slug: Value) -> Result<()> {
        let url = render_url(
            "billing/plans/resume",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (team_slug.clone()))],
                )),
            )
            .await
    }
    pub async fn update_payment_account(
        &self,
        team: Value,
        provider: Value,
        input: Value,
    ) -> Result<PaymentAccount> {
        let url = render_url(
            "payment-accounts/__a1__",
            &[
                ("__a1__", value_string(&(provider.clone()))),
                (
                    "__a2_providerAccountId__",
                    value_string(
                        &(input.clone())
                            .get("providerAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_chargesEnabled__",
                    value_string(
                        &(input.clone())
                            .get("chargesEnabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_payoutsEnabled__",
                    value_string(
                        &(input.clone())
                            .get("payoutsEnabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_detailsSubmitted__",
                    value_string(
                        &(input.clone())
                            .get("detailsSubmitted")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_requirements__",
                    value_string(
                        &(input.clone())
                            .get("requirements")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"providerAccountId\":\"__a2_providerAccountId__\",\"chargesEnabled\":\"__a2_chargesEnabled__\",\"payoutsEnabled\":\"__a2_payoutsEnabled__\",\"detailsSubmitted\":\"__a2_detailsSubmitted__\",\"requirements\":\"__a2_requirements__\"}").unwrap_or(Value::Null), &[("__a2_providerAccountId__", (input.clone()).get("providerAccountId").cloned().unwrap_or(Value::Null)), ("__a2_chargesEnabled__", (input.clone()).get("chargesEnabled").cloned().unwrap_or(Value::Null)), ("__a2_payoutsEnabled__", (input.clone()).get("payoutsEnabled").cloned().unwrap_or(Value::Null)), ("__a2_detailsSubmitted__", (input.clone()).get("detailsSubmitted").cloned().unwrap_or(Value::Null)), ("__a2_requirements__", (input.clone()).get("requirements").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn verify_iap(
        &self,
        receipt: Value,
        team: Value,
        meta: Option<Value>,
    ) -> Result<PurchaseResult> {
        let url = render_url(
            "billing/gateways/google/validate-receipt",
            &[
                (
                    "__a0_productId__",
                    value_string(
                        &(receipt.clone())
                            .get("productId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_receipt__",
                    value_string(
                        &(receipt.clone())
                            .get("receipt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                ("__a1__", value_string(&(team.clone()))),
                (
                    "__a2_value__",
                    value_string(
                        &(meta.clone().unwrap_or(Value::Null))
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2__",
                    value_string(&(meta.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"product_id\":\"__a0_productId__\",\"purchase_token\":\"__a0_receipt__\",\"team\":\"__a1__\",\"__a2_value__\":\"__a2__\"}").unwrap_or(Value::Null), &[("__a0_productId__", (receipt.clone()).get("productId").cloned().unwrap_or(Value::Null)), ("__a0_receipt__", (receipt.clone()).get("receipt").cloned().unwrap_or(Value::Null)), ("__a1__", (team.clone())), ("__a2_value__", (meta.clone().unwrap_or(Value::Null)).get("value").cloned().unwrap_or(Value::Null)), ("__a2__", (meta.clone().unwrap_or(Value::Null)))]))).await
    }
}

#[derive(Clone)]
pub struct BlueprintsResource(pub Resource);

impl BlueprintsResource {
    pub async fn assemble(
        &self,
        blueprint: Value,
        team: Value,
        name: Option<Value>,
    ) -> Result<AgentPrivate> {
        let url = render_url(
            "blueprints/__a0__/assemble",
            &[
                ("__a0__", value_string(&(blueprint.clone()))),
                ("__a1__", value_string(&(team.clone()))),
                (
                    "__a2__",
                    value_string(&(name.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a1__\",\"name\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (team.clone())),
                        ("__a2__", (name.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn create(&self, data: Value) -> Result<Blueprint> {
        let url = render_url(
            "blueprints",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"name\":\"__a0_name__\",\"description\":\"__a0_description__\",\"settings\":\"__a0_settings__\",\"price\":\"__a0_price__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a0_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(
        &self,
        slug: Value,
        locale: Option<Value>,
        team: Option<Value>,
    ) -> Result<Blueprint> {
        let url = render_url(
            "blueprints/__a0__?locale=__a1__&team=__a2__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1__",
                    value_string(&(locale.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a2__",
                    value_string(&(team.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Blueprint>> {
        let url = render_url(
            "blueprints?page=__a0_page__&size=__a0_size__&locale=__a0_locale__&team=__a0_team__&verified=true",
            &[
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_size__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("size")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_locale__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("locale")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct CampaignsResource(pub Resource);

impl CampaignsResource {
    pub async fn archive(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/archive",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn cancel(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/cancel",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn cancel_schedule(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/cancel-schedule",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn channel_status(&self) -> Result<CampaignChannelStatus> {
        let url = "campaigns/channel-status";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, payload: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subjectB__",
                    value_string(
                        &(payload.clone())
                            .get("subjectB")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_preheader__",
                    value_string(
                        &(payload.clone())
                            .get("preheader")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_category__",
                    value_string(
                        &(payload.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_templateParams__",
                    value_string(
                        &(payload.clone())
                            .get("templateParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_aiParams__",
                    value_string(
                        &(payload.clone())
                            .get("aiParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tags__",
                    value_string(
                        &(payload.clone())
                            .get("tags")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactIds__",
                    value_string(
                        &(payload.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_installIds__",
                    value_string(
                        &(payload.clone())
                            .get("installIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_segmentId__",
                    value_string(
                        &(payload.clone())
                            .get("segmentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_send__",
                    value_string(
                        &(payload.clone())
                            .get("send")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(payload.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"channel\":\"__a0_channel__\",\"subject\":\"__a0_subject__\",\"subjectB\":\"__a0_subjectB__\",\"preheader\":\"__a0_preheader__\",\"content\":\"__a0_content__\",\"blocks\":\"__a0_blocks__\",\"language\":\"__a0_language__\",\"category\":\"__a0_category__\",\"templateParams\":\"__a0_templateParams__\",\"aiParams\":\"__a0_aiParams__\",\"agentId\":\"__a0_agentId__\",\"tags\":\"__a0_tags__\",\"contactIds\":\"__a0_contactIds__\",\"installIds\":\"__a0_installIds__\",\"segmentId\":\"__a0_segmentId__\",\"send\":\"__a0_send__\",\"scheduledAt\":\"__a0_scheduledAt__\"}").unwrap_or(Value::Null), &[("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_channel__", (payload.clone()).get("channel").cloned().unwrap_or(Value::Null)), ("__a0_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a0_subjectB__", (payload.clone()).get("subjectB").cloned().unwrap_or(Value::Null)), ("__a0_preheader__", (payload.clone()).get("preheader").cloned().unwrap_or(Value::Null)), ("__a0_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_blocks__", (payload.clone()).get("blocks").cloned().unwrap_or(Value::Null)), ("__a0_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a0_category__", (payload.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a0_templateParams__", (payload.clone()).get("templateParams").cloned().unwrap_or(Value::Null)), ("__a0_aiParams__", (payload.clone()).get("aiParams").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_tags__", (payload.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a0_contactIds__", (payload.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a0_installIds__", (payload.clone()).get("installIds").cloned().unwrap_or(Value::Null)), ("__a0_segmentId__", (payload.clone()).get("segmentId").cloned().unwrap_or(Value::Null)), ("__a0_send__", (payload.clone()).get("send").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (payload.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_template(&self, payload: Value) -> Result<CampaignTemplate> {
        let url = render_url(
            "campaign-templates",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subjectB__",
                    value_string(
                        &(payload.clone())
                            .get("subjectB")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_preheader__",
                    value_string(
                        &(payload.clone())
                            .get("preheader")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_category__",
                    value_string(
                        &(payload.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_templateParams__",
                    value_string(
                        &(payload.clone())
                            .get("templateParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_aiParams__",
                    value_string(
                        &(payload.clone())
                            .get("aiParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"channel\":\"__a0_channel__\",\"subject\":\"__a0_subject__\",\"subjectB\":\"__a0_subjectB__\",\"preheader\":\"__a0_preheader__\",\"content\":\"__a0_content__\",\"blocks\":\"__a0_blocks__\",\"language\":\"__a0_language__\",\"category\":\"__a0_category__\",\"templateParams\":\"__a0_templateParams__\",\"aiParams\":\"__a0_aiParams__\"}").unwrap_or(Value::Null), &[("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_channel__", (payload.clone()).get("channel").cloned().unwrap_or(Value::Null)), ("__a0_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a0_subjectB__", (payload.clone()).get("subjectB").cloned().unwrap_or(Value::Null)), ("__a0_preheader__", (payload.clone()).get("preheader").cloned().unwrap_or(Value::Null)), ("__a0_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_blocks__", (payload.clone()).get("blocks").cloned().unwrap_or(Value::Null)), ("__a0_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a0_category__", (payload.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a0_templateParams__", (payload.clone()).get("templateParams").cloned().unwrap_or(Value::Null)), ("__a0_aiParams__", (payload.clone()).get("aiParams").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "campaigns/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_template(&self, id: Value) -> Result<()> {
        let url = render_url(
            "campaign-templates/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn duplicate(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/duplicate",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn get(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Campaign>> {
        let url = "campaigns?archived=1";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn preview_audience(&self, payload: Value) -> Result<CampaignAudiencePreview> {
        let url = render_url(
            "campaigns/audience-preview?campaignId=__a0_campaignId__",
            &[(
                "__a0_campaignId__",
                value_string(
                    &(payload.clone())
                        .get("campaignId")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn recipients(
        &self,
        id: Value,
        params: Option<Value>,
    ) -> Result<Vec<CampaignRecipient>> {
        let url = render_url(
            "campaigns/__a0__/recipients?status=__a1_status__&page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn refresh_approval(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/refresh",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn retry(&self, id: Value, payload: Option<Value>) -> Result<CampaignsRetry> {
        let url = render_url(
            "campaigns/__a0__/retry",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_contactIds__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_installIds__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("installIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"contactIds\":\"__a1_contactIds__\",\"installIds\":\"__a1_installIds__\"}").unwrap_or(Value::Null), &[("__a1_contactIds__", (payload.clone().unwrap_or(Value::Null)).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a1_installIds__", (payload.clone().unwrap_or(Value::Null)).get("installIds").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn send(&self, id: Value, payload: Option<Value>) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/send",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_scheduledAt__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"scheduledAt\":\"__a1_scheduledAt__\"}")
                        .unwrap_or(Value::Null),
                    &[(
                        "__a1_scheduledAt__",
                        (payload.clone().unwrap_or(Value::Null))
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn send_test(&self, id: Value, payload: Value) -> Result<()> {
        let url = render_url(
            "campaigns/__a0__/send-test",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_installId__",
                    value_string(
                        &(payload.clone())
                            .get("installId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_email__",
                    value_string(
                        &(payload.clone())
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_variant__",
                    value_string(
                        &(payload.clone())
                            .get("variant")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_empty("POST", &url, Some(render_json(serde_json::from_str("{\"contactId\":\"__a1_contactId__\",\"installId\":\"__a1_installId__\",\"email\":\"__a1_email__\",\"variant\":\"__a1_variant__\"}").unwrap_or(Value::Null), &[("__a1_contactId__", (payload.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a1_installId__", (payload.clone()).get("installId").cloned().unwrap_or(Value::Null)), ("__a1_email__", (payload.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_variant__", (payload.clone()).get("variant").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn send_test_draft(&self, payload: Value) -> Result<()> {
        let url = render_url(
            "campaigns/send-test",
            &[
                (
                    "__a0_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_subjectB__",
                    value_string(
                        &(payload.clone())
                            .get("subjectB")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_preheader__",
                    value_string(
                        &(payload.clone())
                            .get("preheader")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_category__",
                    value_string(
                        &(payload.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_templateParams__",
                    value_string(
                        &(payload.clone())
                            .get("templateParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_aiParams__",
                    value_string(
                        &(payload.clone())
                            .get("aiParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_installId__",
                    value_string(
                        &(payload.clone())
                            .get("installId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_email__",
                    value_string(
                        &(payload.clone())
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_variant__",
                    value_string(
                        &(payload.clone())
                            .get("variant")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_empty("POST", &url, Some(render_json(serde_json::from_str("{\"channel\":\"__a0_channel__\",\"name\":\"__a0_name__\",\"subject\":\"__a0_subject__\",\"subjectB\":\"__a0_subjectB__\",\"preheader\":\"__a0_preheader__\",\"content\":\"__a0_content__\",\"language\":\"__a0_language__\",\"category\":\"__a0_category__\",\"templateParams\":\"__a0_templateParams__\",\"aiParams\":\"__a0_aiParams__\",\"agentId\":\"__a0_agentId__\",\"contactId\":\"__a0_contactId__\",\"installId\":\"__a0_installId__\",\"email\":\"__a0_email__\",\"variant\":\"__a0_variant__\"}").unwrap_or(Value::Null), &[("__a0_channel__", (payload.clone()).get("channel").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a0_subjectB__", (payload.clone()).get("subjectB").cloned().unwrap_or(Value::Null)), ("__a0_preheader__", (payload.clone()).get("preheader").cloned().unwrap_or(Value::Null)), ("__a0_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a0_category__", (payload.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a0_templateParams__", (payload.clone()).get("templateParams").cloned().unwrap_or(Value::Null)), ("__a0_aiParams__", (payload.clone()).get("aiParams").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_contactId__", (payload.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_installId__", (payload.clone()).get("installId").cloned().unwrap_or(Value::Null)), ("__a0_email__", (payload.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_variant__", (payload.clone()).get("variant").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn stats(&self) -> Result<CampaignStats> {
        let url = "campaigns/stats";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn submit_for_approval(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/submit",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn subscribe(&self, payload: Value) -> Result<CampaignSubscription> {
        let url = render_url(
            "campaigns/subscribe",
            &[
                (
                    "__a0_email__",
                    value_string(
                        &(payload.clone())
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_marketingConsent__",
                    value_string(
                        &(payload.clone())
                            .get("marketingConsent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_locale__",
                    value_string(
                        &(payload.clone())
                            .get("locale")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_sourceUrl__",
                    value_string(
                        &(payload.clone())
                            .get("sourceUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"email\":\"__a0_email__\",\"name\":\"__a0_name__\",\"marketingConsent\":\"__a0_marketingConsent__\",\"locale\":\"__a0_locale__\",\"sourceUrl\":\"__a0_sourceUrl__\"}").unwrap_or(Value::Null), &[("__a0_email__", (payload.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_marketingConsent__", (payload.clone()).get("marketingConsent").cloned().unwrap_or(Value::Null)), ("__a0_locale__", (payload.clone()).get("locale").cloned().unwrap_or(Value::Null)), ("__a0_sourceUrl__", (payload.clone()).get("sourceUrl").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn templates(&self) -> Result<Vec<CampaignTemplate>> {
        let url = "campaign-templates";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn unarchive(&self, id: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__/unarchive",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Campaign> {
        let url = render_url(
            "campaigns/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_subjectB__",
                    value_string(
                        &(payload.clone())
                            .get("subjectB")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preheader__",
                    value_string(
                        &(payload.clone())
                            .get("preheader")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_category__",
                    value_string(
                        &(payload.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_templateParams__",
                    value_string(
                        &(payload.clone())
                            .get("templateParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_aiParams__",
                    value_string(
                        &(payload.clone())
                            .get("aiParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_tags__",
                    value_string(
                        &(payload.clone())
                            .get("tags")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_contactIds__",
                    value_string(
                        &(payload.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_installIds__",
                    value_string(
                        &(payload.clone())
                            .get("installIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_segmentId__",
                    value_string(
                        &(payload.clone())
                            .get("segmentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"subject\":\"__a1_subject__\",\"subjectB\":\"__a1_subjectB__\",\"preheader\":\"__a1_preheader__\",\"content\":\"__a1_content__\",\"blocks\":\"__a1_blocks__\",\"language\":\"__a1_language__\",\"category\":\"__a1_category__\",\"templateParams\":\"__a1_templateParams__\",\"aiParams\":\"__a1_aiParams__\",\"agentId\":\"__a1_agentId__\",\"tags\":\"__a1_tags__\",\"contactIds\":\"__a1_contactIds__\",\"installIds\":\"__a1_installIds__\",\"segmentId\":\"__a1_segmentId__\"}").unwrap_or(Value::Null), &[("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a1_subjectB__", (payload.clone()).get("subjectB").cloned().unwrap_or(Value::Null)), ("__a1_preheader__", (payload.clone()).get("preheader").cloned().unwrap_or(Value::Null)), ("__a1_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_blocks__", (payload.clone()).get("blocks").cloned().unwrap_or(Value::Null)), ("__a1_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a1_category__", (payload.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a1_templateParams__", (payload.clone()).get("templateParams").cloned().unwrap_or(Value::Null)), ("__a1_aiParams__", (payload.clone()).get("aiParams").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a1_tags__", (payload.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a1_contactIds__", (payload.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a1_installIds__", (payload.clone()).get("installIds").cloned().unwrap_or(Value::Null)), ("__a1_segmentId__", (payload.clone()).get("segmentId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_template(&self, id: Value, payload: Value) -> Result<CampaignTemplate> {
        let url = render_url(
            "campaign-templates/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_subject__",
                    value_string(
                        &(payload.clone())
                            .get("subject")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_subjectB__",
                    value_string(
                        &(payload.clone())
                            .get("subjectB")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preheader__",
                    value_string(
                        &(payload.clone())
                            .get("preheader")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_blocks__",
                    value_string(
                        &(payload.clone())
                            .get("blocks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_language__",
                    value_string(
                        &(payload.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_category__",
                    value_string(
                        &(payload.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_templateParams__",
                    value_string(
                        &(payload.clone())
                            .get("templateParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_aiParams__",
                    value_string(
                        &(payload.clone())
                            .get("aiParams")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"channel\":\"__a1_channel__\",\"subject\":\"__a1_subject__\",\"subjectB\":\"__a1_subjectB__\",\"preheader\":\"__a1_preheader__\",\"content\":\"__a1_content__\",\"blocks\":\"__a1_blocks__\",\"language\":\"__a1_language__\",\"category\":\"__a1_category__\",\"templateParams\":\"__a1_templateParams__\",\"aiParams\":\"__a1_aiParams__\"}").unwrap_or(Value::Null), &[("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_channel__", (payload.clone()).get("channel").cloned().unwrap_or(Value::Null)), ("__a1_subject__", (payload.clone()).get("subject").cloned().unwrap_or(Value::Null)), ("__a1_subjectB__", (payload.clone()).get("subjectB").cloned().unwrap_or(Value::Null)), ("__a1_preheader__", (payload.clone()).get("preheader").cloned().unwrap_or(Value::Null)), ("__a1_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_blocks__", (payload.clone()).get("blocks").cloned().unwrap_or(Value::Null)), ("__a1_language__", (payload.clone()).get("language").cloned().unwrap_or(Value::Null)), ("__a1_category__", (payload.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a1_templateParams__", (payload.clone()).get("templateParams").cloned().unwrap_or(Value::Null)), ("__a1_aiParams__", (payload.clone()).get("aiParams").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct CardsResource(pub Resource);

impl CardsResource {
    pub async fn create(&self, agent: Value, warp: Value, inputs: Option<Value>) -> Result<Card> {
        let url = render_url(
            "cards",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(warp.clone()))),
                (
                    "__a2__",
                    value_string(&(inputs.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"agent\":\"__a0__\",\"warp\":\"__a1__\",\"inputs\":[\"__a2__\"]}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (agent.clone())),
                        ("__a1__", (warp.clone())),
                        ("__a2__", (inputs.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("cards/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, agent: Value) -> Result<Vec<Card>> {
        let url = render_url(
            "cards?agent=__a0__",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn toggle(&self, id: Value) -> Result<Card> {
        let url = render_url(
            "cards/__a0__/toggle",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, warp: Value, inputs: Option<Value>) -> Result<Card> {
        let url = render_url(
            "cards/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(warp.clone()))),
                (
                    "__a2__",
                    value_string(&(inputs.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"warp\":\"__a1__\",\"inputs\":[\"__a2__\"]}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (warp.clone())),
                        ("__a2__", (inputs.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct CartsResource(pub Resource);

impl CartsResource {
    pub async fn add(
        &self,
        r#type: Value,
        id: Value,
        quantity: Option<Value>,
        options: Option<Value>,
    ) -> Result<Cart> {
        let url = render_url(
            "cart/add",
            &[
                ("__a1__", value_string(&(id.clone()))),
                ("__a0__", value_string(&(r#type.clone()))),
                (
                    "__a2__",
                    value_string(&(quantity.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3_fresh__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("fresh")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_configuration__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1__\",\"type\":\"__a0__\",\"quantity\":\"__a2__\",\"fresh\":\"__a3_fresh__\",\"configuration\":\"__a3_configuration__\"}").unwrap_or(Value::Null), &[("__a1__", (id.clone())), ("__a0__", (r#type.clone())), ("__a2__", (quantity.clone().unwrap_or(Value::Null))), ("__a3_fresh__", (options.clone().unwrap_or(Value::Null)).get("fresh").cloned().unwrap_or(Value::Null)), ("__a3_configuration__", (options.clone().unwrap_or(Value::Null)).get("configuration").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn apply_coupon(&self, code: Value, team: Option<Value>) -> Result<()> {
        let url = render_url(
            "cart/coupon",
            &[
                ("__a0__", value_string(&(code.clone()))),
                (
                    "__a1__",
                    value_string(&(team.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"code\":\"__a0__\",\"team\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (code.clone())),
                        ("__a1__", (team.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn checkout_url(&self) -> Result<CartCheckout> {
        let url = "cart/checkout";
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn clear(&self) -> Result<Cart> {
        let url = "cart/clear";
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn get(&self, provider: Option<Value>) -> Result<Cart> {
        let url = render_url(
            "cart?provider=__a0__",
            &[(
                "__a0__",
                value_string(&(provider.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn remove(
        &self,
        r#type: Value,
        id: Value,
        cart_line_id: Option<Value>,
    ) -> Result<Cart> {
        let url = render_url(
            "cart/remove",
            &[
                ("__a1__", value_string(&(id.clone()))),
                ("__a0__", value_string(&(r#type.clone()))),
                (
                    "__a2__",
                    value_string(&(cart_line_id.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"id\":\"__a1__\",\"type\":\"__a0__\",\"cartLineId\":\"__a2__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (id.clone())),
                        ("__a0__", (r#type.clone())),
                        ("__a2__", (cart_line_id.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn remove_coupon(&self) -> Result<()> {
        let url = "cart/coupon/remove";
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update_quantity(
        &self,
        r#type: Value,
        id: Value,
        quantity: Value,
        cart_line_id: Option<Value>,
    ) -> Result<Cart> {
        let url = render_url(
            "cart/quantity",
            &[
                ("__a1__", value_string(&(id.clone()))),
                ("__a0__", value_string(&(r#type.clone()))),
                ("__a2__", value_string(&(quantity.clone()))),
                (
                    "__a3__",
                    value_string(&(cart_line_id.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1__\",\"type\":\"__a0__\",\"quantity\":\"__a2__\",\"cartLineId\":\"__a3__\"}").unwrap_or(Value::Null), &[("__a1__", (id.clone())), ("__a0__", (r#type.clone())), ("__a2__", (quantity.clone())), ("__a3__", (cart_line_id.clone().unwrap_or(Value::Null)))]))).await
    }
}

#[derive(Clone)]
pub struct ChallengesResource(pub Resource);

impl ChallengesResource {
    pub async fn archive(&self, id: Value) -> Result<ChallengeRecord> {
        let url = render_url(
            "challenges/__a0__/archive",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn complete_context(&self, id: Value, data: Value) -> Result<ChallengeCompletion> {
        let url = render_url(
            "challenge-contexts/__a0__/complete",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_contact__",
                    value_string(
                        &(data.clone())
                            .get("contact")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_location__",
                    value_string(
                        &(data.clone())
                            .get("location")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"contact\":\"__a1_contact__\",\"location\":\"__a1_location__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_contact__",
                            (data.clone())
                                .get("contact")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_location__",
                            (data.clone())
                                .get("location")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create(&self, data: Value) -> Result<ChallengeRecord> {
        let url = render_url(
            "challenges",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_evaluation__",
                    value_string(
                        &(data.clone())
                            .get("evaluation")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"slug\":\"__a0_slug__\",\"content\":\"__a0_content__\",\"evaluation\":\"__a0_evaluation__\",\"settings\":\"__a0_settings__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_evaluation__", (data.clone()).get("evaluation").cloned().unwrap_or(Value::Null)), ("__a0_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn current_participation(
        &self,
        id: Value,
        context: Option<Value>,
        contact_id: Option<Value>,
    ) -> Result<ChallengeParticipation> {
        let url = render_url(
            "challenges/__a0__/participations/current?context=__a1__&contactId=__a2__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(context.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a2__",
                    value_string(&(contact_id.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "challenges/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn ensure_context(&self, input: Value) -> Result<ChallengeContext> {
        let url = render_url(
            "challenge-contexts",
            &[
                (
                    "__a0_team__",
                    value_string(&(input.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_type__",
                    value_string(&(input.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_key__",
                    value_string(&(input.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(input.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(input.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(&(input.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_reward__",
                    value_string(
                        &(input.clone())
                            .get("reward")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_challenges__",
                    value_string(
                        &(input.clone())
                            .get("challenges")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"type\":\"__a0_type__\",\"key\":\"__a0_key__\",\"name\":\"__a0_name__\",\"contactId\":\"__a0_contactId__\",\"meta\":\"__a0_meta__\",\"reward\":\"__a0_reward__\",\"challenges\":\"__a0_challenges__\"}").unwrap_or(Value::Null), &[("__a0_team__", (input.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_type__", (input.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_key__", (input.clone()).get("key").cloned().unwrap_or(Value::Null)), ("__a0_name__", (input.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_contactId__", (input.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (input.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_reward__", (input.clone()).get("reward").cloned().unwrap_or(Value::Null)), ("__a0_challenges__", (input.clone()).get("challenges").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, id: Value) -> Result<ChallengeRecord> {
        let url = render_url(
            "challenges/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_context(&self, id: Value) -> Result<ChallengeContext> {
        let url = render_url(
            "challenge-contexts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_submission(&self, id: Value) -> Result<ChallengeSubmission> {
        let url = render_url(
            "challenge-submissions/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<ChallengeRecord>> {
        let url = render_url(
            "challenges?id=__a0_id__&name=__a0_name__&slug=__a0_slug__&email=__a0_email__&page=__a0_page__&perPage=__a0_perPage__&search=__a0_search__&type=__a0_type__&status=__a0_status__&from=__a0_from__&to=__a0_to__&date=__a0_date__&limit=__a0_limit__&team=__a0_team__&userId=__a0_userId__&agentId=__a0_agentId__&value=__a0_value__",
            &[
                (
                    "__a0_id__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("id")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_slug__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_email__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_date__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("date")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_userId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_value__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_submissions(
        &self,
        challenge_id: Value,
        params: Option<Value>,
    ) -> Result<Vec<ChallengeSubmission>> {
        let url = render_url(
            "challenges/__a0__/submissions?id=__a1_id__&name=__a1_name__&slug=__a1_slug__&email=__a1_email__&page=__a1_page__&perPage=__a1_perPage__&search=__a1_search__&type=__a1_type__&status=__a1_status__&from=__a1_from__&to=__a1_to__&date=__a1_date__&limit=__a1_limit__&team=__a1_team__&userId=__a1_userId__&agentId=__a1_agentId__&value=__a1_value__",
            &[
                ("__a0__", value_string(&(challenge_id.clone()))),
                (
                    "__a1_id__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("id")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_slug__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_email__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_date__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("date")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_userId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_value__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn publish(&self, id: Value) -> Result<ChallengeRecord> {
        let url = render_url(
            "challenges/__a0__/publish",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn review_submission(&self, id: Value, data: Value) -> Result<ChallengeSubmission> {
        let url = render_url(
            "challenge-submissions/__a0__/review",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_decision__",
                    value_string(
                        &(data.clone())
                            .get("decision")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_note__",
                    value_string(&(data.clone()).get("note").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"decision\":\"__a1_decision__\",\"note\":\"__a1_note__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_decision__",
                            (data.clone())
                                .get("decision")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_note__",
                            (data.clone()).get("note").cloned().unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn start(&self, id: Value, data: Option<Value>) -> Result<ChallengeParticipation> {
        let url = render_url(
            "challenges/__a0__/participations",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_context__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("context")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_contactId__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"context\":\"__a1_context__\",\"contactId\":\"__a1_contactId__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_context__",
                            (data.clone().unwrap_or(Value::Null))
                                .get("context")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_contactId__",
                            (data.clone().unwrap_or(Value::Null))
                                .get("contactId")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn submissions(&self, participation_id: Value) -> Result<Vec<ChallengeSubmission>> {
        let url = render_url(
            "challenge-participations/__a0__/submissions",
            &[("__a0__", value_string(&(participation_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn submit(
        &self,
        participation_id: Value,
        data: Value,
    ) -> Result<ChallengeSubmission> {
        let url = render_url(
            "challenge-participations/__a0__/submissions",
            &[
                ("__a0__", value_string(&(participation_id.clone()))),
                (
                    "__a1_payload__",
                    value_string(
                        &(data.clone())
                            .get("payload")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_idempotencyKey__",
                    value_string(
                        &(data.clone())
                            .get("idempotencyKey")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"payload\":\"__a1_payload__\",\"idempotencyKey\":\"__a1_idempotencyKey__\"}").unwrap_or(Value::Null), &[("__a1_payload__", (data.clone()).get("payload").cloned().unwrap_or(Value::Null)), ("__a1_idempotencyKey__", (data.clone()).get("idempotencyKey").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<ChallengeRecord> {
        let url = render_url(
            "challenges/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_evaluation__",
                    value_string(
                        &(data.clone())
                            .get("evaluation")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"content\":\"__a1_content__\",\"evaluation\":\"__a1_evaluation__\",\"settings\":\"__a1_settings__\"}").unwrap_or(Value::Null), &[("__a1_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_evaluation__", (data.clone()).get("evaluation").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ChangelogResource(pub Resource);

impl ChangelogResource {
    pub async fn get(&self, locale: Value) -> Result<Vec<ChangelogEntry>> {
        let url = render_url(
            "changelog?locale=__a0__",
            &[("__a0__", value_string(&(locale.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn subscribe(&self, email: Value) -> Result<()> {
        let url = render_url(
            "changelog/subscribe",
            &[("__a0__", value_string(&(email.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"email\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (email.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct CharactersResource(pub Resource);

impl CharactersResource {
    pub async fn create(
        &self,
        agent: Value,
        name: Value,
        system: Value,
        bio: Value,
    ) -> Result<Character> {
        let url = render_url(
            "agents/characters",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(system.clone()))),
                ("__a3__", value_string(&(bio.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"name\":\"__a1__\",\"system\":\"__a2__\",\"bio\":\"__a3__\"}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1__", (name.clone())), ("__a2__", (system.clone())), ("__a3__", (bio.clone()))]))).await
    }
    pub async fn get_by_agent(&self, agent: Value) -> Result<Option<Character>> {
        let url = render_url(
            "agents/__a0__/character",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(
        &self,
        id: Value,
        name: Value,
        system: Value,
        bio: Value,
    ) -> Result<Character> {
        let url = render_url(
            "agents/characters/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(system.clone()))),
                ("__a3__", value_string(&(bio.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1__\",\"system\":\"__a2__\",\"bio\":\"__a3__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (name.clone())),
                        ("__a2__", (system.clone())),
                        ("__a3__", (bio.clone())),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ContactStagesResource(pub Resource);

impl ContactStagesResource {
    pub async fn create(&self, payload: Value) -> Result<ContactStage> {
        let url = render_url(
            "contacts/stages",
            &[
                (
                    "__a0_key__",
                    value_string(&(payload.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_position__",
                    value_string(
                        &(payload.clone())
                            .get("position")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_archived__",
                    value_string(
                        &(payload.clone())
                            .get("archived")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"key\":\"__a0_key__\",\"name\":\"__a0_name__\",\"position\":\"__a0_position__\",\"archived\":\"__a0_archived__\"}").unwrap_or(Value::Null), &[("__a0_key__", (payload.clone()).get("key").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_position__", (payload.clone()).get("position").cloned().unwrap_or(Value::Null)), ("__a0_archived__", (payload.clone()).get("archived").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self) -> Result<Vec<ContactStage>> {
        let url = "contacts/stages";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn set_for_contact(&self, contact_id: Value, payload: Value) -> Result<Contact> {
        let url = render_url(
            "contacts/__a0__/stage",
            &[
                ("__a0__", value_string(&(contact_id.clone()))),
                (
                    "__a1_key__",
                    value_string(&(payload.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_reason__",
                    value_string(
                        &(payload.clone())
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"key\":\"__a1_key__\",\"reason\":\"__a1_reason__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_key__",
                            (payload.clone()).get("key").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_reason__",
                            (payload.clone())
                                .get("reason")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn update(&self, key: Value, payload: Value) -> Result<ContactStage> {
        let url = render_url(
            "contacts/stages/__a0__",
            &[
                ("__a0__", value_string(&(key.clone()))),
                (
                    "__a1_key__",
                    value_string(&(payload.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_position__",
                    value_string(
                        &(payload.clone())
                            .get("position")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_archived__",
                    value_string(
                        &(payload.clone())
                            .get("archived")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"key\":\"__a1_key__\",\"name\":\"__a1_name__\",\"position\":\"__a1_position__\",\"archived\":\"__a1_archived__\"}").unwrap_or(Value::Null), &[("__a1_key__", (payload.clone()).get("key").cloned().unwrap_or(Value::Null)), ("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_position__", (payload.clone()).get("position").cloned().unwrap_or(Value::Null)), ("__a1_archived__", (payload.clone()).get("archived").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ContactsResource(pub Resource);

impl ContactsResource {
    pub async fn add_activity(&self, id: Value, data: Value) -> Result<ContactActivity> {
        let url = render_url(
            "contacts/__a0__/activities",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"type\":\"__a1_type__\",\"description\":\"__a1_description__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn audience_growth(&self, params: Option<Value>) -> Result<AudienceGrowthReport> {
        let url = render_url(
            "contacts/audience-growth?from=__a0_from__&to=__a0_to__&interval=__a0_interval__",
            &[
                (
                    "__a0_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_interval__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("interval")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, payload: Value) -> Result<Contact> {
        let url = render_url(
            "contacts",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_wallets__",
                    value_string(
                        &(payload.clone())
                            .get("wallets")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a0_name__\",\"wallets\":\"__a0_wallets__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_name__",
                            (payload.clone())
                                .get("name")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_wallets__",
                            (payload.clone())
                                .get("wallets")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create_relation(&self, id: Value, data: Value) -> Result<ContactRelation> {
        let url = render_url(
            "contacts/__a0__/relations",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_relatedContactId__",
                    value_string(
                        &(data.clone())
                            .get("relatedContactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"relatedContactId\":\"__a1_relatedContactId__\",\"type\":\"__a1_type__\",\"notes\":\"__a1_notes__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_relatedContactId__", (data.clone()).get("relatedContactId").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "contacts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_activity(&self, id: Value, activity_id: Value) -> Result<()> {
        let url = render_url(
            "contacts/__a0__/activities/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(activity_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_relation(&self, id: Value, relation_id: Value) -> Result<()> {
        let url = render_url(
            "contacts/__a0__/relations/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(relation_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Contact> {
        let url = render_url(
            "contacts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_timeline(&self, id: Value, page: Option<Value>) -> Result<PaginatedResponse> {
        let url = render_url(
            "contacts/__a0__/timeline?page=__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn lift_suppression(&self, id: Value, channel: Value) -> Result<()> {
        let url = render_url(
            "contacts/__a0__/suppressions/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(channel.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Contact>> {
        let url = "contacts?filter%5Bsearch%5D=function+search%28%29+%7B+%5Bnative+code%5D+%7D";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_activities(&self, id: Value) -> Result<Vec<ContactActivity>> {
        let url = render_url(
            "contacts/__a0__/activities",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_relations(&self, id: Value) -> Result<Vec<ContactRelation>> {
        let url = render_url(
            "contacts/__a0__/relations",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn merge(&self, id: Value, into_id: Value) -> Result<Contact> {
        let url = render_url(
            "contacts/__a0__/merge",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(into_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"intoId\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (into_id.clone()))],
                )),
            )
            .await
    }
    pub async fn send(
        &self,
        id: Value,
        message: Value,
        subject: Option<Value>,
        integration: Option<Value>,
    ) -> Result<()> {
        let url = render_url(
            "contacts/__a0__/send",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(message.clone()))),
                (
                    "__a2__",
                    value_string(&(subject.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3_type__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_name__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_description__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_logoUrl__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("logoUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_logoUrlDark__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("logoUrlDark")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_slug__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_category__",
                    value_string(
                        &(integration.clone().unwrap_or(Value::Null))
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_empty("POST", &url, Some(render_json(serde_json::from_str("{\"message\":\"__a1__\",\"subject\":\"__a2__\",\"integration\":{\"type\":\"__a3_type__\",\"name\":\"__a3_name__\",\"description\":\"__a3_description__\",\"logoUrl\":\"__a3_logoUrl__\",\"logoUrlDark\":\"__a3_logoUrlDark__\",\"slug\":\"__a3_slug__\",\"category\":\"__a3_category__\"}}").unwrap_or(Value::Null), &[("__a1__", (message.clone())), ("__a2__", (subject.clone().unwrap_or(Value::Null))), ("__a3_type__", (integration.clone().unwrap_or(Value::Null)).get("type").cloned().unwrap_or(Value::Null)), ("__a3_name__", (integration.clone().unwrap_or(Value::Null)).get("name").cloned().unwrap_or(Value::Null)), ("__a3_description__", (integration.clone().unwrap_or(Value::Null)).get("description").cloned().unwrap_or(Value::Null)), ("__a3_logoUrl__", (integration.clone().unwrap_or(Value::Null)).get("logoUrl").cloned().unwrap_or(Value::Null)), ("__a3_logoUrlDark__", (integration.clone().unwrap_or(Value::Null)).get("logoUrlDark").cloned().unwrap_or(Value::Null)), ("__a3_slug__", (integration.clone().unwrap_or(Value::Null)).get("slug").cloned().unwrap_or(Value::Null)), ("__a3_category__", (integration.clone().unwrap_or(Value::Null)).get("category").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn set_property(&self, id: Value, key: Value, value: Value) -> Result<()> {
        let url = render_url(
            "contacts/__a0__/properties",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(key.clone()))),
                ("__a2__", value_string(&(value.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"key\":\"__a1__\",\"value\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a1__", (key.clone())), ("__a2__", (value.clone()))],
                )),
            )
            .await
    }
    pub async fn suppress(&self, id: Value, payload: Value) -> Result<ContactSuppression> {
        let url = render_url(
            "contacts/__a0__/suppressions",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_reason__",
                    value_string(
                        &(payload.clone())
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_note__",
                    value_string(
                        &(payload.clone())
                            .get("note")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"channel\":\"__a1_channel__\",\"reason\":\"__a1_reason__\",\"note\":\"__a1_note__\"}").unwrap_or(Value::Null), &[("__a1_channel__", (payload.clone()).get("channel").cloned().unwrap_or(Value::Null)), ("__a1_reason__", (payload.clone()).get("reason").cloned().unwrap_or(Value::Null)), ("__a1_note__", (payload.clone()).get("note").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn suppressions(&self, params: Option<Value>) -> Result<Vec<ContactSuppression>> {
        let url = render_url(
            "contacts/suppressions?channel=__a0_channel__&reason=__a0_reason__&search=__a0_search__&page=__a0_page__&perPage=__a0_perPage__",
            &[
                (
                    "__a0_channel__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_reason__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Contact> {
        let url = render_url(
            "contacts/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_phone__",
                    value_string(&(data.clone()).get("phone").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_company__",
                    value_string(
                        &(data.clone())
                            .get("company")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_birthday__",
                    value_string(
                        &(data.clone())
                            .get("birthday")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_website__",
                    value_string(
                        &(data.clone())
                            .get("website")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_location__",
                    value_string(
                        &(data.clone())
                            .get("location")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_socials__",
                    value_string(
                        &(data.clone())
                            .get("socials")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_locale__",
                    value_string(&(data.clone()).get("locale").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_props__",
                    value_string(&(data.clone()).get("props").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_nextFollowUpAt__",
                    value_string(
                        &(data.clone())
                            .get("nextFollowUpAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_followUpNote__",
                    value_string(
                        &(data.clone())
                            .get("followUpNote")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_avatar__",
                    value_string(&(data.clone()).get("avatar").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"email\":\"__a1_email__\",\"phone\":\"__a1_phone__\",\"company\":\"__a1_company__\",\"title\":\"__a1_title__\",\"birthday\":\"__a1_birthday__\",\"website\":\"__a1_website__\",\"location\":\"__a1_location__\",\"socials\":\"__a1_socials__\",\"notes\":\"__a1_notes__\",\"tags\":\"__a1_tags__\",\"locale\":\"__a1_locale__\",\"props\":\"__a1_props__\",\"settings\":\"__a1_settings__\",\"nextFollowUpAt\":\"__a1_nextFollowUpAt__\",\"followUpNote\":\"__a1_followUpNote__\",\"avatar\":\"__a1_avatar__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_phone__", (data.clone()).get("phone").cloned().unwrap_or(Value::Null)), ("__a1_company__", (data.clone()).get("company").cloned().unwrap_or(Value::Null)), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_birthday__", (data.clone()).get("birthday").cloned().unwrap_or(Value::Null)), ("__a1_website__", (data.clone()).get("website").cloned().unwrap_or(Value::Null)), ("__a1_location__", (data.clone()).get("location").cloned().unwrap_or(Value::Null)), ("__a1_socials__", (data.clone()).get("socials").cloned().unwrap_or(Value::Null)), ("__a1_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a1_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a1_locale__", (data.clone()).get("locale").cloned().unwrap_or(Value::Null)), ("__a1_props__", (data.clone()).get("props").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_nextFollowUpAt__", (data.clone()).get("nextFollowUpAt").cloned().unwrap_or(Value::Null)), ("__a1_followUpNote__", (data.clone()).get("followUpNote").cloned().unwrap_or(Value::Null)), ("__a1_avatar__", (data.clone()).get("avatar").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_activity(
        &self,
        id: Value,
        activity_id: Value,
        data: Value,
    ) -> Result<ContactActivity> {
        let url = render_url(
            "contacts/__a0__/activities/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(activity_id.clone()))),
                (
                    "__a2_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"type\":\"__a2_type__\",\"description\":\"__a2_description__\",\"meta\":\"__a2_meta__\"}").unwrap_or(Value::Null), &[("__a2_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a2_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a2_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_relation(
        &self,
        id: Value,
        relation_id: Value,
        data: Value,
    ) -> Result<ContactRelation> {
        let url = render_url(
            "contacts/__a0__/relations/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(relation_id.clone()))),
                (
                    "__a2_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"type\":\"__a2_type__\",\"notes\":\"__a2_notes__\",\"meta\":\"__a2_meta__\"}").unwrap_or(Value::Null), &[("__a2_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a2_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a2_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ContentResource(pub Resource);

impl ContentResource {
    pub async fn create(&self, input: Value) -> Result<Content> {
        let url = render_url(
            "contents",
            &[
                (
                    "__a0_team__",
                    value_string(&(input.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(input.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(input.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_schema__",
                    value_string(
                        &(input.clone())
                            .get("schema")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_definition__",
                    value_string(
                        &(input.clone())
                            .get("definition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_metadata__",
                    value_string(
                        &(input.clone())
                            .get("metadata")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"name\":\"__a0_name__\",\"slug\":\"__a0_slug__\",\"schema\":\"__a0_schema__\",\"definition\":\"__a0_definition__\",\"metadata\":\"__a0_metadata__\"}").unwrap_or(Value::Null), &[("__a0_team__", (input.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_name__", (input.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (input.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_schema__", (input.clone()).get("schema").cloned().unwrap_or(Value::Null)), ("__a0_definition__", (input.clone()).get("definition").cloned().unwrap_or(Value::Null)), ("__a0_metadata__", (input.clone()).get("metadata").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, content_id: Value) -> Result<Content> {
        let url = render_url(
            "contents/__a0__",
            &[("__a0__", value_string(&(content_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_public(&self, slug: Value) -> Result<Content> {
        let url = render_url(
            "content/__a0__",
            &[("__a0__", value_string(&(slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, team: Value) -> Result<Vec<Content>> {
        let url = render_url(
            "contents?team=__a0__",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn patch(&self, content_id: Value, input: Value) -> Result<ContentVersion> {
        let url = render_url(
            "contents/__a0__",
            &[
                ("__a0__", value_string(&(content_id.clone()))),
                (
                    "__a1_expectedVersion__",
                    value_string(
                        &(input.clone())
                            .get("expectedVersion")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_patches__",
                    value_string(
                        &(input.clone())
                            .get("patches")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_origin__",
                    value_string(
                        &(input.clone())
                            .get("origin")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_publish__",
                    value_string(
                        &(input.clone())
                            .get("publish")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"expectedVersion\":\"__a1_expectedVersion__\",\"patches\":\"__a1_patches__\",\"origin\":\"__a1_origin__\",\"publish\":\"__a1_publish__\"}").unwrap_or(Value::Null), &[("__a1_expectedVersion__", (input.clone()).get("expectedVersion").cloned().unwrap_or(Value::Null)), ("__a1_patches__", (input.clone()).get("patches").cloned().unwrap_or(Value::Null)), ("__a1_origin__", (input.clone()).get("origin").cloned().unwrap_or(Value::Null)), ("__a1_publish__", (input.clone()).get("publish").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn preview(&self, content_id: Value) -> Result<ContentVersion> {
        let url = render_url(
            "contents/__a0__/preview",
            &[("__a0__", value_string(&(content_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn publish(
        &self,
        content_id: Value,
        expected_version: Value,
    ) -> Result<ContentVersion> {
        let url = render_url(
            "contents/__a0__/publish",
            &[
                ("__a0__", value_string(&(content_id.clone()))),
                ("__a1__", value_string(&(expected_version.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"expectedVersion\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (expected_version.clone()))],
                )),
            )
            .await
    }
    pub async fn rollback(
        &self,
        content_id: Value,
        version_id: Value,
        expected_version: Value,
    ) -> Result<ContentVersion> {
        let url = render_url(
            "contents/__a0__/rollback/__a1__",
            &[
                ("__a0__", value_string(&(content_id.clone()))),
                ("__a1__", value_string(&(version_id.clone()))),
                ("__a2__", value_string(&(expected_version.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"expectedVersion\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (expected_version.clone()))],
                )),
            )
            .await
    }
    pub async fn versions(&self, content_id: Value) -> Result<Vec<ContentVersion>> {
        let url = render_url(
            "contents/__a0__/versions",
            &[("__a0__", value_string(&(content_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct ContractsResource(pub Resource);

impl ContractsResource {
    pub async fn create(
        &self,
        agent_uuid: Value,
        name: Value,
        chain: Value,
        category: Option<Value>,
        is_public: Option<Value>,
        description: Option<Value>,
    ) -> Result<Contract> {
        let url = render_url(
            "contracts",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(chain.clone()))),
                (
                    "__a3_default__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("default")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_nft__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("nft")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_marketplace__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("marketplace")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_staking__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("staking")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_governance__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("governance")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_defi__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("defi")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_game__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("game")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_social__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("social")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_identity__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("identity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_infra__",
                    value_string(
                        &(category.clone().unwrap_or(Value::Null))
                            .get("infra")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a4__",
                    value_string(&(is_public.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a5__",
                    value_string(&(description.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"name\":\"__a1__\",\"chain\":\"__a2__\",\"category\":{\"default\":\"__a3_default__\",\"nft\":\"__a3_nft__\",\"marketplace\":\"__a3_marketplace__\",\"staking\":\"__a3_staking__\",\"governance\":\"__a3_governance__\",\"defi\":\"__a3_defi__\",\"game\":\"__a3_game__\",\"social\":\"__a3_social__\",\"identity\":\"__a3_identity__\",\"infra\":\"__a3_infra__\"},\"public\":\"__a4__\",\"description\":\"__a5__\"}").unwrap_or(Value::Null), &[("__a0__", (agent_uuid.clone())), ("__a1__", (name.clone())), ("__a2__", (chain.clone())), ("__a3_default__", (category.clone().unwrap_or(Value::Null)).get("default").cloned().unwrap_or(Value::Null)), ("__a3_nft__", (category.clone().unwrap_or(Value::Null)).get("nft").cloned().unwrap_or(Value::Null)), ("__a3_marketplace__", (category.clone().unwrap_or(Value::Null)).get("marketplace").cloned().unwrap_or(Value::Null)), ("__a3_staking__", (category.clone().unwrap_or(Value::Null)).get("staking").cloned().unwrap_or(Value::Null)), ("__a3_governance__", (category.clone().unwrap_or(Value::Null)).get("governance").cloned().unwrap_or(Value::Null)), ("__a3_defi__", (category.clone().unwrap_or(Value::Null)).get("defi").cloned().unwrap_or(Value::Null)), ("__a3_game__", (category.clone().unwrap_or(Value::Null)).get("game").cloned().unwrap_or(Value::Null)), ("__a3_social__", (category.clone().unwrap_or(Value::Null)).get("social").cloned().unwrap_or(Value::Null)), ("__a3_identity__", (category.clone().unwrap_or(Value::Null)).get("identity").cloned().unwrap_or(Value::Null)), ("__a3_infra__", (category.clone().unwrap_or(Value::Null)).get("infra").cloned().unwrap_or(Value::Null)), ("__a4__", (is_public.clone().unwrap_or(Value::Null))), ("__a5__", (description.clone().unwrap_or(Value::Null)))]))).await
    }
    pub async fn delete(&self, uuid: Value) -> Result<()> {
        let url = render_url(
            "contracts/__a0__",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn deploy(
        &self,
        uuid: Value,
        env: Value,
        tx_hash: Value,
        r#type: Value,
    ) -> Result<ContractVersion> {
        let url = render_url(
            "contracts/__a0__/deployment",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(env.clone()))),
                ("__a2__", value_string(&(tx_hash.clone()))),
                ("__a3__", value_string(&(r#type.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"env\":\"__a1__\",\"tx\":\"__a2__\",\"type\":\"__a3__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (env.clone())),
                        ("__a2__", (tx_hash.clone())),
                        ("__a3__", (r#type.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn get(&self, uuid: Value) -> Result<Contract> {
        let url = render_url(
            "contracts/__a0__",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_code(&self, uuid: Value, version_id: Value) -> Result<ContractsGetCode> {
        let url = render_url(
            "contracts/__a0__/versions/__a1__/code",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(version_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, agent_uuid: Value) -> Result<Vec<Contract>> {
        let url = render_url(
            "contracts?agent=__a0__",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_versions(&self, uuid: Value) -> Result<Vec<ContractVersion>> {
        let url = render_url(
            "contracts/__a0__/versions",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn prepare_verification(
        &self,
        uuid: Value,
        data: Value,
    ) -> Result<ContractsPrepareVerification> {
        let url = render_url(
            "contracts/__a0__/verify/prepare",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                (
                    "__a1_env__",
                    value_string(&(data.clone()).get("env").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_sourceCode__",
                    value_string(
                        &(data.clone())
                            .get("sourceCode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_dockerImage__",
                    value_string(
                        &(data.clone())
                            .get("dockerImage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"env\":\"__a1_env__\",\"sourceCode\":\"__a1_sourceCode__\",\"dockerImage\":\"__a1_dockerImage__\"}").unwrap_or(Value::Null), &[("__a1_env__", (data.clone()).get("env").cloned().unwrap_or(Value::Null)), ("__a1_sourceCode__", (data.clone()).get("sourceCode").cloned().unwrap_or(Value::Null)), ("__a1_dockerImage__", (data.clone()).get("dockerImage").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn reset_address(&self, uuid: Value, env: Value) -> Result<Contract> {
        let url = render_url(
            "contracts/__a0__/reset",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(env.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"env\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (env.clone()))],
                )),
            )
            .await
    }
    pub async fn set_address(&self, uuid: Value, env: Value, address: Value) -> Result<Contract> {
        let url = render_url(
            "contracts/__a0__/addresses",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(env.clone()))),
                ("__a2__", value_string(&(address.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"env\":\"__a1__\",\"address\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a1__", (env.clone())), ("__a2__", (address.clone()))],
                )),
            )
            .await
    }
    pub async fn submit_verification(
        &self,
        uuid: Value,
        data: Value,
    ) -> Result<ContractsSubmitVerification> {
        let url = render_url(
            "contracts/__a0__/verify",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                (
                    "__a1_env__",
                    value_string(&(data.clone()).get("env").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_signature__",
                    value_string(
                        &(data.clone())
                            .get("signature")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"env\":\"__a1_env__\",\"signature\":\"__a1_signature__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_env__",
                            (data.clone()).get("env").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_signature__",
                            (data.clone())
                                .get("signature")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn update(&self, uuid: Value, data: Value) -> Result<Contract> {
        let url = render_url(
            "contracts/__a0__",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1_name__\",\"description\":\"__a1_description__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_name__",
                            (data.clone()).get("name").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_description__",
                            (data.clone())
                                .get("description")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn upload_abi(&self, uuid: Value, file: Value) -> Result<Contract> {
        let url = render_url(
            "contracts/__a0__/abi",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("POST", &url, None).await
    }
    pub async fn upload_code(&self, uuid: Value, version_id: Value, file: Value) -> Result<()> {
        let url = render_url(
            "contracts/__a0__/versions/__a1__/code",
            &[
                ("__a0__", value_string(&(uuid.clone()))),
                ("__a1__", value_string(&(version_id.clone()))),
            ],
        );
        self.0.request_empty("POST", &url, None).await
    }
}

#[derive(Clone)]
pub struct CouponsResource(pub Resource);

impl CouponsResource {
    pub async fn create(&self, team: Value, data: Value) -> Result<Coupon> {
        let url = render_url(
            "coupons",
            &[
                (
                    "__a1_code__",
                    value_string(&(data.clone()).get("code").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_percent__",
                    value_string(
                        &(data.clone())
                            .get("percent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_voucherValidityDays__",
                    value_string(
                        &(data.clone())
                            .get("voucherValidityDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_digital__",
                    value_string(
                        &(data.clone())
                            .get("digital")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_condition__",
                    value_string(
                        &(data.clone())
                            .get("condition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_restrictedItems__",
                    value_string(
                        &(data.clone())
                            .get("restrictedItems")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_usesLeft__",
                    value_string(
                        &(data.clone())
                            .get("usesLeft")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_expiresAt__",
                    value_string(
                        &(data.clone())
                            .get("expiresAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(&(data.clone()).get("media").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"code\":\"__a1_code__\",\"name\":\"__a1_name__\",\"percent\":\"__a1_percent__\",\"amount\":\"__a1_amount__\",\"price\":\"__a1_price__\",\"type\":\"__a1_type__\",\"voucherValidityDays\":\"__a1_voucherValidityDays__\",\"digital\":\"__a1_digital__\",\"active\":\"__a1_active__\",\"public\":\"__a1_public__\",\"condition\":\"__a1_condition__\",\"restrictedItems\":\"__a1_restrictedItems__\",\"usesLeft\":\"__a1_usesLeft__\",\"expiresAt\":\"__a1_expiresAt__\",\"media\":\"__a1_media__\"}").unwrap_or(Value::Null), &[("__a1_code__", (data.clone()).get("code").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_percent__", (data.clone()).get("percent").cloned().unwrap_or(Value::Null)), ("__a1_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_voucherValidityDays__", (data.clone()).get("voucherValidityDays").cloned().unwrap_or(Value::Null)), ("__a1_digital__", (data.clone()).get("digital").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_condition__", (data.clone()).get("condition").cloned().unwrap_or(Value::Null)), ("__a1_restrictedItems__", (data.clone()).get("restrictedItems").cloned().unwrap_or(Value::Null)), ("__a1_usesLeft__", (data.clone()).get("usesLeft").cloned().unwrap_or(Value::Null)), ("__a1_expiresAt__", (data.clone()).get("expiresAt").cloned().unwrap_or(Value::Null)), ("__a1_media__", (data.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("coupons/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn generate_voucher_pass(
        &self,
        team: Value,
        code: Value,
        platform: Value,
    ) -> Result<CouponsGenerateVoucherPass> {
        let url = render_url(
            "voucher/__a0__/__a1__/pass",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(code.clone()))),
                ("__a2__", value_string(&(platform.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"platform\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (platform.clone()))],
                )),
            )
            .await
    }
    pub async fn get(&self, id: Value) -> Result<Coupon> {
        let url = render_url("coupons/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_code(&self, code: Value, team: Value) -> Result<CouponCode> {
        let url = render_url(
            "coupon-codes/__a0__",
            &[("__a0__", value_string(&(code.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_voucher(&self, team: Value, code: Value) -> Result<Voucher> {
        let url = render_url(
            "voucher/__a0__/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(code.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn issue_codes(
        &self,
        coupon_id: Value,
        team: Value,
        data: Value,
    ) -> Result<Vec<CouponCode>> {
        let url = render_url(
            "coupons/__a0__/codes",
            &[
                ("__a0__", value_string(&(coupon_id.clone()))),
                (
                    "__a2_quantity__",
                    value_string(
                        &(data.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_orderId__",
                    value_string(
                        &(data.clone())
                            .get("orderId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_expiresAt__",
                    value_string(
                        &(data.clone())
                            .get("expiresAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_validForMinutes__",
                    value_string(
                        &(data.clone())
                            .get("validForMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"quantity\":\"__a2_quantity__\",\"contactId\":\"__a2_contactId__\",\"orderId\":\"__a2_orderId__\",\"email\":\"__a2_email__\",\"name\":\"__a2_name__\",\"expiresAt\":\"__a2_expiresAt__\",\"validForMinutes\":\"__a2_validForMinutes__\"}").unwrap_or(Value::Null), &[("__a2_quantity__", (data.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a2_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a2_orderId__", (data.clone()).get("orderId").cloned().unwrap_or(Value::Null)), ("__a2_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_expiresAt__", (data.clone()).get("expiresAt").cloned().unwrap_or(Value::Null)), ("__a2_validForMinutes__", (data.clone()).get("validForMinutes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, team: Value, options: Option<Value>) -> Result<Vec<Coupon>> {
        let url = render_url(
            "coupons?team=__a0__",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_codes(&self, coupon_id: Value, team: Value) -> Result<Vec<CouponCode>> {
        let url = render_url(
            "coupons/__a0__/codes",
            &[("__a0__", value_string(&(coupon_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn redeem_code(
        &self,
        code: Value,
        team: Value,
        data: Value,
    ) -> Result<CouponsRedeemCode> {
        let url = render_url(
            "coupon-codes/__a0__/redeem",
            &[
                ("__a0__", value_string(&(code.clone()))),
                (
                    "__a2_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_orderId__",
                    value_string(
                        &(data.clone())
                            .get("orderId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_meetingId__",
                    value_string(
                        &(data.clone())
                            .get("meetingId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_via__",
                    value_string(&(data.clone()).get("via").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"amount\":\"__a2_amount__\",\"orderId\":\"__a2_orderId__\",\"meetingId\":\"__a2_meetingId__\",\"via\":\"__a2_via__\"}").unwrap_or(Value::Null), &[("__a2_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a2_orderId__", (data.clone()).get("orderId").cloned().unwrap_or(Value::Null)), ("__a2_meetingId__", (data.clone()).get("meetingId").cloned().unwrap_or(Value::Null)), ("__a2_via__", (data.clone()).get("via").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Coupon> {
        let url = render_url(
            "coupons/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_code__",
                    value_string(&(data.clone()).get("code").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_percent__",
                    value_string(
                        &(data.clone())
                            .get("percent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_voucherValidityDays__",
                    value_string(
                        &(data.clone())
                            .get("voucherValidityDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_digital__",
                    value_string(
                        &(data.clone())
                            .get("digital")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_condition__",
                    value_string(
                        &(data.clone())
                            .get("condition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_restrictedItems__",
                    value_string(
                        &(data.clone())
                            .get("restrictedItems")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_usesLeft__",
                    value_string(
                        &(data.clone())
                            .get("usesLeft")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_expiresAt__",
                    value_string(
                        &(data.clone())
                            .get("expiresAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(&(data.clone()).get("media").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"code\":\"__a1_code__\",\"name\":\"__a1_name__\",\"percent\":\"__a1_percent__\",\"amount\":\"__a1_amount__\",\"price\":\"__a1_price__\",\"type\":\"__a1_type__\",\"voucherValidityDays\":\"__a1_voucherValidityDays__\",\"digital\":\"__a1_digital__\",\"active\":\"__a1_active__\",\"public\":\"__a1_public__\",\"condition\":\"__a1_condition__\",\"restrictedItems\":\"__a1_restrictedItems__\",\"usesLeft\":\"__a1_usesLeft__\",\"expiresAt\":\"__a1_expiresAt__\",\"media\":\"__a1_media__\"}").unwrap_or(Value::Null), &[("__a1_code__", (data.clone()).get("code").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_percent__", (data.clone()).get("percent").cloned().unwrap_or(Value::Null)), ("__a1_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_voucherValidityDays__", (data.clone()).get("voucherValidityDays").cloned().unwrap_or(Value::Null)), ("__a1_digital__", (data.clone()).get("digital").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_condition__", (data.clone()).get("condition").cloned().unwrap_or(Value::Null)), ("__a1_restrictedItems__", (data.clone()).get("restrictedItems").cloned().unwrap_or(Value::Null)), ("__a1_usesLeft__", (data.clone()).get("usesLeft").cloned().unwrap_or(Value::Null)), ("__a1_expiresAt__", (data.clone()).get("expiresAt").cloned().unwrap_or(Value::Null)), ("__a1_media__", (data.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn void_code(&self, code: Value, team: Value) -> Result<CouponCode> {
        let url = render_url(
            "coupon-codes/__a0__",
            &[("__a0__", value_string(&(code.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
}

#[derive(Clone)]
pub struct CoursesResource(pub Resource);

impl CoursesResource {
    pub async fn archive(&self, id: Value) -> Result<CourseRecord> {
        let url = render_url(
            "courses/__a0__/archive",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn complete_fake_upload(&self, id: Value) -> Result<CourseVideo> {
        let url = render_url(
            "course-videos/__a0__/fake-upload",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn course_enrollments(
        &self,
        course_id: Value,
        params: Option<Value>,
    ) -> Result<Vec<CourseEnrollment>> {
        let url = render_url(
            "courses/__a0__/enrollments?limit=__a1_limit__&page=__a1_page__",
            &[
                ("__a0__", value_string(&(course_id.clone()))),
                (
                    "__a1_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, data: Value) -> Result<CourseRecord> {
        let url = render_url(
            "courses",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_productIds__",
                    value_string(
                        &(data.clone())
                            .get("productIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"slug\":\"__a0_slug__\",\"content\":\"__a0_content__\",\"productIds\":\"__a0_productIds__\",\"settings\":\"__a0_settings__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_productIds__", (data.clone()).get("productIds").cloned().unwrap_or(Value::Null)), ("__a0_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_enrollment(
        &self,
        course_id: Value,
        data: Value,
    ) -> Result<CourseEnrollment> {
        let url = render_url(
            "courses/__a0__/enrollments",
            &[
                ("__a0__", value_string(&(course_id.clone()))),
                (
                    "__a1_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_sourceType__",
                    value_string(
                        &(data.clone())
                            .get("sourceType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_ttlDays__",
                    value_string(
                        &(data.clone())
                            .get("ttlDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"contactId\":\"__a1_contactId__\",\"sourceType\":\"__a1_sourceType__\",\"ttlDays\":\"__a1_ttlDays__\"}").unwrap_or(Value::Null), &[("__a1_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a1_sourceType__", (data.clone()).get("sourceType").cloned().unwrap_or(Value::Null)), ("__a1_ttlDays__", (data.clone()).get("ttlDays").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_video(&self, data: Option<Value>) -> Result<CourseVideo> {
        let url = render_url(
            "course-videos",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_filename__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("filename")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_mimeType__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("mimeType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_sizeBytes__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("sizeBytes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"filename\":\"__a0_filename__\",\"mimeType\":\"__a0_mimeType__\",\"sizeBytes\":\"__a0_sizeBytes__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone().unwrap_or(Value::Null)).get("team").cloned().unwrap_or(Value::Null)), ("__a0_filename__", (data.clone().unwrap_or(Value::Null)).get("filename").cloned().unwrap_or(Value::Null)), ("__a0_mimeType__", (data.clone().unwrap_or(Value::Null)).get("mimeType").cloned().unwrap_or(Value::Null)), ("__a0_sizeBytes__", (data.clone().unwrap_or(Value::Null)).get("sizeBytes").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("courses/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_video(&self, id: Value, force: Option<Value>) -> Result<()> {
        let url = render_url(
            "course-videos/__a0__?force=1",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn enrollments(&self, params: Option<Value>) -> Result<Vec<CourseEnrollment>> {
        let url = render_url(
            "course-enrollments?team=__a0_team__&limit=__a0_limit__&page=__a0_page__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<CoursesGet> {
        let url = render_url("courses/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_video(&self, id: Value) -> Result<CourseVideo> {
        let url = render_url(
            "course-videos/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<CourseRecord>> {
        let url = render_url(
            "courses?team=__a0_team__&status=__a0_status__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn playback(
        &self,
        enrollment_id: Value,
        lesson_key: Value,
    ) -> Result<CoursePlayback> {
        let url = render_url(
            "course-enrollments/__a0__/lessons/__a1__/playback",
            &[
                ("__a0__", value_string(&(enrollment_id.clone()))),
                ("__a1__", value_string(&(lesson_key.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn publish(&self, id: Value) -> Result<CourseRecord> {
        let url = render_url(
            "courses/__a0__/publish",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn revoke_enrollment(&self, id: Value) -> Result<()> {
        let url = render_url(
            "course-enrollments/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn show_enrollment(&self, id: Value) -> Result<CourseEnrollment> {
        let url = render_url(
            "course-enrollments/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<CourseRecord> {
        let url = render_url(
            "courses/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_productIds__",
                    value_string(
                        &(data.clone())
                            .get("productIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"content\":\"__a1_content__\",\"productIds\":\"__a1_productIds__\",\"settings\":\"__a1_settings__\"}").unwrap_or(Value::Null), &[("__a1_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_productIds__", (data.clone()).get("productIds").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_enrollment(&self, id: Value, data: Value) -> Result<CourseEnrollment> {
        let url = render_url(
            "course-enrollments/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_expiresAt__",
                    value_string(
                        &(data.clone())
                            .get("expiresAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"status\":\"__a1_status__\",\"expiresAt\":\"__a1_expiresAt__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_expiresAt__", (data.clone()).get("expiresAt").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_progress(
        &self,
        enrollment_id: Value,
        lesson_key: Value,
        data: Value,
    ) -> Result<CourseProgress> {
        let url = render_url(
            "course-enrollments/__a0__/lessons/__a1__/progress",
            &[
                ("__a0__", value_string(&(enrollment_id.clone()))),
                ("__a1__", value_string(&(lesson_key.clone()))),
                (
                    "__a2_positionSeconds__",
                    value_string(
                        &(data.clone())
                            .get("positionSeconds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_percent__",
                    value_string(
                        &(data.clone())
                            .get("percent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_completed__",
                    value_string(
                        &(data.clone())
                            .get("completed")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"positionSeconds\":\"__a2_positionSeconds__\",\"percent\":\"__a2_percent__\",\"completed\":\"__a2_completed__\"}").unwrap_or(Value::Null), &[("__a2_positionSeconds__", (data.clone()).get("positionSeconds").cloned().unwrap_or(Value::Null)), ("__a2_percent__", (data.clone()).get("percent").cloned().unwrap_or(Value::Null)), ("__a2_completed__", (data.clone()).get("completed").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct DeskResource(pub Resource);

impl DeskResource {
    pub async fn upload(
        &self,
        agent_uuid: Value,
        room_id: Value,
        files: Value,
    ) -> Result<DeskUploadResponse> {
        let url = render_url(
            "agents/__a0__/desk/upload",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0.request_typed("POST", &url, None).await
    }
}

#[derive(Clone)]
pub struct DocumentsResource(pub Resource);

impl DocumentsResource {
    pub async fn create(&self, agent: Value, data: Value) -> Result<Document> {
        let url = render_url(
            "agents/__a0__/documents",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_blueprint__",
                    value_string(
                        &(data.clone())
                            .get("blueprint")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a1_title__\",\"content\":\"__a1_content__\",\"blueprint\":\"__a1_blueprint__\"}").unwrap_or(Value::Null), &[("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_blueprint__", (data.clone()).get("blueprint").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "documents/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Document> {
        let url = render_url(
            "documents/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_shared(&self, slug: Value, password: Option<Value>) -> Result<Document> {
        let url = render_url(
            "documents/shared/__a0__?password=__a1__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1__",
                    value_string(&(password.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, agent: Value, params: Option<Value>) -> Result<Vec<Document>> {
        let url = render_url(
            "agents/__a0__/documents?search=__a1_search__&archived=1",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn train_from_url(&self, agent: Value, arg1: Value) -> Result<Document> {
        let url = render_url(
            "documents/training/url",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(arg1.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agent\":\"__a0__\",\"url\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a0__", (agent.clone())), ("__a1__", (arg1.clone()))],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Document> {
        let url = render_url(
            "documents/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_archived__",
                    value_string(
                        &(data.clone())
                            .get("archived")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_password__",
                    value_string(
                        &(data.clone())
                            .get("password")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_clearPassword__",
                    value_string(
                        &(data.clone())
                            .get("clearPassword")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a1_title__\",\"content\":\"__a1_content__\",\"public\":\"__a1_public__\",\"archived\":\"__a1_archived__\",\"password\":\"__a1_password__\",\"clearPassword\":\"__a1_clearPassword__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_content__", (data.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_archived__", (data.clone()).get("archived").cloned().unwrap_or(Value::Null)), ("__a1_password__", (data.clone()).get("password").cloned().unwrap_or(Value::Null)), ("__a1_clearPassword__", (data.clone()).get("clearPassword").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn upload_file(
        &self,
        agent_uuid: Value,
        name: Value,
        document: Value,
    ) -> Result<Document> {
        let url = render_url(
            "documents/upload",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(document.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"agent\":\"__a0__\",\"name\":\"__a1__\",\"document\":[\"__a2__\"]}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (agent_uuid.clone())),
                        ("__a1__", (name.clone())),
                        ("__a2__", (document.clone())),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ElementsResource(pub Resource);

impl ElementsResource {
    pub async fn create(&self, team: Value, payload: Value) -> Result<Element> {
        let url = render_url(
            "teams/__a0__/elements",
            &[
                ("__a0__", value_string(&(team.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_spec__",
                    value_string(
                        &(payload.clone())
                            .get("spec")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_preview__",
                    value_string(
                        &(payload.clone())
                            .get("preview")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"type\":\"__a1_type__\",\"description\":\"__a1_description__\",\"spec\":\"__a1_spec__\",\"preview\":\"__a1_preview__\",\"media\":\"__a1_media__\"}").unwrap_or(Value::Null), &[("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_spec__", (payload.clone()).get("spec").cloned().unwrap_or(Value::Null)), ("__a1_preview__", (payload.clone()).get("preview").cloned().unwrap_or(Value::Null)), ("__a1_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, team: Value, element_id: Value) -> Result<()> {
        let url = render_url(
            "teams/__a0__/elements/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_variation(
        &self,
        team: Value,
        element_id: Value,
        variation_id: Value,
    ) -> Result<()> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/__a2__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(variation_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn generate_spec(&self, team: Value, payload: Value) -> Result<ElementsGenerateSpec> {
        let url = render_url(
            "teams/__a0__/elements/generate-spec",
            &[
                ("__a0__", value_string(&(team.clone()))),
                (
                    "__a1_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_imageUrl__",
                    value_string(
                        &(payload.clone())
                            .get("imageUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_imageDataUrl__",
                    value_string(
                        &(payload.clone())
                            .get("imageDataUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"description\":\"__a1_description__\",\"imageUrl\":\"__a1_imageUrl__\",\"imageDataUrl\":\"__a1_imageDataUrl__\",\"type\":\"__a1_type__\"}").unwrap_or(Value::Null), &[("__a1_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_imageUrl__", (payload.clone()).get("imageUrl").cloned().unwrap_or(Value::Null)), ("__a1_imageDataUrl__", (payload.clone()).get("imageDataUrl").cloned().unwrap_or(Value::Null)), ("__a1_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn generate_variation(
        &self,
        team: Value,
        element_id: Value,
        payload: Option<Value>,
    ) -> Result<ElementVariation> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/generate-variation",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                (
                    "__a2_label__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("label")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_overrides__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("overrides")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_aspectRatio__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("aspectRatio")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_mode__",
                    value_string(
                        &(payload.clone().unwrap_or(Value::Null))
                            .get("mode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"label\":\"__a2_label__\",\"overrides\":\"__a2_overrides__\",\"aspectRatio\":\"__a2_aspectRatio__\",\"mode\":\"__a2_mode__\"}").unwrap_or(Value::Null), &[("__a2_label__", (payload.clone().unwrap_or(Value::Null)).get("label").cloned().unwrap_or(Value::Null)), ("__a2_overrides__", (payload.clone().unwrap_or(Value::Null)).get("overrides").cloned().unwrap_or(Value::Null)), ("__a2_aspectRatio__", (payload.clone().unwrap_or(Value::Null)).get("aspectRatio").cloned().unwrap_or(Value::Null)), ("__a2_mode__", (payload.clone().unwrap_or(Value::Null)).get("mode").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, team: Value, element_id: Value) -> Result<Element> {
        let url = render_url(
            "teams/__a0__/elements/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, team: Value) -> Result<Vec<Element>> {
        let url = render_url(
            "teams/__a0__/elements",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn regenerate_variation(
        &self,
        team: Value,
        element_id: Value,
        variation_id: Value,
    ) -> Result<ElementsRegenerateVariation> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/__a2__/regenerate",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(variation_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn render(
        &self,
        team: Value,
        element_id: Value,
        payload: Value,
    ) -> Result<ElementRenderResult> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/render",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                (
                    "__a2_values__",
                    value_string(
                        &(payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"values\":\"__a2_values__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a2_values__",
                        (payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn render_variation(
        &self,
        team: Value,
        element_id: Value,
        variation_id: Value,
        payload: Value,
    ) -> Result<ElementRenderResult> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/__a2__/render",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(variation_id.clone()))),
                (
                    "__a3_values__",
                    value_string(
                        &(payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"values\":\"__a3_values__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a3_values__",
                        (payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn reorder_variations(
        &self,
        team: Value,
        element_id: Value,
        ordered_ids: Value,
    ) -> Result<()> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/reorder",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(ordered_ids.clone()))),
            ],
        );
        self.0
            .request_empty(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"orderedIds\":[\"__a2__\"]}").unwrap_or(Value::Null),
                    &[("__a2__", (ordered_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn set_variation_primary_image(
        &self,
        team: Value,
        element_id: Value,
        variation_id: Value,
        media_id: Value,
    ) -> Result<ElementVariation> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/__a2__/primary/__a3__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(variation_id.clone()))),
                ("__a3__", value_string(&(media_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, team: Value, element_id: Value, payload: Value) -> Result<Element> {
        let url = render_url(
            "teams/__a0__/elements/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                (
                    "__a2_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_spec__",
                    value_string(
                        &(payload.clone())
                            .get("spec")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_preview__",
                    value_string(
                        &(payload.clone())
                            .get("preview")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a2_name__\",\"type\":\"__a2_type__\",\"description\":\"__a2_description__\",\"spec\":\"__a2_spec__\",\"preview\":\"__a2_preview__\",\"media\":\"__a2_media__\"}").unwrap_or(Value::Null), &[("__a2_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a2_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a2_spec__", (payload.clone()).get("spec").cloned().unwrap_or(Value::Null)), ("__a2_preview__", (payload.clone()).get("preview").cloned().unwrap_or(Value::Null)), ("__a2_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_variation(
        &self,
        team: Value,
        element_id: Value,
        variation_id: Value,
        payload: Value,
    ) -> Result<ElementVariation> {
        let url = render_url(
            "teams/__a0__/elements/__a1__/variations/__a2__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(element_id.clone()))),
                ("__a2__", value_string(&(variation_id.clone()))),
                (
                    "__a3_label__",
                    value_string(
                        &(payload.clone())
                            .get("label")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_overrides__",
                    value_string(
                        &(payload.clone())
                            .get("overrides")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_model__",
                    value_string(
                        &(payload.clone())
                            .get("model")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_aspectRatio__",
                    value_string(
                        &(payload.clone())
                            .get("aspectRatio")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_mode__",
                    value_string(
                        &(payload.clone())
                            .get("mode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_preview__",
                    value_string(
                        &(payload.clone())
                            .get("preview")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"label\":\"__a3_label__\",\"overrides\":\"__a3_overrides__\",\"model\":\"__a3_model__\",\"aspectRatio\":\"__a3_aspectRatio__\",\"mode\":\"__a3_mode__\",\"preview\":\"__a3_preview__\"}").unwrap_or(Value::Null), &[("__a3_label__", (payload.clone()).get("label").cloned().unwrap_or(Value::Null)), ("__a3_overrides__", (payload.clone()).get("overrides").cloned().unwrap_or(Value::Null)), ("__a3_model__", (payload.clone()).get("model").cloned().unwrap_or(Value::Null)), ("__a3_aspectRatio__", (payload.clone()).get("aspectRatio").cloned().unwrap_or(Value::Null)), ("__a3_mode__", (payload.clone()).get("mode").cloned().unwrap_or(Value::Null)), ("__a3_preview__", (payload.clone()).get("preview").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct EntitiesResource(pub Resource);

impl EntitiesResource {
    pub async fn get(&self, entity_id: Value, with_params: Option<Value>) -> Result<Entity> {
        let url = render_url(
            "entities/__a0__?with=__a1__",
            &[
                ("__a0__", value_string(&(entity_id.clone()))),
                (
                    "__a1__",
                    value_string(&(with_params.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_proposal(
        &self,
        proposal_id: Value,
        with_params: Option<Value>,
    ) -> Result<Proposal> {
        let url = render_url(
            "proposals/__a0__?with=__a1__",
            &[
                ("__a0__", value_string(&(proposal_id.clone()))),
                (
                    "__a1__",
                    value_string(&(with_params.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_proposals(
        &self,
        entity_id: Value,
        page: Option<Value>,
    ) -> Result<Vec<Proposal>> {
        let url = render_url(
            "proposals?entity=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(entity_id.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct EventSeriesResource(pub Resource);

impl EventSeriesResource {
    pub async fn create(&self, payload: Value) -> Result<EventSeries> {
        let url = render_url(
            "event-series",
            &[
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(payload.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_startsOn__",
                    value_string(
                        &(payload.clone())
                            .get("startsOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_durationMinutes__",
                    value_string(
                        &(payload.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_body__",
                    value_string(
                        &(payload.clone())
                            .get("body")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endsOn__",
                    value_string(
                        &(payload.clone())
                            .get("endsOn")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_visibility__",
                    value_string(
                        &(payload.clone())
                            .get("visibility")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_rule__",
                    value_string(
                        &(payload.clone())
                            .get("rule")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a0_title__\",\"timezone\":\"__a0_timezone__\",\"startsOn\":\"__a0_startsOn__\",\"durationMinutes\":\"__a0_durationMinutes__\",\"body\":\"__a0_body__\",\"endsOn\":\"__a0_endsOn__\",\"visibility\":\"__a0_visibility__\",\"media\":\"__a0_media__\",\"rule\":\"__a0_rule__\"}").unwrap_or(Value::Null), &[("__a0_title__", (payload.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (payload.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_startsOn__", (payload.clone()).get("startsOn").cloned().unwrap_or(Value::Null)), ("__a0_durationMinutes__", (payload.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a0_body__", (payload.clone()).get("body").cloned().unwrap_or(Value::Null)), ("__a0_endsOn__", (payload.clone()).get("endsOn").cloned().unwrap_or(Value::Null)), ("__a0_visibility__", (payload.clone()).get("visibility").cloned().unwrap_or(Value::Null)), ("__a0_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_rule__", (payload.clone()).get("rule").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "event-series/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<EventSeries> {
        let url = render_url(
            "event-series/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<EventSeries>> {
        let url = "event-series";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn public_list(&self, team: Value) -> Result<Vec<EventSeries>> {
        let url = render_url(
            "teams/__a0__/event-series",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<EventSeries> {
        let url = render_url(
            "event-series/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_totalUpdates__",
                    value_string(
                        &(payload.clone())
                            .get("totalUpdates")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_activeUpdates__",
                    value_string(
                        &(payload.clone())
                            .get("activeUpdates")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_dealsCount__",
                    value_string(
                        &(payload.clone())
                            .get("dealsCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_eventsCount__",
                    value_string(
                        &(payload.clone())
                            .get("eventsCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_newsCount__",
                    value_string(
                        &(payload.clone())
                            .get("newsCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_articlesCount__",
                    value_string(
                        &(payload.clone())
                            .get("articlesCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_jobsCount__",
                    value_string(
                        &(payload.clone())
                            .get("jobsCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_publishedCount__",
                    value_string(
                        &(payload.clone())
                            .get("publishedCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_draftCount__",
                    value_string(
                        &(payload.clone())
                            .get("draftCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_archivedCount__",
                    value_string(
                        &(payload.clone())
                            .get("archivedCount")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_creationHistory__",
                    value_string(
                        &(payload.clone())
                            .get("creationHistory")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"totalUpdates\":\"__a1_totalUpdates__\",\"activeUpdates\":\"__a1_activeUpdates__\",\"dealsCount\":\"__a1_dealsCount__\",\"eventsCount\":\"__a1_eventsCount__\",\"newsCount\":\"__a1_newsCount__\",\"articlesCount\":\"__a1_articlesCount__\",\"jobsCount\":\"__a1_jobsCount__\",\"publishedCount\":\"__a1_publishedCount__\",\"draftCount\":\"__a1_draftCount__\",\"archivedCount\":\"__a1_archivedCount__\",\"creationHistory\":\"__a1_creationHistory__\"}").unwrap_or(Value::Null), &[("__a1_totalUpdates__", (payload.clone()).get("totalUpdates").cloned().unwrap_or(Value::Null)), ("__a1_activeUpdates__", (payload.clone()).get("activeUpdates").cloned().unwrap_or(Value::Null)), ("__a1_dealsCount__", (payload.clone()).get("dealsCount").cloned().unwrap_or(Value::Null)), ("__a1_eventsCount__", (payload.clone()).get("eventsCount").cloned().unwrap_or(Value::Null)), ("__a1_newsCount__", (payload.clone()).get("newsCount").cloned().unwrap_or(Value::Null)), ("__a1_articlesCount__", (payload.clone()).get("articlesCount").cloned().unwrap_or(Value::Null)), ("__a1_jobsCount__", (payload.clone()).get("jobsCount").cloned().unwrap_or(Value::Null)), ("__a1_publishedCount__", (payload.clone()).get("publishedCount").cloned().unwrap_or(Value::Null)), ("__a1_draftCount__", (payload.clone()).get("draftCount").cloned().unwrap_or(Value::Null)), ("__a1_archivedCount__", (payload.clone()).get("archivedCount").cloned().unwrap_or(Value::Null)), ("__a1_creationHistory__", (payload.clone()).get("creationHistory").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ExportsResource(pub Resource);

impl ExportsResource {
    pub async fn catalog(&self, input: Value) -> Result<ExportsCatalog> {
        let url = render_url(
            "exports/catalog",
            &[
                (
                    "__a0_id__",
                    value_string(&(input.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(input.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(input.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_email__",
                    value_string(&(input.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_page__",
                    value_string(&(input.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(input.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(input.clone())
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(&(input.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(input.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_from__",
                    value_string(&(input.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_to__",
                    value_string(&(input.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_date__",
                    value_string(&(input.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_limit__",
                    value_string(&(input.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_team__",
                    value_string(&(input.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_userId__",
                    value_string(
                        &(input.clone())
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(input.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_value__",
                    value_string(&(input.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a0_id__\",\"name\":\"__a0_name__\",\"slug\":\"__a0_slug__\",\"email\":\"__a0_email__\",\"page\":\"__a0_page__\",\"perPage\":\"__a0_perPage__\",\"search\":\"__a0_search__\",\"type\":\"__a0_type__\",\"status\":\"__a0_status__\",\"from\":\"__a0_from__\",\"to\":\"__a0_to__\",\"date\":\"__a0_date__\",\"limit\":\"__a0_limit__\",\"team\":\"__a0_team__\",\"userId\":\"__a0_userId__\",\"agentId\":\"__a0_agentId__\",\"value\":\"__a0_value__\"}").unwrap_or(Value::Null), &[("__a0_id__", (input.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a0_name__", (input.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (input.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_email__", (input.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_page__", (input.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a0_perPage__", (input.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a0_search__", (input.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a0_type__", (input.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_status__", (input.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_from__", (input.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a0_to__", (input.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a0_date__", (input.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a0_limit__", (input.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a0_team__", (input.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_userId__", (input.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (input.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_value__", (input.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, uuid: Value) -> Result<ProjectExport> {
        let url = render_url(
            "exports/__a0__",
            &[("__a0__", value_string(&(uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct FlowsResource(pub Resource);

impl FlowsResource {
    pub async fn create(&self, data: Value) -> Result<Flow> {
        let url = render_url(
            "flows",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"name\":\"__a0_name__\",\"description\":\"__a0_description__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, slug: Value) -> Result<()> {
        let url = render_url("flows/__a0__", &[("__a0__", value_string(&(slug.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, slug: Value, locale: Option<Value>) -> Result<Flow> {
        let url = render_url(
            "flows/__a0__?locale=__a1__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1__",
                    value_string(&(locale.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Flow>> {
        let url = render_url(
            "flows?locale=__a0_locale__&page=__a0_page__&team=__a0_team__&all=true",
            &[
                (
                    "__a0_locale__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("locale")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, slug: Value, data: Value) -> Result<Flow> {
        let url = render_url(
            "flows/__a0__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_steps__",
                    value_string(&(data.clone()).get("steps").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"description\":\"__a1_description__\",\"steps\":\"__a1_steps__\",\"price\":\"__a1_price__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_steps__", (data.clone()).get("steps").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct FollowsResource(pub Resource);

impl FollowsResource {
    pub async fn create(&self, payload: Value) -> Result<FollowsListItem> {
        let url = render_url(
            "follows",
            &[
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_followable__",
                    value_string(
                        &(payload.clone())
                            .get("followable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"type\":\"__a0_type__\",\"followable\":\"__a0_followable__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_type__",
                            (payload.clone())
                                .get("type")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_followable__",
                            (payload.clone())
                                .get("followable")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn delete(&self, payload: Value) -> Result<()> {
        let url = render_url(
            "follows?type=__a0_type__&followable=__a0_followable__",
            &[
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_followable__",
                    value_string(
                        &(payload.clone())
                            .get("followable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<FollowsListItem>> {
        let url = render_url(
            "follows?type=__a0_type__&team=__a0_team__&perPage=__a0_perPage__&page=__a0_page__",
            &[
                (
                    "__a0_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct FunnelsResource(pub Resource);

impl FunnelsResource {
    pub async fn create(&self, payload: Value) -> Result<Funnel> {
        let url = render_url(
            "funnels",
            &[
                (
                    "__a0_key__",
                    value_string(&(payload.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_steps__",
                    value_string(
                        &(payload.clone())
                            .get("steps")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_windowDays__",
                    value_string(
                        &(payload.clone())
                            .get("windowDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_enabled__",
                    value_string(
                        &(payload.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"key\":\"__a0_key__\",\"name\":\"__a0_name__\",\"steps\":\"__a0_steps__\",\"windowDays\":\"__a0_windowDays__\",\"enabled\":\"__a0_enabled__\"}").unwrap_or(Value::Null), &[("__a0_key__", (payload.clone()).get("key").cloned().unwrap_or(Value::Null)), ("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_steps__", (payload.clone()).get("steps").cloned().unwrap_or(Value::Null)), ("__a0_windowDays__", (payload.clone()).get("windowDays").cloned().unwrap_or(Value::Null)), ("__a0_enabled__", (payload.clone()).get("enabled").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, key: Value) -> Result<()> {
        let url = render_url(
            "funnels/__a0__",
            &[("__a0__", value_string(&(key.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn events(&self) -> Result<FunnelsEvents> {
        let url = "funnels/events";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, key: Value) -> Result<Funnel> {
        let url = render_url(
            "funnels/__a0__",
            &[("__a0__", value_string(&(key.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<Funnel>> {
        let url = "funnels";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn metrics(&self, key: Value, params: Option<Value>) -> Result<FunnelMetrics> {
        let url = render_url(
            "funnels/__a0__/metrics?from=__a1_from__&to=__a1_to__",
            &[
                ("__a0__", value_string(&(key.clone()))),
                (
                    "__a1_from__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn runs(&self, key: Value, params: Option<Value>) -> Result<Vec<FunnelRun>> {
        let url = render_url(
            "funnels/__a0__/runs?page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(key.clone()))),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn site_events(&self, site_id: Value) -> Result<FunnelsSiteEvents> {
        let url = render_url(
            "funnels/sites/__a0__/events",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn step_contacts(&self, key: Value, step: Value) -> Result<Vec<Contact>> {
        let url = render_url(
            "funnels/__a0__/steps/__a1__/contacts",
            &[
                ("__a0__", value_string(&(key.clone()))),
                ("__a1__", value_string(&(step.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, key: Value, payload: Value) -> Result<Funnel> {
        let url = render_url(
            "funnels/__a0__",
            &[
                ("__a0__", value_string(&(key.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_steps__",
                    value_string(
                        &(payload.clone())
                            .get("steps")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_windowDays__",
                    value_string(
                        &(payload.clone())
                            .get("windowDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_enabled__",
                    value_string(
                        &(payload.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"steps\":\"__a1_steps__\",\"windowDays\":\"__a1_windowDays__\",\"enabled\":\"__a1_enabled__\"}").unwrap_or(Value::Null), &[("__a1_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_steps__", (payload.clone()).get("steps").cloned().unwrap_or(Value::Null)), ("__a1_windowDays__", (payload.clone()).get("windowDays").cloned().unwrap_or(Value::Null)), ("__a1_enabled__", (payload.clone()).get("enabled").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct GoalsResource(pub Resource);

impl GoalsResource {
    pub async fn create(&self, payload: Value) -> Result<Goal> {
        let url = render_url(
            "goals",
            &[
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_priority__",
                    value_string(
                        &(payload.clone())
                            .get("priority")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a0_title__\",\"description\":\"__a0_description__\",\"priority\":\"__a0_priority__\"}").unwrap_or(Value::Null), &[("__a0_title__", (payload.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_priority__", (payload.clone()).get("priority").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("goals/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<Goal>> {
        let url = "goals";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Goal> {
        let url = render_url(
            "goals/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1_id__\",\"name\":\"__a1_name__\",\"slug\":\"__a1_slug__\",\"email\":\"__a1_email__\",\"page\":\"__a1_page__\",\"perPage\":\"__a1_perPage__\",\"search\":\"__a1_search__\",\"type\":\"__a1_type__\",\"status\":\"__a1_status__\",\"from\":\"__a1_from__\",\"to\":\"__a1_to__\",\"date\":\"__a1_date__\",\"limit\":\"__a1_limit__\",\"team\":\"__a1_team__\",\"userId\":\"__a1_userId__\",\"agentId\":\"__a1_agentId__\",\"value\":\"__a1_value__\"}").unwrap_or(Value::Null), &[("__a1_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a1_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a1_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a1_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a1_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a1_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a1_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct HooksResource(pub Resource);

impl HooksResource {
    pub async fn create(&self, agent_id: Value, payload: Value) -> Result<Hook> {
        let url = render_url(
            "hooks?agent=__a0__",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                (
                    "__a1_source__",
                    value_string(
                        &(payload.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_payload__",
                    value_string(
                        &(payload.clone())
                            .get("payload")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_recordedAt__",
                    value_string(
                        &(payload.clone())
                            .get("recordedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"source\":\"__a1_source__\",\"payload\":\"__a1_payload__\",\"recordedAt\":\"__a1_recordedAt__\"}").unwrap_or(Value::Null), &[("__a1_source__", (payload.clone()).get("source").cloned().unwrap_or(Value::Null)), ("__a1_payload__", (payload.clone()).get("payload").cloned().unwrap_or(Value::Null)), ("__a1_recordedAt__", (payload.clone()).get("recordedAt").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, agent_id: Value) -> Result<Vec<Hook>> {
        let url = render_url(
            "hooks?agent=__a0__",
            &[("__a0__", value_string(&(agent_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn remove_by_hook(&self, agent_id: Value, hook_id: Value) -> Result<()> {
        let url = render_url(
            "hooks?agent=__a0__&hookId=__a1__",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(hook_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn remove_by_warp(&self, agent_id: Value, warp_identifier: Value) -> Result<()> {
        let url = render_url(
            "hooks?agent=__a0__&warpIdentifier=__a1__",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(warp_identifier.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn rotate_secret(&self, agent_id: Value, source: Value) -> Result<HooksRotateSecret> {
        let url = render_url(
            "agents/__a0__/hooks/__a1__/secret/rotate",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(source.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn sample(&self, agent_id: Value, source: Value) -> Result<HookSample> {
        let url = render_url(
            "hooks/sample?agent=__a0__&source=__a1__",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(source.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn secret(&self, agent_id: Value, source: Value) -> Result<HooksSecret> {
        let url = render_url(
            "agents/__a0__/hooks/__a1__/secret",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(source.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn toggle(&self, agent_id: Value, hook_id: Value) -> Result<Hook> {
        let url = render_url(
            "hooks/__a1__/toggle?agent=__a0__",
            &[
                ("__a1__", value_string(&(hook_id.clone()))),
                ("__a0__", value_string(&(agent_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct HubResource(pub Resource);

impl HubResource {
    pub async fn subscribe(&self, email: Value, tag: Value) -> Result<()> {
        let url = render_url(
            "hub/subscribe",
            &[
                ("__a0__", value_string(&(email.clone()))),
                ("__a1__", value_string(&(tag.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"email\":\"__a0__\",\"tag\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a0__", (email.clone())), ("__a1__", (tag.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct IngestionsResource(pub Resource);

impl IngestionsResource {
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "ingestions/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<AppIngestion> {
        let url = render_url(
            "ingestions/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<AppIngestion>> {
        let url = render_url(
            "ingestions?public=true&page=__a0_page__&size=__a0_size__&agent=__a0_agent__",
            &[
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_size__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("size")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agent__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("agent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn publish(&self, id: Value) -> Result<IngestionsPublish> {
        let url = render_url(
            "ingestions/__a0__/publish",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn unpublish(&self, id: Value) -> Result<IngestionsUnpublish> {
        let url = render_url(
            "ingestions/__a0__/unpublish",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct InquiriesResource(pub Resource);

impl InquiriesResource {
    pub async fn create(
        &self,
        content: Value,
        r#type: Value,
        message: Option<Value>,
    ) -> Result<Inquiry> {
        let url = render_url(
            "inquiries",
            &[
                ("__a0__", value_string(&(content.clone()))),
                ("__a1__", value_string(&(r#type.clone()))),
                (
                    "__a2__",
                    value_string(&(message.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"content\":\"__a0__\",\"type\":\"__a1__\",\"message\":\"__a2__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (content.clone())),
                        ("__a1__", (r#type.clone())),
                        ("__a2__", (message.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct InstallsResource(pub Resource);

impl InstallsResource {
    pub async fn claim(&self, data: Value) -> Result<Install> {
        let url = render_url(
            "installs/claim",
            &[
                (
                    "__a0_pushProvider__",
                    value_string(
                        &(data.clone())
                            .get("pushProvider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pushProviderRef__",
                    value_string(
                        &(data.clone())
                            .get("pushProviderRef")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"pushProvider\":\"__a0_pushProvider__\",\"pushProviderRef\":\"__a0_pushProviderRef__\"}").unwrap_or(Value::Null), &[("__a0_pushProvider__", (data.clone()).get("pushProvider").cloned().unwrap_or(Value::Null)), ("__a0_pushProviderRef__", (data.clone()).get("pushProviderRef").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Install>> {
        let url = render_url(
            "installs?pushStatus=__a0_pushStatus__&perPage=__a0_perPage__&page=__a0_page__&q=__a0_q__",
            &[
                (
                    "__a0_pushStatus__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("pushStatus")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_q__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("q")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn opt_out(&self, data: Value) -> Result<Install> {
        let url = render_url(
            "installs/opt-out",
            &[
                (
                    "__a0_pushProvider__",
                    value_string(
                        &(data.clone())
                            .get("pushProvider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pushProviderRef__",
                    value_string(
                        &(data.clone())
                            .get("pushProviderRef")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pushStatus__",
                    value_string(
                        &(data.clone())
                            .get("pushStatus")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_platform__",
                    value_string(
                        &(data.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"pushProvider\":\"__a0_pushProvider__\",\"pushProviderRef\":\"__a0_pushProviderRef__\",\"pushStatus\":\"__a0_pushStatus__\",\"platform\":\"__a0_platform__\"}").unwrap_or(Value::Null), &[("__a0_pushProvider__", (data.clone()).get("pushProvider").cloned().unwrap_or(Value::Null)), ("__a0_pushProviderRef__", (data.clone()).get("pushProviderRef").cloned().unwrap_or(Value::Null)), ("__a0_pushStatus__", (data.clone()).get("pushStatus").cloned().unwrap_or(Value::Null)), ("__a0_platform__", (data.clone()).get("platform").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn register(&self, data: Value) -> Result<Install> {
        let url = render_url(
            "installs",
            &[
                (
                    "__a0_pushProvider__",
                    value_string(
                        &(data.clone())
                            .get("pushProvider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pushProviderRef__",
                    value_string(
                        &(data.clone())
                            .get("pushProviderRef")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_platform__",
                    value_string(
                        &(data.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pushStatus__",
                    value_string(
                        &(data.clone())
                            .get("pushStatus")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_appBundleId__",
                    value_string(
                        &(data.clone())
                            .get("appBundleId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_locale__",
                    value_string(&(data.clone()).get("locale").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_version__",
                    value_string(
                        &(data.clone())
                            .get("version")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_model__",
                    value_string(&(data.clone()).get("model").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_os__",
                    value_string(&(data.clone()).get("os").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"pushProvider\":\"__a0_pushProvider__\",\"pushProviderRef\":\"__a0_pushProviderRef__\",\"platform\":\"__a0_platform__\",\"pushStatus\":\"__a0_pushStatus__\",\"appBundleId\":\"__a0_appBundleId__\",\"locale\":\"__a0_locale__\",\"version\":\"__a0_version__\",\"model\":\"__a0_model__\",\"os\":\"__a0_os__\"}").unwrap_or(Value::Null), &[("__a0_pushProvider__", (data.clone()).get("pushProvider").cloned().unwrap_or(Value::Null)), ("__a0_pushProviderRef__", (data.clone()).get("pushProviderRef").cloned().unwrap_or(Value::Null)), ("__a0_platform__", (data.clone()).get("platform").cloned().unwrap_or(Value::Null)), ("__a0_pushStatus__", (data.clone()).get("pushStatus").cloned().unwrap_or(Value::Null)), ("__a0_appBundleId__", (data.clone()).get("appBundleId").cloned().unwrap_or(Value::Null)), ("__a0_locale__", (data.clone()).get("locale").cloned().unwrap_or(Value::Null)), ("__a0_version__", (data.clone()).get("version").cloned().unwrap_or(Value::Null)), ("__a0_model__", (data.clone()).get("model").cloned().unwrap_or(Value::Null)), ("__a0_os__", (data.clone()).get("os").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct IntegrationsResource(pub Resource);

impl IntegrationsResource {
    pub async fn confirm_device_push(
        &self,
        agent: Value,
        event_ids: Value,
    ) -> Result<IntegrationsConfirmDevicePush> {
        let url = render_url(
            "integrations/calendar/__a0__/confirm-push",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(event_ids.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"eventIds\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (event_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn connect_calendar(
        &self,
        agent: Value,
        provider: Value,
    ) -> Result<IntegrationsConnectCalendar> {
        let url = render_url(
            "integrations/calendar/__a0__/connect/__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(provider.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn connect_device_calendar(
        &self,
        agent: Value,
        timezone: Value,
    ) -> Result<IntegrationsConnectDeviceCalendar> {
        let url = render_url(
            "integrations/calendar/__a0__/connect/apple",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(timezone.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"timezone\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (timezone.clone()))],
                )),
            )
            .await
    }
    pub async fn create_calendar_feed(&self, data: Value) -> Result<CalendarFeed> {
        let url = render_url(
            "calendar/feeds",
            &[
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_url__",
                    value_string(&(data.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_publish__",
                    value_string(
                        &(data.clone())
                            .get("publish")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_properties__",
                    value_string(
                        &(data.clone())
                            .get("properties")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"url\":\"__a0_url__\",\"timezone\":\"__a0_timezone__\",\"publish\":\"__a0_publish__\",\"active\":\"__a0_active__\",\"properties\":\"__a0_properties__\"}").unwrap_or(Value::Null), &[("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_url__", (data.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_publish__", (data.clone()).get("publish").cloned().unwrap_or(Value::Null)), ("__a0_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a0_properties__", (data.clone()).get("properties").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "integrations/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_calendar(&self, agent: Value) -> Result<()> {
        let url = render_url(
            "integrations/calendar/__a0__",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_calendar_feed(&self, id: Value) -> Result<()> {
        let url = render_url(
            "calendar/feeds/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get_bot(&self, platform: Value, agent: Value) -> Result<Option<SocialBot>> {
        let url = render_url(
            "integrations/[object Object]/__a1__/bot",
            &[("__a1__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_calendar_status(&self, agent: Value) -> Result<CalendarStatus> {
        let url = render_url(
            "integrations/calendar/__a0__",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_embed_status(&self, agent_uuid: Value) -> Result<EmbedStatus> {
        let url = render_url(
            "integrations/embed/__a0__",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_x_status(&self, agent: Value) -> Result<XIntegrationStatus> {
        let url = render_url(
            "integrations/x/__a0__/status",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, agent: Value, page: Option<Value>) -> Result<Vec<Integration>> {
        let url = render_url(
            "integrations?agent=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_calendar_feeds(&self) -> Result<Vec<CalendarFeed>> {
        let url = "calendar/feeds";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn push_calendar_events(
        &self,
        agent: Value,
        payload: Value,
    ) -> Result<PushCalendarEventsResponse> {
        let url = render_url(
            "integrations/calendar/__a0__/push-events",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_events__",
                    value_string(
                        &(payload.clone())
                            .get("events")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_syncWindowFrom__",
                    value_string(
                        &(payload.clone())
                            .get("syncWindowFrom")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_syncWindowTo__",
                    value_string(
                        &(payload.clone())
                            .get("syncWindowTo")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"events\":\"__a1_events__\",\"syncWindowFrom\":\"__a1_syncWindowFrom__\",\"syncWindowTo\":\"__a1_syncWindowTo__\"}").unwrap_or(Value::Null), &[("__a1_events__", (payload.clone()).get("events").cloned().unwrap_or(Value::Null)), ("__a1_syncWindowFrom__", (payload.clone()).get("syncWindowFrom").cloned().unwrap_or(Value::Null)), ("__a1_syncWindowTo__", (payload.clone()).get("syncWindowTo").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn reconfigure_whats_app_webhook(
        &self,
        agent: Value,
    ) -> Result<IntegrationsReconfigureWhatsAppWebhook> {
        let url = render_url(
            "integrations/whatsapp/__a0__/reconfigure",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn rotate_snm_key(&self, agent: Value) -> Result<Integration> {
        let url = render_url(
            "integrations/snm/__a0__/rotate-key",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn setup(
        &self,
        r#type: Value,
        agent: Value,
        data: Option<Value>,
    ) -> Result<Integration> {
        let url = render_url(
            "integrations/[object Object]/__a1__/setup",
            &[
                ("__a1__", value_string(&(agent.clone()))),
                (
                    "__a2_id__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("id")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_name__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_slug__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_email__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("email")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_page__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_perPage__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_search__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_type__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_status__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_from__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_to__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("to")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_date__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("date")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_limit__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_team__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_userId__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("userId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_agentId__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_value__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a2_id__\",\"name\":\"__a2_name__\",\"slug\":\"__a2_slug__\",\"email\":\"__a2_email__\",\"page\":\"__a2_page__\",\"perPage\":\"__a2_perPage__\",\"search\":\"__a2_search__\",\"type\":\"__a2_type__\",\"status\":\"__a2_status__\",\"from\":\"__a2_from__\",\"to\":\"__a2_to__\",\"date\":\"__a2_date__\",\"limit\":\"__a2_limit__\",\"team\":\"__a2_team__\",\"userId\":\"__a2_userId__\",\"agentId\":\"__a2_agentId__\",\"value\":\"__a2_value__\"}").unwrap_or(Value::Null), &[("__a2_id__", (data.clone().unwrap_or(Value::Null)).get("id").cloned().unwrap_or(Value::Null)), ("__a2_name__", (data.clone().unwrap_or(Value::Null)).get("name").cloned().unwrap_or(Value::Null)), ("__a2_slug__", (data.clone().unwrap_or(Value::Null)).get("slug").cloned().unwrap_or(Value::Null)), ("__a2_email__", (data.clone().unwrap_or(Value::Null)).get("email").cloned().unwrap_or(Value::Null)), ("__a2_page__", (data.clone().unwrap_or(Value::Null)).get("page").cloned().unwrap_or(Value::Null)), ("__a2_perPage__", (data.clone().unwrap_or(Value::Null)).get("perPage").cloned().unwrap_or(Value::Null)), ("__a2_search__", (data.clone().unwrap_or(Value::Null)).get("search").cloned().unwrap_or(Value::Null)), ("__a2_type__", (data.clone().unwrap_or(Value::Null)).get("type").cloned().unwrap_or(Value::Null)), ("__a2_status__", (data.clone().unwrap_or(Value::Null)).get("status").cloned().unwrap_or(Value::Null)), ("__a2_from__", (data.clone().unwrap_or(Value::Null)).get("from").cloned().unwrap_or(Value::Null)), ("__a2_to__", (data.clone().unwrap_or(Value::Null)).get("to").cloned().unwrap_or(Value::Null)), ("__a2_date__", (data.clone().unwrap_or(Value::Null)).get("date").cloned().unwrap_or(Value::Null)), ("__a2_limit__", (data.clone().unwrap_or(Value::Null)).get("limit").cloned().unwrap_or(Value::Null)), ("__a2_team__", (data.clone().unwrap_or(Value::Null)).get("team").cloned().unwrap_or(Value::Null)), ("__a2_userId__", (data.clone().unwrap_or(Value::Null)).get("userId").cloned().unwrap_or(Value::Null)), ("__a2_agentId__", (data.clone().unwrap_or(Value::Null)).get("agentId").cloned().unwrap_or(Value::Null)), ("__a2_value__", (data.clone().unwrap_or(Value::Null)).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn setup_embed(
        &self,
        agent_uuid: Value,
        allowed_domains: Option<Value>,
    ) -> Result<EmbedStatus> {
        let url = render_url(
            "integrations/embed/__a0__/setup",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                (
                    "__a1__",
                    value_string(&(allowed_domains.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"allowedDomains\":[\"__a1__\"]}")
                        .unwrap_or(Value::Null),
                    &[("__a1__", (allowed_domains.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
    pub async fn setup_x(&self, agent: Value) -> Result<IntegrationsSetupX> {
        let url = render_url(
            "integrations/x/__a0__/setup",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn store_bot(&self, platform: Value, agent: Value, data: Value) -> Result<SocialBot> {
        let url = render_url(
            "integrations/[object Object]/__a1__/bot",
            &[
                ("__a1__", value_string(&(agent.clone()))),
                (
                    "__a2_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a2_id__\",\"name\":\"__a2_name__\",\"slug\":\"__a2_slug__\",\"email\":\"__a2_email__\",\"page\":\"__a2_page__\",\"perPage\":\"__a2_perPage__\",\"search\":\"__a2_search__\",\"type\":\"__a2_type__\",\"status\":\"__a2_status__\",\"from\":\"__a2_from__\",\"to\":\"__a2_to__\",\"date\":\"__a2_date__\",\"limit\":\"__a2_limit__\",\"team\":\"__a2_team__\",\"userId\":\"__a2_userId__\",\"agentId\":\"__a2_agentId__\",\"value\":\"__a2_value__\"}").unwrap_or(Value::Null), &[("__a2_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a2_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a2_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a2_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a2_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a2_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a2_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a2_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a2_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a2_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a2_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a2_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a2_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a2_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a2_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn store_whats_app_embedded_signup(
        &self,
        agent: Value,
        data: Value,
    ) -> Result<SocialBot> {
        let url = render_url(
            "integrations/whatsapp/__a0__/embedded-signup",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_code__",
                    value_string(&(data.clone()).get("code").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_phoneNumberId__",
                    value_string(
                        &(data.clone())
                            .get("phoneNumberId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_businessAccountId__",
                    value_string(
                        &(data.clone())
                            .get("businessAccountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"code\":\"__a1_code__\",\"phoneNumberId\":\"__a1_phoneNumberId__\",\"businessAccountId\":\"__a1_businessAccountId__\"}").unwrap_or(Value::Null), &[("__a1_code__", (data.clone()).get("code").cloned().unwrap_or(Value::Null)), ("__a1_phoneNumberId__", (data.clone()).get("phoneNumberId").cloned().unwrap_or(Value::Null)), ("__a1_businessAccountId__", (data.clone()).get("businessAccountId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn sync_calendar(&self, agent: Value) -> Result<IntegrationsSyncCalendar> {
        let url = render_url(
            "integrations/calendar/__a0__/sync",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn sync_calendar_feed(&self, id: Value) -> Result<CalendarFeedSyncResult> {
        let url = render_url(
            "calendar/feeds/__a0__/sync",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn toggle(&self, id: Value) -> Result<Integration> {
        let url = render_url(
            "integrations/__a0__/toggle",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Integration> {
        let url = render_url(
            "integrations/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_meta__",
                        (data.clone()).get("meta").cloned().unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn update_calendar_feed(&self, id: Value, data: Value) -> Result<CalendarFeed> {
        let url = render_url(
            "calendar/feeds/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_url__",
                    value_string(&(data.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_publish__",
                    value_string(
                        &(data.clone())
                            .get("publish")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_properties__",
                    value_string(
                        &(data.clone())
                            .get("properties")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"url\":\"__a1_url__\",\"timezone\":\"__a1_timezone__\",\"publish\":\"__a1_publish__\",\"active\":\"__a1_active__\",\"properties\":\"__a1_properties__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_url__", (data.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_publish__", (data.clone()).get("publish").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_properties__", (data.clone()).get("properties").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_email_signature(&self, agent: Value, data: Value) -> Result<Integration> {
        let url = render_url(
            "integrations/email/__a0__/signature",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_enabled__",
                    value_string(
                        &(data.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_role__",
                    value_string(&(data.clone()).get("role").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_company__",
                    value_string(
                        &(data.clone())
                            .get("company")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_phone__",
                    value_string(&(data.clone()).get("phone").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_website__",
                    value_string(
                        &(data.clone())
                            .get("website")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_linkedin__",
                    value_string(
                        &(data.clone())
                            .get("linkedin")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_logoUrl__",
                    value_string(
                        &(data.clone())
                            .get("logoUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"enabled\":\"__a1_enabled__\",\"name\":\"__a1_name__\",\"role\":\"__a1_role__\",\"company\":\"__a1_company__\",\"phone\":\"__a1_phone__\",\"email\":\"__a1_email__\",\"website\":\"__a1_website__\",\"linkedin\":\"__a1_linkedin__\",\"logoUrl\":\"__a1_logoUrl__\"}").unwrap_or(Value::Null), &[("__a1_enabled__", (data.clone()).get("enabled").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_role__", (data.clone()).get("role").cloned().unwrap_or(Value::Null)), ("__a1_company__", (data.clone()).get("company").cloned().unwrap_or(Value::Null)), ("__a1_phone__", (data.clone()).get("phone").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_website__", (data.clone()).get("website").cloned().unwrap_or(Value::Null)), ("__a1_linkedin__", (data.clone()).get("linkedin").cloned().unwrap_or(Value::Null)), ("__a1_logoUrl__", (data.clone()).get("logoUrl").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn upload_snm_inventory(
        &self,
        agent: Value,
        file: Value,
        sync_at: Option<Value>,
    ) -> Result<SnmInventoryImportResult> {
        let url = render_url(
            "integrations/snm/__a0__/inventory/upload",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("POST", &url, None).await
    }
}

#[derive(Clone)]
pub struct IntentsResource(pub Resource);

impl IntentsResource {
    pub async fn get_unseen(&self, agent: Value) -> Result<Vec<Intent>> {
        let url = render_url(
            "intents?agent=__a0__&unseen",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct ItemsResource(pub Resource);

impl ItemsResource {
    pub async fn create(&self, payload: Value) -> Result<Item> {
        let url = render_url(
            "items",
            &[
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_source__",
                    value_string(
                        &(payload.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_bot__",
                    value_string(&(payload.clone()).get("bot").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_priority__",
                    value_string(
                        &(payload.clone())
                            .get("priority")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tags__",
                    value_string(
                        &(payload.clone())
                            .get("tags")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_dueDate__",
                    value_string(
                        &(payload.clone())
                            .get("dueDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_goalId__",
                    value_string(
                        &(payload.clone())
                            .get("goalId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agents__",
                    value_string(
                        &(payload.clone())
                            .get("agents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactIds__",
                    value_string(
                        &(payload.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_assignedToIds__",
                    value_string(
                        &(payload.clone())
                            .get("assignedToIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a0_title__\",\"source\":\"__a0_source__\",\"description\":\"__a0_description__\",\"bot\":\"__a0_bot__\",\"priority\":\"__a0_priority__\",\"tags\":\"__a0_tags__\",\"dueDate\":\"__a0_dueDate__\",\"goalId\":\"__a0_goalId__\",\"status\":\"__a0_status__\",\"agents\":\"__a0_agents__\",\"contactIds\":\"__a0_contactIds__\",\"assignedToIds\":\"__a0_assignedToIds__\"}").unwrap_or(Value::Null), &[("__a0_title__", (payload.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_source__", (payload.clone()).get("source").cloned().unwrap_or(Value::Null)), ("__a0_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_bot__", (payload.clone()).get("bot").cloned().unwrap_or(Value::Null)), ("__a0_priority__", (payload.clone()).get("priority").cloned().unwrap_or(Value::Null)), ("__a0_tags__", (payload.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a0_dueDate__", (payload.clone()).get("dueDate").cloned().unwrap_or(Value::Null)), ("__a0_goalId__", (payload.clone()).get("goalId").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_agents__", (payload.clone()).get("agents").cloned().unwrap_or(Value::Null)), ("__a0_contactIds__", (payload.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a0_assignedToIds__", (payload.clone()).get("assignedToIds").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("items/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Item> {
        let url = render_url("items/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Item>> {
        let url = render_url(
            "items?status=__a0_status__&priority=__a0_priority__&dueToday=1&scope=__a0_scope__&tag=__a0_tag__",
            &[
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_priority__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("priority")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scope__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("scope")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tag__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tag")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn sort(&self, team: Value, item_ids: Value) -> Result<()> {
        let url = render_url(
            "items/sort",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(item_ids.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\",\"itemIds\":[\"__a1__\"]}")
                        .unwrap_or(Value::Null),
                    &[("__a0__", (team.clone())), ("__a1__", (item_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Item> {
        let url = render_url(
            "items/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_bot__",
                    value_string(&(data.clone()).get("bot").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_priority__",
                    value_string(
                        &(data.clone())
                            .get("priority")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_dueDate__",
                    value_string(
                        &(data.clone())
                            .get("dueDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_goalId__",
                    value_string(&(data.clone()).get("goalId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agents__",
                    value_string(&(data.clone()).get("agents").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_contactIds__",
                    value_string(
                        &(data.clone())
                            .get("contactIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_assignedToIds__",
                    value_string(
                        &(data.clone())
                            .get("assignedToIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a1_title__\",\"description\":\"__a1_description__\",\"bot\":\"__a1_bot__\",\"status\":\"__a1_status__\",\"priority\":\"__a1_priority__\",\"tags\":\"__a1_tags__\",\"dueDate\":\"__a1_dueDate__\",\"goalId\":\"__a1_goalId__\",\"agents\":\"__a1_agents__\",\"contactIds\":\"__a1_contactIds__\",\"assignedToIds\":\"__a1_assignedToIds__\"}").unwrap_or(Value::Null), &[("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_bot__", (data.clone()).get("bot").cloned().unwrap_or(Value::Null)), ("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_priority__", (data.clone()).get("priority").cloned().unwrap_or(Value::Null)), ("__a1_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a1_dueDate__", (data.clone()).get("dueDate").cloned().unwrap_or(Value::Null)), ("__a1_goalId__", (data.clone()).get("goalId").cloned().unwrap_or(Value::Null)), ("__a1_agents__", (data.clone()).get("agents").cloned().unwrap_or(Value::Null)), ("__a1_contactIds__", (data.clone()).get("contactIds").cloned().unwrap_or(Value::Null)), ("__a1_assignedToIds__", (data.clone()).get("assignedToIds").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct KvResource(pub Resource);

impl KvResource {
    pub async fn append_entry(&self, payload: Value) -> Result<AppendKvEntryResult> {
        let url = render_url(
            "kv/entries/append",
            &[
                (
                    "__a0_field__",
                    value_string(
                        &(payload.clone())
                            .get("field")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_value__",
                    value_string(
                        &(payload.clone())
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_label__",
                    value_string(
                        &(payload.clone())
                            .get("label")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"field\":\"__a0_field__\",\"value\":\"__a0_value__\",\"label\":\"__a0_label__\"}").unwrap_or(Value::Null), &[("__a0_field__", (payload.clone()).get("field").cloned().unwrap_or(Value::Null)), ("__a0_value__", (payload.clone()).get("value").cloned().unwrap_or(Value::Null)), ("__a0_label__", (payload.clone()).get("label").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create(&self, payload: Value) -> Result<KvField> {
        let url = render_url(
            "kv",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(payload.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_valueType__",
                    value_string(
                        &(payload.clone())
                            .get("valueType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_unit__",
                    value_string(
                        &(payload.clone())
                            .get("unit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"description\":\"__a0_description__\",\"valueType\":\"__a0_valueType__\",\"unit\":\"__a0_unit__\"}").unwrap_or(Value::Null), &[("__a0_name__", (payload.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_description__", (payload.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_valueType__", (payload.clone()).get("valueType").cloned().unwrap_or(Value::Null)), ("__a0_unit__", (payload.clone()).get("unit").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, field: Value) -> Result<()> {
        let url = render_url("kv/__a0__", &[("__a0__", value_string(&(field.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn entries(&self, params: Option<Value>) -> Result<KvFieldWithEntries> {
        let url = render_url(
            "kv/entries?field=__a0_field__&since=__a0_since__&until=__a0_until__&page=__a0_page__&perPage=__a0_perPage__",
            &[
                (
                    "__a0_field__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("field")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_since__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("since")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_until__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("until")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<KvField>> {
        let url = "kv";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn set_entry(&self, payload: Value) -> Result<SetKvEntryResult> {
        let url = render_url(
            "kv/entries",
            &[
                (
                    "__a0_field__",
                    value_string(
                        &(payload.clone())
                            .get("field")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_value__",
                    value_string(
                        &(payload.clone())
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_label__",
                    value_string(
                        &(payload.clone())
                            .get("label")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"field\":\"__a0_field__\",\"value\":\"__a0_value__\",\"label\":\"__a0_label__\"}").unwrap_or(Value::Null), &[("__a0_field__", (payload.clone()).get("field").cloned().unwrap_or(Value::Null)), ("__a0_value__", (payload.clone()).get("value").cloned().unwrap_or(Value::Null)), ("__a0_label__", (payload.clone()).get("label").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn toggle(&self, field: Option<Value>) -> Result<ToggleKvFieldResult> {
        let url = render_url(
            "kv/toggle",
            &[(
                "__a0__",
                value_string(&(field.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"field\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (field.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct LinksResource(pub Resource);

impl LinksResource {
    pub async fn create(&self, payload: Value) -> Result<Link> {
        let url = render_url(
            "links",
            &[
                (
                    "__a0_url__",
                    value_string(&(payload.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"url\":\"__a0_url__\",\"title\":\"__a0_title__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_url__",
                            (payload.clone()).get("url").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_title__",
                            (payload.clone())
                                .get("title")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create_variation(&self, link_id: Value, payload: Value) -> Result<LinkVariation> {
        let url = render_url(
            "links/__a0__/variations",
            &[
                ("__a0__", value_string(&(link_id.clone()))),
                (
                    "__a1_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_values__",
                    value_string(
                        &(payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"title\":\"__a1_title__\",\"values\":\"__a1_values__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_title__",
                            (payload.clone())
                                .get("title")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_values__",
                            (payload.clone())
                                .get("values")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create_variation_batch(
        &self,
        link_id: Value,
        payload: Value,
    ) -> Result<Vec<LinkVariation>> {
        let url = render_url(
            "links/__a0__/variations/batch",
            &[
                ("__a0__", value_string(&(link_id.clone()))),
                (
                    "__a1_placeholder__",
                    value_string(
                        &(payload.clone())
                            .get("placeholder")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_labelTemplate__",
                    value_string(
                        &(payload.clone())
                            .get("labelTemplate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_from__",
                    value_string(
                        &(payload.clone())
                            .get("from")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_to__",
                    value_string(&(payload.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_values__",
                    value_string(
                        &(payload.clone())
                            .get("values")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"placeholder\":\"__a1_placeholder__\",\"labelTemplate\":\"__a1_labelTemplate__\",\"from\":\"__a1_from__\",\"to\":\"__a1_to__\",\"values\":\"__a1_values__\"}").unwrap_or(Value::Null), &[("__a1_placeholder__", (payload.clone()).get("placeholder").cloned().unwrap_or(Value::Null)), ("__a1_labelTemplate__", (payload.clone()).get("labelTemplate").cloned().unwrap_or(Value::Null)), ("__a1_from__", (payload.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a1_to__", (payload.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a1_values__", (payload.clone()).get("values").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("links/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_variation(&self, link_id: Value, variation_id: Value) -> Result<()> {
        let url = render_url(
            "links/__a0__/variations/__a1__",
            &[
                ("__a0__", value_string(&(link_id.clone()))),
                ("__a1__", value_string(&(variation_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Link>> {
        let url = render_url(
            "links?type=__a0_type__&active=__a0_active__",
            &[
                (
                    "__a0_type__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_active__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("active")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn stats(&self) -> Result<LinkStats> {
        let url = "links/stats";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Link> {
        let url = render_url(
            "links/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_totalLinks__",
                    value_string(
                        &(payload.clone())
                            .get("totalLinks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_activeLinks__",
                    value_string(
                        &(payload.clone())
                            .get("activeLinks")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_totalScans__",
                    value_string(
                        &(payload.clone())
                            .get("totalScans")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_scanHistory__",
                    value_string(
                        &(payload.clone())
                            .get("scanHistory")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"totalLinks\":\"__a1_totalLinks__\",\"activeLinks\":\"__a1_activeLinks__\",\"totalScans\":\"__a1_totalScans__\",\"scanHistory\":\"__a1_scanHistory__\"}").unwrap_or(Value::Null), &[("__a1_totalLinks__", (payload.clone()).get("totalLinks").cloned().unwrap_or(Value::Null)), ("__a1_activeLinks__", (payload.clone()).get("activeLinks").cloned().unwrap_or(Value::Null)), ("__a1_totalScans__", (payload.clone()).get("totalScans").cloned().unwrap_or(Value::Null)), ("__a1_scanHistory__", (payload.clone()).get("scanHistory").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn variations(&self, link_id: Value) -> Result<Vec<LinkVariation>> {
        let url = render_url(
            "links/__a0__/variations",
            &[("__a0__", value_string(&(link_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct LoyaltyResource(pub Resource);

impl LoyaltyResource {
    pub async fn adjust_points(
        &self,
        contact_id: Value,
        points: Value,
        reason: Value,
    ) -> Result<LoyaltyAccount> {
        let url = render_url(
            "loyalty/adjust",
            &[
                ("__a0__", value_string(&(contact_id.clone()))),
                ("__a1__", value_string(&(points.clone()))),
                ("__a2__", value_string(&(reason.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"contactId\":\"__a0__\",\"points\":\"__a1__\",\"reason\":\"__a2__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (contact_id.clone())),
                        ("__a1__", (points.clone())),
                        ("__a2__", (reason.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn collect(&self, params: Value) -> Result<LoyaltyCollectResponse> {
        let url = render_url(
            "loyalty/collect",
            &[
                (
                    "__a0_team__",
                    value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_key__",
                    value_string(&(params.clone()).get("key").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_code__",
                    value_string(&(params.clone()).get("code").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"key\":\"__a0_key__\",\"code\":\"__a0_code__\"}").unwrap_or(Value::Null), &[("__a0_team__", (params.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_key__", (params.clone()).get("key").cloned().unwrap_or(Value::Null)), ("__a0_code__", (params.clone()).get("code").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_promotion(&self, data: Value) -> Result<LoyaltyPromotion> {
        let url = render_url(
            "loyalty/promotions",
            &[
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_startsAt__",
                    value_string(
                        &(data.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endsAt__",
                    value_string(&(data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_minSpendCents__",
                    value_string(
                        &(data.clone())
                            .get("minSpendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"type\":\"__a0_type__\",\"value\":\"__a0_value__\",\"startsAt\":\"__a0_startsAt__\",\"endsAt\":\"__a0_endsAt__\",\"minSpendCents\":\"__a0_minSpendCents__\"}").unwrap_or(Value::Null), &[("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null)), ("__a0_startsAt__", (data.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a0_endsAt__", (data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a0_minSpendCents__", (data.clone()).get("minSpendCents").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_reward(&self, data: Value) -> Result<LoyaltyReward> {
        let url = render_url(
            "loyalty/rewards",
            &[
                (
                    "__a0_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_pointsCost__",
                    value_string(
                        &(data.clone())
                            .get("pointsCost")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_config__",
                    value_string(&(data.clone()).get("config").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_sortOrder__",
                    value_string(
                        &(data.clone())
                            .get("sortOrder")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"type\":\"__a0_type__\",\"name\":\"__a0_name__\",\"pointsCost\":\"__a0_pointsCost__\",\"config\":\"__a0_config__\",\"sortOrder\":\"__a0_sortOrder__\"}").unwrap_or(Value::Null), &[("__a0_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_pointsCost__", (data.clone()).get("pointsCost").cloned().unwrap_or(Value::Null)), ("__a0_config__", (data.clone()).get("config").cloned().unwrap_or(Value::Null)), ("__a0_sortOrder__", (data.clone()).get("sortOrder").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_tier(&self, data: Value) -> Result<LoyaltyTier> {
        let url = render_url(
            "loyalty/tiers",
            &[
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_minPoints__",
                    value_string(
                        &(data.clone())
                            .get("minPoints")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_pointsMultiplier__",
                    value_string(
                        &(data.clone())
                            .get("pointsMultiplier")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_color__",
                    value_string(&(data.clone()).get("color").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_benefits__",
                    value_string(
                        &(data.clone())
                            .get("benefits")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_label__",
                    value_string(&(data.clone()).get("label").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"minPoints\":\"__a0_minPoints__\",\"pointsMultiplier\":\"__a0_pointsMultiplier__\",\"color\":\"__a0_color__\",\"benefits\":\"__a0_benefits__\",\"label\":\"__a0_label__\"}").unwrap_or(Value::Null), &[("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_minPoints__", (data.clone()).get("minPoints").cloned().unwrap_or(Value::Null)), ("__a0_pointsMultiplier__", (data.clone()).get("pointsMultiplier").cloned().unwrap_or(Value::Null)), ("__a0_color__", (data.clone()).get("color").cloned().unwrap_or(Value::Null)), ("__a0_benefits__", (data.clone()).get("benefits").cloned().unwrap_or(Value::Null)), ("__a0_label__", (data.clone()).get("label").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete_promotion(&self, id: Value) -> Result<()> {
        let url = render_url(
            "loyalty/promotions/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_reward(&self, id: Value) -> Result<()> {
        let url = render_url(
            "loyalty/rewards/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_tier(&self, id: Value) -> Result<()> {
        let url = render_url(
            "loyalty/tiers/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn earn(&self, contact_id: Value, context: Option<Value>) -> Result<EarnResponse> {
        let url = render_url(
            "loyalty/earn",
            &[
                ("__a0__", value_string(&(contact_id.clone()))),
                (
                    "__a1_spendCents__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("spendCents")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_items__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("items")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_category__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"contactId\":\"__a0__\",\"spendCents\":\"__a1_spendCents__\",\"items\":\"__a1_items__\",\"category\":\"__a1_category__\"}").unwrap_or(Value::Null), &[("__a0__", (contact_id.clone())), ("__a1_spendCents__", (context.clone().unwrap_or(Value::Null)).get("spendCents").cloned().unwrap_or(Value::Null)), ("__a1_items__", (context.clone().unwrap_or(Value::Null)).get("items").cloned().unwrap_or(Value::Null)), ("__a1_category__", (context.clone().unwrap_or(Value::Null)).get("category").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn enroll(&self, contact_id: Value) -> Result<LoyaltyAccount> {
        let url = render_url(
            "loyalty/enroll",
            &[("__a0__", value_string(&(contact_id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"contactId\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (contact_id.clone()))],
                )),
            )
            .await
    }
    pub async fn generate_pass(
        &self,
        contact: Value,
        platform: Value,
    ) -> Result<LoyaltyGeneratePass> {
        let url = render_url(
            "pass/__a0__/generate",
            &[
                ("__a0__", value_string(&(contact.clone()))),
                ("__a1__", value_string(&(platform.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"platform\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (platform.clone()))],
                )),
            )
            .await
    }
    pub async fn get_account(&self, contact_id: Value) -> Result<Option<LoyaltyAccount>> {
        let url = render_url(
            "loyalty/accounts/__a0__",
            &[("__a0__", value_string(&(contact_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_pass(&self, contact: Value) -> Result<Pass> {
        let url = render_url(
            "pass/__a0__",
            &[("__a0__", value_string(&(contact.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_program(&self, params: Option<Value>) -> Result<LoyaltyProgram> {
        let url = render_url(
            "loyalty/program?team=__a0_team__",
            &[(
                "__a0_team__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("team")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_promotions(&self) -> Result<Vec<LoyaltyPromotion>> {
        let url = "loyalty/promotions";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_rewards(&self) -> Result<Vec<LoyaltyReward>> {
        let url = "loyalty/rewards";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_tiers(&self) -> Result<Vec<LoyaltyTier>> {
        let url = "loyalty/tiers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_transaction_history(
        &self,
        contact_id: Value,
    ) -> Result<Vec<LoyaltyTransaction>> {
        let url = render_url(
            "loyalty/accounts/__a0__/history",
            &[("__a0__", value_string(&(contact_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_wallet(&self) -> Result<Vec<LoyaltyWalletAccount>> {
        let url = "loyalty/wallet";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_wallet_history(&self, params: Value) -> Result<Vec<LoyaltyTransaction>> {
        let url = render_url(
            "loyalty/wallet/__a0_team__/history?page=__a0_page__",
            &[
                (
                    "__a0_team__",
                    value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_page__",
                    value_string(&(params.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn join(&self, params: Value) -> Result<LoyaltyJoinResponse> {
        let url = render_url(
            "loyalty/join",
            &[(
                "__a0_team__",
                value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
            )],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0_team__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a0_team__",
                        (params.clone()).get("team").cloned().unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn list_members(&self) -> Result<PaginatedResponse> {
        let url = "loyalty/members";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn redeem(&self, contact_id: Value, reward_id: Value) -> Result<RedeemResponse> {
        let url = render_url(
            "loyalty/redeem",
            &[
                ("__a0__", value_string(&(contact_id.clone()))),
                ("__a1__", value_string(&(reward_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"contactId\":\"__a0__\",\"rewardId\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (contact_id.clone())),
                        ("__a1__", (reward_id.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn stamp(&self, contact_id: Value) -> Result<StampResponse> {
        let url = render_url(
            "loyalty/stamp",
            &[("__a0__", value_string(&(contact_id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"contactId\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (contact_id.clone()))],
                )),
            )
            .await
    }
    pub async fn update_program(&self, data: Value) -> Result<LoyaltyUpdateProgram> {
        let url = render_url(
            "loyalty/program",
            &[
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_collectPointsAdd__",
                    value_string(
                        &(data.clone())
                            .get("collectPointsAdd")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"settings\":\"__a0_settings__\",\"collectPointsAdd\":\"__a0_collectPointsAdd__\"}").unwrap_or(Value::Null), &[("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a0_collectPointsAdd__", (data.clone()).get("collectPointsAdd").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_promotion(&self, id: Value, data: Value) -> Result<LoyaltyPromotion> {
        let url = render_url(
            "loyalty/promotions/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_startsAt__",
                    value_string(
                        &(data.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_endsAt__",
                    value_string(&(data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"value\":\"__a1_value__\",\"startsAt\":\"__a1_startsAt__\",\"endsAt\":\"__a1_endsAt__\",\"active\":\"__a1_active__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null)), ("__a1_startsAt__", (data.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a1_endsAt__", (data.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_reward(&self, id: Value, data: Value) -> Result<LoyaltyReward> {
        let url = render_url(
            "loyalty/rewards/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_pointsCost__",
                    value_string(
                        &(data.clone())
                            .get("pointsCost")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_config__",
                    value_string(&(data.clone()).get("config").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_sortOrder__",
                    value_string(
                        &(data.clone())
                            .get("sortOrder")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"type\":\"__a1_type__\",\"name\":\"__a1_name__\",\"pointsCost\":\"__a1_pointsCost__\",\"config\":\"__a1_config__\",\"sortOrder\":\"__a1_sortOrder__\"}").unwrap_or(Value::Null), &[("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_pointsCost__", (data.clone()).get("pointsCost").cloned().unwrap_or(Value::Null)), ("__a1_config__", (data.clone()).get("config").cloned().unwrap_or(Value::Null)), ("__a1_sortOrder__", (data.clone()).get("sortOrder").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_tier(&self, id: Value, data: Value) -> Result<LoyaltyTier> {
        let url = render_url(
            "loyalty/tiers/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_minPoints__",
                    value_string(
                        &(data.clone())
                            .get("minPoints")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_pointsMultiplier__",
                    value_string(
                        &(data.clone())
                            .get("pointsMultiplier")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_color__",
                    value_string(&(data.clone()).get("color").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_benefits__",
                    value_string(
                        &(data.clone())
                            .get("benefits")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_label__",
                    value_string(&(data.clone()).get("label").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"minPoints\":\"__a1_minPoints__\",\"pointsMultiplier\":\"__a1_pointsMultiplier__\",\"color\":\"__a1_color__\",\"benefits\":\"__a1_benefits__\",\"label\":\"__a1_label__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_minPoints__", (data.clone()).get("minPoints").cloned().unwrap_or(Value::Null)), ("__a1_pointsMultiplier__", (data.clone()).get("pointsMultiplier").cloned().unwrap_or(Value::Null)), ("__a1_color__", (data.clone()).get("color").cloned().unwrap_or(Value::Null)), ("__a1_benefits__", (data.clone()).get("benefits").cloned().unwrap_or(Value::Null)), ("__a1_label__", (data.clone()).get("label").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct McpResource(pub Resource);

impl McpResource {
    pub async fn list_tool_calls(
        &self,
        agent: Value,
        page: Option<Value>,
        integration: Option<Value>,
    ) -> Result<Vec<McpToolCall>> {
        let url = render_url(
            "mcp/tool-calls?agent=__a0__&page=__a1__&integration=__a2__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a2__",
                    value_string(&(integration.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct MediaResource(pub Resource);

impl MediaResource {
    pub async fn delete(&self, team: Value, media_id: Value) -> Result<()> {
        let url = render_url(
            "media/__a1__",
            &[("__a1__", value_string(&(media_id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, team: Value, media_id: Value) -> Result<Media> {
        let url = render_url(
            "media/__a1__",
            &[("__a1__", value_string(&(media_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, team: Value, params: Option<Value>) -> Result<Vec<Media>> {
        let url = render_url(
            "media?page=__a1_page__&mime=__a1_mime__",
            &[
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_mime__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("mime")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_public(&self, params: Option<Value>) -> Result<Vec<Media>> {
        let url = render_url(
            "media/public?tags=__a0_tags__&team=__a0_team__&mime=__a0_mime__",
            &[
                (
                    "__a0_tags__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tags")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_mime__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("mime")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, team: Value, media_id: Value, data: Value) -> Result<Media> {
        let url = render_url(
            "media/__a1__",
            &[
                ("__a1__", value_string(&(media_id.clone()))),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_copyright__",
                    value_string(
                        &(data.clone())
                            .get("copyright")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_aiGenerated__",
                    value_string(
                        &(data.clone())
                            .get("aiGenerated")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a2_name__\",\"copyright\":\"__a2_copyright__\",\"aiGenerated\":\"__a2_aiGenerated__\"}").unwrap_or(Value::Null), &[("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_copyright__", (data.clone()).get("copyright").cloned().unwrap_or(Value::Null)), ("__a2_aiGenerated__", (data.clone()).get("aiGenerated").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_tags(&self, team: Value, media_id: Value, tags: Value) -> Result<Media> {
        let url = render_url(
            "media/__a1__/tags",
            &[
                ("__a1__", value_string(&(media_id.clone()))),
                ("__a2__", value_string(&(tags.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"tags\":[\"__a2__\"]}").unwrap_or(Value::Null),
                    &[("__a2__", (tags.clone()))],
                )),
            )
            .await
    }
    pub async fn upload(&self, data: Value) -> Result<Media> {
        let url = "media";
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct MeetingsResource(pub Resource);

impl MeetingsResource {
    pub async fn cancel(&self, code: Value, options: Option<Value>) -> Result<Meeting> {
        let url = render_url(
            "meetings/cancel/__a0__",
            &[
                ("__a0__", value_string(&(code.clone()))),
                (
                    "__a1_reason__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"reason\":\"__a1_reason__\"}").unwrap_or(Value::Null),
                    &[(
                        "__a1_reason__",
                        (options.clone().unwrap_or(Value::Null))
                            .get("reason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn finalize(&self, id: Value, notify: Value) -> Result<Meeting> {
        let url = render_url(
            "meetings/__a0__/finalize",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(notify.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"notify\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (notify.clone()))],
                )),
            )
            .await
    }
    pub async fn get(&self, id: Value) -> Result<Meeting> {
        let url = render_url(
            "meetings/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_summary(&self, id: Value) -> Result<MeetingSummary> {
        let url = render_url(
            "meetings/__a0__/summary",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn join(&self, code: Value) -> Result<MeetingJoinInfo> {
        let url = render_url(
            "meetings/join/__a0__",
            &[("__a0__", value_string(&(code.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_calendar(&self, from: Value, to: Value) -> Result<Vec<Meeting>> {
        let url = render_url(
            "teams/demo/meetings/calendar?from=__a0__&to=__a1__",
            &[
                ("__a0__", value_string(&(from.clone()))),
                ("__a1__", value_string(&(to.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_upcoming(&self) -> Result<Vec<Meeting>> {
        let url = "teams/demo/meetings/upcoming";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn reschedule(&self, code: Value, data: Value) -> Result<MeetingJoinInfo> {
        let url = render_url(
            "meetings/reschedule/__a0__",
            &[
                ("__a0__", value_string(&(code.clone()))),
                (
                    "__a1_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_note__",
                    value_string(&(data.clone()).get("note").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"scheduledAt\":\"__a1_scheduledAt__\",\"timezone\":\"__a1_timezone__\",\"note\":\"__a1_note__\"}").unwrap_or(Value::Null), &[("__a1_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a1_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a1_note__", (data.clone()).get("note").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn share(&self, id: Value, recipients: Value) -> Result<()> {
        let url = render_url(
            "meetings/__a0__/share",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(recipients.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"recipients\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (recipients.clone()))],
                )),
            )
            .await
    }
    pub async fn update(
        &self,
        id: Value,
        name: Value,
        notify: Option<Value>,
        speakers: Option<Value>,
    ) -> Result<Meeting> {
        let url = render_url(
            "meetings/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                (
                    "__a2__",
                    value_string(&(notify.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3__",
                    value_string(&(speakers.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1__\",\"notify\":\"__a2__\",\"speakers\":[\"__a3__\"]}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (name.clone())),
                        ("__a2__", (notify.clone().unwrap_or(Value::Null))),
                        ("__a3__", (speakers.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct MemoriesResource(pub Resource);

impl MemoriesResource {
    pub async fn add(&self, payload: Value) -> Result<Memory> {
        let url = render_url(
            "agents/__a0_agentId__/memories",
            &[
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(payload.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(payload.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agentId\":\"__a0_agentId__\",\"content\":\"__a0_content__\",\"contactId\":\"__a0_contactId__\"}").unwrap_or(Value::Null), &[("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_content__", (payload.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_contactId__", (payload.clone()).get("contactId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "memories/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Memory>> {
        let url = render_url(
            "memories?search=__a0_search__&contactId=__a0_contactId__",
            &[
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_contactId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Memory> {
        let url = render_url(
            "memories/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_content__",
                    value_string(
                        &(data.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1_name__\",\"content\":\"__a1_content__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_name__",
                            (data.clone()).get("name").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_content__",
                            (data.clone())
                                .get("content")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct MessagesResource(pub Resource);

impl MessagesResource {
    pub async fn delete(&self, message_id: Value) -> Result<()> {
        let url = render_url(
            "messages/__a0__",
            &[("__a0__", value_string(&(message_id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn generate_audio(&self, message_id: Value) -> Result<MessagesGenerateAudio> {
        let url = render_url(
            "messages/__a0__/audio",
            &[("__a0__", value_string(&(message_id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn list(
        &self,
        team: Value,
        room: Value,
        page: Option<Value>,
        per_page: Option<Value>,
    ) -> Result<Vec<Message>> {
        let url = render_url(
            "messages?team=__a0__&room=__a1__&page=__a2__&perPage=__a3__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(room.clone()))),
                (
                    "__a2__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3__",
                    value_string(&(per_page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pending_approvals(&self, teams: Value) -> Result<Vec<PendingApprovalMessage>> {
        let url = render_url(
            "messages/pending-approvals?teams%5B%5D=__a0__",
            &[("__a0__", value_string(&(teams.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pending_media_imports(&self, teams: Value) -> Result<Vec<PendingMediaImport>> {
        let url = render_url(
            "media-imports/pending?teams%5B%5D=__a0__",
            &[("__a0__", value_string(&(teams.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn search(&self, team: Value, search: Value) -> Result<Vec<Message>> {
        let url = render_url(
            "messages/search?search=__a1__",
            &[("__a1__", value_string(&(search.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn store_feedback(
        &self,
        agent: Value,
        message: Value,
        positive: Value,
        inquiry: Value,
    ) -> Result<()> {
        let url = render_url(
            "feedback",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(message.clone()))),
                ("__a2__", value_string(&(positive.clone()))),
                (
                    "__a3_id__",
                    value_string(&(inquiry.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_empty("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"message\":\"__a1__\",\"positive\":\"__a2__\",\"inquiry\":\"__a3_id__\"}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1__", (message.clone())), ("__a2__", (positive.clone())), ("__a3_id__", (inquiry.clone()).get("id").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn toggle_reaction(
        &self,
        message_id: Value,
        emoji: Value,
    ) -> Result<MessagesToggleReaction> {
        let url = render_url(
            "messages/__a0__/reactions",
            &[
                ("__a0__", value_string(&(message_id.clone()))),
                ("__a1__", value_string(&(emoji.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"emoji\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (emoji.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct MetricsResource(pub Resource);

impl MetricsResource {
    pub async fn query(&self, params: Value) -> Result<MetricsResult> {
        let url = render_url(
            "metrics?source=__a0_source__&resource=__a0_resource__&from=__a0_from__&to=__a0_to__",
            &[
                (
                    "__a0_source__",
                    value_string(
                        &(params.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_resource__",
                    value_string(
                        &(params.clone())
                            .get("resource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_from__",
                    value_string(&(params.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_to__",
                    value_string(&(params.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct MissionsResource(pub Resource);

impl MissionsResource {
    pub async fn cancel(&self, mission_id: Value) -> Result<Mission> {
        let url = render_url(
            "missions/__a0__",
            &[("__a0__", value_string(&(mission_id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn create(&self, agent: Value, data: Value) -> Result<Mission> {
        let url = render_url(
            "missions",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_priority__",
                    value_string(
                        &(data.clone())
                            .get("priority")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"title\":\"__a1_title__\",\"description\":\"__a1_description__\",\"priority\":\"__a1_priority__\"}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_priority__", (data.clone()).get("priority").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get(&self, mission_id: Value) -> Result<Mission> {
        let url = render_url(
            "missions/__a0__",
            &[("__a0__", value_string(&(mission_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, agent: Value, page: Option<Value>) -> Result<Vec<Mission>> {
        let url = render_url(
            "missions?agent=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pause(&self, mission_id: Value) -> Result<Mission> {
        let url = render_url(
            "missions/__a0__",
            &[("__a0__", value_string(&(mission_id.clone())))],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"paused\"}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn resume(&self, mission_id: Value) -> Result<Mission> {
        let url = render_url(
            "missions/__a0__",
            &[("__a0__", value_string(&(mission_id.clone())))],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"status\":\"active\"}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct NotificationsResource(pub Resource);

impl NotificationsResource {
    pub async fn get_agent_settings(&self) -> Result<NotificationsGetAgentSettings> {
        let url = "notifications/settings/agents";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_dismissed_push_keys(&self) -> Result<NotificationsGetDismissedPushKeys> {
        let url = "notifications/dismissed-push-keys";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_settings(&self) -> Result<Vec<NotificationSetting>> {
        let url = "notifications/settings";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_unread(&self) -> Result<Vec<Notification>> {
        let url = "notifications?unread";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, page: Option<Value>) -> Result<Vec<Notification>> {
        let url = render_url(
            "notifications?page=__a0__",
            &[(
                "__a0__",
                value_string(&(page.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn toggle_agent(&self, agent_uuid: Value) -> Result<NotificationsToggleAgent> {
        let url = render_url(
            "notifications/settings/agents",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agent\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (agent_uuid.clone()))],
                )),
            )
            .await
    }
    pub async fn update_settings(
        &self,
        notification_type: Value,
        channel: Value,
    ) -> Result<Vec<NotificationSetting>> {
        let url = render_url(
            "notifications/settings",
            &[
                ("__a0__", value_string(&(notification_type.clone()))),
                (
                    "__a1_uuid__",
                    value_string(
                        &(channel.clone())
                            .get("uuid")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(
                        &(channel.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_avatar__",
                    value_string(
                        &(channel.clone())
                            .get("avatar")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"ntype\":\"__a0__\",\"nchannel\":{\"uuid\":\"__a1_uuid__\",\"name\":\"__a1_name__\",\"avatar\":\"__a1_avatar__\"}}").unwrap_or(Value::Null), &[("__a0__", (notification_type.clone())), ("__a1_uuid__", (channel.clone()).get("uuid").cloned().unwrap_or(Value::Null)), ("__a1_name__", (channel.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_avatar__", (channel.clone()).get("avatar").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct OfficeResource(pub Resource);

impl OfficeResource {
    pub async fn get_snapshot(&self, team: Value) -> Result<OfficeSnapshot> {
        let url = render_url(
            "teams/__a0__/office",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct OrdersResource(pub Resource);

impl OrdersResource {
    pub async fn approve(&self, id: Value, items: Option<Value>) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/approve",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(items.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"items\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (items.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
    pub async fn cancel(&self, id: Value, access_token: Option<Value>) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/cancel",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn convert_to_order(&self, id: Value) -> Result<Order> {
        let url = render_url("orders/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"type\":\"order\"}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn create(&self, data: Value) -> Result<Order> {
        let url = render_url(
            "orders",
            &[
                (
                    "__a0_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_invoiceContactId__",
                    value_string(
                        &(data.clone())
                            .get("invoiceContactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_notes__",
                    value_string(&(data.clone()).get("notes").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_fresh__",
                    value_string(&(data.clone()).get("fresh").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_source__",
                    value_string(&(data.clone()).get("source").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_context__",
                    value_string(
                        &(data.clone())
                            .get("context")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_linkVariationId__",
                    value_string(
                        &(data.clone())
                            .get("linkVariationId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_priceMode__",
                    value_string(
                        &(data.clone())
                            .get("priceMode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_sendConfirmation__",
                    value_string(
                        &(data.clone())
                            .get("sendConfirmation")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_invoiceDate__",
                    value_string(
                        &(data.clone())
                            .get("invoiceDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_serviceDate__",
                    value_string(
                        &(data.clone())
                            .get("serviceDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_items__",
                    value_string(&(data.clone()).get("items").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_quantity__",
                    value_string(
                        &(data.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_unitPrice__",
                    value_string(
                        &(data.clone())
                            .get("unitPrice")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_taxClassId__",
                    value_string(
                        &(data.clone())
                            .get("taxClassId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_configuration__",
                    value_string(
                        &(data.clone())
                            .get("configuration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_fulfillmentMethod__",
                    value_string(
                        &(data.clone())
                            .get("fulfillmentMethod")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_snapshotId__",
                    value_string(
                        &(data.clone())
                            .get("snapshotId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_snapshotAccessToken__",
                    value_string(
                        &(data.clone())
                            .get("snapshotAccessToken")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_billingAddressId__",
                    value_string(
                        &(data.clone())
                            .get("billingAddressId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_shippingAddressId__",
                    value_string(
                        &(data.clone())
                            .get("shippingAddressId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_billingAddress__",
                    value_string(
                        &(data.clone())
                            .get("billingAddress")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_shippingAddress__",
                    value_string(
                        &(data.clone())
                            .get("shippingAddress")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_shippingRateId__",
                    value_string(
                        &(data.clone())
                            .get("shippingRateId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_fulfillmentLocationId__",
                    value_string(
                        &(data.clone())
                            .get("fulfillmentLocationId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_idempotencyKey__",
                    value_string(
                        &(data.clone())
                            .get("idempotencyKey")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_guest__",
                    value_string(&(data.clone()).get("guest").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_phone__",
                    value_string(&(data.clone()).get("phone").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(data.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_serviceSlug__",
                    value_string(
                        &(data.clone())
                            .get("serviceSlug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_couponCode__",
                    value_string(
                        &(data.clone())
                            .get("couponCode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"contactId\":\"__a0_contactId__\",\"invoiceContactId\":\"__a0_invoiceContactId__\",\"notes\":\"__a0_notes__\",\"team\":\"__a0_team__\",\"fresh\":\"__a0_fresh__\",\"source\":\"__a0_source__\",\"context\":\"__a0_context__\",\"linkVariationId\":\"__a0_linkVariationId__\",\"priceMode\":\"__a0_priceMode__\",\"type\":\"__a0_type__\",\"sendConfirmation\":\"__a0_sendConfirmation__\",\"invoiceDate\":\"__a0_invoiceDate__\",\"serviceDate\":\"__a0_serviceDate__\",\"items\":\"__a0_items__\",\"id\":\"__a0_id__\",\"quantity\":\"__a0_quantity__\",\"name\":\"__a0_name__\",\"unitPrice\":\"__a0_unitPrice__\",\"taxClassId\":\"__a0_taxClassId__\",\"configuration\":\"__a0_configuration__\",\"fulfillmentMethod\":\"__a0_fulfillmentMethod__\",\"snapshotId\":\"__a0_snapshotId__\",\"snapshotAccessToken\":\"__a0_snapshotAccessToken__\",\"billingAddressId\":\"__a0_billingAddressId__\",\"shippingAddressId\":\"__a0_shippingAddressId__\",\"billingAddress\":\"__a0_billingAddress__\",\"shippingAddress\":\"__a0_shippingAddress__\",\"shippingRateId\":\"__a0_shippingRateId__\",\"fulfillmentLocationId\":\"__a0_fulfillmentLocationId__\",\"idempotencyKey\":\"__a0_idempotencyKey__\",\"guest\":\"__a0_guest__\",\"email\":\"__a0_email__\",\"phone\":\"__a0_phone__\",\"scheduledAt\":\"__a0_scheduledAt__\",\"serviceSlug\":\"__a0_serviceSlug__\",\"couponCode\":\"__a0_couponCode__\"}").unwrap_or(Value::Null), &[("__a0_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_invoiceContactId__", (data.clone()).get("invoiceContactId").cloned().unwrap_or(Value::Null)), ("__a0_notes__", (data.clone()).get("notes").cloned().unwrap_or(Value::Null)), ("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_fresh__", (data.clone()).get("fresh").cloned().unwrap_or(Value::Null)), ("__a0_source__", (data.clone()).get("source").cloned().unwrap_or(Value::Null)), ("__a0_context__", (data.clone()).get("context").cloned().unwrap_or(Value::Null)), ("__a0_linkVariationId__", (data.clone()).get("linkVariationId").cloned().unwrap_or(Value::Null)), ("__a0_priceMode__", (data.clone()).get("priceMode").cloned().unwrap_or(Value::Null)), ("__a0_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_sendConfirmation__", (data.clone()).get("sendConfirmation").cloned().unwrap_or(Value::Null)), ("__a0_invoiceDate__", (data.clone()).get("invoiceDate").cloned().unwrap_or(Value::Null)), ("__a0_serviceDate__", (data.clone()).get("serviceDate").cloned().unwrap_or(Value::Null)), ("__a0_items__", (data.clone()).get("items").cloned().unwrap_or(Value::Null)), ("__a0_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a0_quantity__", (data.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_unitPrice__", (data.clone()).get("unitPrice").cloned().unwrap_or(Value::Null)), ("__a0_taxClassId__", (data.clone()).get("taxClassId").cloned().unwrap_or(Value::Null)), ("__a0_configuration__", (data.clone()).get("configuration").cloned().unwrap_or(Value::Null)), ("__a0_fulfillmentMethod__", (data.clone()).get("fulfillmentMethod").cloned().unwrap_or(Value::Null)), ("__a0_snapshotId__", (data.clone()).get("snapshotId").cloned().unwrap_or(Value::Null)), ("__a0_snapshotAccessToken__", (data.clone()).get("snapshotAccessToken").cloned().unwrap_or(Value::Null)), ("__a0_billingAddressId__", (data.clone()).get("billingAddressId").cloned().unwrap_or(Value::Null)), ("__a0_shippingAddressId__", (data.clone()).get("shippingAddressId").cloned().unwrap_or(Value::Null)), ("__a0_billingAddress__", (data.clone()).get("billingAddress").cloned().unwrap_or(Value::Null)), ("__a0_shippingAddress__", (data.clone()).get("shippingAddress").cloned().unwrap_or(Value::Null)), ("__a0_shippingRateId__", (data.clone()).get("shippingRateId").cloned().unwrap_or(Value::Null)), ("__a0_fulfillmentLocationId__", (data.clone()).get("fulfillmentLocationId").cloned().unwrap_or(Value::Null)), ("__a0_idempotencyKey__", (data.clone()).get("idempotencyKey").cloned().unwrap_or(Value::Null)), ("__a0_guest__", (data.clone()).get("guest").cloned().unwrap_or(Value::Null)), ("__a0_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a0_phone__", (data.clone()).get("phone").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (data.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a0_serviceSlug__", (data.clone()).get("serviceSlug").cloned().unwrap_or(Value::Null)), ("__a0_couponCode__", (data.clone()).get("couponCode").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("orders/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value, access_token: Option<Value>) -> Result<Order> {
        let url = render_url("orders/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, filters: Option<Value>) -> Result<Vec<Order>> {
        let filters = filters.unwrap_or(Value::Null);
        let scope = filters
            .get("scope")
            .and_then(Value::as_str)
            .unwrap_or("mine");
        let page = filters.get("page").cloned().unwrap_or(json!(1));
        let per_page = filters.get("perPage").cloned().unwrap_or(json!(10));
        let mut url = format!(
            "orders?scope={}&page={}&perPage={}",
            enc_value(scope),
            enc_value(&value_string(&page)),
            enc_value(&value_string(&per_page))
        );
        for key in ["team", "contactId", "couponId", "search", "approvalState"] {
            if let Some(value) = filters
                .get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            {
                url.push_str(&format!("&{key}={}", enc_value(value)));
            }
        }
        if let Some(values) = filters.get("status").and_then(Value::as_array) {
            let joined = values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(",");
            if !joined.is_empty() {
                url.push_str(&format!("&status={}", enc_value(&joined)));
            }
        }
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn notify(
        &self,
        id: Value,
        r#type: Option<Value>,
        agent_id: Option<Value>,
    ) -> Result<OrdersNotify> {
        let url = render_url(
            "orders/__a0__/notify",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(r#type.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a2__",
                    value_string(&(agent_id.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"type\":\"__a1__\",\"agentId\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (r#type.clone().unwrap_or(Value::Null))),
                        ("__a2__", (agent_id.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn pay(
        &self,
        id: Value,
        provider: Option<Value>,
        access_token: Option<Value>,
        expected_revision: Option<Value>,
    ) -> Result<OrdersPay> {
        let url = render_url(
            "orders/__a0__/pay",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(provider.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3__",
                    value_string(&(expected_revision.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"provider\":\"__a1__\",\"expectedRevision\":\"__a3__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (provider.clone().unwrap_or(Value::Null))),
                        ("__a3__", (expected_revision.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn preview_approval(&self, id: Value, items: Value) -> Result<OrdersPreviewApproval> {
        let url = render_url(
            "orders/__a0__/approval-preview",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(items.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"items\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (items.clone()))],
                )),
            )
            .await
    }
    pub async fn reorder(&self, id: Value, access_token: Option<Value>) -> Result<OrdersReorder> {
        let url = render_url(
            "orders/__a0__/reorder",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn trigger_payment_milestone(
        &self,
        order_id: Value,
        payment_milestone: Value,
    ) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/payment-milestones/__a1__/trigger",
            &[
                ("__a0__", value_string(&(order_id.clone()))),
                ("__a1__", value_string(&(payment_milestone.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update_payment_schedule(
        &self,
        order_id: Value,
        payment_milestones: Value,
    ) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/payment-milestones",
            &[("__a0__", value_string(&(order_id.clone())))],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"paymentMilestones\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a1__", payment_milestones.clone())],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Order> {
        let url = render_url(
            "orders/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_serviceDate__",
                    value_string(
                        &(data.clone())
                            .get("serviceDate")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_invoiceContactId__",
                    value_string(
                        &(data.clone())
                            .get("invoiceContactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_priceMode__",
                    value_string(
                        &(data.clone())
                            .get("priceMode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_cancelReason__",
                    value_string(
                        &(data.clone())
                            .get("cancelReason")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"status\":\"__a1_status__\",\"date\":\"__a1_date__\",\"serviceDate\":\"__a1_serviceDate__\",\"type\":\"__a1_type__\",\"invoiceContactId\":\"__a1_invoiceContactId__\",\"priceMode\":\"__a1_priceMode__\",\"cancelReason\":\"__a1_cancelReason__\"}").unwrap_or(Value::Null), &[("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a1_serviceDate__", (data.clone()).get("serviceDate").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_invoiceContactId__", (data.clone()).get("invoiceContactId").cloned().unwrap_or(Value::Null)), ("__a1_priceMode__", (data.clone()).get("priceMode").cloned().unwrap_or(Value::Null)), ("__a1_cancelReason__", (data.clone()).get("cancelReason").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_items(
        &self,
        id: Value,
        items: Value,
        access_token: Option<Value>,
    ) -> Result<Order> {
        let url = render_url(
            "orders/__a0__/items",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(items.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"items\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (items.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct PersonaResource(pub Resource);

impl PersonaResource {
    pub async fn dismiss(&self, question_key: Value) -> Result<()> {
        let url = render_url(
            "persona/dismiss",
            &[("__a0__", value_string(&(question_key.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"questionKey\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (question_key.clone()))],
                )),
            )
            .await
    }
    pub async fn record_answer(&self, question_key: Value, answer: Value) -> Result<()> {
        let url = render_url(
            "persona/answer",
            &[
                ("__a0__", value_string(&(question_key.clone()))),
                ("__a1__", value_string(&(answer.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"questionKey\":\"__a0__\",\"answer\":[\"__a1__\"]}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (question_key.clone())),
                        ("__a1__", (answer.clone())),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct PlacesResource(pub Resource);

impl PlacesResource {
    pub async fn create(&self, data: Value) -> Result<Place> {
        let url = render_url(
            "places",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_tagline__",
                    value_string(
                        &(data.clone())
                            .get("tagline")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_lat__",
                    value_string(&(data.clone()).get("lat").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_lng__",
                    value_string(&(data.clone()).get("lng").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_altitudeM__",
                    value_string(
                        &(data.clone())
                            .get("altitudeM")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_address__",
                    value_string(
                        &(data.clone())
                            .get("address")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_postalCode__",
                    value_string(
                        &(data.clone())
                            .get("postalCode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_city__",
                    value_string(&(data.clone()).get("city").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_country__",
                    value_string(
                        &(data.clone())
                            .get("country")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_timezone__",
                    value_string(
                        &(data.clone())
                            .get("timezone")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_category__",
                    value_string(
                        &(data.clone())
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_website__",
                    value_string(
                        &(data.clone())
                            .get("website")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_phone__",
                    value_string(&(data.clone()).get("phone").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_openingHours__",
                    value_string(
                        &(data.clone())
                            .get("openingHours")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_bookable__",
                    value_string(
                        &(data.clone())
                            .get("bookable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_currency__",
                    value_string(
                        &(data.clone())
                            .get("currency")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_publishedAt__",
                    value_string(
                        &(data.clone())
                            .get("publishedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_cover__",
                    value_string(&(data.clone()).get("cover").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_gallery__",
                    value_string(
                        &(data.clone())
                            .get("gallery")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_audio__",
                    value_string(&(data.clone()).get("audio").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_models__",
                    value_string(&(data.clone()).get("models").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"slug\":\"__a0_slug__\",\"name\":\"__a0_name__\",\"tagline\":\"__a0_tagline__\",\"description\":\"__a0_description__\",\"lat\":\"__a0_lat__\",\"lng\":\"__a0_lng__\",\"altitudeM\":\"__a0_altitudeM__\",\"address\":\"__a0_address__\",\"postalCode\":\"__a0_postalCode__\",\"city\":\"__a0_city__\",\"country\":\"__a0_country__\",\"timezone\":\"__a0_timezone__\",\"category\":\"__a0_category__\",\"tags\":\"__a0_tags__\",\"website\":\"__a0_website__\",\"phone\":\"__a0_phone__\",\"openingHours\":\"__a0_openingHours__\",\"meta\":\"__a0_meta__\",\"active\":\"__a0_active__\",\"bookable\":\"__a0_bookable__\",\"currency\":\"__a0_currency__\",\"public\":\"__a0_public__\",\"publishedAt\":\"__a0_publishedAt__\",\"cover\":\"__a0_cover__\",\"gallery\":\"__a0_gallery__\",\"audio\":\"__a0_audio__\",\"models\":\"__a0_models__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_tagline__", (data.clone()).get("tagline").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_lat__", (data.clone()).get("lat").cloned().unwrap_or(Value::Null)), ("__a0_lng__", (data.clone()).get("lng").cloned().unwrap_or(Value::Null)), ("__a0_altitudeM__", (data.clone()).get("altitudeM").cloned().unwrap_or(Value::Null)), ("__a0_address__", (data.clone()).get("address").cloned().unwrap_or(Value::Null)), ("__a0_postalCode__", (data.clone()).get("postalCode").cloned().unwrap_or(Value::Null)), ("__a0_city__", (data.clone()).get("city").cloned().unwrap_or(Value::Null)), ("__a0_country__", (data.clone()).get("country").cloned().unwrap_or(Value::Null)), ("__a0_timezone__", (data.clone()).get("timezone").cloned().unwrap_or(Value::Null)), ("__a0_category__", (data.clone()).get("category").cloned().unwrap_or(Value::Null)), ("__a0_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a0_website__", (data.clone()).get("website").cloned().unwrap_or(Value::Null)), ("__a0_phone__", (data.clone()).get("phone").cloned().unwrap_or(Value::Null)), ("__a0_openingHours__", (data.clone()).get("openingHours").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a0_bookable__", (data.clone()).get("bookable").cloned().unwrap_or(Value::Null)), ("__a0_currency__", (data.clone()).get("currency").cloned().unwrap_or(Value::Null)), ("__a0_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a0_publishedAt__", (data.clone()).get("publishedAt").cloned().unwrap_or(Value::Null)), ("__a0_cover__", (data.clone()).get("cover").cloned().unwrap_or(Value::Null)), ("__a0_gallery__", (data.clone()).get("gallery").cloned().unwrap_or(Value::Null)), ("__a0_audio__", (data.clone()).get("audio").cloned().unwrap_or(Value::Null)), ("__a0_models__", (data.clone()).get("models").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("places/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn discover(&self, params: Option<Value>) -> Result<Vec<DiscoverPlace>> {
        let url = render_url(
            "discover/places?city=__a0_city__&category=__a0_category__&cuisine=__a0_cuisine__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            &[
                (
                    "__a0_city__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("city")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_category__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("category")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_cuisine__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("cuisine")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tag__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tag")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, slug: Value, params: Option<Value>) -> Result<Place> {
        let url = render_url(
            "places/__a0__?team=__a1_team__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn import(&self, data: Value) -> Result<Place> {
        let url = render_url(
            "places/import",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_provider__",
                    value_string(
                        &(data.clone())
                            .get("provider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_sourceId__",
                    value_string(
                        &(data.clone())
                            .get("sourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"provider\":\"__a0_provider__\",\"sourceId\":\"__a0_sourceId__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_provider__", (data.clone()).get("provider").cloned().unwrap_or(Value::Null)), ("__a0_sourceId__", (data.clone()).get("sourceId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Place>> {
        let url = render_url(
            "places?team=__a0_team__&city=__a0_city__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_city__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("city")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tag__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tag")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn providers(&self) -> Result<Vec<PlaceProvider>> {
        let url = "places/providers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn search(&self, params: Value) -> Result<Vec<PlaceProviderSearchResult>> {
        let url = render_url(
            "places/search?team=__a0_team__&provider=__a0_provider__&query=__a0_query__&language=__a0_language__&region=__a0_region__&limit=__a0_limit__",
            &[
                (
                    "__a0_team__",
                    value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_provider__",
                    value_string(
                        &(params.clone())
                            .get("provider")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_query__",
                    value_string(
                        &(params.clone())
                            .get("query")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_language__",
                    value_string(
                        &(params.clone())
                            .get("language")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_region__",
                    value_string(
                        &(params.clone())
                            .get("region")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone())
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Place> {
        let url = render_url(
            "places/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1_id__\",\"name\":\"__a1_name__\",\"slug\":\"__a1_slug__\",\"email\":\"__a1_email__\",\"page\":\"__a1_page__\",\"perPage\":\"__a1_perPage__\",\"search\":\"__a1_search__\",\"type\":\"__a1_type__\",\"status\":\"__a1_status__\",\"from\":\"__a1_from__\",\"to\":\"__a1_to__\",\"date\":\"__a1_date__\",\"limit\":\"__a1_limit__\",\"team\":\"__a1_team__\",\"userId\":\"__a1_userId__\",\"agentId\":\"__a1_agentId__\",\"value\":\"__a1_value__\"}").unwrap_or(Value::Null), &[("__a1_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a1_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a1_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a1_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a1_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a1_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a1_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct WarpsResource(pub Resource);

impl WarpsResource {
    pub async fn clear_execution(&self, identifier: Value, execution_id: Value) -> Result<()> {
        let url = render_url(
            "warps/__a0__/executions/__a1__",
            &[
                ("__a0__", value_string(&(identifier.clone()))),
                ("__a1__", value_string(&(execution_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn clear_executions(&self, identifier: Value) -> Result<()> {
        let url = render_url(
            "warps/__a0__/executions",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn create(&self, data: Value) -> Result<BackendWarpCreateResponse> {
        let url = render_url(
            "warps",
            &[
                (
                    "__a0_brand__",
                    value_string(&(data.clone()).get("brand").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_definition__",
                    value_string(
                        &(data.clone())
                            .get("definition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_extras__",
                    value_string(&(data.clone()).get("extras").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_notify__",
                    value_string(&(data.clone()).get("notify").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_form__",
                    value_string(&(data.clone()).get("form").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_store__",
                    value_string(&(data.clone()).get("store").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_agent__",
                    value_string(&(data.clone()).get("agent").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_optIn__",
                    value_string(&(data.clone()).get("optIn").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"brand\":\"__a0_brand__\",\"definition\":\"__a0_definition__\",\"title\":\"__a0_title__\",\"description\":\"__a0_description__\",\"extras\":\"__a0_extras__\",\"notify\":\"__a0_notify__\",\"public\":\"__a0_public__\",\"form\":\"__a0_form__\",\"store\":\"__a0_store__\",\"agent\":\"__a0_agent__\",\"optIn\":\"__a0_optIn__\"}").unwrap_or(Value::Null), &[("__a0_brand__", (data.clone()).get("brand").cloned().unwrap_or(Value::Null)), ("__a0_definition__", (data.clone()).get("definition").cloned().unwrap_or(Value::Null)), ("__a0_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_extras__", (data.clone()).get("extras").cloned().unwrap_or(Value::Null)), ("__a0_notify__", (data.clone()).get("notify").cloned().unwrap_or(Value::Null)), ("__a0_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a0_form__", (data.clone()).get("form").cloned().unwrap_or(Value::Null)), ("__a0_store__", (data.clone()).get("store").cloned().unwrap_or(Value::Null)), ("__a0_agent__", (data.clone()).get("agent").cloned().unwrap_or(Value::Null)), ("__a0_optIn__", (data.clone()).get("optIn").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_brand_warp(
        &self,
        team_slug: Value,
        brand_slug: Value,
        data: Value,
    ) -> Result<WarpBackend> {
        let url = render_url(
            "teams/__a0__/brands/__a1__/warps",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_definition__",
                    value_string(
                        &(data.clone())
                            .get("definition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_extras__",
                    value_string(&(data.clone()).get("extras").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_agent__",
                    value_string(&(data.clone()).get("agent").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_form__",
                    value_string(&(data.clone()).get("form").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_store__",
                    value_string(&(data.clone()).get("store").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a2_name__\",\"title\":\"__a2_title__\",\"description\":\"__a2_description__\",\"definition\":\"__a2_definition__\",\"extras\":\"__a2_extras__\",\"agent\":\"__a2_agent__\",\"form\":\"__a2_form__\",\"store\":\"__a2_store__\"}").unwrap_or(Value::Null), &[("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a2_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a2_definition__", (data.clone()).get("definition").cloned().unwrap_or(Value::Null)), ("__a2_extras__", (data.clone()).get("extras").cloned().unwrap_or(Value::Null)), ("__a2_agent__", (data.clone()).get("agent").cloned().unwrap_or(Value::Null)), ("__a2_form__", (data.clone()).get("form").cloned().unwrap_or(Value::Null)), ("__a2_store__", (data.clone()).get("store").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_team_brand(&self, team_slug: Value, data: Value) -> Result<BrandBackend> {
        let url = render_url(
            "teams/__a0__/brands",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_source__",
                    value_string(&(data.clone()).get("source").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"description\":\"__a1_description__\",\"public\":\"__a1_public__\",\"source\":\"__a1_source__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_source__", (data.clone()).get("source").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete_brand_warp(
        &self,
        team_slug: Value,
        brand_slug: Value,
        warp_hash: Value,
    ) -> Result<()> {
        let url = render_url(
            "teams/__a0__/brands/__a1__/warps/__a2__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
                ("__a2__", value_string(&(warp_hash.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_team_brand(&self, team_slug: Value, brand_slug: Value) -> Result<()> {
        let url = render_url(
            "teams/__a0__/brands/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn destroy(&self, identifier: Value) -> Result<()> {
        let url = render_url(
            "warps/__a0__",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn ensure_link(&self, identifier: Value) -> Result<Link> {
        let url = render_url(
            "warps/__a0__/link",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn execute(
        &self,
        identifier: Value,
        inputs: Value,
        room: Option<Value>,
        context: Option<Value>,
    ) -> Result<WarpExecutionBackend> {
        let url = render_url(
            "warps/__a0__/execute",
            &[
                ("__a0__", value_string(&(identifier.clone()))),
                ("__a1__", value_string(&(inputs.clone()))),
                (
                    "__a2__",
                    value_string(&(room.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a3_locale__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("locale")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_sourceUrl__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("sourceUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_ipAddress__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("ipAddress")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_userAgent__",
                    value_string(
                        &(context.clone().unwrap_or(Value::Null))
                            .get("userAgent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"inputs\":[\"__a1__\"],\"room\":\"__a2__\",\"context\":{\"locale\":\"__a3_locale__\",\"sourceUrl\":\"__a3_sourceUrl__\",\"ipAddress\":\"__a3_ipAddress__\",\"userAgent\":\"__a3_userAgent__\"}}").unwrap_or(Value::Null), &[("__a1__", (inputs.clone())), ("__a2__", (room.clone().unwrap_or(Value::Null))), ("__a3_locale__", (context.clone().unwrap_or(Value::Null)).get("locale").cloned().unwrap_or(Value::Null)), ("__a3_sourceUrl__", (context.clone().unwrap_or(Value::Null)).get("sourceUrl").cloned().unwrap_or(Value::Null)), ("__a3_ipAddress__", (context.clone().unwrap_or(Value::Null)).get("ipAddress").cloned().unwrap_or(Value::Null)), ("__a3_userAgent__", (context.clone().unwrap_or(Value::Null)).get("userAgent").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn executions(
        &self,
        identifier: Value,
        page: Option<Value>,
        per_page: Option<Value>,
    ) -> Result<Vec<WarpExecutionBackend>> {
        let url = render_url(
            "warps/__a0__/executions?page=__a1__&perPage=__a2__",
            &[
                ("__a0__", value_string(&(identifier.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a2__",
                    value_string(&(per_page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn fetch_source_schema_from_url(&self, arg0: Value) -> Result<JsonValue> {
        let url = render_url(
            "schema/fetch-url",
            &[("__a0__", value_string(&(arg0.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"url\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (arg0.clone()))],
                )),
            )
            .await
    }
    pub async fn get_brand(&self, slug: Value, locale: Value) -> Result<BrandBackend> {
        let url = render_url(
            "brands/__a0__?with=warps,external&locale=__a1__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                ("__a1__", value_string(&(locale.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_team_brand(
        &self,
        team_slug: Value,
        brand_slug: Value,
    ) -> Result<BrandBackend> {
        let url = render_url(
            "teams/__a0__/brands/__a1__?with=warps,external",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn install(&self, identifier: Value) -> Result<WarpsInstall> {
        let url = render_url(
            "warps/__a0__/install",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn join_brand(&self, invite_code: Value, team_slug: Value) -> Result<BrandBackend> {
        let url = render_url(
            "brands/join",
            &[
                ("__a0__", value_string(&(invite_code.clone()))),
                ("__a1__", value_string(&(team_slug.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"invite_code\":\"__a0__\",\"team_slug\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (invite_code.clone())),
                        ("__a1__", (team_slug.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn list(&self, options: Option<Value>) -> Result<Vec<WarpBackend>> {
        let url = render_url(
            "warps?brand=__a0_brand__&creator=__a0_creator__&primaryAddress=__a0_primaryAddress__&status=__a0_status__&form=1&store=1&page=__a0_page__&perPage=__a0_perPage__",
            &[
                (
                    "__a0_brand__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("brand")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_creator__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("creator")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_primaryAddress__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("primaryAddress")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_brands(
        &self,
        locale: Value,
        options: Option<Value>,
    ) -> Result<Vec<BrandBackend>> {
        let url = render_url(
            "brands?locale=__a0__&chain=__a1_chain__",
            &[
                ("__a0__", value_string(&(locale.clone()))),
                (
                    "__a1_chain__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("chain")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_popular_brands(&self, locale: Value) -> Result<Vec<BrandBackend>> {
        let url = render_url(
            "brands/popular?locale=__a0__",
            &[("__a0__", value_string(&(locale.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_team_brands(&self, team_slug: Value) -> Result<Vec<BrandBackend>> {
        let url = render_url(
            "teams/__a0__/brands",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn lookup_brand(&self, hash: Value, locale: Value) -> Result<BrandBackend> {
        let url = render_url(
            "brands/lookup?hash=__a0__&locale=__a1__",
            &[
                ("__a0__", value_string(&(hash.clone()))),
                ("__a1__", value_string(&(locale.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn preview_brand_invite(&self, code: Value) -> Result<WarpsPreviewBrandInvite> {
        let url = render_url(
            "brands/preview?code=__a0__",
            &[("__a0__", value_string(&(code.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn regenerate_brand_invite(
        &self,
        team_slug: Value,
        brand_slug: Value,
    ) -> Result<WarpsRegenerateBrandInvite> {
        let url = render_url(
            "teams/__a0__/brands/__a1__/regenerate-invite",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn results(&self, identifier: Value) -> Result<PublicFormResults> {
        let url = render_url(
            "warps/__a0__/results",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn show(&self, identifier: Value) -> Result<WarpBackend> {
        let url = render_url(
            "warps/__a0__",
            &[("__a0__", value_string(&(identifier.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn sync(&self, tx: Value) -> Result<()> {
        let url = render_url(
            "warps/sync/alias",
            &[("__a0__", value_string(&(tx.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"tx\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (tx.clone()))],
                )),
            )
            .await
    }
    pub async fn update(
        &self,
        identifier: Value,
        data: Value,
    ) -> Result<BackendWarpUpdateResponse> {
        let url = render_url(
            "warps/__a0__",
            &[
                ("__a0__", value_string(&(identifier.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_definition__",
                    value_string(
                        &(data.clone())
                            .get("definition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_extras__",
                    value_string(&(data.clone()).get("extras").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_notify__",
                    value_string(&(data.clone()).get("notify").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_form__",
                    value_string(&(data.clone()).get("form").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_store__",
                    value_string(&(data.clone()).get("store").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agent__",
                    value_string(&(data.clone()).get("agent").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_optIn__",
                    value_string(&(data.clone()).get("optIn").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"title\":\"__a1_title__\",\"description\":\"__a1_description__\",\"definition\":\"__a1_definition__\",\"extras\":\"__a1_extras__\",\"notify\":\"__a1_notify__\",\"form\":\"__a1_form__\",\"store\":\"__a1_store__\",\"agent\":\"__a1_agent__\",\"public\":\"__a1_public__\",\"optIn\":\"__a1_optIn__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_definition__", (data.clone()).get("definition").cloned().unwrap_or(Value::Null)), ("__a1_extras__", (data.clone()).get("extras").cloned().unwrap_or(Value::Null)), ("__a1_notify__", (data.clone()).get("notify").cloned().unwrap_or(Value::Null)), ("__a1_form__", (data.clone()).get("form").cloned().unwrap_or(Value::Null)), ("__a1_store__", (data.clone()).get("store").cloned().unwrap_or(Value::Null)), ("__a1_agent__", (data.clone()).get("agent").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_optIn__", (data.clone()).get("optIn").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_brand_warp(
        &self,
        team_slug: Value,
        brand_slug: Value,
        warp_hash: Value,
        data: Value,
    ) -> Result<WarpBackend> {
        let url = render_url(
            "teams/__a0__/brands/__a1__/warps/__a2__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
                ("__a2__", value_string(&(warp_hash.clone()))),
                (
                    "__a3_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a3_definition__",
                    value_string(
                        &(data.clone())
                            .get("definition")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_extras__",
                    value_string(&(data.clone()).get("extras").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a3_agent__",
                    value_string(&(data.clone()).get("agent").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a3_form__",
                    value_string(&(data.clone()).get("form").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a3_store__",
                    value_string(&(data.clone()).get("store").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a3_name__\",\"definition\":\"__a3_definition__\",\"extras\":\"__a3_extras__\",\"agent\":\"__a3_agent__\",\"form\":\"__a3_form__\",\"store\":\"__a3_store__\"}").unwrap_or(Value::Null), &[("__a3_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a3_definition__", (data.clone()).get("definition").cloned().unwrap_or(Value::Null)), ("__a3_extras__", (data.clone()).get("extras").cloned().unwrap_or(Value::Null)), ("__a3_agent__", (data.clone()).get("agent").cloned().unwrap_or(Value::Null)), ("__a3_form__", (data.clone()).get("form").cloned().unwrap_or(Value::Null)), ("__a3_store__", (data.clone()).get("store").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_team_brand(
        &self,
        team_slug: Value,
        brand_slug: Value,
        data: Value,
    ) -> Result<BrandBackend> {
        let url = render_url(
            "teams/__a0__/brands/__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(brand_slug.clone()))),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_logo__",
                    value_string(&(data.clone()).get("logo").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_source__",
                    value_string(&(data.clone()).get("source").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a2_name__\",\"description\":\"__a2_description__\",\"public\":\"__a2_public__\",\"logo\":\"__a2_logo__\",\"source\":\"__a2_source__\"}").unwrap_or(Value::Null), &[("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a2_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a2_logo__", (data.clone()).get("logo").cloned().unwrap_or(Value::Null)), ("__a2_source__", (data.clone()).get("source").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ProductsResource(pub Resource);

impl ProductsResource {
    pub async fn categories(&self, params: Option<Value>) -> Result<ProductCategories> {
        let url = render_url(
            "products/categories?team=__a0_team__",
            &[(
                "__a0_team__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("team")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, data: Value, team_slug: Option<Value>) -> Result<Product> {
        let url = render_url(
            "products?team=__a1__",
            &[
                (
                    "__a1__",
                    value_string(&(team_slug.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_priceDisplay__",
                    value_string(
                        &(data.clone())
                            .get("priceDisplay")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_unit__",
                    value_string(&(data.clone()).get("unit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_virtual__",
                    value_string(
                        &(data.clone())
                            .get("virtual")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_taxClassId__",
                    value_string(
                        &(data.clone())
                            .get("taxClassId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_stock__",
                    value_string(&(data.clone()).get("stock").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_perishable__",
                    value_string(
                        &(data.clone())
                            .get("perishable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0_name__\",\"price\":\"__a0_price__\",\"priceDisplay\":\"__a0_priceDisplay__\",\"unit\":\"__a0_unit__\",\"tags\":\"__a0_tags__\",\"description\":\"__a0_description__\",\"virtual\":\"__a0_virtual__\",\"public\":\"__a0_public__\",\"taxClassId\":\"__a0_taxClassId__\",\"stock\":\"__a0_stock__\",\"meta\":\"__a0_meta__\",\"perishable\":\"__a0_perishable__\"}").unwrap_or(Value::Null), &[("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a0_priceDisplay__", (data.clone()).get("priceDisplay").cloned().unwrap_or(Value::Null)), ("__a0_unit__", (data.clone()).get("unit").cloned().unwrap_or(Value::Null)), ("__a0_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_virtual__", (data.clone()).get("virtual").cloned().unwrap_or(Value::Null)), ("__a0_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a0_taxClassId__", (data.clone()).get("taxClassId").cloned().unwrap_or(Value::Null)), ("__a0_stock__", (data.clone()).get("stock").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_perishable__", (data.clone()).get("perishable").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_relation(
        &self,
        product_slug: Value,
        data: Value,
    ) -> Result<ProductRelation> {
        let url = render_url(
            "products/__a0__/relations",
            &[
                ("__a0__", value_string(&(product_slug.clone()))),
                (
                    "__a1_relatedProductId__",
                    value_string(
                        &(data.clone())
                            .get("relatedProductId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"relatedProductId\":\"__a1_relatedProductId__\",\"type\":\"__a1_type__\"}").unwrap_or(Value::Null), &[("__a1_relatedProductId__", (data.clone()).get("relatedProductId").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_variation(
        &self,
        product_slug: Value,
        data: Value,
    ) -> Result<ProductVariation> {
        let url = render_url(
            "products/__a0__/variations",
            &[
                ("__a0__", value_string(&(product_slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_sku__",
                    value_string(&(data.clone()).get("sku").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_barcode__",
                    value_string(
                        &(data.clone())
                            .get("barcode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"sku\":\"__a1_sku__\",\"barcode\":\"__a1_barcode__\",\"price\":\"__a1_price__\",\"type\":\"__a1_type__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_sku__", (data.clone()).get("sku").cloned().unwrap_or(Value::Null)), ("__a1_barcode__", (data.clone()).get("barcode").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_variation_external_reference(
        &self,
        variation_id: Value,
        data: Value,
    ) -> Result<ProductVariationExternalReference> {
        let url = render_url(
            "products/variations/__a0__/external-references",
            &[
                ("__a0__", value_string(&(variation_id.clone()))),
                (
                    "__a1_source__",
                    value_string(&(data.clone()).get("source").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_externalId__",
                    value_string(
                        &(data.clone())
                            .get("externalId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"source\":\"__a1_source__\",\"externalId\":\"__a1_externalId__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_source__",
                            (data.clone()).get("source").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_externalId__",
                            (data.clone())
                                .get("externalId")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "products/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_relation(
        &self,
        product_slug: Value,
        related_product_id: Value,
    ) -> Result<()> {
        let url = render_url(
            "products/__a0__/relations?relatedProductId=__a1__",
            &[
                ("__a0__", value_string(&(product_slug.clone()))),
                ("__a1__", value_string(&(related_product_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_variation(&self, variation_id: Value) -> Result<()> {
        let url = render_url(
            "products/variations/__a0__",
            &[("__a0__", value_string(&(variation_id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_variation_external_reference(
        &self,
        variation_id: Value,
        reference_id: Value,
    ) -> Result<()> {
        let url = render_url(
            "products/variations/__a0__/external-references/__a1__",
            &[
                ("__a0__", value_string(&(variation_id.clone()))),
                ("__a1__", value_string(&(reference_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn facets(&self, params: Option<Value>) -> Result<ProductFacets> {
        let url = render_url(
            "products/facets?team=__a0_team__",
            &[(
                "__a0_team__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("team")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Product> {
        let url = render_url(
            "products/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_variation(&self, id: Value) -> Result<ProductVariation> {
        let url = render_url(
            "products/variations/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Product>> {
        let url = render_url(
            "products?team=__a0_team__&page=__a0_page__&perPage=__a0_perPage__&search=__a0_search__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_all(&self, params: Option<Value>) -> Result<Vec<Product>> {
        let url = render_url(
            "products?team=__a0_team__&all=1&search=__a0_search__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_variation_external_references(
        &self,
        variation_id: Value,
    ) -> Result<Vec<ProductVariationExternalReference>> {
        let url = render_url(
            "products/variations/__a0__/external-references",
            &[("__a0__", value_string(&(variation_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn lookup_variation(&self, params: Value) -> Result<ProductVariation> {
        let url = render_url(
            "products/variations/lookup?barcode=__a0_barcode__&source=__a0_source__&externalId=__a0_externalId__",
            &[
                (
                    "__a0_barcode__",
                    value_string(
                        &(params.clone())
                            .get("barcode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_source__",
                    value_string(
                        &(params.clone())
                            .get("source")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_externalId__",
                    value_string(
                        &(params.clone())
                            .get("externalId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn sort_variations(&self, ids: Value) -> Result<MessageResponse> {
        let url = render_url(
            "products/variations/sort",
            &[("__a0__", value_string(&(ids.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"ids\":[\"__a0__\"]}").unwrap_or(Value::Null),
                    &[("__a0__", (ids.clone()))],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Product> {
        let url = render_url(
            "products/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_priceDisplay__",
                    value_string(
                        &(data.clone())
                            .get("priceDisplay")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_unit__",
                    value_string(&(data.clone()).get("unit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_perishable__",
                    value_string(
                        &(data.clone())
                            .get("perishable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_virtual__",
                    value_string(
                        &(data.clone())
                            .get("virtual")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_taxClassId__",
                    value_string(
                        &(data.clone())
                            .get("taxClassId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(&(data.clone()).get("media").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"priceDisplay\":\"__a1_priceDisplay__\",\"unit\":\"__a1_unit__\",\"tags\":\"__a1_tags__\",\"description\":\"__a1_description__\",\"settings\":\"__a1_settings__\",\"meta\":\"__a1_meta__\",\"perishable\":\"__a1_perishable__\",\"active\":\"__a1_active__\",\"public\":\"__a1_public__\",\"virtual\":\"__a1_virtual__\",\"taxClassId\":\"__a1_taxClassId__\",\"media\":\"__a1_media__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_priceDisplay__", (data.clone()).get("priceDisplay").cloned().unwrap_or(Value::Null)), ("__a1_unit__", (data.clone()).get("unit").cloned().unwrap_or(Value::Null)), ("__a1_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a1_perishable__", (data.clone()).get("perishable").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_virtual__", (data.clone()).get("virtual").cloned().unwrap_or(Value::Null)), ("__a1_taxClassId__", (data.clone()).get("taxClassId").cloned().unwrap_or(Value::Null)), ("__a1_media__", (data.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_variation(
        &self,
        variation_id: Value,
        data: Value,
    ) -> Result<ProductVariation> {
        let url = render_url(
            "products/variations/__a0__",
            &[
                ("__a0__", value_string(&(variation_id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_barcode__",
                    value_string(
                        &(data.clone())
                            .get("barcode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_hidden__",
                    value_string(&(data.clone()).get("hidden").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(&(data.clone()).get("media").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_preview__",
                    value_string(
                        &(data.clone())
                            .get("preview")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_stock__",
                    value_string(&(data.clone()).get("stock").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_batchTracked__",
                    value_string(
                        &(data.clone())
                            .get("batchTracked")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_weight__",
                    value_string(&(data.clone()).get("weight").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"barcode\":\"__a1_barcode__\",\"price\":\"__a1_price__\",\"active\":\"__a1_active__\",\"hidden\":\"__a1_hidden__\",\"type\":\"__a1_type__\",\"settings\":\"__a1_settings__\",\"media\":\"__a1_media__\",\"preview\":\"__a1_preview__\",\"stock\":\"__a1_stock__\",\"batchTracked\":\"__a1_batchTracked__\",\"weight\":\"__a1_weight__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_barcode__", (data.clone()).get("barcode").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_hidden__", (data.clone()).get("hidden").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_media__", (data.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a1_preview__", (data.clone()).get("preview").cloned().unwrap_or(Value::Null)), ("__a1_stock__", (data.clone()).get("stock").cloned().unwrap_or(Value::Null)), ("__a1_batchTracked__", (data.clone()).get("batchTracked").cloned().unwrap_or(Value::Null)), ("__a1_weight__", (data.clone()).get("weight").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_variation_external_reference(
        &self,
        variation_id: Value,
        reference_id: Value,
        data: Value,
    ) -> Result<ProductVariationExternalReference> {
        let url = render_url(
            "products/variations/__a0__/external-references/__a1__",
            &[
                ("__a0__", value_string(&(variation_id.clone()))),
                ("__a1__", value_string(&(reference_id.clone()))),
                (
                    "__a2_source__",
                    value_string(&(data.clone()).get("source").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_externalId__",
                    value_string(
                        &(data.clone())
                            .get("externalId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"source\":\"__a2_source__\",\"externalId\":\"__a2_externalId__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a2_source__",
                            (data.clone()).get("source").cloned().unwrap_or(Value::Null),
                        ),
                        (
                            "__a2_externalId__",
                            (data.clone())
                                .get("externalId")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn update_volume_prices(
        &self,
        product_slug: Value,
        data: Value,
    ) -> Result<Vec<VolumePrice>> {
        let url = render_url(
            "products/__a0__/volume-prices",
            &[
                ("__a0__", value_string(&(product_slug.clone()))),
                ("__a1__", value_string(&(data.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"prices\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (data.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ProjectsResource(pub Resource);

impl ProjectsResource {
    pub async fn assist(
        &self,
        team: Value,
        agent: Value,
        payload: Value,
    ) -> Result<ProjectInputAssistResponse> {
        let url = render_url(
            "teams/__a0__/projects/assist",
            &[
                ("__a0__", value_string(&(team.clone()))),
                (
                    "__a2_draft__",
                    value_string(
                        &(payload.clone())
                            .get("draft")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_intent__",
                    value_string(
                        &(payload.clone())
                            .get("intent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_projectId__",
                    value_string(
                        &(payload.clone())
                            .get("projectId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_selectedSkills__",
                    value_string(
                        &(payload.clone())
                            .get("selectedSkills")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_outputPreset__",
                    value_string(
                        &(payload.clone())
                            .get("outputPreset")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                ("__a1__", value_string(&(agent.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"draft\":\"__a2_draft__\",\"intent\":\"__a2_intent__\",\"projectId\":\"__a2_projectId__\",\"selectedSkills\":\"__a2_selectedSkills__\",\"outputPreset\":\"__a2_outputPreset__\",\"agentId\":\"__a1__\"}").unwrap_or(Value::Null), &[("__a2_draft__", (payload.clone()).get("draft").cloned().unwrap_or(Value::Null)), ("__a2_intent__", (payload.clone()).get("intent").cloned().unwrap_or(Value::Null)), ("__a2_projectId__", (payload.clone()).get("projectId").cloned().unwrap_or(Value::Null)), ("__a2_selectedSkills__", (payload.clone()).get("selectedSkills").cloned().unwrap_or(Value::Null)), ("__a2_outputPreset__", (payload.clone()).get("outputPreset").cloned().unwrap_or(Value::Null)), ("__a1__", (agent.clone()))]))).await
    }
    pub async fn delete(&self, team: Value, project_id: Value) -> Result<()> {
        let url = render_url(
            "teams/__a0__/projects/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(project_id.clone()))),
            ],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn export_project(
        &self,
        team: Value,
        agent: Value,
        project_id: Value,
    ) -> Result<ProjectExportResponse> {
        let url = render_url(
            "teams/__a0__/projects/__a2__/export",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a2__", value_string(&(project_id.clone()))),
                ("__a1__", value_string(&(agent.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agentId\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (agent.clone()))],
                )),
            )
            .await
    }
    pub async fn get(&self, team: Value, project_id: Value) -> Result<Project> {
        let url = render_url(
            "teams/__a0__/projects/__a1__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a1__", value_string(&(project_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, team: Value) -> Result<Vec<Project>> {
        let url = render_url(
            "teams/__a0__/projects",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn orchestrate(
        &self,
        team: Value,
        agent: Value,
        payload: Value,
    ) -> Result<ProjectsOrchestrate> {
        let url = render_url(
            "teams/__a0__/projects/studio",
            &[
                ("__a0__", value_string(&(team.clone()))),
                (
                    "__a2_message__",
                    value_string(
                        &(payload.clone())
                            .get("message")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_projectId__",
                    value_string(
                        &(payload.clone())
                            .get("projectId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_history__",
                    value_string(
                        &(payload.clone())
                            .get("history")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_selectedSkills__",
                    value_string(
                        &(payload.clone())
                            .get("selectedSkills")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_elementIds__",
                    value_string(
                        &(payload.clone())
                            .get("elementIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_outputPreset__",
                    value_string(
                        &(payload.clone())
                            .get("outputPreset")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_outputType__",
                    value_string(
                        &(payload.clone())
                            .get("outputType")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_sourceUrl__",
                    value_string(
                        &(payload.clone())
                            .get("sourceUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_nsfw__",
                    value_string(
                        &(payload.clone())
                            .get("nsfw")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                ("__a1__", value_string(&(agent.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"message\":\"__a2_message__\",\"projectId\":\"__a2_projectId__\",\"history\":\"__a2_history__\",\"selectedSkills\":\"__a2_selectedSkills__\",\"elementIds\":\"__a2_elementIds__\",\"outputPreset\":\"__a2_outputPreset__\",\"outputType\":\"__a2_outputType__\",\"sourceUrl\":\"__a2_sourceUrl__\",\"nsfw\":\"__a2_nsfw__\",\"agentId\":\"__a1__\"}").unwrap_or(Value::Null), &[("__a2_message__", (payload.clone()).get("message").cloned().unwrap_or(Value::Null)), ("__a2_projectId__", (payload.clone()).get("projectId").cloned().unwrap_or(Value::Null)), ("__a2_history__", (payload.clone()).get("history").cloned().unwrap_or(Value::Null)), ("__a2_selectedSkills__", (payload.clone()).get("selectedSkills").cloned().unwrap_or(Value::Null)), ("__a2_elementIds__", (payload.clone()).get("elementIds").cloned().unwrap_or(Value::Null)), ("__a2_outputPreset__", (payload.clone()).get("outputPreset").cloned().unwrap_or(Value::Null)), ("__a2_outputType__", (payload.clone()).get("outputType").cloned().unwrap_or(Value::Null)), ("__a2_sourceUrl__", (payload.clone()).get("sourceUrl").cloned().unwrap_or(Value::Null)), ("__a2_nsfw__", (payload.clone()).get("nsfw").cloned().unwrap_or(Value::Null)), ("__a1__", (agent.clone()))]))).await
    }
    pub async fn produce(
        &self,
        team: Value,
        agent: Value,
        project_id: Value,
    ) -> Result<ProjectsProduce> {
        let url = render_url(
            "studio/projects/__a2__/produce",
            &[
                ("__a2__", value_string(&(project_id.clone()))),
                ("__a1__", value_string(&(agent.clone()))),
                ("__a0__", value_string(&(team.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agentId\":\"__a1__\",\"team\":\"__a0__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a1__", (agent.clone())), ("__a0__", (team.clone()))],
                )),
            )
            .await
    }
    pub async fn update(
        &self,
        team: Value,
        agent: Value,
        project_id: Value,
        payload: Value,
    ) -> Result<Project> {
        let url = render_url(
            "teams/__a0__/projects/__a2__",
            &[
                ("__a0__", value_string(&(team.clone()))),
                ("__a2__", value_string(&(project_id.clone()))),
                (
                    "__a3_script__",
                    value_string(
                        &(payload.clone())
                            .get("script")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_outputAssets__",
                    value_string(
                        &(payload.clone())
                            .get("outputAssets")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                ("__a1__", value_string(&(agent.clone()))),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"script\":\"__a3_script__\",\"outputAssets\":\"__a3_outputAssets__\",\"agentId\":\"__a1__\"}").unwrap_or(Value::Null), &[("__a3_script__", (payload.clone()).get("script").cloned().unwrap_or(Value::Null)), ("__a3_outputAssets__", (payload.clone()).get("outputAssets").cloned().unwrap_or(Value::Null)), ("__a1__", (agent.clone()))]))).await
    }
}

#[derive(Clone)]
pub struct ProposalsResource(pub Resource);

impl ProposalsResource {
    pub async fn add_item(&self, id: Value, item: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/items",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(item.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(item.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_required__",
                    value_string(
                        &(item.clone())
                            .get("required")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(item.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_minimumTermDays__",
                    value_string(
                        &(item.clone())
                            .get("minimumTermDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_choiceGroup__",
                    value_string(
                        &(item.clone())
                            .get("choiceGroup")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_position__",
                    value_string(
                        &(item.clone())
                            .get("position")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_price__",
                    value_string(&(item.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"description\":\"__a1_description__\",\"required\":\"__a1_required__\",\"quantity\":\"__a1_quantity__\",\"minimumTermDays\":\"__a1_minimumTermDays__\",\"choiceGroup\":\"__a1_choiceGroup__\",\"position\":\"__a1_position__\",\"price\":\"__a1_price__\"}").unwrap_or(Value::Null), &[("__a1_name__", (item.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_description__", (item.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_required__", (item.clone()).get("required").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (item.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_minimumTermDays__", (item.clone()).get("minimumTermDays").cloned().unwrap_or(Value::Null)), ("__a1_choiceGroup__", (item.clone()).get("choiceGroup").cloned().unwrap_or(Value::Null)), ("__a1_position__", (item.clone()).get("position").cloned().unwrap_or(Value::Null)), ("__a1_price__", (item.clone()).get("price").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn analytics(&self, params: Option<Value>) -> Result<ProposalAnalytics> {
        let url = render_url(
            "proposals/analytics?range=__a0_range__",
            &[(
                "__a0_range__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("range")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn archive(&self, id: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/archive",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn confirm(
        &self,
        slug: Value,
        password: Value,
        item_ids: Value,
    ) -> Result<SharedProposal> {
        let url = render_url(
            "proposals/shared/__a0__/confirm",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                ("__a2__", value_string(&(item_ids.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"itemIds\":[\"__a2__\"]}").unwrap_or(Value::Null),
                    &[("__a2__", (item_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn create(&self, data: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals",
            &[
                (
                    "__a0_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_couponId__",
                    value_string(
                        &(data.clone())
                            .get("couponId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_priceMode__",
                    value_string(
                        &(data.clone())
                            .get("priceMode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_objective__",
                    value_string(
                        &(data.clone())
                            .get("objective")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_intro__",
                    value_string(&(data.clone()).get("intro").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_nextStep__",
                    value_string(
                        &(data.clone())
                            .get("nextStep")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agreements__",
                    value_string(
                        &(data.clone())
                            .get("agreements")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_paymentMilestones__",
                    value_string(
                        &(data.clone())
                            .get("paymentMilestones")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_password__",
                    value_string(
                        &(data.clone())
                            .get("password")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_validUntil__",
                    value_string(
                        &(data.clone())
                            .get("validUntil")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_send__",
                    value_string(&(data.clone()).get("send").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_items__",
                    value_string(&(data.clone()).get("items").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"contactId\":\"__a0_contactId__\",\"couponId\":\"__a0_couponId__\",\"priceMode\":\"__a0_priceMode__\",\"title\":\"__a0_title__\",\"objective\":\"__a0_objective__\",\"intro\":\"__a0_intro__\",\"nextStep\":\"__a0_nextStep__\",\"agreements\":\"__a0_agreements__\",\"paymentMilestones\":\"__a0_paymentMilestones__\",\"password\":\"__a0_password__\",\"validUntil\":\"__a0_validUntil__\",\"send\":\"__a0_send__\",\"items\":\"__a0_items__\"}").unwrap_or(Value::Null), &[("__a0_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a0_couponId__", (data.clone()).get("couponId").cloned().unwrap_or(Value::Null)), ("__a0_priceMode__", (data.clone()).get("priceMode").cloned().unwrap_or(Value::Null)), ("__a0_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_objective__", (data.clone()).get("objective").cloned().unwrap_or(Value::Null)), ("__a0_intro__", (data.clone()).get("intro").cloned().unwrap_or(Value::Null)), ("__a0_nextStep__", (data.clone()).get("nextStep").cloned().unwrap_or(Value::Null)), ("__a0_agreements__", (data.clone()).get("agreements").cloned().unwrap_or(Value::Null)), ("__a0_paymentMilestones__", (data.clone()).get("paymentMilestones").cloned().unwrap_or(Value::Null)), ("__a0_password__", (data.clone()).get("password").cloned().unwrap_or(Value::Null)), ("__a0_validUntil__", (data.clone()).get("validUntil").cloned().unwrap_or(Value::Null)), ("__a0_send__", (data.clone()).get("send").cloned().unwrap_or(Value::Null)), ("__a0_items__", (data.clone()).get("items").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<ProposalsDelete> {
        let url = render_url(
            "proposals/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_shared(&self, slug: Value, password: Option<Value>) -> Result<SharedProposal> {
        let url = render_url(
            "proposals/shared/__a0__",
            &[("__a0__", value_string(&(slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<ClientProposal>> {
        let url = render_url(
            "proposals?page=__a0_page__&perPage=__a0_perPage__&includeArchived=__a0_includeArchived__",
            &[
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_includeArchived__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("includeArchived")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pricing(
        &self,
        slug: Value,
        password: Value,
        item_ids: Value,
    ) -> Result<ProposalPricing> {
        let url = render_url(
            "proposals/shared/__a0__/pricing",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                ("__a2__", value_string(&(item_ids.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"itemIds\":[\"__a2__\"]}").unwrap_or(Value::Null),
                    &[("__a2__", (item_ids.clone()))],
                )),
            )
            .await
    }
    pub async fn publish(&self, id: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/publish",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn remove_item(&self, id: Value, item_id: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/items/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(item_id.clone()))),
            ],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn set_items(&self, id: Value, items: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/items",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(items.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"items\":[\"__a1__\"]}").unwrap_or(Value::Null),
                    &[("__a1__", (items.clone()))],
                )),
            )
            .await
    }
    pub async fn stats(&self) -> Result<ProposalStats> {
        let url = "proposals/stats";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_couponId__",
                    value_string(
                        &(data.clone())
                            .get("couponId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_priceMode__",
                    value_string(
                        &(data.clone())
                            .get("priceMode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_title__",
                    value_string(&(data.clone()).get("title").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_objective__",
                    value_string(
                        &(data.clone())
                            .get("objective")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_intro__",
                    value_string(&(data.clone()).get("intro").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_nextStep__",
                    value_string(
                        &(data.clone())
                            .get("nextStep")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_agreements__",
                    value_string(
                        &(data.clone())
                            .get("agreements")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_paymentMilestones__",
                    value_string(
                        &(data.clone())
                            .get("paymentMilestones")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_password__",
                    value_string(
                        &(data.clone())
                            .get("password")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_validUntil__",
                    value_string(
                        &(data.clone())
                            .get("validUntil")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"couponId\":\"__a1_couponId__\",\"priceMode\":\"__a1_priceMode__\",\"title\":\"__a1_title__\",\"objective\":\"__a1_objective__\",\"intro\":\"__a1_intro__\",\"nextStep\":\"__a1_nextStep__\",\"agreements\":\"__a1_agreements__\",\"paymentMilestones\":\"__a1_paymentMilestones__\",\"password\":\"__a1_password__\",\"validUntil\":\"__a1_validUntil__\"}").unwrap_or(Value::Null), &[("__a1_couponId__", (data.clone()).get("couponId").cloned().unwrap_or(Value::Null)), ("__a1_priceMode__", (data.clone()).get("priceMode").cloned().unwrap_or(Value::Null)), ("__a1_title__", (data.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a1_objective__", (data.clone()).get("objective").cloned().unwrap_or(Value::Null)), ("__a1_intro__", (data.clone()).get("intro").cloned().unwrap_or(Value::Null)), ("__a1_nextStep__", (data.clone()).get("nextStep").cloned().unwrap_or(Value::Null)), ("__a1_agreements__", (data.clone()).get("agreements").cloned().unwrap_or(Value::Null)), ("__a1_paymentMilestones__", (data.clone()).get("paymentMilestones").cloned().unwrap_or(Value::Null)), ("__a1_password__", (data.clone()).get("password").cloned().unwrap_or(Value::Null)), ("__a1_validUntil__", (data.clone()).get("validUntil").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update_item(
        &self,
        id: Value,
        item_id: Value,
        data: Value,
    ) -> Result<ClientProposal> {
        let url = render_url(
            "proposals/__a0__/items/__a1__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(item_id.clone()))),
                (
                    "__a2_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a2_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a2_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a2_id__\",\"name\":\"__a2_name__\",\"slug\":\"__a2_slug__\",\"email\":\"__a2_email__\",\"page\":\"__a2_page__\",\"perPage\":\"__a2_perPage__\",\"search\":\"__a2_search__\",\"type\":\"__a2_type__\",\"status\":\"__a2_status__\",\"from\":\"__a2_from__\",\"to\":\"__a2_to__\",\"date\":\"__a2_date__\",\"limit\":\"__a2_limit__\",\"team\":\"__a2_team__\",\"userId\":\"__a2_userId__\",\"agentId\":\"__a2_agentId__\",\"value\":\"__a2_value__\"}").unwrap_or(Value::Null), &[("__a2_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a2_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a2_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a2_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a2_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a2_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a2_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a2_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a2_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a2_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a2_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a2_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a2_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a2_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a2_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a2_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a2_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct RemindersResource(pub Resource);

impl RemindersResource {
    pub async fn add(&self, payload: Value) -> Result<Reminder> {
        let url = render_url(
            "agents/__a0_agentId__/reminders",
            &[
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_text__",
                    value_string(
                        &(payload.clone())
                            .get("text")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(payload.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agentId\":\"__a0_agentId__\",\"text\":\"__a0_text__\",\"scheduledAt\":\"__a0_scheduledAt__\"}").unwrap_or(Value::Null), &[("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a0_text__", (payload.clone()).get("text").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (payload.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "reminders/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<Reminder>> {
        let url = "reminders";
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct RoomsResource(pub Resource);

impl RoomsResource {
    pub async fn create(
        &self,
        agent: Value,
        name: Value,
        description: Value,
        is_public: Value,
        kind: Option<Value>,
        archived_at: Option<Value>,
        meta: Option<Value>,
    ) -> Result<Room> {
        let url = render_url(
            "rooms",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(description.clone()))),
                ("__a3__", value_string(&(is_public.clone()))),
                (
                    "__a4__",
                    value_string(&(kind.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a5__",
                    value_string(&(archived_at.clone().unwrap_or(Value::Null))),
                ),
                (
                    "__a6_value__",
                    value_string(
                        &(meta.clone().unwrap_or(Value::Null))
                            .get("value")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a6__",
                    value_string(&(meta.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"name\":\"__a1__\",\"description\":\"__a2__\",\"public\":\"__a3__\",\"kind\":\"__a4__\",\"archivedAt\":\"__a5__\",\"meta\":{\"__a6_value__\":\"__a6__\"}}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1__", (name.clone())), ("__a2__", (description.clone())), ("__a3__", (is_public.clone())), ("__a4__", (kind.clone().unwrap_or(Value::Null))), ("__a5__", (archived_at.clone().unwrap_or(Value::Null))), ("__a6_value__", (meta.clone().unwrap_or(Value::Null)).get("value").cloned().unwrap_or(Value::Null)), ("__a6__", (meta.clone().unwrap_or(Value::Null)))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("rooms/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Room> {
        let url = render_url("rooms/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, options: Option<Value>) -> Result<Vec<Room>> {
        let url = render_url(
            "rooms?team=__a0_team__&agent=__a0_agent__&integration=__a0_integration__&includeArchived=__a0_includeArchived__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agent__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("agent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_integration__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("integration")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_includeArchived__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("includeArchived")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn messages(&self, room_id: Value, params: Option<Value>) -> Result<Vec<Message>> {
        let url = render_url(
            "rooms/__a0__/messages?perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(room_id.clone()))),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Room> {
        let url = render_url(
            "rooms/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_kind__",
                    value_string(&(data.clone()).get("kind").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_archivedAt__",
                    value_string(
                        &(data.clone())
                            .get("archivedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1_name__\",\"description\":\"__a1_description__\",\"public\":\"__a1_public__\",\"kind\":\"__a1_kind__\",\"archivedAt\":\"__a1_archivedAt__\",\"active\":\"__a1_active__\",\"meta\":\"__a1_meta__\"}").unwrap_or(Value::Null), &[("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_kind__", (data.clone()).get("kind").cloned().unwrap_or(Value::Null)), ("__a1_archivedAt__", (data.clone()).get("archivedAt").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct RoutesResource(pub Resource);

impl RoutesResource {
    pub async fn create(&self, data: Value) -> Result<Route> {
        let url = render_url(
            "routes",
            &[
                (
                    "__a0_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_tagline__",
                    value_string(
                        &(data.clone())
                            .get("tagline")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_publishedAt__",
                    value_string(
                        &(data.clone())
                            .get("publishedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(&(data.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_cover__",
                    value_string(&(data.clone()).get("cover").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_gallery__",
                    value_string(
                        &(data.clone())
                            .get("gallery")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0_team__\",\"slug\":\"__a0_slug__\",\"name\":\"__a0_name__\",\"tagline\":\"__a0_tagline__\",\"description\":\"__a0_description__\",\"tags\":\"__a0_tags__\",\"public\":\"__a0_public__\",\"publishedAt\":\"__a0_publishedAt__\",\"meta\":\"__a0_meta__\",\"cover\":\"__a0_cover__\",\"gallery\":\"__a0_gallery__\"}").unwrap_or(Value::Null), &[("__a0_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a0_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a0_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_tagline__", (data.clone()).get("tagline").cloned().unwrap_or(Value::Null)), ("__a0_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a0_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a0_publishedAt__", (data.clone()).get("publishedAt").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (data.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_cover__", (data.clone()).get("cover").cloned().unwrap_or(Value::Null)), ("__a0_gallery__", (data.clone()).get("gallery").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("routes/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, slug: Value, params: Option<Value>) -> Result<Route> {
        let url = render_url(
            "routes/__a0__?team=__a1_team__",
            &[
                ("__a0__", value_string(&(slug.clone()))),
                (
                    "__a1_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Route>> {
        let url = render_url(
            "routes?team=__a0_team__&city=__a0_city__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            &[
                (
                    "__a0_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_city__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("city")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tag__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tag")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Route> {
        let url = render_url(
            "routes/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_places__",
                    value_string(&(data.clone()).get("places").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_expectedUpdatedAt__",
                    value_string(
                        &(data.clone())
                            .get("expectedUpdatedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"places\":\"__a1_places__\",\"expectedUpdatedAt\":\"__a1_expectedUpdatedAt__\"}").unwrap_or(Value::Null), &[("__a1_places__", (data.clone()).get("places").cloned().unwrap_or(Value::Null)), ("__a1_expectedUpdatedAt__", (data.clone()).get("expectedUpdatedAt").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct SecretsResource(pub Resource);

impl SecretsResource {
    pub async fn clear(&self, agent: Value, key: Value) -> Result<SecretsClear> {
        let url = render_url(
            "agents/__a0__/secrets/__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(key.clone()))),
            ],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn get_status(
        &self,
        agent: Value,
        keys: Value,
    ) -> Result<std::collections::HashMap<String, bool>> {
        let url = render_url(
            "agents/__a0__/secrets/status?keys=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(keys.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn set(&self, agent: Value, key: Value, value: Value) -> Result<SecretsSet> {
        let url = render_url(
            "agents/__a0__/secrets/__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(key.clone()))),
                ("__a2__", value_string(&(value.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"value\":\"__a2__\"}").unwrap_or(Value::Null),
                    &[("__a2__", (value.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct SegmentsResource(pub Resource);

impl SegmentsResource {
    pub async fn contacts(&self, id: Value, params: Option<Value>) -> Result<Vec<Contact>> {
        let url = render_url(
            "segments/__a0__/contacts?page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn count(&self, payload: Value) -> Result<SegmentCountResult> {
        let url = render_url(
            "segments/count",
            &[
                (
                    "__a0_conditions__",
                    value_string(
                        &(payload.clone())
                            .get("conditions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_channel__",
                    value_string(
                        &(payload.clone())
                            .get("channel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"conditions\":\"__a0_conditions__\",\"channel\":\"__a0_channel__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_conditions__",
                            (payload.clone())
                                .get("conditions")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_channel__",
                            (payload.clone())
                                .get("channel")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn create(&self, payload: Value) -> Result<Segment> {
        let url = render_url(
            "segments",
            &[
                (
                    "__a0_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_conditions__",
                    value_string(
                        &(payload.clone())
                            .get("conditions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a0_name__\",\"conditions\":\"__a0_conditions__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a0_name__",
                            (payload.clone())
                                .get("name")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a0_conditions__",
                            (payload.clone())
                                .get("conditions")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "segments/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn installs(&self, id: Value, params: Option<Value>) -> Result<Vec<Install>> {
        let url = render_url(
            "segments/__a0__/installs?page=__a1_page__&perPage=__a1_perPage__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_page__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("page")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self) -> Result<Vec<Segment>> {
        let url = "segments";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Segment> {
        let url = render_url(
            "segments/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_name__",
                    value_string(
                        &(payload.clone())
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_conditions__",
                    value_string(
                        &(payload.clone())
                            .get("conditions")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a1_name__\",\"conditions\":\"__a1_conditions__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        (
                            "__a1_name__",
                            (payload.clone())
                                .get("name")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                        (
                            "__a1_conditions__",
                            (payload.clone())
                                .get("conditions")
                                .cloned()
                                .unwrap_or(Value::Null),
                        ),
                    ],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct ServicesResource(pub Resource);

impl ServicesResource {
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "services/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, slug: Value) -> Result<Service> {
        let url = render_url(
            "services/__a0__",
            &[("__a0__", value_string(&(slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Service>> {
        let url = render_url(
            "services?includePrivate=1&all=1&search=__a0_search__&tags=__a0_tags__&bookable=1",
            &[
                (
                    "__a0_search__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("search")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_tags__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("tags")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_all(&self, params: Option<Value>) -> Result<Vec<Service>> {
        let url = "services?all=1";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn store(&self, team: Value, data: Value) -> Result<Service> {
        let url = render_url(
            "services",
            &[
                ("__a0__", value_string(&(team.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_priceDisplay__",
                    value_string(
                        &(data.clone())
                            .get("priceDisplay")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_durationMinutes__",
                    value_string(
                        &(data.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_digital__",
                    value_string(
                        &(data.clone())
                            .get("digital")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_bookable__",
                    value_string(
                        &(data.clone())
                            .get("bookable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_taxClassId__",
                    value_string(
                        &(data.clone())
                            .get("taxClassId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_pricingModel__",
                    value_string(
                        &(data.clone())
                            .get("pricingModel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_order__",
                    value_string(&(data.clone()).get("order").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0__\",\"name\":\"__a1_name__\",\"price\":\"__a1_price__\",\"priceDisplay\":\"__a1_priceDisplay__\",\"durationMinutes\":\"__a1_durationMinutes__\",\"description\":\"__a1_description__\",\"digital\":\"__a1_digital__\",\"public\":\"__a1_public__\",\"bookable\":\"__a1_bookable__\",\"taxClassId\":\"__a1_taxClassId__\",\"pricingModel\":\"__a1_pricingModel__\",\"settings\":\"__a1_settings__\",\"order\":\"__a1_order__\"}").unwrap_or(Value::Null), &[("__a0__", (team.clone())), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_priceDisplay__", (data.clone()).get("priceDisplay").cloned().unwrap_or(Value::Null)), ("__a1_durationMinutes__", (data.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_digital__", (data.clone()).get("digital").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_bookable__", (data.clone()).get("bookable").cloned().unwrap_or(Value::Null)), ("__a1_taxClassId__", (data.clone()).get("taxClassId").cloned().unwrap_or(Value::Null)), ("__a1_pricingModel__", (data.clone()).get("pricingModel").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_order__", (data.clone()).get("order").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Service> {
        let url = render_url(
            "services/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_price__",
                    value_string(&(data.clone()).get("price").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_priceDisplay__",
                    value_string(
                        &(data.clone())
                            .get("priceDisplay")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_durationMinutes__",
                    value_string(
                        &(data.clone())
                            .get("durationMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_tags__",
                    value_string(&(data.clone()).get("tags").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_description__",
                    value_string(
                        &(data.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_active__",
                    value_string(&(data.clone()).get("active").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_digital__",
                    value_string(
                        &(data.clone())
                            .get("digital")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_public__",
                    value_string(&(data.clone()).get("public").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_bookable__",
                    value_string(
                        &(data.clone())
                            .get("bookable")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_pricingModel__",
                    value_string(
                        &(data.clone())
                            .get("pricingModel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_order__",
                    value_string(&(data.clone()).get("order").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_taxClassId__",
                    value_string(
                        &(data.clone())
                            .get("taxClassId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_resourceRequirements__",
                    value_string(
                        &(data.clone())
                            .get("resourceRequirements")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_place__",
                    value_string(&(data.clone()).get("place").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_resourceKind__",
                    value_string(
                        &(data.clone())
                            .get("resourceKind")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_resourceId__",
                    value_string(
                        &(data.clone())
                            .get("resourceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_resourceLabel__",
                    value_string(
                        &(data.clone())
                            .get("resourceLabel")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_quantity__",
                    value_string(
                        &(data.clone())
                            .get("quantity")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_required__",
                    value_string(
                        &(data.clone())
                            .get("required")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_matchMode__",
                    value_string(
                        &(data.clone())
                            .get("matchMode")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_forms__",
                    value_string(&(data.clone()).get("forms").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_deposit__",
                    value_string(
                        &(data.clone())
                            .get("deposit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_enabled__",
                    value_string(
                        &(data.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_minGroupSize__",
                    value_string(
                        &(data.clone())
                            .get("minGroupSize")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_amount__",
                    value_string(&(data.clone()).get("amount").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_holdMinutes__",
                    value_string(
                        &(data.clone())
                            .get("holdMinutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_forfeitOnNoShow__",
                    value_string(
                        &(data.clone())
                            .get("forfeitOnNoShow")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_refundWindowHours__",
                    value_string(
                        &(data.clone())
                            .get("refundWindowHours")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_createdAt__",
                    value_string(
                        &(data.clone())
                            .get("createdAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_updatedAt__",
                    value_string(
                        &(data.clone())
                            .get("updatedAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1_id__\",\"slug\":\"__a1_slug__\",\"name\":\"__a1_name__\",\"price\":\"__a1_price__\",\"priceDisplay\":\"__a1_priceDisplay__\",\"durationMinutes\":\"__a1_durationMinutes__\",\"tags\":\"__a1_tags__\",\"description\":\"__a1_description__\",\"active\":\"__a1_active__\",\"digital\":\"__a1_digital__\",\"public\":\"__a1_public__\",\"bookable\":\"__a1_bookable__\",\"pricingModel\":\"__a1_pricingModel__\",\"order\":\"__a1_order__\",\"taxClassId\":\"__a1_taxClassId__\",\"settings\":\"__a1_settings__\",\"resourceRequirements\":\"__a1_resourceRequirements__\",\"place\":\"__a1_place__\",\"resourceKind\":\"__a1_resourceKind__\",\"resourceId\":\"__a1_resourceId__\",\"resourceLabel\":\"__a1_resourceLabel__\",\"quantity\":\"__a1_quantity__\",\"required\":\"__a1_required__\",\"matchMode\":\"__a1_matchMode__\",\"forms\":\"__a1_forms__\",\"deposit\":\"__a1_deposit__\",\"enabled\":\"__a1_enabled__\",\"minGroupSize\":\"__a1_minGroupSize__\",\"amount\":\"__a1_amount__\",\"holdMinutes\":\"__a1_holdMinutes__\",\"forfeitOnNoShow\":\"__a1_forfeitOnNoShow__\",\"refundWindowHours\":\"__a1_refundWindowHours__\",\"createdAt\":\"__a1_createdAt__\",\"updatedAt\":\"__a1_updatedAt__\"}").unwrap_or(Value::Null), &[("__a1_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a1_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_price__", (data.clone()).get("price").cloned().unwrap_or(Value::Null)), ("__a1_priceDisplay__", (data.clone()).get("priceDisplay").cloned().unwrap_or(Value::Null)), ("__a1_durationMinutes__", (data.clone()).get("durationMinutes").cloned().unwrap_or(Value::Null)), ("__a1_tags__", (data.clone()).get("tags").cloned().unwrap_or(Value::Null)), ("__a1_description__", (data.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a1_active__", (data.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a1_digital__", (data.clone()).get("digital").cloned().unwrap_or(Value::Null)), ("__a1_public__", (data.clone()).get("public").cloned().unwrap_or(Value::Null)), ("__a1_bookable__", (data.clone()).get("bookable").cloned().unwrap_or(Value::Null)), ("__a1_pricingModel__", (data.clone()).get("pricingModel").cloned().unwrap_or(Value::Null)), ("__a1_order__", (data.clone()).get("order").cloned().unwrap_or(Value::Null)), ("__a1_taxClassId__", (data.clone()).get("taxClassId").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_resourceRequirements__", (data.clone()).get("resourceRequirements").cloned().unwrap_or(Value::Null)), ("__a1_place__", (data.clone()).get("place").cloned().unwrap_or(Value::Null)), ("__a1_resourceKind__", (data.clone()).get("resourceKind").cloned().unwrap_or(Value::Null)), ("__a1_resourceId__", (data.clone()).get("resourceId").cloned().unwrap_or(Value::Null)), ("__a1_resourceLabel__", (data.clone()).get("resourceLabel").cloned().unwrap_or(Value::Null)), ("__a1_quantity__", (data.clone()).get("quantity").cloned().unwrap_or(Value::Null)), ("__a1_required__", (data.clone()).get("required").cloned().unwrap_or(Value::Null)), ("__a1_matchMode__", (data.clone()).get("matchMode").cloned().unwrap_or(Value::Null)), ("__a1_forms__", (data.clone()).get("forms").cloned().unwrap_or(Value::Null)), ("__a1_deposit__", (data.clone()).get("deposit").cloned().unwrap_or(Value::Null)), ("__a1_enabled__", (data.clone()).get("enabled").cloned().unwrap_or(Value::Null)), ("__a1_minGroupSize__", (data.clone()).get("minGroupSize").cloned().unwrap_or(Value::Null)), ("__a1_amount__", (data.clone()).get("amount").cloned().unwrap_or(Value::Null)), ("__a1_holdMinutes__", (data.clone()).get("holdMinutes").cloned().unwrap_or(Value::Null)), ("__a1_forfeitOnNoShow__", (data.clone()).get("forfeitOnNoShow").cloned().unwrap_or(Value::Null)), ("__a1_refundWindowHours__", (data.clone()).get("refundWindowHours").cloned().unwrap_or(Value::Null)), ("__a1_createdAt__", (data.clone()).get("createdAt").cloned().unwrap_or(Value::Null)), ("__a1_updatedAt__", (data.clone()).get("updatedAt").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct ShortcutsResource(pub Resource);

impl ShortcutsResource {
    pub async fn create(
        &self,
        agent: Value,
        name: Value,
        warp: Value,
        options: Option<Value>,
    ) -> Result<Shortcut> {
        let url = render_url(
            "shortcuts",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(warp.clone()))),
                (
                    "__a3_description__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_inputs__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("inputs")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_chat__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("chat")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"name\":\"__a1__\",\"warp\":\"__a2__\",\"description\":\"__a3_description__\",\"inputs\":\"__a3_inputs__\",\"chat\":\"__a3_chat__\"}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1__", (name.clone())), ("__a2__", (warp.clone())), ("__a3_description__", (options.clone().unwrap_or(Value::Null)).get("description").cloned().unwrap_or(Value::Null)), ("__a3_inputs__", (options.clone().unwrap_or(Value::Null)).get("inputs").cloned().unwrap_or(Value::Null)), ("__a3_chat__", (options.clone().unwrap_or(Value::Null)).get("chat").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "shortcuts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, agent: Value, page: Option<Value>) -> Result<Vec<Shortcut>> {
        let url = render_url(
            "shortcuts?agent=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(
        &self,
        id: Value,
        name: Value,
        warp: Value,
        options: Option<Value>,
    ) -> Result<Shortcut> {
        let url = render_url(
            "shortcuts/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                ("__a1__", value_string(&(name.clone()))),
                ("__a2__", value_string(&(warp.clone()))),
                (
                    "__a3_description__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_inputs__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("inputs")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_chat__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("chat")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a1__\",\"warp\":\"__a2__\",\"description\":\"__a3_description__\",\"inputs\":\"__a3_inputs__\",\"chat\":\"__a3_chat__\"}").unwrap_or(Value::Null), &[("__a1__", (name.clone())), ("__a2__", (warp.clone())), ("__a3_description__", (options.clone().unwrap_or(Value::Null)).get("description").cloned().unwrap_or(Value::Null)), ("__a3_inputs__", (options.clone().unwrap_or(Value::Null)).get("inputs").cloned().unwrap_or(Value::Null)), ("__a3_chat__", (options.clone().unwrap_or(Value::Null)).get("chat").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct SitesResource(pub Resource);

impl SitesResource {
    pub async fn analytics_live(
        &self,
        site_id: Value,
        params: Option<Value>,
    ) -> Result<SiteAnalyticsLive> {
        let url = render_url(
            "sites/__a0__/analytics/live?minutes=__a1_minutes__",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_minutes__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("minutes")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn analytics_share(&self, site_id: Value) -> Result<SiteAnalyticsShare> {
        let url = render_url(
            "sites/__a0__/analytics-share",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn brands(&self) -> Result<Vec<SiteBrand>> {
        let url = "sites/brands";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, team_slug: Value, data: Value) -> Result<Site> {
        let url = render_url(
            "sites",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_url__",
                    value_string(&(data.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_metricsSource__",
                    value_string(
                        &(data.clone())
                            .get("metricsSource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_metricsResource__",
                    value_string(
                        &(data.clone())
                            .get("metricsResource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_analyticsDomains__",
                    value_string(
                        &(data.clone())
                            .get("analyticsDomains")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_monthlyReport__",
                    value_string(
                        &(data.clone())
                            .get("monthlyReport")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0__\",\"name\":\"__a1_name__\",\"url\":\"__a1_url__\",\"type\":\"__a1_type__\",\"contactId\":\"__a1_contactId__\",\"metricsSource\":\"__a1_metricsSource__\",\"metricsResource\":\"__a1_metricsResource__\",\"analyticsDomains\":\"__a1_analyticsDomains__\",\"monthlyReport\":\"__a1_monthlyReport__\"}").unwrap_or(Value::Null), &[("__a0__", (team_slug.clone())), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_url__", (data.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a1_metricsSource__", (data.clone()).get("metricsSource").cloned().unwrap_or(Value::Null)), ("__a1_metricsResource__", (data.clone()).get("metricsResource").cloned().unwrap_or(Value::Null)), ("__a1_analyticsDomains__", (data.clone()).get("analyticsDomains").cloned().unwrap_or(Value::Null)), ("__a1_monthlyReport__", (data.clone()).get("monthlyReport").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn create_analytics_handoff(
        &self,
        site_id: Value,
    ) -> Result<SitesCreateAnalyticsHandoff> {
        let url = render_url(
            "sites/__a0__/analytics-handoff",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn create_analytics_share(
        &self,
        site_id: Value,
        data: Option<Value>,
    ) -> Result<SiteAnalyticsShare> {
        let url = render_url(
            "sites/__a0__/analytics-share",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_includeLive__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("includeLive")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_expiresInDays__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("expiresInDays")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_password__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("password")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"includeLive\":\"__a1_includeLive__\",\"expiresInDays\":\"__a1_expiresInDays__\",\"password\":\"__a1_password__\"}").unwrap_or(Value::Null), &[("__a1_includeLive__", (data.clone().unwrap_or(Value::Null)).get("includeLive").cloned().unwrap_or(Value::Null)), ("__a1_expiresInDays__", (data.clone().unwrap_or(Value::Null)).get("expiresInDays").cloned().unwrap_or(Value::Null)), ("__a1_password__", (data.clone().unwrap_or(Value::Null)).get("password").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, site_id: Value) -> Result<()> {
        let url = render_url(
            "sites/__a0__",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn delete_analytics_share(&self, site_id: Value) -> Result<SiteAnalyticsShare> {
        let url = render_url(
            "sites/__a0__/analytics-share",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn event_metrics(&self, site_id: Value, params: Value) -> Result<SiteEventMetrics> {
        let url = render_url(
            "sites/__a0__/event-metrics?from=__a1_from__&to=__a1_to__",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_from__",
                    value_string(&(params.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(params.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn event_properties(
        &self,
        site_id: Value,
        params: Value,
    ) -> Result<SiteEventProperties> {
        let url = render_url(
            "sites/__a0__/event-properties?from=__a1_from__&to=__a1_to__",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_from__",
                    value_string(&(params.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(params.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Value) -> Result<Vec<Site>> {
        let url = render_url(
            "sites?team=__a0_team__&monthlyReport=__a0_monthlyReport__",
            &[
                (
                    "__a0_team__",
                    value_string(&(params.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_monthlyReport__",
                    value_string(
                        &(params.clone())
                            .get("monthlyReport")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn provision(
        &self,
        team_slug: Value,
        brand_slug: Value,
        data: Option<Value>,
    ) -> Result<Site> {
        let url = render_url(
            "sites/__a1__/provision",
            &[
                ("__a1__", value_string(&(brand_slug.clone()))),
                (
                    "__a2_settings__",
                    value_string(
                        &(data.clone().unwrap_or(Value::Null))
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"settings\":\"__a2_settings__\"}")
                        .unwrap_or(Value::Null),
                    &[(
                        "__a2_settings__",
                        (data.clone().unwrap_or(Value::Null))
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
    pub async fn resolve(&self, team_slug: Value, brand_slug: Option<Value>) -> Result<Site> {
        let url = render_url(
            "sites/resolve?team=__a0__&brand=__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1__",
                    value_string(&(brand_slug.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn resolve_by_domain(&self, domain: Value) -> Result<Site> {
        let url = render_url(
            "sites/resolve?domain=__a0__",
            &[("__a0__", value_string(&(domain.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn transfer(&self, site_id: Value, team_slug: Value) -> Result<Site> {
        let url = render_url(
            "sites/__a0__/transfer",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                ("__a1__", value_string(&(team_slug.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (team_slug.clone()))],
                )),
            )
            .await
    }
    pub async fn update(&self, site_id: Value, data: Value) -> Result<Site> {
        let url = render_url(
            "sites/__a0__",
            &[
                ("__a0__", value_string(&(site_id.clone()))),
                (
                    "__a1_customDomain__",
                    value_string(
                        &(data.clone())
                            .get("customDomain")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_enabled__",
                    value_string(
                        &(data.clone())
                            .get("enabled")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_modules__",
                    value_string(
                        &(data.clone())
                            .get("modules")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_settings__",
                    value_string(
                        &(data.clone())
                            .get("settings")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_url__",
                    value_string(&(data.clone()).get("url").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_contactId__",
                    value_string(
                        &(data.clone())
                            .get("contactId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_metricsSource__",
                    value_string(
                        &(data.clone())
                            .get("metricsSource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_metricsResource__",
                    value_string(
                        &(data.clone())
                            .get("metricsResource")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_analyticsDomains__",
                    value_string(
                        &(data.clone())
                            .get("analyticsDomains")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_monthlyReport__",
                    value_string(
                        &(data.clone())
                            .get("monthlyReport")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_uptime__",
                    value_string(&(data.clone()).get("uptime").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_uptimePath__",
                    value_string(
                        &(data.clone())
                            .get("uptimePath")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"customDomain\":\"__a1_customDomain__\",\"enabled\":\"__a1_enabled__\",\"modules\":\"__a1_modules__\",\"settings\":\"__a1_settings__\",\"name\":\"__a1_name__\",\"url\":\"__a1_url__\",\"type\":\"__a1_type__\",\"contactId\":\"__a1_contactId__\",\"metricsSource\":\"__a1_metricsSource__\",\"metricsResource\":\"__a1_metricsResource__\",\"analyticsDomains\":\"__a1_analyticsDomains__\",\"monthlyReport\":\"__a1_monthlyReport__\",\"uptime\":\"__a1_uptime__\",\"uptimePath\":\"__a1_uptimePath__\"}").unwrap_or(Value::Null), &[("__a1_customDomain__", (data.clone()).get("customDomain").cloned().unwrap_or(Value::Null)), ("__a1_enabled__", (data.clone()).get("enabled").cloned().unwrap_or(Value::Null)), ("__a1_modules__", (data.clone()).get("modules").cloned().unwrap_or(Value::Null)), ("__a1_settings__", (data.clone()).get("settings").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_url__", (data.clone()).get("url").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_contactId__", (data.clone()).get("contactId").cloned().unwrap_or(Value::Null)), ("__a1_metricsSource__", (data.clone()).get("metricsSource").cloned().unwrap_or(Value::Null)), ("__a1_metricsResource__", (data.clone()).get("metricsResource").cloned().unwrap_or(Value::Null)), ("__a1_analyticsDomains__", (data.clone()).get("analyticsDomains").cloned().unwrap_or(Value::Null)), ("__a1_monthlyReport__", (data.clone()).get("monthlyReport").cloned().unwrap_or(Value::Null)), ("__a1_uptime__", (data.clone()).get("uptime").cloned().unwrap_or(Value::Null)), ("__a1_uptimePath__", (data.clone()).get("uptimePath").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn uptime(&self, site_id: Value) -> Result<SiteUptime> {
        let url = render_url(
            "sites/__a0__/uptime",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn verify_custom_domain(&self, site_id: Value) -> Result<Site> {
        let url = render_url(
            "sites/__a0__/custom-domain/verify",
            &[("__a0__", value_string(&(site_id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct SkillsResource(pub Resource);

impl SkillsResource {
    pub async fn create(&self, params: Value) -> Result<Skill> {
        let url = render_url(
            "skills",
            &[
                (
                    "__a0_agent__",
                    value_string(
                        &(params.clone())
                            .get("agent")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_name__",
                    value_string(&(params.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_content__",
                    value_string(
                        &(params.clone())
                            .get("content")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_description__",
                    value_string(
                        &(params.clone())
                            .get("description")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scope__",
                    value_string(
                        &(params.clone())
                            .get("scope")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_meta__",
                    value_string(&(params.clone()).get("meta").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a0_license__",
                    value_string(
                        &(params.clone())
                            .get("license")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_compatibility__",
                    value_string(
                        &(params.clone())
                            .get("compatibility")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_allowedTools__",
                    value_string(
                        &(params.clone())
                            .get("allowedTools")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(params.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_active__",
                    value_string(
                        &(params.clone())
                            .get("active")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_isPublic__",
                    value_string(
                        &(params.clone())
                            .get("isPublic")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_price__",
                    value_string(
                        &(params.clone())
                            .get("price")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0_agent__\",\"name\":\"__a0_name__\",\"content\":\"__a0_content__\",\"description\":\"__a0_description__\",\"scope\":\"__a0_scope__\",\"meta\":\"__a0_meta__\",\"license\":\"__a0_license__\",\"compatibility\":\"__a0_compatibility__\",\"allowedTools\":\"__a0_allowedTools__\",\"media\":\"__a0_media__\",\"active\":\"__a0_active__\",\"isPublic\":\"__a0_isPublic__\",\"price\":\"__a0_price__\"}").unwrap_or(Value::Null), &[("__a0_agent__", (params.clone()).get("agent").cloned().unwrap_or(Value::Null)), ("__a0_name__", (params.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a0_content__", (params.clone()).get("content").cloned().unwrap_or(Value::Null)), ("__a0_description__", (params.clone()).get("description").cloned().unwrap_or(Value::Null)), ("__a0_scope__", (params.clone()).get("scope").cloned().unwrap_or(Value::Null)), ("__a0_meta__", (params.clone()).get("meta").cloned().unwrap_or(Value::Null)), ("__a0_license__", (params.clone()).get("license").cloned().unwrap_or(Value::Null)), ("__a0_compatibility__", (params.clone()).get("compatibility").cloned().unwrap_or(Value::Null)), ("__a0_allowedTools__", (params.clone()).get("allowedTools").cloned().unwrap_or(Value::Null)), ("__a0_media__", (params.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_active__", (params.clone()).get("active").cloned().unwrap_or(Value::Null)), ("__a0_isPublic__", (params.clone()).get("isPublic").cloned().unwrap_or(Value::Null)), ("__a0_price__", (params.clone()).get("price").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("skills/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn export_skill(&self, id: Value) -> Result<SkillsExportSkill> {
        let url = render_url(
            "skills/__a0__/export",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, id: Value) -> Result<Skill> {
        let url = render_url("skills/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn import_skill(&self, agent: Value, content: Value) -> Result<Skill> {
        let url = render_url(
            "skills/import",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(content.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agent\":\"__a0__\",\"content\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a0__", (agent.clone())), ("__a1__", (content.clone()))],
                )),
            )
            .await
    }
    pub async fn list(&self, agent: Value) -> Result<Vec<Skill>> {
        let url = render_url(
            "skills?agent=__a0__",
            &[("__a0__", value_string(&(agent.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn parse_file(&self, content: Value) -> Result<SkillsParseFile> {
        let url = render_url(
            "skills/parse",
            &[("__a0__", value_string(&(content.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"content\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (content.clone()))],
                )),
            )
            .await
    }
    pub async fn toggle(&self, id: Value) -> Result<Skill> {
        let url = render_url(
            "skills/__a0__/toggle",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, data: Value) -> Result<Skill> {
        let url = render_url(
            "skills/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_id__",
                    value_string(&(data.clone()).get("id").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_name__",
                    value_string(&(data.clone()).get("name").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_slug__",
                    value_string(&(data.clone()).get("slug").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_email__",
                    value_string(&(data.clone()).get("email").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_page__",
                    value_string(&(data.clone()).get("page").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_perPage__",
                    value_string(
                        &(data.clone())
                            .get("perPage")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_search__",
                    value_string(&(data.clone()).get("search").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_type__",
                    value_string(&(data.clone()).get("type").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_status__",
                    value_string(&(data.clone()).get("status").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_from__",
                    value_string(&(data.clone()).get("from").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_to__",
                    value_string(&(data.clone()).get("to").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_date__",
                    value_string(&(data.clone()).get("date").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_limit__",
                    value_string(&(data.clone()).get("limit").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_team__",
                    value_string(&(data.clone()).get("team").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_userId__",
                    value_string(&(data.clone()).get("userId").cloned().unwrap_or(Value::Null)),
                ),
                (
                    "__a1_agentId__",
                    value_string(
                        &(data.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_value__",
                    value_string(&(data.clone()).get("value").cloned().unwrap_or(Value::Null)),
                ),
            ],
        );
        self.0.request_typed("PUT", &url, Some(render_json(serde_json::from_str("{\"id\":\"__a1_id__\",\"name\":\"__a1_name__\",\"slug\":\"__a1_slug__\",\"email\":\"__a1_email__\",\"page\":\"__a1_page__\",\"perPage\":\"__a1_perPage__\",\"search\":\"__a1_search__\",\"type\":\"__a1_type__\",\"status\":\"__a1_status__\",\"from\":\"__a1_from__\",\"to\":\"__a1_to__\",\"date\":\"__a1_date__\",\"limit\":\"__a1_limit__\",\"team\":\"__a1_team__\",\"userId\":\"__a1_userId__\",\"agentId\":\"__a1_agentId__\",\"value\":\"__a1_value__\"}").unwrap_or(Value::Null), &[("__a1_id__", (data.clone()).get("id").cloned().unwrap_or(Value::Null)), ("__a1_name__", (data.clone()).get("name").cloned().unwrap_or(Value::Null)), ("__a1_slug__", (data.clone()).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_email__", (data.clone()).get("email").cloned().unwrap_or(Value::Null)), ("__a1_page__", (data.clone()).get("page").cloned().unwrap_or(Value::Null)), ("__a1_perPage__", (data.clone()).get("perPage").cloned().unwrap_or(Value::Null)), ("__a1_search__", (data.clone()).get("search").cloned().unwrap_or(Value::Null)), ("__a1_type__", (data.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a1_status__", (data.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a1_from__", (data.clone()).get("from").cloned().unwrap_or(Value::Null)), ("__a1_to__", (data.clone()).get("to").cloned().unwrap_or(Value::Null)), ("__a1_date__", (data.clone()).get("date").cloned().unwrap_or(Value::Null)), ("__a1_limit__", (data.clone()).get("limit").cloned().unwrap_or(Value::Null)), ("__a1_team__", (data.clone()).get("team").cloned().unwrap_or(Value::Null)), ("__a1_userId__", (data.clone()).get("userId").cloned().unwrap_or(Value::Null)), ("__a1_agentId__", (data.clone()).get("agentId").cloned().unwrap_or(Value::Null)), ("__a1_value__", (data.clone()).get("value").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct SocialPostsResource(pub Resource);

impl SocialPostsResource {
    pub async fn analytics(&self, days: Option<Value>) -> Result<SocialPostAnalytics> {
        let url = render_url(
            "social-posts/analytics?days=__a0__",
            &[(
                "__a0__",
                value_string(&(days.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn best_times(&self, params: Option<Value>) -> Result<Vec<SocialPostScheduleSlot>> {
        let url = render_url(
            "social-posts/best-times?platform=__a0_platform__&accountId=__a0_accountId__&limit=__a0_limit__",
            &[
                (
                    "__a0_platform__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_accountId__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("accountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_limit__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn cancel(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/cancel",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn connections(&self) -> Result<Vec<SocialPostConnection>> {
        let url = "social-posts/connections";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn create(&self, payload: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts",
            &[
                (
                    "__a0_platform__",
                    value_string(
                        &(payload.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_accountId__",
                    value_string(
                        &(payload.clone())
                            .get("accountId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_format__",
                    value_string(
                        &(payload.clone())
                            .get("format")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_body__",
                    value_string(
                        &(payload.clone())
                            .get("body")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_collaborators__",
                    value_string(
                        &(payload.clone())
                            .get("collaborators")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_exportIds__",
                    value_string(
                        &(payload.clone())
                            .get("exportIds")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_elementVariationId__",
                    value_string(
                        &(payload.clone())
                            .get("elementVariationId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(payload.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"platform\":\"__a0_platform__\",\"accountId\":\"__a0_accountId__\",\"format\":\"__a0_format__\",\"body\":\"__a0_body__\",\"collaborators\":\"__a0_collaborators__\",\"media\":\"__a0_media__\",\"exportIds\":\"__a0_exportIds__\",\"elementVariationId\":\"__a0_elementVariationId__\",\"scheduledAt\":\"__a0_scheduledAt__\"}").unwrap_or(Value::Null), &[("__a0_platform__", (payload.clone()).get("platform").cloned().unwrap_or(Value::Null)), ("__a0_accountId__", (payload.clone()).get("accountId").cloned().unwrap_or(Value::Null)), ("__a0_format__", (payload.clone()).get("format").cloned().unwrap_or(Value::Null)), ("__a0_body__", (payload.clone()).get("body").cloned().unwrap_or(Value::Null)), ("__a0_collaborators__", (payload.clone()).get("collaborators").cloned().unwrap_or(Value::Null)), ("__a0_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_exportIds__", (payload.clone()).get("exportIds").cloned().unwrap_or(Value::Null)), ("__a0_elementVariationId__", (payload.clone()).get("elementVariationId").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (payload.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "social-posts/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn generate_caption(&self, payload: Value) -> Result<SocialPostGeneratedCaption> {
        let url = render_url(
            "social-posts/generate-caption",
            &[
                (
                    "__a0_platform__",
                    value_string(
                        &(payload.clone())
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_exportId__",
                    value_string(
                        &(payload.clone())
                            .get("exportId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_elementVariationId__",
                    value_string(
                        &(payload.clone())
                            .get("elementVariationId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_hint__",
                    value_string(
                        &(payload.clone())
                            .get("hint")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_agentId__",
                    value_string(
                        &(payload.clone())
                            .get("agentId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"platform\":\"__a0_platform__\",\"exportId\":\"__a0_exportId__\",\"elementVariationId\":\"__a0_elementVariationId__\",\"hint\":\"__a0_hint__\",\"agentId\":\"__a0_agentId__\"}").unwrap_or(Value::Null), &[("__a0_platform__", (payload.clone()).get("platform").cloned().unwrap_or(Value::Null)), ("__a0_exportId__", (payload.clone()).get("exportId").cloned().unwrap_or(Value::Null)), ("__a0_elementVariationId__", (payload.clone()).get("elementVariationId").cloned().unwrap_or(Value::Null)), ("__a0_hint__", (payload.clone()).get("hint").cloned().unwrap_or(Value::Null)), ("__a0_agentId__", (payload.clone()).get("agentId").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn get_shared(&self, token: Value) -> Result<SharedSocialPost> {
        let url = render_url(
            "social-posts/shared/__a0__",
            &[("__a0__", value_string(&(token.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<SocialPost>> {
        let url = render_url(
            "social-posts?status=__a0_status__&platform=__a0_platform__",
            &[
                (
                    "__a0_status__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_platform__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("platform")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn publish_now(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/publish-now",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn retry(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/retry",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn revoke_share(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/share",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn schedule(&self, id: Value, scheduled_at: Option<Value>) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/schedule",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1__",
                    value_string(&(scheduled_at.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"scheduledAt\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (scheduled_at.clone().unwrap_or(Value::Null)))],
                )),
            )
            .await
    }
    pub async fn share(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/share",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn sync_insights(&self, id: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__/sync-insights",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<SocialPost> {
        let url = render_url(
            "social-posts/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_body__",
                    value_string(
                        &(payload.clone())
                            .get("body")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_collaborators__",
                    value_string(
                        &(payload.clone())
                            .get("collaborators")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_format__",
                    value_string(
                        &(payload.clone())
                            .get("format")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"body\":\"__a1_body__\",\"collaborators\":\"__a1_collaborators__\",\"format\":\"__a1_format__\",\"media\":\"__a1_media__\"}").unwrap_or(Value::Null), &[("__a1_body__", (payload.clone()).get("body").cloned().unwrap_or(Value::Null)), ("__a1_collaborators__", (payload.clone()).get("collaborators").cloned().unwrap_or(Value::Null)), ("__a1_format__", (payload.clone()).get("format").cloned().unwrap_or(Value::Null)), ("__a1_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct StatsResource(pub Resource);

impl StatsResource {
    pub async fn get_gamification(&self) -> Result<GamificationData> {
        let url = "me/stats";
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct StoreResource(pub Resource);

impl StoreResource {
    pub async fn commissions(&self, team_slug: Value) -> Result<Vec<CommissionAgreement>> {
        let url = render_url(
            "billing/commissions?team=__a0__",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn earnings(
        &self,
        team_slug: Value,
        page: Option<Value>,
    ) -> Result<Vec<TeamEarning>> {
        let url = render_url(
            "earnings?team=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn earnings_balance(&self, team_slug: Value) -> Result<TeamEarningsBalance> {
        let url = render_url(
            "earnings/balance?team=__a0__",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, locale: Option<Value>) -> Result<StoreData> {
        let url = render_url(
            "billing/catalog?locale=__a0__",
            &[(
                "__a0__",
                value_string(&(locale.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn payout_address(&self, team_slug: Value) -> Result<TeamPayoutAddress> {
        let url = render_url(
            "payouts/payout-address?team=__a0__",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn payouts(&self, team_slug: Value, page: Option<Value>) -> Result<Vec<TeamPayout>> {
        let url = render_url(
            "payouts?team=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn price_tiers(&self) -> Result<Vec<StorePriceTier>> {
        let url = "billing/price-tiers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn purchase(
        &self,
        entity_type: Value,
        entity_id: Value,
        payment_method: Option<Value>,
    ) -> Result<StorePurchaseResult> {
        let url = render_url(
            "billing/purchase",
            &[
                ("__a0__", value_string(&(entity_type.clone()))),
                ("__a1__", value_string(&(entity_id.clone()))),
                (
                    "__a2__",
                    value_string(&(payment_method.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"entityType\":\"__a0__\",\"entityId\":\"__a1__\",\"paymentMethod\":\"__a2__\"}").unwrap_or(Value::Null), &[("__a0__", (entity_type.clone())), ("__a1__", (entity_id.clone())), ("__a2__", (payment_method.clone().unwrap_or(Value::Null)))]))).await
    }
    pub async fn request_payout(&self, team_slug: Value) -> Result<TeamPayout> {
        let url = render_url("payouts", &[("__a0__", value_string(&(team_slug.clone())))]);
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (team_slug.clone()))],
                )),
            )
            .await
    }
    pub async fn update_payout_address(
        &self,
        team_slug: Value,
        address: Value,
        chain: Option<Value>,
    ) -> Result<()> {
        let url = render_url(
            "payouts/payout-address",
            &[
                ("__a0__", value_string(&(team_slug.clone()))),
                ("__a1__", value_string(&(address.clone()))),
                (
                    "__a2__",
                    value_string(&(chain.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_empty("PUT", &url, Some(render_json(serde_json::from_str("{\"team\":\"__a0__\",\"payoutAddress\":\"__a1__\",\"payoutChain\":\"__a2__\"}").unwrap_or(Value::Null), &[("__a0__", (team_slug.clone())), ("__a1__", (address.clone())), ("__a2__", (chain.clone().unwrap_or(Value::Null)))]))).await
    }
}

#[derive(Clone)]
pub struct SubscriptionsResource(pub Resource);

impl SubscriptionsResource {
    pub async fn cancel(&self, id: Value, team: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/cancel",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn cancel_plan(&self, team: Value) -> Result<()> {
        let url = render_url(
            "billing/plans/cancel",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (team.clone()))],
                )),
            )
            .await
    }
    pub async fn get(&self, id: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(
        &self,
        team: Option<Value>,
        filters: Option<Value>,
    ) -> Result<Vec<Subscription>> {
        let url = render_url(
            "subscriptions?shop=__a1_shop__",
            &[(
                "__a1_shop__",
                value_string(
                    &(filters.clone().unwrap_or(Value::Null))
                        .get("shop")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn pause(&self, id: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/pause",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn resume(&self, id: Value, team: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/resume",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn resume_delivery(&self, id: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/resume-delivery",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn resume_plan(&self, team: Value) -> Result<()> {
        let url = render_url(
            "billing/plans/resume",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"team\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (team.clone()))],
                )),
            )
            .await
    }
    pub async fn skip(&self, id: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/skip",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn stats(&self, team: Value) -> Result<TeamSubscriptionStats> {
        let url = render_url(
            "subscriptions/stats?team=__a0__",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update_delivery(&self, id: Value, data: Value) -> Result<Subscription> {
        let url = render_url(
            "subscriptions/__a0__/delivery",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_fulfillmentMethod__",
                    value_string(
                        &(data.clone())
                            .get("fulfillmentMethod")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_shippingAddressId__",
                    value_string(
                        &(data.clone())
                            .get("shippingAddressId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_shippingRateId__",
                    value_string(
                        &(data.clone())
                            .get("shippingRateId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_fulfillmentLocationId__",
                    value_string(
                        &(data.clone())
                            .get("fulfillmentLocationId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("PATCH", &url, Some(render_json(serde_json::from_str("{\"fulfillmentMethod\":\"__a1_fulfillmentMethod__\",\"shippingAddressId\":\"__a1_shippingAddressId__\",\"shippingRateId\":\"__a1_shippingRateId__\",\"fulfillmentLocationId\":\"__a1_fulfillmentLocationId__\"}").unwrap_or(Value::Null), &[("__a1_fulfillmentMethod__", (data.clone()).get("fulfillmentMethod").cloned().unwrap_or(Value::Null)), ("__a1_shippingAddressId__", (data.clone()).get("shippingAddressId").cloned().unwrap_or(Value::Null)), ("__a1_shippingRateId__", (data.clone()).get("shippingRateId").cloned().unwrap_or(Value::Null)), ("__a1_fulfillmentLocationId__", (data.clone()).get("fulfillmentLocationId").cloned().unwrap_or(Value::Null))]))).await
    }
}

#[derive(Clone)]
pub struct SwarmsResource(pub Resource);

impl SwarmsResource {
    pub async fn finalize_execution(
        &self,
        chain: Value,
        tx_hash: Value,
        actions: Option<Value>,
    ) -> Result<()> {
        let url = render_url(
            "swarms/finalize-exec",
            &[
                ("__a0__", value_string(&(chain.clone()))),
                ("__a1__", value_string(&(tx_hash.clone()))),
                (
                    "__a2__",
                    value_string(&(actions.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"chain\":\"__a0__\",\"tx\":\"__a1__\",\"actions\":[\"__a2__\"]}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (chain.clone())),
                        ("__a1__", (tx_hash.clone())),
                        ("__a2__", (actions.clone().unwrap_or(Value::Null))),
                    ],
                )),
            )
            .await
    }
    pub async fn finalize_proposal(
        &self,
        swarm: Value,
        tx_hash: Value,
        proposal: Value,
    ) -> Result<()> {
        let url = render_url(
            "swarms/__a0__/entities/finalize-proposal",
            &[
                ("__a0__", value_string(&(swarm.clone()))),
                ("__a1__", value_string(&(tx_hash.clone()))),
                ("__a2__", value_string(&(proposal.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"tx\":\"__a1__\",\"proposal\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (tx_hash.clone())),
                        ("__a2__", (proposal.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn finalize_signature(
        &self,
        swarm: Value,
        tx_hash: Value,
        proposal: Value,
    ) -> Result<()> {
        let url = render_url(
            "swarms/__a0__/entities/finalize-signature",
            &[
                ("__a0__", value_string(&(swarm.clone()))),
                ("__a1__", value_string(&(tx_hash.clone()))),
                ("__a2__", value_string(&(proposal.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"tx\":\"__a1__\",\"proposal\":\"__a2__\"}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a1__", (tx_hash.clone())),
                        ("__a2__", (proposal.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn list_agents(&self, swarm: Value) -> Result<Vec<Agent>> {
        let url = render_url(
            "swarms/__a0__/agents",
            &[("__a0__", value_string(&(swarm.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_swarms(&self, team: Value) -> Result<Vec<Swarm>> {
        let url = render_url(
            "swarms?team=__a0__",
            &[("__a0__", value_string(&(team.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn store_proposal(
        &self,
        agent: Value,
        swarm: Value,
        title: Value,
        description: Value,
        actions: Value,
        attachments: Value,
        poll: Value,
    ) -> Result<Proposal> {
        let url = render_url(
            "swarms/__a1__/entities/proposals",
            &[
                ("__a1__", value_string(&(swarm.clone()))),
                ("__a0__", value_string(&(agent.clone()))),
                ("__a2__", value_string(&(title.clone()))),
                ("__a3__", value_string(&(description.clone()))),
                ("__a4__", value_string(&(actions.clone()))),
                ("__a5__", value_string(&(attachments.clone()))),
                ("__a6__", value_string(&(poll.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"title\":\"__a2__\",\"description\":\"__a3__\",\"actions\":[\"__a4__\"],\"attachments\":[\"__a5__\"],\"poll\":[\"__a6__\"]}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a2__", (title.clone())), ("__a3__", (description.clone())), ("__a4__", (actions.clone())), ("__a5__", (attachments.clone())), ("__a6__", (poll.clone()))]))).await
    }
}

#[derive(Clone)]
pub struct TagsResource(pub Resource);

impl TagsResource {
    pub async fn create(&self, name: Value, r#type: Option<Value>) -> Result<Vec<Tag>> {
        let url = render_url(
            "tags",
            &[
                ("__a0__", value_string(&(name.clone()))),
                (
                    "__a1_slug__",
                    value_string(
                        &(r#type.clone().unwrap_or(Value::Null))
                            .get("slug")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_name__",
                    value_string(
                        &(r#type.clone().unwrap_or(Value::Null))
                            .get("name")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_type__",
                    value_string(
                        &(r#type.clone().unwrap_or(Value::Null))
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"name\":\"__a0__\",\"type\":{\"slug\":\"__a1_slug__\",\"name\":\"__a1_name__\",\"type\":\"__a1_type__\"}}").unwrap_or(Value::Null), &[("__a0__", (name.clone())), ("__a1_slug__", (r#type.clone().unwrap_or(Value::Null)).get("slug").cloned().unwrap_or(Value::Null)), ("__a1_name__", (r#type.clone().unwrap_or(Value::Null)).get("name").cloned().unwrap_or(Value::Null)), ("__a1_type__", (r#type.clone().unwrap_or(Value::Null)).get("type").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn list(&self, r#type: Option<Value>) -> Result<Vec<Tag>> {
        let url = render_url(
            "tags?type=__a0__",
            &[(
                "__a0__",
                value_string(&(r#type.clone().unwrap_or(Value::Null))),
            )],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

#[derive(Clone)]
pub struct TasksResource(pub Resource);

impl TasksResource {
    pub async fn create(
        &self,
        agent: Value,
        room: Value,
        warp: Value,
        options: Option<Value>,
    ) -> Result<Task> {
        let url = render_url(
            "tasks",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                ("__a1__", value_string(&(room.clone()))),
                ("__a2__", value_string(&(warp.clone()))),
                (
                    "__a3_cronExpression__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("cronExpression")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_inputs__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("inputs")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_maxRuns__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("maxRuns")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_startsAt__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a3_endsAt__",
                    value_string(
                        &(options.clone().unwrap_or(Value::Null))
                            .get("endsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"room\":\"__a1__\",\"warp\":\"__a2__\",\"cron_expression\":\"__a3_cronExpression__\",\"inputs\":\"__a3_inputs__\",\"max_runs\":\"__a3_maxRuns__\",\"starts_at\":\"__a3_startsAt__\",\"ends_at\":\"__a3_endsAt__\"}").unwrap_or(Value::Null), &[("__a0__", (agent.clone())), ("__a1__", (room.clone())), ("__a2__", (warp.clone())), ("__a3_cronExpression__", (options.clone().unwrap_or(Value::Null)).get("cronExpression").cloned().unwrap_or(Value::Null)), ("__a3_inputs__", (options.clone().unwrap_or(Value::Null)).get("inputs").cloned().unwrap_or(Value::Null)), ("__a3_maxRuns__", (options.clone().unwrap_or(Value::Null)).get("maxRuns").cloned().unwrap_or(Value::Null)), ("__a3_startsAt__", (options.clone().unwrap_or(Value::Null)).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a3_endsAt__", (options.clone().unwrap_or(Value::Null)).get("endsAt").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("tasks/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn list(&self, agent: Value, page: Option<Value>) -> Result<Vec<Task>> {
        let url = render_url(
            "tasks?agent=__a0__&page=__a1__",
            &[
                ("__a0__", value_string(&(agent.clone()))),
                (
                    "__a1__",
                    value_string(&(page.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn toggle(&self, id: Value) -> Result<Task> {
        let url = render_url(
            "tasks/__a0__/toggle",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct UpdatesResource(pub Resource);

impl UpdatesResource {
    pub async fn create(&self, payload: Value) -> Result<Update> {
        let url = render_url(
            "updates",
            &[
                (
                    "__a0_title__",
                    value_string(
                        &(payload.clone())
                            .get("title")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_type__",
                    value_string(
                        &(payload.clone())
                            .get("type")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_kind__",
                    value_string(
                        &(payload.clone())
                            .get("kind")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_body__",
                    value_string(
                        &(payload.clone())
                            .get("body")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_imageUrl__",
                    value_string(
                        &(payload.clone())
                            .get("imageUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_media__",
                    value_string(
                        &(payload.clone())
                            .get("media")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_linkUrl__",
                    value_string(
                        &(payload.clone())
                            .get("linkUrl")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_startsAt__",
                    value_string(
                        &(payload.clone())
                            .get("startsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_endsAt__",
                    value_string(
                        &(payload.clone())
                            .get("endsAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_allDay__",
                    value_string(
                        &(payload.clone())
                            .get("allDay")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_visibility__",
                    value_string(
                        &(payload.clone())
                            .get("visibility")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_seriesId__",
                    value_string(
                        &(payload.clone())
                            .get("seriesId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_recurrenceId__",
                    value_string(
                        &(payload.clone())
                            .get("recurrenceId")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_status__",
                    value_string(
                        &(payload.clone())
                            .get("status")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_scheduledAt__",
                    value_string(
                        &(payload.clone())
                            .get("scheduledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a0_props__",
                    value_string(
                        &(payload.clone())
                            .get("props")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"title\":\"__a0_title__\",\"type\":\"__a0_type__\",\"kind\":\"__a0_kind__\",\"body\":\"__a0_body__\",\"imageUrl\":\"__a0_imageUrl__\",\"media\":\"__a0_media__\",\"linkUrl\":\"__a0_linkUrl__\",\"startsAt\":\"__a0_startsAt__\",\"endsAt\":\"__a0_endsAt__\",\"allDay\":\"__a0_allDay__\",\"visibility\":\"__a0_visibility__\",\"seriesId\":\"__a0_seriesId__\",\"recurrenceId\":\"__a0_recurrenceId__\",\"status\":\"__a0_status__\",\"scheduledAt\":\"__a0_scheduledAt__\",\"props\":\"__a0_props__\"}").unwrap_or(Value::Null), &[("__a0_title__", (payload.clone()).get("title").cloned().unwrap_or(Value::Null)), ("__a0_type__", (payload.clone()).get("type").cloned().unwrap_or(Value::Null)), ("__a0_kind__", (payload.clone()).get("kind").cloned().unwrap_or(Value::Null)), ("__a0_body__", (payload.clone()).get("body").cloned().unwrap_or(Value::Null)), ("__a0_imageUrl__", (payload.clone()).get("imageUrl").cloned().unwrap_or(Value::Null)), ("__a0_media__", (payload.clone()).get("media").cloned().unwrap_or(Value::Null)), ("__a0_linkUrl__", (payload.clone()).get("linkUrl").cloned().unwrap_or(Value::Null)), ("__a0_startsAt__", (payload.clone()).get("startsAt").cloned().unwrap_or(Value::Null)), ("__a0_endsAt__", (payload.clone()).get("endsAt").cloned().unwrap_or(Value::Null)), ("__a0_allDay__", (payload.clone()).get("allDay").cloned().unwrap_or(Value::Null)), ("__a0_visibility__", (payload.clone()).get("visibility").cloned().unwrap_or(Value::Null)), ("__a0_seriesId__", (payload.clone()).get("seriesId").cloned().unwrap_or(Value::Null)), ("__a0_recurrenceId__", (payload.clone()).get("recurrenceId").cloned().unwrap_or(Value::Null)), ("__a0_status__", (payload.clone()).get("status").cloned().unwrap_or(Value::Null)), ("__a0_scheduledAt__", (payload.clone()).get("scheduledAt").cloned().unwrap_or(Value::Null)), ("__a0_props__", (payload.clone()).get("props").cloned().unwrap_or(Value::Null))]))).await
    }
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url("updates/__a0__", &[("__a0__", value_string(&(id.clone())))]);
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn get(&self, id: Value, params: Option<Value>) -> Result<Update> {
        let url = render_url(
            "updates/__a0__?team=__a1_team__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_team__",
                    value_string(
                        &(params.clone().unwrap_or(Value::Null))
                            .get("team")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_shared(&self, token: Value) -> Result<Update> {
        let url = render_url(
            "updates/shared/__a0__",
            &[("__a0__", value_string(&(token.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list(&self, params: Option<Value>) -> Result<Vec<Update>> {
        let url = "updates";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn stats(&self) -> Result<UpdateStats> {
        let url = "updates/stats";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn update(&self, id: Value, payload: Value) -> Result<Update> {
        let url = render_url(
            "updates/__a0__",
            &[
                ("__a0__", value_string(&(id.clone()))),
                (
                    "__a1_cancelledAt__",
                    value_string(
                        &(payload.clone())
                            .get("cancelledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0
            .request_typed(
                "PATCH",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"cancelledAt\":\"__a1_cancelledAt__\"}")
                        .unwrap_or(Value::Null),
                    &[(
                        "__a1_cancelledAt__",
                        (payload.clone())
                            .get("cancelledAt")
                            .cloned()
                            .unwrap_or(Value::Null),
                    )],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct UpgradesResource(pub Resource);

impl UpgradesResource {
    pub async fn accept(&self, agent_id: Value, upgrade_id: Value) -> Result<Upgrade> {
        let url = render_url(
            "agents/__a0__/upgrades/__a1__/accept",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(upgrade_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn get(&self, agent_id: Value, upgrade_id: Value) -> Result<Upgrade> {
        let url = render_url(
            "agents/__a0__/upgrades/__a1__",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(upgrade_id.clone()))),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_pending_by_agent(
        &self,
        agent_id: Value,
        entity_type: Option<Value>,
        status: Option<Value>,
    ) -> Result<Vec<Upgrade>> {
        let url = render_url(
            "agents/__a0__/upgrades?entityType=__a1__&status=%5Bobject+Object%5D",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                (
                    "__a1__",
                    value_string(&(entity_type.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_pending_by_team(&self, team_slug: Value) -> Result<Vec<Upgrade>> {
        let url = render_url(
            "teams/__a0__/upgrades/pending",
            &[("__a0__", value_string(&(team_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn propose(
        &self,
        agent_id: Value,
        entity_type: Value,
        proposed_content: Value,
        reason: Option<Value>,
        entity_id: Option<Value>,
    ) -> Result<Upgrade> {
        let url = render_url(
            "agents/__a0__/upgrades",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(entity_type.clone()))),
                (
                    "__a4__",
                    value_string(&(entity_id.clone().unwrap_or(Value::Null))),
                ),
                ("__a2__", value_string(&(proposed_content.clone()))),
                (
                    "__a3__",
                    value_string(&(reason.clone().unwrap_or(Value::Null))),
                ),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"entityType\":\"__a1__\",\"entityId\":\"__a4__\",\"proposedContent\":\"__a2__\",\"reason\":\"__a3__\"}").unwrap_or(Value::Null), &[("__a1__", (entity_type.clone())), ("__a4__", (entity_id.clone().unwrap_or(Value::Null))), ("__a2__", (proposed_content.clone())), ("__a3__", (reason.clone().unwrap_or(Value::Null)))]))).await
    }
    pub async fn reject(&self, agent_id: Value, upgrade_id: Value) -> Result<Upgrade> {
        let url = render_url(
            "agents/__a0__/upgrades/__a1__/reject",
            &[
                ("__a0__", value_string(&(agent_id.clone()))),
                ("__a1__", value_string(&(upgrade_id.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct UsersResource(pub Resource);

impl UsersResource {
    pub async fn delete(&self, params: Option<Value>) -> Result<()> {
        let url = render_url(
            "me?type=__a0_type__&team=undefined",
            &[(
                "__a0_type__",
                value_string(
                    &(params.clone().unwrap_or(Value::Null))
                        .get("type")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            )],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn disconnect_social(&self, provider: Value) -> Result<UserPrivate> {
        let url = render_url(
            "me/socials/__a0__",
            &[("__a0__", value_string(&(provider.clone())))],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn get_affiliate(&self, code: Value) -> Result<Affiliate> {
        let url = render_url(
            "affiliates/__a0__",
            &[("__a0__", value_string(&(code.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_affiliate_tiers(&self) -> Result<Vec<AffiliateTier>> {
        let url = "affiliates/tiers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_me(&self) -> Result<UserPrivate> {
        let url = "me";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get_preference(&self, key: Value) -> Result<UsersGetPreference> {
        let url = render_url(
            "me/preferences/__a0__",
            &[("__a0__", value_string(&(key.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn resend_email_verification(&self) -> Result<UserPrivate> {
        let url = "me/resend-email-verification";
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{}").unwrap_or(Value::Null),
                    &[],
                )),
            )
            .await
    }
    pub async fn store_affiliate(
        &self,
        name: Value,
        email: Value,
        application: Value,
    ) -> Result<()> {
        let url = render_url(
            "affiliates",
            &[
                ("__a0__", value_string(&(name.clone()))),
                ("__a1__", value_string(&(email.clone()))),
                ("__a2__", value_string(&(application.clone()))),
            ],
        );
        self.0
            .request_empty(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str(
                        "{\"name\":\"__a0__\",\"email\":\"__a1__\",\"application\":\"__a2__\"}",
                    )
                    .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (name.clone())),
                        ("__a1__", (email.clone())),
                        ("__a2__", (application.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn update_email(&self, email: Value) -> Result<UserPrivate> {
        let url = render_url(
            "me/update-email",
            &[("__a0__", value_string(&(email.clone())))],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"email\":\"__a0__\"}").unwrap_or(Value::Null),
                    &[("__a0__", (email.clone()))],
                )),
            )
            .await
    }
    pub async fn update_me(&self, name: Value, timezone: Value) -> Result<UserPrivate> {
        let url = render_url(
            "me/update",
            &[
                ("__a0__", value_string(&(name.clone()))),
                ("__a1__", value_string(&(timezone.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"name\":\"__a0__\",\"timezone\":\"__a1__\"}")
                        .unwrap_or(Value::Null),
                    &[("__a0__", (name.clone())), ("__a1__", (timezone.clone()))],
                )),
            )
            .await
    }
    pub async fn update_preference(&self, key: Value, value: Value) -> Result<UserPrivate> {
        let url = render_url(
            "me/preferences/__a0__",
            &[
                ("__a0__", value_string(&(key.clone()))),
                ("__a1__", value_string(&(value.clone()))),
            ],
        );
        self.0
            .request_typed(
                "PUT",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"value\":\"__a1__\"}").unwrap_or(Value::Null),
                    &[("__a1__", (value.clone()))],
                )),
            )
            .await
    }
}

#[derive(Clone)]
pub struct WalletsResource(pub Resource);

impl WalletsResource {
    pub async fn delete(&self, agent_uuid: Value, chain: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "wallets?agent=__a0__&chain=__a1__",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(chain.clone()))),
            ],
        );
        self.0.request_typed("DELETE", &url, None).await
    }
    pub async fn get_providers(
        &self,
        agent_uuid: Value,
    ) -> Result<std::collections::HashMap<String, serde_json::Value>> {
        let url = render_url(
            "wallets/providers?agent=__a0__",
            &[("__a0__", value_string(&(agent_uuid.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn list_ramp_providers(&self) -> Result<Vec<RampProviderInfo>> {
        let url = "ramp/providers";
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn sort(&self, agent_uuid: Value, wallet_orders: Value) -> Result<AgentPrivate> {
        let url = render_url(
            "wallets/sort",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(wallet_orders.clone()))),
            ],
        );
        self.0
            .request_typed(
                "POST",
                &url,
                Some(render_json(
                    serde_json::from_str("{\"agent\":\"__a0__\",\"walletOrders\":[\"__a1__\"]}")
                        .unwrap_or(Value::Null),
                    &[
                        ("__a0__", (agent_uuid.clone())),
                        ("__a1__", (wallet_orders.clone())),
                    ],
                )),
            )
            .await
    }
    pub async fn store(
        &self,
        agent_uuid: Value,
        provider: Value,
        chain: Value,
        address: Value,
    ) -> Result<AgentPrivate> {
        let url = render_url(
            "wallets",
            &[
                ("__a0__", value_string(&(agent_uuid.clone()))),
                ("__a1__", value_string(&(provider.clone()))),
                ("__a2__", value_string(&(chain.clone()))),
                ("__a3__", value_string(&(address.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"agent\":\"__a0__\",\"provider\":\"__a1__\",\"chain\":\"__a2__\",\"address\":\"__a3__\"}").unwrap_or(Value::Null), &[("__a0__", (agent_uuid.clone())), ("__a1__", (provider.clone())), ("__a2__", (chain.clone())), ("__a3__", (address.clone()))]))).await
    }
}

#[derive(Clone)]
pub struct WorkspaceResource(pub Resource);

impl WorkspaceResource {
    pub async fn delete(&self, id: Value) -> Result<()> {
        let url = render_url(
            "workspaces/__a0__",
            &[("__a0__", value_string(&(id.clone())))],
        );
        self.0.request_empty("DELETE", &url, None).await
    }
    pub async fn files(
        &self,
        workspace_id: Value,
        opts: Option<Value>,
    ) -> Result<Vec<WorkspaceCloudFile>> {
        let url = render_url(
            "workspaces/__a0__/files?path=__a1_path__&offset=__a1_offset__&limit=__a1_limit__",
            &[
                ("__a0__", value_string(&(workspace_id.clone()))),
                (
                    "__a1_path__",
                    value_string(
                        &(opts.clone().unwrap_or(Value::Null))
                            .get("path")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_offset__",
                    value_string(
                        &(opts.clone().unwrap_or(Value::Null))
                            .get("offset")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
                (
                    "__a1_limit__",
                    value_string(
                        &(opts.clone().unwrap_or(Value::Null))
                            .get("limit")
                            .cloned()
                            .unwrap_or(Value::Null),
                    ),
                ),
            ],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn get(&self, team_id_or_slug: Value) -> Result<Vec<WorkspaceInfo>> {
        let url = render_url(
            "workspaces?team=__a0__",
            &[("__a0__", value_string(&(team_id_or_slug.clone())))],
        );
        self.0.request_typed("GET", &url, None).await
    }
    pub async fn register(
        &self,
        team_id: Value,
        device_id: Value,
        device_name: Value,
        device_type: Value,
        workspace_path: Value,
        encryption_key_hash: Value,
        platform_version: Value,
        name: Option<Value>,
    ) -> Result<WorkspaceInfo> {
        let url = render_url(
            "workspaces/register",
            &[
                ("__a1__", value_string(&(device_id.clone()))),
                ("__a2__", value_string(&(device_name.clone()))),
                ("__a3__", value_string(&(device_type.clone()))),
                ("__a4__", value_string(&(workspace_path.clone()))),
                ("__a5__", value_string(&(encryption_key_hash.clone()))),
                ("__a6__", value_string(&(platform_version.clone()))),
                (
                    "__a7__",
                    value_string(&(name.clone().unwrap_or(Value::Null))),
                ),
                ("__a0__", value_string(&(team_id.clone()))),
            ],
        );
        self.0.request_typed("POST", &url, Some(render_json(serde_json::from_str("{\"deviceId\":\"__a1__\",\"deviceName\":\"__a2__\",\"deviceType\":\"__a3__\",\"workspacePath\":\"__a4__\",\"encryptionKeyHash\":\"__a5__\",\"platformVersion\":\"__a6__\",\"name\":\"__a7__\",\"team\":\"__a0__\"}").unwrap_or(Value::Null), &[("__a1__", (device_id.clone())), ("__a2__", (device_name.clone())), ("__a3__", (device_type.clone())), ("__a4__", (workspace_path.clone())), ("__a5__", (encryption_key_hash.clone())), ("__a6__", (platform_version.clone())), ("__a7__", (name.clone().unwrap_or(Value::Null))), ("__a0__", (team_id.clone()))]))).await
    }
    pub async fn upload_file(
        &self,
        workspace_id: Value,
        file: Value,
        path_override: Option<Value>,
    ) -> Result<WorkspaceUploadedFile> {
        let url = render_url(
            "workspaces/__a0__/files/upload",
            &[("__a0__", value_string(&(workspace_id.clone())))],
        );
        self.0.request_typed("POST", &url, None).await
    }
}

impl crate::JoAiClient {
    pub fn accounting(&self) -> crate::resources::api::AccountingResource {
        crate::resources::api::AccountingResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn ads(&self) -> crate::resources::api::AdsResource {
        crate::resources::api::AdsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn agents(&self) -> crate::resources::api::AgentsResource {
        crate::resources::api::AgentsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn alerts(&self) -> crate::resources::api::AlertsResource {
        crate::resources::api::AlertsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn analytics(&self) -> crate::resources::api::AnalyticsResource {
        crate::resources::api::AnalyticsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn api_tokens(&self) -> crate::resources::api::ApiTokensResource {
        crate::resources::api::ApiTokensResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn appointments(&self) -> crate::resources::api::AppointmentsResource {
        crate::resources::api::AppointmentsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn artifacts(&self) -> crate::resources::api::ArtifactsResource {
        crate::resources::api::ArtifactsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn audit_logs(&self) -> crate::resources::api::AuditLogsResource {
        crate::resources::api::AuditLogsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn automations(&self) -> crate::resources::api::AutomationsResource {
        crate::resources::api::AutomationsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn billing(&self) -> crate::resources::api::BillingResource {
        crate::resources::api::BillingResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn blueprints(&self) -> crate::resources::api::BlueprintsResource {
        crate::resources::api::BlueprintsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn campaigns(&self) -> crate::resources::api::CampaignsResource {
        crate::resources::api::CampaignsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn cards(&self) -> crate::resources::api::CardsResource {
        crate::resources::api::CardsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn cart(&self) -> crate::resources::api::CartsResource {
        crate::resources::api::CartsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn challenges(&self) -> crate::resources::api::ChallengesResource {
        crate::resources::api::ChallengesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn changelog(&self) -> crate::resources::api::ChangelogResource {
        crate::resources::api::ChangelogResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn characters(&self) -> crate::resources::api::CharactersResource {
        crate::resources::api::CharactersResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn contact_stages(&self) -> crate::resources::api::ContactStagesResource {
        crate::resources::api::ContactStagesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn contacts(&self) -> crate::resources::api::ContactsResource {
        crate::resources::api::ContactsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn content(&self) -> crate::resources::api::ContentResource {
        crate::resources::api::ContentResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn contracts(&self) -> crate::resources::api::ContractsResource {
        crate::resources::api::ContractsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn coupons(&self) -> crate::resources::api::CouponsResource {
        crate::resources::api::CouponsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn courses(&self) -> crate::resources::api::CoursesResource {
        crate::resources::api::CoursesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn desk(&self) -> crate::resources::api::DeskResource {
        crate::resources::api::DeskResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn documents(&self) -> crate::resources::api::DocumentsResource {
        crate::resources::api::DocumentsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn elements(&self) -> crate::resources::api::ElementsResource {
        crate::resources::api::ElementsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn entities(&self) -> crate::resources::api::EntitiesResource {
        crate::resources::api::EntitiesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn event_series(&self) -> crate::resources::api::EventSeriesResource {
        crate::resources::api::EventSeriesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn exports(&self) -> crate::resources::api::ExportsResource {
        crate::resources::api::ExportsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn flows(&self) -> crate::resources::api::FlowsResource {
        crate::resources::api::FlowsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn follows(&self) -> crate::resources::api::FollowsResource {
        crate::resources::api::FollowsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn funnels(&self) -> crate::resources::api::FunnelsResource {
        crate::resources::api::FunnelsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn goals(&self) -> crate::resources::api::GoalsResource {
        crate::resources::api::GoalsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn hooks(&self) -> crate::resources::api::HooksResource {
        crate::resources::api::HooksResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn hub(&self) -> crate::resources::api::HubResource {
        crate::resources::api::HubResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn ingestions(&self) -> crate::resources::api::IngestionsResource {
        crate::resources::api::IngestionsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn inquiries(&self) -> crate::resources::api::InquiriesResource {
        crate::resources::api::InquiriesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn installs(&self) -> crate::resources::api::InstallsResource {
        crate::resources::api::InstallsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn integrations(&self) -> crate::resources::api::IntegrationsResource {
        crate::resources::api::IntegrationsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn intents(&self) -> crate::resources::api::IntentsResource {
        crate::resources::api::IntentsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn items(&self) -> crate::resources::api::ItemsResource {
        crate::resources::api::ItemsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn kv(&self) -> crate::resources::api::KvResource {
        crate::resources::api::KvResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn links(&self) -> crate::resources::api::LinksResource {
        crate::resources::api::LinksResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn loyalty(&self) -> crate::resources::api::LoyaltyResource {
        crate::resources::api::LoyaltyResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn mcp(&self) -> crate::resources::api::McpResource {
        crate::resources::api::McpResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn media(&self) -> crate::resources::api::MediaResource {
        crate::resources::api::MediaResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn meetings(&self) -> crate::resources::api::MeetingsResource {
        crate::resources::api::MeetingsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn memories(&self) -> crate::resources::api::MemoriesResource {
        crate::resources::api::MemoriesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn messages(&self) -> crate::resources::api::MessagesResource {
        crate::resources::api::MessagesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn metrics(&self) -> crate::resources::api::MetricsResource {
        crate::resources::api::MetricsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn missions(&self) -> crate::resources::api::MissionsResource {
        crate::resources::api::MissionsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn notifications(&self) -> crate::resources::api::NotificationsResource {
        crate::resources::api::NotificationsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn office(&self) -> crate::resources::api::OfficeResource {
        crate::resources::api::OfficeResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn orders(&self) -> crate::resources::api::OrdersResource {
        crate::resources::api::OrdersResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn persona(&self) -> crate::resources::api::PersonaResource {
        crate::resources::api::PersonaResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn places(&self) -> crate::resources::api::PlacesResource {
        crate::resources::api::PlacesResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn private_warps(&self) -> crate::resources::api::WarpsResource {
        crate::resources::api::WarpsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn products(&self) -> crate::resources::api::ProductsResource {
        crate::resources::api::ProductsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn projects(&self) -> crate::resources::api::ProjectsResource {
        crate::resources::api::ProjectsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn proposals(&self) -> crate::resources::api::ProposalsResource {
        crate::resources::api::ProposalsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn reminders(&self) -> crate::resources::api::RemindersResource {
        crate::resources::api::RemindersResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn rooms(&self) -> crate::resources::api::RoomsResource {
        crate::resources::api::RoomsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn routes(&self) -> crate::resources::api::RoutesResource {
        crate::resources::api::RoutesResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn secrets(&self) -> crate::resources::api::SecretsResource {
        crate::resources::api::SecretsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn segments(&self) -> crate::resources::api::SegmentsResource {
        crate::resources::api::SegmentsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn services(&self) -> crate::resources::api::ServicesResource {
        crate::resources::api::ServicesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn shortcuts(&self) -> crate::resources::api::ShortcutsResource {
        crate::resources::api::ShortcutsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn sites(&self) -> crate::resources::api::SitesResource {
        crate::resources::api::SitesResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn skills(&self) -> crate::resources::api::SkillsResource {
        crate::resources::api::SkillsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn social_posts(&self) -> crate::resources::api::SocialPostsResource {
        crate::resources::api::SocialPostsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn stats(&self) -> crate::resources::api::StatsResource {
        crate::resources::api::StatsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn store(&self) -> crate::resources::api::StoreResource {
        crate::resources::api::StoreResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn subscriptions(&self) -> crate::resources::api::SubscriptionsResource {
        crate::resources::api::SubscriptionsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn swarms(&self) -> crate::resources::api::SwarmsResource {
        crate::resources::api::SwarmsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn tags(&self) -> crate::resources::api::TagsResource {
        crate::resources::api::TagsResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn tasks(&self) -> crate::resources::api::TasksResource {
        crate::resources::api::TasksResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn updates(&self) -> crate::resources::api::UpdatesResource {
        crate::resources::api::UpdatesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn upgrades(&self) -> crate::resources::api::UpgradesResource {
        crate::resources::api::UpgradesResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn users(&self) -> crate::resources::api::UsersResource {
        crate::resources::api::UsersResource(crate::resources::Resource::new(std::sync::Arc::new(
            self.clone(),
        )))
    }
    pub fn wallets(&self) -> crate::resources::api::WalletsResource {
        crate::resources::api::WalletsResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
    pub fn workspace(&self) -> crate::resources::api::WorkspaceResource {
        crate::resources::api::WorkspaceResource(crate::resources::Resource::new(
            std::sync::Arc::new(self.clone()),
        ))
    }
}
