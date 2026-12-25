// Request conformance: every Rust SDK method emits the same method, path and body as the TypeScript SDK.
use joai_sdk::{JoAiClient, JoAiClientConfig};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

struct Captured {
    method: String,
    path: String,
    body: Option<Value>,
}

fn mock_server(expected: usize) -> (String, mpsc::Receiver<Captured>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for _ in 0..expected {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buffer = Vec::new();
            let mut chunk = [0u8; 8192];
            loop {
                let read = match stream.read(&mut chunk) {
                    Ok(n) if n > 0 => n,
                    _ => break,
                };
                buffer.extend_from_slice(&chunk[..read]);
                if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                    let header_end = buffer.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                    let headers = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            line.to_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|v| v.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    while buffer.len() < header_end + length {
                        let read = match stream.read(&mut chunk) {
                            Ok(n) if n > 0 => n,
                            _ => break,
                        };
                        buffer.extend_from_slice(&chunk[..read]);
                    }
                    let text = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                    let mut lines = text.lines();
                    let request_line = lines.next().unwrap_or("");
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or("").to_string();
                    let path = parts.next().unwrap_or("").to_string();
                    let body_text =
                        String::from_utf8_lossy(&buffer[header_end..header_end + length])
                            .to_string();
                    let body = if body_text.trim().is_empty() {
                        None
                    } else {
                        Some(serde_json::from_str(&body_text).unwrap_or(Value::String(body_text)))
                    };
                    let _ = tx.send(Captured { method, path, body });
                    break;
                }
            }
            let payload = "[]";
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (format!("http://{addr}"), rx)
}

#[tokio::test]
async fn request_conformance_0() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .accounting()
        .accounts(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.accounts method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/ledger-accounts?includeArchived=1",
            "accounting.accounts path"
        );
        assert_eq!(req.body, None, "accounting.accounts body");
    }
    client
        .accounting()
        .asset_register(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.assetRegister method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/asset-register?fiscalYear=__a1__",
            "accounting.assetRegister path"
        );
        assert_eq!(req.body, None, "accounting.assetRegister body");
    }
    client
        .accounting()
        .bank_accounts(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.bankAccounts method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-accounts",
            "accounting.bankAccounts path"
        );
        assert_eq!(req.body, None, "accounting.bankAccounts body");
    }
    client
        .accounting()
        .bank_importers(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.bankImporters method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-importers",
            "accounting.bankImporters path"
        );
        assert_eq!(req.body, None, "accounting.bankImporters body");
    }
    client.accounting().bank_imports(serde_json::json!("__a0__"), Some(serde_json::json!({"bankAccountId":"__a1_bankAccountId__","page":"__a1_page__","perPage":"__a1_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.bankImports method");
        assert_eq!(
            req.path,
            "/v1/teams/__a0__/bank-imports?bankAccountId=__a1_bankAccountId__&page=__a1_page__&perPage=__a1_perPage__",
            "accounting.bankImports path"
        );
        assert_eq!(req.body, None, "accounting.bankImports body");
    }
    client
        .accounting()
        .bank_transaction(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.bankTransaction method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-transactions/__a1__",
            "accounting.bankTransaction path"
        );
        assert_eq!(req.body, None, "accounting.bankTransaction body");
    }
    client.accounting().bank_transactions(serde_json::json!("__a0__"), Some(serde_json::json!({"bankAccountId":"__a1_bankAccountId__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","search":"__a1_search__","page":"__a1_page__","perPage":"__a1_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.bankTransactions method");
        assert_eq!(
            req.path,
            "/v1/teams/__a0__/bank-transactions?bankAccountId=__a1_bankAccountId__&status=__a1_status__&from=__a1_from__&to=__a1_to__&search=__a1_search__&page=__a1_page__&perPage=__a1_perPage__",
            "accounting.bankTransactions path"
        );
        assert_eq!(req.body, None, "accounting.bankTransactions body");
    }
    client.accounting().book_depreciation(serde_json::json!("__a0__"), serde_json::json!({"fiscalYear":"__a1_fiscalYear__","approvalReference":"__a1_approvalReference__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.bookDepreciation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/depreciation-runs",
            "accounting.bookDepreciation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"fiscalYear":"__a1_fiscalYear__","approvalReference":"__a1_approvalReference__"})
            ),
            "accounting.bookDepreciation body"
        );
    }
    client.accounting().create_bank_account(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","iban":"__a1_iban__","bic":"__a1_bic__","currency":"__a1_currency__","ledgerAccountId":"__a1_ledgerAccountId__","provider":"__a1_provider__","openingBalance":"__a1_openingBalance__","openingBalanceDate":"__a1_openingBalanceDate__","importMapping":"__a1_importMapping__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.createBankAccount method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-accounts",
            "accounting.createBankAccount path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","iban":"__a1_iban__","bic":"__a1_bic__","currency":"__a1_currency__","ledgerAccountId":"__a1_ledgerAccountId__","provider":"__a1_provider__","openingBalance":"__a1_openingBalance__","openingBalanceDate":"__a1_openingBalanceDate__","importMapping":"__a1_importMapping__"})
            ),
            "accounting.createBankAccount body"
        );
    }
    client.accounting().create_fixed_asset(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","category":"__a1_category__","acquiredOn":"__a1_acquiredOn__","cost":"__a1_cost__","number":"__a1_number__","residualValue":"__a1_residualValue__","currency":"__a1_currency__","usefulLifeMonths":"__a1_usefulLifeMonths__","depreciationMethod":"__a1_depreciationMethod__","assetAccountId":"__a1_assetAccountId__","depreciationAccountId":"__a1_depreciationAccountId__","accumulatedDepreciationAccountId":"__a1_accumulatedDepreciationAccountId__","acquisitionLedgerEntryId":"__a1_acquisitionLedgerEntryId__","documentMediaId":"__a1_documentMediaId__","vendorContactId":"__a1_vendorContactId__","vendorName":"__a1_vendorName__","openingBookValue":"__a1_openingBookValue__","depreciationStartsOn":"__a1_depreciationStartsOn__","remainingLifeMonths":"__a1_remainingLifeMonths__","notes":"__a1_notes__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.createFixedAsset method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets",
            "accounting.createFixedAsset path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","category":"__a1_category__","acquiredOn":"__a1_acquiredOn__","cost":"__a1_cost__","number":"__a1_number__","residualValue":"__a1_residualValue__","currency":"__a1_currency__","usefulLifeMonths":"__a1_usefulLifeMonths__","depreciationMethod":"__a1_depreciationMethod__","assetAccountId":"__a1_assetAccountId__","depreciationAccountId":"__a1_depreciationAccountId__","accumulatedDepreciationAccountId":"__a1_accumulatedDepreciationAccountId__","acquisitionLedgerEntryId":"__a1_acquisitionLedgerEntryId__","documentMediaId":"__a1_documentMediaId__","vendorContactId":"__a1_vendorContactId__","vendorName":"__a1_vendorName__","openingBookValue":"__a1_openingBookValue__","depreciationStartsOn":"__a1_depreciationStartsOn__","remainingLifeMonths":"__a1_remainingLifeMonths__","notes":"__a1_notes__"})
            ),
            "accounting.createFixedAsset body"
        );
    }
    client
        .accounting()
        .depreciation_preview(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.depreciationPreview method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/depreciation-runs/preview?fiscalYear=__a1__",
            "accounting.depreciationPreview path"
        );
        assert_eq!(req.body, None, "accounting.depreciationPreview body");
    }
    client.accounting().disposal_preview(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"disposedOn":"__a2_disposedOn__","proceeds":"__a2_proceeds__","taxCodeId":"__a2_taxCodeId__","depositAccountId":"__a2_depositAccountId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.disposalPreview method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets/__a1__/disposal-preview",
            "accounting.disposalPreview path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"disposedOn":"__a2_disposedOn__","proceeds":"__a2_proceeds__","taxCodeId":"__a2_taxCodeId__","depositAccountId":"__a2_depositAccountId__"})
            ),
            "accounting.disposalPreview body"
        );
    }
    client.accounting().dispose_fixed_asset(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"disposedOn":"__a2_disposedOn__","proceeds":"__a2_proceeds__","taxCodeId":"__a2_taxCodeId__","depositAccountId":"__a2_depositAccountId__","approvalReference":"__a2_approvalReference__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.disposeFixedAsset method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets/__a1__/dispose",
            "accounting.disposeFixedAsset path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"disposedOn":"__a2_disposedOn__","proceeds":"__a2_proceeds__","taxCodeId":"__a2_taxCodeId__","depositAccountId":"__a2_depositAccountId__","approvalReference":"__a2_approvalReference__"})
            ),
            "accounting.disposeFixedAsset body"
        );
    }
    client.accounting().entries(serde_json::json!("__a0__"), Some(serde_json::json!({"from":"__a1_from__","to":"__a1_to__","sourceType":"__a1_sourceType__","sourceId":"__a1_sourceId__","accountId":"__a1_accountId__","page":"__a1_page__","perPage":"__a1_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.entries method");
        assert_eq!(
            req.path,
            "/v1/teams/__a0__/ledger-entries?from=__a1_from__&to=__a1_to__&sourceType=__a1_sourceType__&sourceId=__a1_sourceId__&accountId=__a1_accountId__&page=__a1_page__&perPage=__a1_perPage__",
            "accounting.entries path"
        );
        assert_eq!(req.body, None, "accounting.entries body");
    }
    client
        .accounting()
        .entry(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.entry method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/ledger-entries/__a1__",
            "accounting.entry path"
        );
        assert_eq!(req.body, None, "accounting.entry body");
    }
    client
        .accounting()
        .fixed_asset(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.fixedAsset method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets/__a1__?fiscalYear=__a2__",
            "accounting.fixedAsset path"
        );
        assert_eq!(req.body, None, "accounting.fixedAsset body");
    }
    client
        .accounting()
        .fixed_asset_options(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.fixedAssetOptions method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets/options",
            "accounting.fixedAssetOptions path"
        );
        assert_eq!(req.body, None, "accounting.fixedAssetOptions body");
    }
    client.accounting().fixed_assets(serde_json::json!("__a0__"), Some(serde_json::json!({"fiscalYear":"__a1_fiscalYear__","category":"__a1_category__","status":"__a1_status__","search":"__a1_search__","page":"__a1_page__","perPage":"__a1_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.fixedAssets method");
        assert_eq!(
            req.path,
            "/v1/teams/__a0__/fixed-assets?fiscalYear=__a1_fiscalYear__&category=__a1_category__&status=__a1_status__&search=__a1_search__&page=__a1_page__&perPage=__a1_perPage__",
            "accounting.fixedAssets path"
        );
        assert_eq!(req.body, None, "accounting.fixedAssets body");
    }
    client
        .accounting()
        .ignore_bank_transaction(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "accounting.ignoreBankTransaction method"
        );
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-transactions/__a1__/ignore",
            "accounting.ignoreBankTransaction path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "accounting.ignoreBankTransaction body"
        );
    }
    client.accounting().reopen_depreciation(serde_json::json!("__a0__"), serde_json::json!({"fiscalYear":"__a1_fiscalYear__","approvalReference":"__a1_approvalReference__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "accounting.reopenDepreciation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/depreciation-runs/reopen",
            "accounting.reopenDepreciation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"fiscalYear":"__a1_fiscalYear__","approvalReference":"__a1_approvalReference__"})
            ),
            "accounting.reopenDepreciation body"
        );
    }
    client
        .accounting()
        .tax_codes(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.taxCodes method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/tax-codes",
            "accounting.taxCodes path"
        );
        assert_eq!(req.body, None, "accounting.taxCodes body");
    }
    client.accounting().update_bank_account(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"fiscalYear":"__a2_fiscalYear__","amount":"__a2_amount__","months":"__a2_months__","cumulative":"__a2_cumulative__","bookValue":"__a2_bookValue__","status":"__a2_status__","bookedAt":"__a2_bookedAt__","runId":"__a2_runId__","ledgerEntryId":"__a2_ledgerEntryId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "accounting.updateBankAccount method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/bank-accounts/__a1__",
            "accounting.updateBankAccount path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"fiscalYear":"__a2_fiscalYear__","amount":"__a2_amount__","months":"__a2_months__","cumulative":"__a2_cumulative__","bookValue":"__a2_bookValue__","status":"__a2_status__","bookedAt":"__a2_bookedAt__","runId":"__a2_runId__","ledgerEntryId":"__a2_ledgerEntryId__"})
            ),
            "accounting.updateBankAccount body"
        );
    }
    client.accounting().update_fixed_asset(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"assetId":"__a2_assetId__","number":"__a2_number__","name":"__a2_name__","category":"__a2_category__","categoryLabel":"__a2_categoryLabel__","amount":"__a2_amount__","months":"__a2_months__","cumulative":"__a2_cumulative__","bookValue":"__a2_bookValue__","status":"__a2_status__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "accounting.updateFixedAsset method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/fixed-assets/__a1__",
            "accounting.updateFixedAsset path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"assetId":"__a2_assetId__","number":"__a2_number__","name":"__a2_name__","category":"__a2_category__","categoryLabel":"__a2_categoryLabel__","amount":"__a2_amount__","months":"__a2_months__","cumulative":"__a2_cumulative__","bookValue":"__a2_bookValue__","status":"__a2_status__"})
            ),
            "accounting.updateFixedAsset body"
        );
    }
    client
        .accounting()
        .vat_summary(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "accounting.vatSummary method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/vat-summary?from=__a1__&to=__a2__",
            "accounting.vatSummary path"
        );
        assert_eq!(req.body, None, "accounting.vatSummary body");
    }
    client.ads().accounts().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.accounts method");
        assert_eq!(req.path, "/v1/ads/accounts", "ads.accounts path");
        assert_eq!(req.body, None, "ads.accounts body");
    }
}

#[tokio::test]
async fn request_conformance_1() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.ads().actions(Some(serde_json::json!({"experimentId":"__a0_experimentId__","type":"__a0_type__","status":"__a0_status__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.actions method");
        assert_eq!(
            req.path,
            "/v1/ads/actions?experimentId=__a0_experimentId__&type=__a0_type__&status=__a0_status__",
            "ads.actions path"
        );
        assert_eq!(req.body, None, "ads.actions body");
    }
    client
        .ads()
        .add_audience_members(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.addAudienceMembers method");
        assert_eq!(
            req.path, "/v1/ads/audiences/__a0__/members",
            "ads.addAudienceMembers path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"members":[["__a1__"]]})),
            "ads.addAudienceMembers body"
        );
    }
    client
        .ads()
        .audience(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.audience method");
        assert_eq!(req.path, "/v1/ads/audiences/__a0__", "ads.audience path");
        assert_eq!(req.body, None, "ads.audience body");
    }
    client.ads().audiences().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.audiences method");
        assert_eq!(req.path, "/v1/ads/audiences", "ads.audiences path");
        assert_eq!(req.body, None, "ads.audiences body");
    }
    client
        .ads()
        .campaign(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.campaign method");
        assert_eq!(req.path, "/v1/ads/campaigns/__a0__", "ads.campaign path");
        assert_eq!(req.body, None, "ads.campaign body");
    }
    client
        .ads()
        .campaigns(Some(serde_json::json!({"status":"__a0_status__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.campaigns method");
        assert_eq!(
            req.path, "/v1/ads/campaigns?status=__a0_status__",
            "ads.campaigns path"
        );
        assert_eq!(req.body, None, "ads.campaigns body");
    }
    client.ads().create_account(serde_json::json!({"name":"__a0_name__","platform":"__a0_platform__","externalAccountId":"__a0_externalAccountId__","currency":"__a0_currency__","timezone":"__a0_timezone__","credentials":"__a0_credentials__","capabilities":"__a0_capabilities__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.createAccount method");
        assert_eq!(req.path, "/v1/ads/accounts", "ads.createAccount path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","platform":"__a0_platform__","externalAccountId":"__a0_externalAccountId__","currency":"__a0_currency__","timezone":"__a0_timezone__","credentials":"__a0_credentials__","capabilities":"__a0_capabilities__","meta":"__a0_meta__"})
            ),
            "ads.createAccount body"
        );
    }
    client.ads().create_audience(serde_json::json!({"adAccountId":"__a0_adAccountId__","name":"__a0_name__","type":"__a0_type__","source":"__a0_source__","retentionDays":"__a0_retentionDays__","refreshIntervalHours":"__a0_refreshIntervalHours__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.createAudience method");
        assert_eq!(req.path, "/v1/ads/audiences", "ads.createAudience path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"adAccountId":"__a0_adAccountId__","name":"__a0_name__","type":"__a0_type__","source":"__a0_source__","retentionDays":"__a0_retentionDays__","refreshIntervalHours":"__a0_refreshIntervalHours__","meta":"__a0_meta__"})
            ),
            "ads.createAudience body"
        );
    }
    client.ads().create_campaign(serde_json::json!({"accountId":"__a0_accountId__","name":"__a0_name__","market":"__a0_market__","language":"__a0_language__","objective":"__a0_objective__","conversionEvent":"__a0_conversionEvent__","dailyBudgetCents":"__a0_dailyBudgetCents__","monthlyBudgetCents":"__a0_monthlyBudgetCents__","targetCpaCents":"__a0_targetCpaCents__","targetRoas":"__a0_targetRoas__","currency":"__a0_currency__","entryUrl":"__a0_entryUrl__","awarenessStage":"__a0_awarenessStage__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.createCampaign method");
        assert_eq!(req.path, "/v1/ads/campaigns", "ads.createCampaign path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"accountId":"__a0_accountId__","name":"__a0_name__","market":"__a0_market__","language":"__a0_language__","objective":"__a0_objective__","conversionEvent":"__a0_conversionEvent__","dailyBudgetCents":"__a0_dailyBudgetCents__","monthlyBudgetCents":"__a0_monthlyBudgetCents__","targetCpaCents":"__a0_targetCpaCents__","targetRoas":"__a0_targetRoas__","currency":"__a0_currency__","entryUrl":"__a0_entryUrl__","awarenessStage":"__a0_awarenessStage__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","meta":"__a0_meta__"})
            ),
            "ads.createCampaign body"
        );
    }
    client.ads().create_creative(serde_json::json!({"concept":"__a0_concept__","hook":"__a0_hook__","headline":"__a0_headline__","primaryText":"__a0_primaryText__","description":"__a0_description__","callToAction":"__a0_callToAction__","destinationUrl":"__a0_destinationUrl__","awarenessStage":"__a0_awarenessStage__","format":"__a0_format__","claimsSource":"__a0_claimsSource__","status":"__a0_status__","media":"__a0_media__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.createCreative method");
        assert_eq!(req.path, "/v1/ads/creatives", "ads.createCreative path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"concept":"__a0_concept__","hook":"__a0_hook__","headline":"__a0_headline__","primaryText":"__a0_primaryText__","description":"__a0_description__","callToAction":"__a0_callToAction__","destinationUrl":"__a0_destinationUrl__","awarenessStage":"__a0_awarenessStage__","format":"__a0_format__","claimsSource":"__a0_claimsSource__","status":"__a0_status__","media":"__a0_media__","meta":"__a0_meta__"})
            ),
            "ads.createCreative body"
        );
    }
    client.ads().create_experiment(serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.createExperiment method");
        assert_eq!(req.path, "/v1/ads/experiments", "ads.createExperiment path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"})
            ),
            "ads.createExperiment body"
        );
    }
    client
        .ads()
        .creative(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.creative method");
        assert_eq!(req.path, "/v1/ads/creatives/__a0__", "ads.creative path");
        assert_eq!(req.body, None, "ads.creative body");
    }
    client.ads().creatives().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.creatives method");
        assert_eq!(req.path, "/v1/ads/creatives", "ads.creatives path");
        assert_eq!(req.body, None, "ads.creatives body");
    }
    client
        .ads()
        .delete_audience(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "ads.deleteAudience method");
        assert_eq!(
            req.path, "/v1/ads/audiences/__a0__",
            "ads.deleteAudience path"
        );
        assert_eq!(req.body, None, "ads.deleteAudience body");
    }
    client
        .ads()
        .events(Some(serde_json::json!({"eventName":"__a0_eventName__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.events method");
        assert_eq!(
            req.path, "/v1/ads/events?eventName=__a0_eventName__",
            "ads.events path"
        );
        assert_eq!(req.body, None, "ads.events body");
    }
    client
        .ads()
        .experiment(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.experiment method");
        assert_eq!(
            req.path, "/v1/ads/experiments/__a0__",
            "ads.experiment path"
        );
        assert_eq!(req.body, None, "ads.experiment body");
    }
    client
        .ads()
        .experiments(Some(
            serde_json::json!({"campaignId":"__a0_campaignId__","status":"__a0_status__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.experiments method");
        assert_eq!(
            req.path, "/v1/ads/experiments?campaignId=__a0_campaignId__&status=__a0_status__",
            "ads.experiments path"
        );
        assert_eq!(req.body, None, "ads.experiments body");
    }
    client
        .ads()
        .launch_experiment(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.launchExperiment method");
        assert_eq!(
            req.path, "/v1/ads/experiments/__a0__/launch",
            "ads.launchExperiment path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "ads.launchExperiment body"
        );
    }
    client
        .ads()
        .overview(Some(
            serde_json::json!({"from":"__a0_from__","to":"__a0_to__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.overview method");
        assert_eq!(
            req.path, "/v1/ads/overview?from=__a0_from__&to=__a0_to__",
            "ads.overview path"
        );
        assert_eq!(req.body, None, "ads.overview body");
    }
    client
        .ads()
        .pause_experiment(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"reason":"__a1_reason__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.pauseExperiment method");
        assert_eq!(
            req.path, "/v1/ads/experiments/__a0__/pause",
            "ads.pauseExperiment path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"reason":"__a1_reason__"})),
            "ads.pauseExperiment body"
        );
    }
    client.ads().performance(Some(serde_json::json!({"from":"__a0_from__","to":"__a0_to__","campaignId":"__a0_campaignId__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.performance method");
        assert_eq!(
            req.path,
            "/v1/ads/performance?from=__a0_from__&to=__a0_to__&campaignId=__a0_campaignId__",
            "ads.performance path"
        );
        assert_eq!(req.body, None, "ads.performance body");
    }
    client.ads().policy().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.policy method");
        assert_eq!(req.path, "/v1/ads/policy", "ads.policy path");
        assert_eq!(req.body, None, "ads.policy body");
    }
    client.ads().providers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.providers method");
        assert_eq!(req.path, "/v1/ads/providers", "ads.providers path");
        assert_eq!(req.body, None, "ads.providers body");
    }
    client.ads().recommendations().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ads.recommendations method");
        assert_eq!(
            req.path, "/v1/ads/recommendations",
            "ads.recommendations path"
        );
        assert_eq!(req.body, None, "ads.recommendations body");
    }
    client.ads().record_conversion(serde_json::json!({"externalRef":"__a0_externalRef__","eventType":"__a0_eventType__","status":"__a0_status__","valueCents":"__a0_valueCents__","currency":"__a0_currency__","clickId":"__a0_clickId__","matchedBy":"__a0_matchedBy__","occurredAt":"__a0_occurredAt__","platform":"__a0_platform__","adId":"__a0_adId__","experimentId":"__a0_experimentId__","campaignId":"__a0_campaignId__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.recordConversion method");
        assert_eq!(req.path, "/v1/ads/conversions", "ads.recordConversion path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"externalRef":"__a0_externalRef__","eventType":"__a0_eventType__","status":"__a0_status__","valueCents":"__a0_valueCents__","currency":"__a0_currency__","clickId":"__a0_clickId__","matchedBy":"__a0_matchedBy__","occurredAt":"__a0_occurredAt__","platform":"__a0_platform__","adId":"__a0_adId__","experimentId":"__a0_experimentId__","campaignId":"__a0_campaignId__","meta":"__a0_meta__"})
            ),
            "ads.recordConversion body"
        );
    }
}

#[tokio::test]
async fn request_conformance_2() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.ads().record_event(serde_json::json!({"externalId":"__a0_externalId__","eventName":"__a0_eventName__","occurredAt":"__a0_occurredAt__","visitorId":"__a0_visitorId__","contactId":"__a0_contactId__","email":"__a0_email__","phone":"__a0_phone__","valueCents":"__a0_valueCents__","currency":"__a0_currency__","url":"__a0_url__","referrer":"__a0_referrer__","clickId":"__a0_clickId__","utmSource":"__a0_utmSource__","utmMedium":"__a0_utmMedium__","utmCampaign":"__a0_utmCampaign__","utmContent":"__a0_utmContent__","utmTerm":"__a0_utmTerm__","campaignId":"__a0_campaignId__","experimentId":"__a0_experimentId__","adId":"__a0_adId__","meta":"__a0_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.recordEvent method");
        assert_eq!(req.path, "/v1/ads/events", "ads.recordEvent path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"externalId":"__a0_externalId__","eventName":"__a0_eventName__","occurredAt":"__a0_occurredAt__","visitorId":"__a0_visitorId__","contactId":"__a0_contactId__","email":"__a0_email__","phone":"__a0_phone__","valueCents":"__a0_valueCents__","currency":"__a0_currency__","url":"__a0_url__","referrer":"__a0_referrer__","clickId":"__a0_clickId__","utmSource":"__a0_utmSource__","utmMedium":"__a0_utmMedium__","utmCampaign":"__a0_utmCampaign__","utmContent":"__a0_utmContent__","utmTerm":"__a0_utmTerm__","campaignId":"__a0_campaignId__","experimentId":"__a0_experimentId__","adId":"__a0_adId__","meta":"__a0_meta__"})
            ),
            "ads.recordEvent body"
        );
    }
    client
        .ads()
        .sync_account(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"from":"__a1_from__","to":"__a1_to__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.syncAccount method");
        assert_eq!(
            req.path, "/v1/ads/accounts/__a0__/sync",
            "ads.syncAccount path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"from":"__a1_from__","to":"__a1_to__"})),
            "ads.syncAccount body"
        );
    }
    client
        .ads()
        .sync_audience(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.syncAudience method");
        assert_eq!(
            req.path, "/v1/ads/audiences/__a0__/sync",
            "ads.syncAudience path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "ads.syncAudience body"
        );
    }
    client
        .ads()
        .update_account(
            serde_json::json!("__a0__"),
            serde_json::json!({"status":"__a1_status__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "ads.updateAccount method");
        assert_eq!(
            req.path, "/v1/ads/accounts/__a0__",
            "ads.updateAccount path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"__a1_status__"})),
            "ads.updateAccount body"
        );
    }
    client
        .ads()
        .update_audience(
            serde_json::json!("__a0__"),
            serde_json::json!({"source":"__a1_source__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "ads.updateAudience method");
        assert_eq!(
            req.path, "/v1/ads/audiences/__a0__",
            "ads.updateAudience path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"source":"__a1_source__"})),
            "ads.updateAudience body"
        );
    }
    client
        .ads()
        .update_campaign(
            serde_json::json!("__a0__"),
            serde_json::json!({"status":"__a1_status__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "ads.updateCampaign method");
        assert_eq!(
            req.path, "/v1/ads/campaigns/__a0__",
            "ads.updateCampaign path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"__a1_status__"})),
            "ads.updateCampaign body"
        );
    }
    client.ads().update_creative(serde_json::json!("__a0__"), serde_json::json!({"campaignId":"__a1_campaignId__","name":"__a1_name__","concept":"__a1_concept__","hypothesis":"__a1_hypothesis__","budgetCents":"__a1_budgetCents__","targetCpaCents":"__a1_targetCpaCents__","minSpendCents":"__a1_minSpendCents__","minConversions":"__a1_minConversions__","decisionDate":"__a1_decisionDate__","startsAt":"__a1_startsAt__","endsAt":"__a1_endsAt__","landingUrl":"__a1_landingUrl__","creativeIds":"__a1_creativeIds__","audienceIds":"__a1_audienceIds__","excludeAudienceIds":"__a1_excludeAudienceIds__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "ads.updateCreative method");
        assert_eq!(
            req.path, "/v1/ads/creatives/__a0__",
            "ads.updateCreative path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"campaignId":"__a1_campaignId__","name":"__a1_name__","concept":"__a1_concept__","hypothesis":"__a1_hypothesis__","budgetCents":"__a1_budgetCents__","targetCpaCents":"__a1_targetCpaCents__","minSpendCents":"__a1_minSpendCents__","minConversions":"__a1_minConversions__","decisionDate":"__a1_decisionDate__","startsAt":"__a1_startsAt__","endsAt":"__a1_endsAt__","landingUrl":"__a1_landingUrl__","creativeIds":"__a1_creativeIds__","audienceIds":"__a1_audienceIds__","excludeAudienceIds":"__a1_excludeAudienceIds__","meta":"__a1_meta__"})
            ),
            "ads.updateCreative body"
        );
    }
    client.ads().update_experiment(serde_json::json!("__a0__"), serde_json::json!({"status":"__a1_status__","result":"__a1_result__","resultReason":"__a1_resultReason__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "ads.updateExperiment method");
        assert_eq!(
            req.path, "/v1/ads/experiments/__a0__",
            "ads.updateExperiment path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"status":"__a1_status__","result":"__a1_result__","resultReason":"__a1_resultReason__"})
            ),
            "ads.updateExperiment body"
        );
    }
    client
        .ads()
        .update_experiment_budget(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ads.updateExperimentBudget method");
        assert_eq!(
            req.path, "/v1/ads/experiments/__a0__/budget",
            "ads.updateExperimentBudget path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"budgetCents":"__a1__"})),
            "ads.updateExperimentBudget body"
        );
    }
    client.ads().update_policy(serde_json::json!({"autoPilotLevel":"__a0_autoPilotLevel__","maxDailySpendCents":"__a0_maxDailySpendCents__","maxMonthlySpendCents":"__a0_maxMonthlySpendCents__","maxScaleStepPercent":"__a0_maxScaleStepPercent__","minChangeIntervalHours":"__a0_minChangeIntervalHours__","testDays":"__a0_testDays__","killGraceDays":"__a0_killGraceDays__","minSpendCents":"__a0_minSpendCents__","minConversions":"__a0_minConversions__","bannedWords":"__a0_bannedWords__","approverIds":"__a0_approverIds__","killSwitch":"__a0_killSwitch__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "ads.updatePolicy method");
        assert_eq!(req.path, "/v1/ads/policy", "ads.updatePolicy path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"autoPilotLevel":"__a0_autoPilotLevel__","maxDailySpendCents":"__a0_maxDailySpendCents__","maxMonthlySpendCents":"__a0_maxMonthlySpendCents__","maxScaleStepPercent":"__a0_maxScaleStepPercent__","minChangeIntervalHours":"__a0_minChangeIntervalHours__","testDays":"__a0_testDays__","killGraceDays":"__a0_killGraceDays__","minSpendCents":"__a0_minSpendCents__","minConversions":"__a0_minConversions__","bannedWords":"__a0_bannedWords__","approverIds":"__a0_approverIds__","killSwitch":"__a0_killSwitch__"})
            ),
            "ads.updatePolicy body"
        );
    }
    client.agents().action_callback(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), serde_json::json!({"success":"__a3_success__","output":"__a3_output__","error":"__a3_error__","meta":"__a3_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.actionCallback method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/action-callback",
            "agents.actionCallback path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"room":"__a1__","action":"__a2__","result":{"success":"__a3_success__","output":"__a3_output__","error":"__a3_error__","meta":"__a3_meta__"}})
            ),
            "agents.actionCallback body"
        );
    }
    client.agents().create(serde_json::json!({"team":"__a0_team__","name":"__a0_name__","wallets":"__a0_wallets__","settings":"__a0_settings__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.create method");
        assert_eq!(req.path, "/v1/agents", "agents.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","name":"__a0_name__","wallets":"__a0_wallets__","settings":"__a0_settings__"})
            ),
            "agents.create body"
        );
    }
    client
        .agents()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "agents.delete method");
        assert_eq!(req.path, "/v1/agents/__a0__", "agents.delete path");
        assert_eq!(req.body, None, "agents.delete body");
    }
    client
        .agents()
        .delete_voice(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "agents.deleteVoice method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/voice/clone",
            "agents.deleteVoice path"
        );
        assert_eq!(req.body, None, "agents.deleteVoice body");
    }
    client
        .agents()
        .execute(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.execute method");
        assert_eq!(req.path, "/v1/agents/__a0__/execute", "agents.execute path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"preferences":{"ghost":false}})),
            "agents.execute body"
        );
    }
    client
        .agents()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.get method");
        assert_eq!(req.path, "/v1/agents/__a0__", "agents.get path");
        assert_eq!(req.body, None, "agents.get body");
    }
    client
        .agents()
        .get_actions(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.getActions method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/actions?page=__a1__",
            "agents.getActions path"
        );
        assert_eq!(req.body, None, "agents.getActions body");
    }
    client
        .agents()
        .get_setting(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.getSetting method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/settings/__a1__?brand=__a2__",
            "agents.getSetting path"
        );
        assert_eq!(req.body, None, "agents.getSetting body");
    }
    client
        .agents()
        .get_settings(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.getSettings method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/settings?brand=__a1__",
            "agents.getSettings path"
        );
        assert_eq!(req.body, None, "agents.getSettings body");
    }
    client.agents().grant_team(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"health":"__a2_health__","retail":"__a2_retail__","general":"__a2_general__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.grantTeam method");
        assert_eq!(req.path, "/v1/agents/__a0__/teams", "agents.grantTeam path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a1__","role":{"health":"__a2_health__","retail":"__a2_retail__","general":"__a2_general__"}})
            ),
            "agents.grantTeam body"
        );
    }
    client
        .agents()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.list method");
        assert_eq!(req.path, "/v1/agents?team=__a0__", "agents.list path");
        assert_eq!(req.body, None, "agents.list body");
    }
    client
        .agents()
        .list_teams(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.listTeams method");
        assert_eq!(req.path, "/v1/agents/__a0__/teams", "agents.listTeams path");
        assert_eq!(req.body, None, "agents.listTeams body");
    }
    client
        .agents()
        .list_trusted_actions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.listTrustedActions method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/trusted-actions",
            "agents.listTrustedActions path"
        );
        assert_eq!(req.body, None, "agents.listTrustedActions body");
    }
    client
        .agents()
        .move_to_team(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "agents.moveToTeam method");
        assert_eq!(req.path, "/v1/agents/__a0__/team", "agents.moveToTeam path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"teamSlug":"__a1__"})),
            "agents.moveToTeam body"
        );
    }
    client
        .agents()
        .provision_phone(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.provisionPhone method");
        assert_eq!(
            req.path, "/v1/integrations/__a0__/phone/provision",
            "agents.provisionPhone path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "agents.provisionPhone body"
        );
    }
}

#[tokio::test]
async fn request_conformance_3() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .agents()
        .publish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.publish method");
        assert_eq!(req.path, "/v1/agents/__a0__/publish", "agents.publish path");
        assert_eq!(req.body, Some(serde_json::json!({})), "agents.publish body");
    }
    client
        .agents()
        .remove_trusted_action(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "agents.removeTrustedAction method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/trusted-actions/__a1__",
            "agents.removeTrustedAction path"
        );
        assert_eq!(req.body, None, "agents.removeTrustedAction body");
    }
    client
        .agents()
        .revoke_team(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "agents.revokeTeam method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/teams/__a1__",
            "agents.revokeTeam path"
        );
        assert_eq!(req.body, None, "agents.revokeTeam body");
    }
    client
        .agents()
        .store_password(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.storePassword method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/password",
            "agents.storePassword path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"password":"__a1__"})),
            "agents.storePassword body"
        );
    }
    client
        .agents()
        .unpublish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "agents.unpublish method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/publish",
            "agents.unpublish path"
        );
        assert_eq!(req.body, None, "agents.unpublish body");
    }
    client
        .agents()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            Some(serde_json::json!(["__a3__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "agents.update method");
        assert_eq!(req.path, "/v1/agents/__a0__", "agents.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1__","description":"__a2__","avatar":[["__a3__"]]})),
            "agents.update body"
        );
    }
    client
        .agents()
        .update_meta(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "agents.updateMeta method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/meta/__a1__",
            "agents.updateMeta path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"value":"__a2__"})),
            "agents.updateMeta body"
        );
    }
    client
        .agents()
        .update_password(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "agents.updatePassword method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/password",
            "agents.updatePassword path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"password":"__a1__"})),
            "agents.updatePassword body"
        );
    }
    client
        .agents()
        .update_setting(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!({"auto":"__a2_auto__","engine":"__a2_engine__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "agents.updateSetting method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/settings/__a1__",
            "agents.updateSetting path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"value":{"auto":"__a2_auto__","engine":"__a2_engine__"}})),
            "agents.updateSetting body"
        );
    }
    client
        .agents()
        .upsert_setting(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.upsertSetting method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/settings",
            "agents.upsertSetting path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"brand":"__a1__","key":"__a2__","value":"__a3__"})),
            "agents.upsertSetting body"
        );
    }
    client
        .agents()
        .verify_password(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "agents.verifyPassword method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/password/verify",
            "agents.verifyPassword path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"password":"__a1__"})),
            "agents.verifyPassword body"
        );
    }
    client
        .agents()
        .wallet_key(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "agents.walletKey method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/wallet-key",
            "agents.walletKey path"
        );
        assert_eq!(req.body, None, "agents.walletKey body");
    }
    client
        .alerts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "alerts.delete method");
        assert_eq!(req.path, "/v1/alerts/__a0__", "alerts.delete path");
        assert_eq!(req.body, None, "alerts.delete body");
    }
    client
        .alerts()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "alerts.list method");
        assert_eq!(
            req.path, "/v1/alerts?agent=__a0__&page=__a1__",
            "alerts.list path"
        );
        assert_eq!(req.body, None, "alerts.list body");
    }
    client
        .alerts()
        .toggle(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "alerts.toggle method");
        assert_eq!(req.path, "/v1/alerts/__a0__/toggle", "alerts.toggle path");
        assert_eq!(req.body, Some(serde_json::json!({})), "alerts.toggle body");
    }
    client
        .analytics()
        .get_configuration(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "analytics.getConfiguration method");
        assert_eq!(
            req.path, "/v1/sites/analytics-config?key=__a0__",
            "analytics.getConfiguration path"
        );
        assert_eq!(req.body, None, "analytics.getConfiguration body");
    }
    client
        .analytics()
        .identity(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "analytics.identity method");
        assert_eq!(
            req.path, "/v1/analytics/identity?site=__a0__",
            "analytics.identity path"
        );
        assert_eq!(req.body, None, "analytics.identity body");
    }
    client.analytics().record_event(serde_json::json!("__a0__"), serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "analytics.recordEvent method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics/contact-events",
            "analytics.recordEvent path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})
            ),
            "analytics.recordEvent body"
        );
    }
    client
        .analytics()
        .track_events(serde_json::json!(["__a0__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "analytics.trackEvents method");
        assert_eq!(
            req.path, "/v1/tracking/events",
            "analytics.trackEvents path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"events":[["__a0__"]]})),
            "analytics.trackEvents body"
        );
    }
    client
        .api_tokens()
        .create(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "apiTokens.create method");
        assert_eq!(req.path, "/v1/api-tokens", "apiTokens.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a0__","teams":"__a1__"})),
            "apiTokens.create body"
        );
    }
    client
        .api_tokens()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "apiTokens.delete method");
        assert_eq!(req.path, "/v1/api-tokens/__a0__", "apiTokens.delete path");
        assert_eq!(req.body, None, "apiTokens.delete body");
    }
    client.api_tokens().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "apiTokens.list method");
        assert_eq!(req.path, "/v1/api-tokens", "apiTokens.list path");
        assert_eq!(req.body, None, "apiTokens.list body");
    }
    client
        .api_tokens()
        .update(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "apiTokens.update method");
        assert_eq!(req.path, "/v1/api-tokens/__a0__", "apiTokens.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"teams":"__a1__"})),
            "apiTokens.update body"
        );
    }
    client
        .appointments()
        .accept_waitlist_offer(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.acceptWaitlistOffer method"
        );
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/waitlist/__a1__/accept",
            "appointments.acceptWaitlistOffer path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"token":"__a2__"})),
            "appointments.acceptWaitlistOffer body"
        );
    }
    client
        .appointments()
        .assign_booking_resources(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "appointments.assignBookingResources method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/bookings/__a0__/resources",
            "appointments.assignBookingResources path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"resourceIds":[["__a1__"]]})),
            "appointments.assignBookingResources body"
        );
    }
}

#[tokio::test]
async fn request_conformance_4() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.appointments().book(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","scheduledAt":"__a1_scheduledAt__","description":"__a1_description__","conferenceProvider":"__a1_conferenceProvider__","timezone":"__a1_timezone__","attendeeEmail":"__a1_attendeeEmail__","attendeeName":"__a1_attendeeName__","contactIds":"__a1_contactIds__","attendees":"__a1_attendees__","serviceSlug":"__a1_serviceSlug__","appointmentRequestId":"__a1_appointmentRequestId__","configuration":"__a1_configuration__","quantity":"__a1_quantity__","couponCode":"__a1_couponCode__","place":"__a1_place__","preferredResourceId":"__a1_preferredResourceId__","adTracking":"__a1_adTracking__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.book method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/book",
            "appointments.book path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a1_title__","scheduledAt":"__a1_scheduledAt__","description":"__a1_description__","conferenceProvider":"__a1_conferenceProvider__","timezone":"__a1_timezone__","attendeeEmail":"__a1_attendeeEmail__","attendeeName":"__a1_attendeeName__","contactIds":"__a1_contactIds__","attendees":"__a1_attendees__","serviceSlug":"__a1_serviceSlug__","appointmentRequestId":"__a1_appointmentRequestId__","configuration":"__a1_configuration__","quantity":"__a1_quantity__","couponCode":"__a1_couponCode__","place":"__a1_place__","preferredResourceId":"__a1_preferredResourceId__","adTracking":"__a1_adTracking__"})
            ),
            "appointments.book body"
        );
    }
    client.appointments().book_as_staff(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","scheduledAt":"__a1_scheduledAt__","description":"__a1_description__","conferenceProvider":"__a1_conferenceProvider__","timezone":"__a1_timezone__","attendeeEmail":"__a1_attendeeEmail__","attendeeName":"__a1_attendeeName__","contactIds":"__a1_contactIds__","attendees":"__a1_attendees__","serviceSlug":"__a1_serviceSlug__","appointmentRequestId":"__a1_appointmentRequestId__","configuration":"__a1_configuration__","quantity":"__a1_quantity__","couponCode":"__a1_couponCode__","place":"__a1_place__","preferredResourceId":"__a1_preferredResourceId__","adTracking":"__a1_adTracking__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.bookAsStaff method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/book",
            "appointments.bookAsStaff path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"staffId":"__a0__","title":"__a1_title__","scheduledAt":"__a1_scheduledAt__","description":"__a1_description__","conferenceProvider":"__a1_conferenceProvider__","timezone":"__a1_timezone__","attendeeEmail":"__a1_attendeeEmail__","attendeeName":"__a1_attendeeName__","contactIds":"__a1_contactIds__","attendees":"__a1_attendees__","serviceSlug":"__a1_serviceSlug__","appointmentRequestId":"__a1_appointmentRequestId__","configuration":"__a1_configuration__","quantity":"__a1_quantity__","couponCode":"__a1_couponCode__","place":"__a1_place__","preferredResourceId":"__a1_preferredResourceId__","adTracking":"__a1_adTracking__"})
            ),
            "appointments.bookAsStaff body"
        );
    }
    client
        .appointments()
        .cancel(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!({"reason":"__a2_reason__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.cancel method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/__a1__/cancel",
            "appointments.cancel path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"reason":"__a2_reason__"})),
            "appointments.cancel body"
        );
    }
    client
        .appointments()
        .cancel_waitlist_entry(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.cancelWaitlistEntry method"
        );
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/waitlist/__a1__/cancel",
            "appointments.cancelWaitlistEntry path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"token":"__a2__"})),
            "appointments.cancelWaitlistEntry body"
        );
    }
    client.appointments().check_availability(serde_json::json!("__a0__"), serde_json::json!({"windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","durationMinutes":"__a1_durationMinutes__","timezone":"__a1_timezone__","limit":"__a1_limit__","serviceSlug":"__a1_serviceSlug__","quantity":"__a1_quantity__","place":"__a1_place__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.checkAvailability method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/availability",
            "appointments.checkAvailability path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","durationMinutes":"__a1_durationMinutes__","timezone":"__a1_timezone__","limit":"__a1_limit__","serviceSlug":"__a1_serviceSlug__","quantity":"__a1_quantity__","place":"__a1_place__"})
            ),
            "appointments.checkAvailability body"
        );
    }
    client.appointments().check_staff_availability(serde_json::json!("__a0__"), serde_json::json!({"windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","durationMinutes":"__a1_durationMinutes__","timezone":"__a1_timezone__","limit":"__a1_limit__","serviceSlug":"__a1_serviceSlug__","quantity":"__a1_quantity__","place":"__a1_place__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.checkStaffAvailability method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/availability",
            "appointments.checkStaffAvailability path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"staffId":"__a0__","windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","durationMinutes":"__a1_durationMinutes__","timezone":"__a1_timezone__","limit":"__a1_limit__","serviceSlug":"__a1_serviceSlug__","quantity":"__a1_quantity__","place":"__a1_place__"})
            ),
            "appointments.checkStaffAvailability body"
        );
    }
    client
        .appointments()
        .complete_booking_form(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "appointments.completeBookingForm method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/bookings/__a0__/forms/__a1__",
            "appointments.completeBookingForm path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "appointments.completeBookingForm body"
        );
    }
    client.appointments().convert_waitlist_entry(serde_json::json!("__a0__"), Some(serde_json::json!({"scheduledAt":"__a1_scheduledAt__","timezone":"__a1_timezone__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.convertWaitlistEntry method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/waitlist/__a0__/convert",
            "appointments.convertWaitlistEntry path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"scheduledAt":"__a1_scheduledAt__","timezone":"__a1_timezone__"})
            ),
            "appointments.convertWaitlistEntry body"
        );
    }
    client.appointments().create_booking(serde_json::json!({"place":"__a0_place__","guestName":"__a0_guestName__","guestEmail":"__a0_guestEmail__","guestPhone":"__a0_guestPhone__","groupSize":"__a0_groupSize__","scheduledAt":"__a0_scheduledAt__","timezone":"__a0_timezone__","notes":"__a0_notes__","resourceId":"__a0_resourceId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.createBooking method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/bookings",
            "appointments.createBooking path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"place":"__a0_place__","guestName":"__a0_guestName__","guestEmail":"__a0_guestEmail__","guestPhone":"__a0_guestPhone__","groupSize":"__a0_groupSize__","scheduledAt":"__a0_scheduledAt__","timezone":"__a0_timezone__","notes":"__a0_notes__","resourceId":"__a0_resourceId__"})
            ),
            "appointments.createBooking body"
        );
    }
    client.appointments().create_request(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","requesterName":"__a1_requesterName__","requesterEmail":"__a1_requesterEmail__","timezone":"__a1_timezone__","durationMinutes":"__a1_durationMinutes__","notes":"__a1_notes__","windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","preferredWindows":"__a1_preferredWindows__","end":"__a1_end__","serviceSlug":"__a1_serviceSlug__","configuration":"__a1_configuration__","place":"__a1_place__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.createRequest method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointment-requests",
            "appointments.createRequest path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a1_title__","requesterName":"__a1_requesterName__","requesterEmail":"__a1_requesterEmail__","timezone":"__a1_timezone__","durationMinutes":"__a1_durationMinutes__","notes":"__a1_notes__","windowStart":"__a1_windowStart__","windowEnd":"__a1_windowEnd__","preferredWindows":"__a1_preferredWindows__","end":"__a1_end__","serviceSlug":"__a1_serviceSlug__","configuration":"__a1_configuration__","place":"__a1_place__"})
            ),
            "appointments.createRequest body"
        );
    }
    client.appointments().create_resource_block(serde_json::json!({"place":"__a0_place__","areaId":"__a0_areaId__","resourceId":"__a0_resourceId__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","timezone":"__a0_timezone__","reason":"__a0_reason__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.createResourceBlock method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/resource-blocks",
            "appointments.createResourceBlock path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"place":"__a0_place__","areaId":"__a0_areaId__","resourceId":"__a0_resourceId__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","timezone":"__a0_timezone__","reason":"__a0_reason__"})
            ),
            "appointments.createResourceBlock body"
        );
    }
    client.appointments().create_time_block(serde_json::json!({"staffId":"__a0_staffId__","title":"__a0_title__","startAt":"__a0_startAt__","endAt":"__a0_endAt__","timezone":"__a0_timezone__","notes":"__a0_notes__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.createTimeBlock method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/time-blocks",
            "appointments.createTimeBlock path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"staffId":"__a0_staffId__","title":"__a0_title__","startAt":"__a0_startAt__","endAt":"__a0_endAt__","timezone":"__a0_timezone__","notes":"__a0_notes__"})
            ),
            "appointments.createTimeBlock body"
        );
    }
    client
        .appointments()
        .decline_waitlist_offer(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.declineWaitlistOffer method"
        );
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/waitlist/__a1__/decline",
            "appointments.declineWaitlistOffer path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"token":"__a2__"})),
            "appointments.declineWaitlistOffer body"
        );
    }
    client
        .appointments()
        .delete_resource_block(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "DELETE",
            "appointments.deleteResourceBlock method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/resource-blocks/__a0__?place=__a1__",
            "appointments.deleteResourceBlock path"
        );
        assert_eq!(req.body, None, "appointments.deleteResourceBlock body");
    }
    client
        .appointments()
        .delete_time_block(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "appointments.deleteTimeBlock method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/time-blocks/__a0__",
            "appointments.deleteTimeBlock path"
        );
        assert_eq!(req.body, None, "appointments.deleteTimeBlock body");
    }
    client
        .appointments()
        .get_booking_layout(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getBookingLayout method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/resources?place=__a0__",
            "appointments.getBookingLayout path"
        );
        assert_eq!(req.body, None, "appointments.getBookingLayout body");
    }
    client
        .appointments()
        .get_booking_report(
            Some(serde_json::json!("__a0__")),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getBookingReport method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/report?from=__a0__&to=__a1__&place=__a2__",
            "appointments.getBookingReport path"
        );
        assert_eq!(req.body, None, "appointments.getBookingReport body");
    }
    client
        .appointments()
        .get_policy(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getPolicy method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/policy?place=__a0__",
            "appointments.getPolicy path"
        );
        assert_eq!(req.body, None, "appointments.getPolicy body");
    }
    client
        .appointments()
        .get_resource_blocks(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getResourceBlocks method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/resource-blocks?place=__a0__",
            "appointments.getResourceBlocks path"
        );
        assert_eq!(req.body, None, "appointments.getResourceBlocks body");
    }
    client
        .appointments()
        .get_resource_board(
            Some(serde_json::json!("__a0__")),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getResourceBoard method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/board?date=__a0__&place=__a1__",
            "appointments.getResourceBoard path"
        );
        assert_eq!(req.body, None, "appointments.getResourceBoard body");
    }
    client
        .appointments()
        .get_waitlist_entry(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.getWaitlistEntry method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/waitlist/__a1__?token=__a2__",
            "appointments.getWaitlistEntry path"
        );
        assert_eq!(req.body, None, "appointments.getWaitlistEntry body");
    }
    client.appointments().join_waitlist(serde_json::json!("__a0__"), serde_json::json!({"place":"__a1_place__","guestName":"__a1_guestName__","guestEmail":"__a1_guestEmail__","guestPhone":"__a1_guestPhone__","groupSize":"__a1_groupSize__","preferredDate":"__a1_preferredDate__","preferredFrom":"__a1_preferredFrom__","notes":"__a1_notes__","timezone":"__a1_timezone__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.joinWaitlist method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/waitlist",
            "appointments.joinWaitlist path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"place":"__a1_place__","guestName":"__a1_guestName__","guestEmail":"__a1_guestEmail__","guestPhone":"__a1_guestPhone__","groupSize":"__a1_groupSize__","preferredDate":"__a1_preferredDate__","preferredFrom":"__a1_preferredFrom__","notes":"__a1_notes__","timezone":"__a1_timezone__"})
            ),
            "appointments.joinWaitlist body"
        );
    }
    client
        .appointments()
        .list_requests(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.listRequests method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointment-requests?agent=__a0__",
            "appointments.listRequests path"
        );
        assert_eq!(req.body, None, "appointments.listRequests body");
    }
    client.appointments().list_staff().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.listStaff method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/staff",
            "appointments.listStaff path"
        );
        assert_eq!(req.body, None, "appointments.listStaff body");
    }
    client
        .appointments()
        .list_time_blocks(
            serde_json::json!({"from":"__a0_from__","to":"__a0_to__","staffId":"__a0_staffId__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "appointments.listTimeBlocks method");
        assert_eq!(
            req.path,
            "/v1/teams/demo/appointments/time-blocks?from=__a0_from__&to=__a0_to__&staffId=__a0_staffId__",
            "appointments.listTimeBlocks path"
        );
        assert_eq!(req.body, None, "appointments.listTimeBlocks body");
    }
}

#[tokio::test]
async fn request_conformance_5() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.appointments().reschedule(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"scheduledAt":"__a2_scheduledAt__","timezone":"__a2_timezone__","note":"__a2_note__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "appointments.reschedule method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointments/__a1__/reschedule",
            "appointments.reschedule path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"scheduledAt":"__a2_scheduledAt__","timezone":"__a2_timezone__","note":"__a2_note__"})
            ),
            "appointments.reschedule body"
        );
    }
    client.appointments().sync_booking_layout(serde_json::json!({"place":"__a0_place__","areas":"__a0_areas__","id":"__a0_id__","clientKey":"__a0_clientKey__","name":"__a0_name__","sort":"__a0_sort__","level":"__a0_level__","active":"__a0_active__","x":"__a0_x__","y":"__a0_y__","width":"__a0_width__","height":"__a0_height__","resources":"__a0_resources__","label":"__a0_label__","kind":"__a0_kind__","shape":"__a0_shape__","rotation":"__a0_rotation__","areaId":"__a0_areaId__","areaKey":"__a0_areaKey__","userId":"__a0_userId__","minCapacity":"__a0_minCapacity__","maxCapacity":"__a0_maxCapacity__","combinable":"__a0_combinable__","joinGroup":"__a0_joinGroup__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "appointments.syncBookingLayout method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/resources",
            "appointments.syncBookingLayout path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"place":"__a0_place__","areas":"__a0_areas__","id":"__a0_id__","clientKey":"__a0_clientKey__","name":"__a0_name__","sort":"__a0_sort__","level":"__a0_level__","active":"__a0_active__","x":"__a0_x__","y":"__a0_y__","width":"__a0_width__","height":"__a0_height__","resources":"__a0_resources__","label":"__a0_label__","kind":"__a0_kind__","shape":"__a0_shape__","rotation":"__a0_rotation__","areaId":"__a0_areaId__","areaKey":"__a0_areaKey__","userId":"__a0_userId__","minCapacity":"__a0_minCapacity__","maxCapacity":"__a0_maxCapacity__","combinable":"__a0_combinable__","joinGroup":"__a0_joinGroup__"})
            ),
            "appointments.syncBookingLayout body"
        );
    }
    client
        .appointments()
        .sync_policy_from_place(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "appointments.syncPolicyFromPlace method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/policy/sync-place",
            "appointments.syncPolicyFromPlace path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"place":"__a0__"})),
            "appointments.syncPolicyFromPlace body"
        );
    }
    client.appointments().update_booking_details(serde_json::json!("__a0__"), serde_json::json!({"guestName":"__a1_guestName__","guestEmail":"__a1_guestEmail__","guestPhone":"__a1_guestPhone__","groupSize":"__a1_groupSize__","notes":"__a1_notes__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "appointments.updateBookingDetails method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/bookings/__a0__/details",
            "appointments.updateBookingDetails path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"guestName":"__a1_guestName__","guestEmail":"__a1_guestEmail__","guestPhone":"__a1_guestPhone__","groupSize":"__a1_groupSize__","notes":"__a1_notes__"})
            ),
            "appointments.updateBookingDetails body"
        );
    }
    client
        .appointments()
        .update_booking_status(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "appointments.updateBookingStatus method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/bookings/__a0__/status",
            "appointments.updateBookingStatus path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"__a1__"})),
            "appointments.updateBookingStatus body"
        );
    }
    client.appointments().update_request(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"status":"__a2_status__","notes":"__a2_notes__","failureReason":"__a2_failureReason__","configuration":"__a2_configuration__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "appointments.updateRequest method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/appointment-requests/__a1__",
            "appointments.updateRequest path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"status":"__a2_status__","notes":"__a2_notes__","failureReason":"__a2_failureReason__","configuration":"__a2_configuration__"})
            ),
            "appointments.updateRequest body"
        );
    }
    client.appointments().update_time_block(serde_json::json!("__a0__"), serde_json::json!({"startAt":"__a1_startAt__","endAt":"__a1_endAt__","timezone":"__a1_timezone__","title":"__a1_title__","notes":"__a1_notes__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "appointments.updateTimeBlock method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/time-blocks/__a0__",
            "appointments.updateTimeBlock path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"startAt":"__a1_startAt__","endAt":"__a1_endAt__","timezone":"__a1_timezone__","title":"__a1_title__","notes":"__a1_notes__"})
            ),
            "appointments.updateTimeBlock body"
        );
    }
    client
        .appointments()
        .update_waitlist_entry(
            serde_json::json!("__a0__"),
            serde_json::json!({"status":"__a1_status__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "appointments.updateWaitlistEntry method"
        );
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/waitlist/__a0__",
            "appointments.updateWaitlistEntry path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"__a1_status__"})),
            "appointments.updateWaitlistEntry body"
        );
    }
    client
        .appointments()
        .upsert_policy(serde_json::json!({"agentUuid":"__a0_agentUuid__","place":"__a0_place__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "appointments.upsertPolicy method");
        assert_eq!(
            req.path, "/v1/teams/demo/appointments/policy",
            "appointments.upsertPolicy path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agentUuid":"__a0_agentUuid__","place":"__a0_place__"})),
            "appointments.upsertPolicy body"
        );
    }
    client.artifacts().create(serde_json::json!({"title":"__a0_title__","type":"__a0_type__","status":"__a0_status__","summary":"__a0_summary__","blocks":"__a0_blocks__","url":"__a0_url__","password":"__a0_password__","links":"__a0_links__","extraLinkUrl":"__a0_extraLinkUrl__","extraLinkLabel":"__a0_extraLinkLabel__","media":"__a0_media__","meta":"__a0_meta__","contactId":"__a0_contactId__","orderId":"__a0_orderId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "artifacts.create method");
        assert_eq!(req.path, "/v1/artifacts", "artifacts.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a0_title__","type":"__a0_type__","status":"__a0_status__","summary":"__a0_summary__","blocks":"__a0_blocks__","url":"__a0_url__","password":"__a0_password__","links":"__a0_links__","extraLinkUrl":"__a0_extraLinkUrl__","extraLinkLabel":"__a0_extraLinkLabel__","media":"__a0_media__","meta":"__a0_meta__","contactId":"__a0_contactId__","orderId":"__a0_orderId__"})
            ),
            "artifacts.create body"
        );
    }
    client
        .artifacts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "artifacts.delete method");
        assert_eq!(req.path, "/v1/artifacts/__a0__", "artifacts.delete path");
        assert_eq!(req.body, None, "artifacts.delete body");
    }
    client.artifacts().deliver(serde_json::json!({"artifactIds":"__a0_artifactIds__","message":"__a0_message__","integration":"__a0_integration__","subject":"__a0_subject__","contactIds":"__a0_contactIds__","agentId":"__a0_agentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "artifacts.deliver method");
        assert_eq!(req.path, "/v1/artifacts/deliver", "artifacts.deliver path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"artifactIds":"__a0_artifactIds__","message":"__a0_message__","integration":"__a0_integration__","subject":"__a0_subject__","contactIds":"__a0_contactIds__","agentId":"__a0_agentId__"})
            ),
            "artifacts.deliver body"
        );
    }
    client
        .artifacts()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "artifacts.get method");
        assert_eq!(req.path, "/v1/artifacts/__a0__", "artifacts.get path");
        assert_eq!(req.body, None, "artifacts.get body");
    }
    client
        .artifacts()
        .get_shared(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "artifacts.getShared method");
        assert_eq!(
            req.path, "/v1/artifacts/shared/__a0__",
            "artifacts.getShared path"
        );
        assert_eq!(req.body, None, "artifacts.getShared body");
    }
    client.artifacts().list(Some(serde_json::json!({"type":"__a0_type__","status":"__a0_status__","contactId":"__a0_contactId__","orderId":"__a0_orderId__","ids":"__a0_ids__","page":"__a0_page__","perPage":"__a0_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "artifacts.list method");
        assert_eq!(
            req.path,
            "/v1/artifacts?type=__a0_type__&status=__a0_status__&contactId=__a0_contactId__&orderId=__a0_orderId__&ids=__a0_ids__&page=__a0_page__&perPage=__a0_perPage__",
            "artifacts.list path"
        );
        assert_eq!(req.body, None, "artifacts.list body");
    }
    client.artifacts().preview_delivery(serde_json::json!({"artifactIds":"__a0_artifactIds__","message":"__a0_message__","integration":"__a0_integration__","subject":"__a0_subject__","contactIds":"__a0_contactIds__","agentId":"__a0_agentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "artifacts.previewDelivery method");
        assert_eq!(
            req.path, "/v1/artifacts/preview-delivery",
            "artifacts.previewDelivery path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"artifactIds":"__a0_artifactIds__","message":"__a0_message__","integration":"__a0_integration__","subject":"__a0_subject__","contactIds":"__a0_contactIds__","agentId":"__a0_agentId__"})
            ),
            "artifacts.previewDelivery body"
        );
    }
    client
        .artifacts()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"blocks":"__a1_blocks__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "artifacts.update method");
        assert_eq!(req.path, "/v1/artifacts/__a0__", "artifacts.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"blocks":"__a1_blocks__"})),
            "artifacts.update body"
        );
    }
    client.audit_logs().list(Some(serde_json::json!({"action":"__a0_action__","event":"__a0_event__","source":"__a0_source__","userId":"__a0_userId__","agentId":"__a0_agentId__","from":"__a0_from__","to":"__a0_to__","page":"__a0_page__","perPage":"__a0_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "auditLogs.list method");
        assert_eq!(
            req.path,
            "/v1/audit-logs?action=__a0_action__&event=__a0_event__&source=__a0_source__&userId=__a0_userId__&agentId=__a0_agentId__&from=__a0_from__&to=__a0_to__&page=__a0_page__&perPage=__a0_perPage__",
            "auditLogs.list path"
        );
        assert_eq!(req.body, None, "auditLogs.list body");
    }
    client.automations().create(serde_json::json!({"name":"__a0_name__","triggerType":"__a0_triggerType__","triggerConfig":"__a0_triggerConfig__","actions":"__a0_actions__","enabled":"__a0_enabled__","agentId":"__a0_agentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "automations.create method");
        assert_eq!(req.path, "/v1/automations", "automations.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","triggerType":"__a0_triggerType__","triggerConfig":"__a0_triggerConfig__","actions":"__a0_actions__","enabled":"__a0_enabled__","agentId":"__a0_agentId__"})
            ),
            "automations.create body"
        );
    }
    client
        .automations()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "automations.delete method");
        assert_eq!(
            req.path, "/v1/automations/__a0__",
            "automations.delete path"
        );
        assert_eq!(req.body, None, "automations.delete body");
    }
    client
        .automations()
        .enrollments(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"page":"__a1_page__","perPage":"__a1_perPage__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "automations.enrollments method");
        assert_eq!(
            req.path, "/v1/automations/__a0__/enrollments?page=__a1_page__&perPage=__a1_perPage__",
            "automations.enrollments path"
        );
        assert_eq!(req.body, None, "automations.enrollments body");
    }
    client
        .automations()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "automations.get method");
        assert_eq!(req.path, "/v1/automations/__a0__", "automations.get path");
        assert_eq!(req.body, None, "automations.get body");
    }
    client.automations().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "automations.list method");
        assert_eq!(req.path, "/v1/automations", "automations.list path");
        assert_eq!(req.body, None, "automations.list body");
    }
    client
        .automations()
        .preview_audience(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "automations.previewAudience method");
        assert_eq!(
            req.path, "/v1/automations/__a0__/audience-preview",
            "automations.previewAudience path"
        );
        assert_eq!(req.body, None, "automations.previewAudience body");
    }
    client
        .automations()
        .retry_enrollment(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "automations.retryEnrollment method");
        assert_eq!(
            req.path, "/v1/automations/__a0__/enrollments/__a1__/retry",
            "automations.retryEnrollment path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "automations.retryEnrollment body"
        );
    }
}

#[tokio::test]
async fn request_conformance_6() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .automations()
        .run(
            serde_json::json!("__a0__"),
            serde_json::json!({"contactId":"__a1_contactId__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "automations.run method");
        assert_eq!(
            req.path, "/v1/automations/__a0__/run",
            "automations.run path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contactId":"__a1_contactId__"})),
            "automations.run body"
        );
    }
    client
        .automations()
        .set_actions(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "automations.setActions method");
        assert_eq!(
            req.path, "/v1/automations/__a0__/actions",
            "automations.setActions path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"actions":[["__a1__"]]})),
            "automations.setActions body"
        );
    }
    client.automations().stats().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "automations.stats method");
        assert_eq!(req.path, "/v1/automations/stats", "automations.stats path");
        assert_eq!(req.body, None, "automations.stats body");
    }
    client.automations().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","triggerType":"__a1_triggerType__","triggerConfig":"__a1_triggerConfig__","enabled":"__a1_enabled__","agentId":"__a1_agentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "automations.update method");
        assert_eq!(
            req.path, "/v1/automations/__a0__",
            "automations.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","triggerType":"__a1_triggerType__","triggerConfig":"__a1_triggerConfig__","enabled":"__a1_enabled__","agentId":"__a1_agentId__"})
            ),
            "automations.update body"
        );
    }
    client
        .billing()
        .cancel_subscription(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.cancelSubscription method");
        assert_eq!(
            req.path, "/v1/billing/plans/cancel",
            "billing.cancelSubscription path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__"})),
            "billing.cancelSubscription body"
        );
    }
    client
        .billing()
        .cancel_terminal_payment_intent(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "billing.cancelTerminalPaymentIntent method"
        );
        assert_eq!(
            req.path, "/v1/orders/__a0__/terminal/__a1__/cancel",
            "billing.cancelTerminalPaymentIntent path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"paymentIntentId":"__a2__"})),
            "billing.cancelTerminalPaymentIntent body"
        );
    }
    client
        .billing()
        .capture_terminal_payment_intent(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "billing.captureTerminalPaymentIntent method"
        );
        assert_eq!(
            req.path, "/v1/orders/__a0__/terminal/__a1__/capture",
            "billing.captureTerminalPaymentIntent path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"paymentIntentId":"__a2__"})),
            "billing.captureTerminalPaymentIntent body"
        );
    }
    client.billing().checkout(serde_json::json!({"team":"__a0_team__","provider":"__a0_provider__","sku":"__a0_sku__","quantity":"__a0_quantity__","fresh":"__a0_fresh__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.checkout method");
        assert_eq!(req.path, "/v1/billing/checkout", "billing.checkout path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"provider":"__a0_provider__","sku":"__a0_sku__","quantity":"__a0_quantity__","fresh":"__a0_fresh__"})
            ),
            "billing.checkout body"
        );
    }
    client
        .billing()
        .checkout_product(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "billing.checkoutProduct method");
        assert_eq!(
            req.path, "/v1/products/__a0__",
            "billing.checkoutProduct path"
        );
        assert_eq!(req.body, None, "billing.checkoutProduct body");
    }
    client.billing().complete_pickup_order(serde_json::json!("__a0__"), Some(serde_json::json!({"provider":"__a1_provider__","connected":"__a1_connected__","chargesEnabled":"__a1_chargesEnabled__","payoutsEnabled":"__a1_payoutsEnabled__","detailsSubmitted":"__a1_detailsSubmitted__","requirements":"__a1_requirements__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.completePickupOrder method");
        assert_eq!(
            req.path, "/v1/orders/__a0__/pickup/complete",
            "billing.completePickupOrder path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"paymentMethod":{"provider":"__a1_provider__","connected":"__a1_connected__","chargesEnabled":"__a1_chargesEnabled__","payoutsEnabled":"__a1_payoutsEnabled__","detailsSubmitted":"__a1_detailsSubmitted__","requirements":"__a1_requirements__"}})
            ),
            "billing.completePickupOrder body"
        );
    }
    client
        .billing()
        .create_payment_account_onboarding(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "billing.createPaymentAccountOnboarding method"
        );
        assert_eq!(
            req.path, "/v1/payment-accounts/__a1__/onboarding",
            "billing.createPaymentAccountOnboarding path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "billing.createPaymentAccountOnboarding body"
        );
    }
    client
        .billing()
        .create_terminal_connection_token(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "billing.createTerminalConnectionToken method"
        );
        assert_eq!(
            req.path, "/v1/payment-accounts/__a1__/terminal/connection-token",
            "billing.createTerminalConnectionToken path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "billing.createTerminalConnectionToken body"
        );
    }
    client
        .billing()
        .create_terminal_payment_intent(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "billing.createTerminalPaymentIntent method"
        );
        assert_eq!(
            req.path, "/v1/orders/__a0__/terminal/__a1__/payment-intent",
            "billing.createTerminalPaymentIntent path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "billing.createTerminalPaymentIntent body"
        );
    }
    client
        .billing()
        .delete_order(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "billing.deleteOrder method");
        assert_eq!(req.path, "/v1/orders/__a0__", "billing.deleteOrder path");
        assert_eq!(req.body, None, "billing.deleteOrder body");
    }
    client
        .billing()
        .disconnect_payment_account(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "DELETE",
            "billing.disconnectPaymentAccount method"
        );
        assert_eq!(
            req.path, "/v1/payment-accounts/__a1__",
            "billing.disconnectPaymentAccount path"
        );
        assert_eq!(req.body, None, "billing.disconnectPaymentAccount body");
    }
    client
        .billing()
        .order_stats(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "billing.orderStats method");
        assert_eq!(
            req.path, "/v1/orders/stats?team=__a0__",
            "billing.orderStats path"
        );
        assert_eq!(req.body, None, "billing.orderStats body");
    }
    client
        .billing()
        .orders(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
            Some(serde_json::json!("__a3__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "billing.orders method");
        assert_eq!(
            req.path,
            "/v1/orders?scope=team&page=__a1__&perPage=__a3__&search=function%20search()%20%7B%20%5Bnative%20code%5D%20%7D",
            "billing.orders path"
        );
        assert_eq!(req.body, None, "billing.orders body");
    }
    client
        .billing()
        .pay_order(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
            Some(serde_json::json!("__a3__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.payOrder method");
        assert_eq!(req.path, "/v1/orders/__a0__/pay", "billing.payOrder path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"provider":"__a1__","expectedRevision":"__a3__"})),
            "billing.payOrder body"
        );
    }
    client
        .billing()
        .payment_account(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "billing.paymentAccount method");
        assert_eq!(
            req.path, "/v1/payment-accounts/__a1__",
            "billing.paymentAccount path"
        );
        assert_eq!(req.body, None, "billing.paymentAccount body");
    }
    client
        .billing()
        .plans(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "billing.plans method");
        assert_eq!(
            req.path, "/v1/billing/plans?type=__a0__",
            "billing.plans path"
        );
        assert_eq!(req.body, None, "billing.plans body");
    }
    client
        .billing()
        .resume_subscription(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.resumeSubscription method");
        assert_eq!(
            req.path, "/v1/billing/plans/resume",
            "billing.resumeSubscription path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__"})),
            "billing.resumeSubscription body"
        );
    }
    client.billing().update_payment_account(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"providerAccountId":"__a2_providerAccountId__","chargesEnabled":"__a2_chargesEnabled__","payoutsEnabled":"__a2_payoutsEnabled__","detailsSubmitted":"__a2_detailsSubmitted__","requirements":"__a2_requirements__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "billing.updatePaymentAccount method");
        assert_eq!(
            req.path, "/v1/payment-accounts/__a1__",
            "billing.updatePaymentAccount path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"providerAccountId":"__a2_providerAccountId__","chargesEnabled":"__a2_chargesEnabled__","payoutsEnabled":"__a2_payoutsEnabled__","detailsSubmitted":"__a2_detailsSubmitted__","requirements":"__a2_requirements__"})
            ),
            "billing.updatePaymentAccount body"
        );
    }
    client.billing().verify_iap(serde_json::json!({"productId":"__a0_productId__","receipt":"__a0_receipt__","platform":"__a0_platform__"}), serde_json::json!("__a1__"), Some(serde_json::json!({"__a2_value__":"__a2__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "billing.verifyIap method");
        assert_eq!(
            req.path, "/v1/billing/gateways/google/validate-receipt",
            "billing.verifyIap path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"product_id":"__a0_productId__","purchase_token":"__a0_receipt__","team":"__a1__","__a2_value__":{"__a2_value__":"__a2__"}})
            ),
            "billing.verifyIap body"
        );
    }
    client
        .blueprints()
        .assemble(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "blueprints.assemble method");
        assert_eq!(
            req.path, "/v1/blueprints/__a0__/assemble",
            "blueprints.assemble path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a1__","name":"__a2__"})),
            "blueprints.assemble body"
        );
    }
    client.blueprints().create(serde_json::json!({"team":"__a0_team__","name":"__a0_name__","description":"__a0_description__","settings":"__a0_settings__","price":"__a0_price__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "blueprints.create method");
        assert_eq!(req.path, "/v1/blueprints", "blueprints.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","name":"__a0_name__","description":"__a0_description__","settings":"__a0_settings__","price":"__a0_price__"})
            ),
            "blueprints.create body"
        );
    }
}

#[tokio::test]
async fn request_conformance_7() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .blueprints()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "blueprints.get method");
        assert_eq!(
            req.path, "/v1/blueprints/__a0__?locale=__a1__&team=__a2__",
            "blueprints.get path"
        );
        assert_eq!(req.body, None, "blueprints.get body");
    }
    client.blueprints().list(Some(serde_json::json!({"page":"__a0_page__","size":"__a0_size__","locale":"__a0_locale__","team":"__a0_team__","verified":"__a0_verified__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "blueprints.list method");
        assert_eq!(
            req.path,
            "/v1/blueprints?page=__a0_page__&size=__a0_size__&locale=__a0_locale__&team=__a0_team__&verified=true",
            "blueprints.list path"
        );
        assert_eq!(req.body, None, "blueprints.list body");
    }
    client
        .campaigns()
        .archive(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.archive method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/archive",
            "campaigns.archive path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.archive body"
        );
    }
    client
        .campaigns()
        .cancel(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.cancel method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/cancel",
            "campaigns.cancel path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.cancel body"
        );
    }
    client
        .campaigns()
        .cancel_schedule(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.cancelSchedule method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/cancel-schedule",
            "campaigns.cancelSchedule path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.cancelSchedule body"
        );
    }
    client.campaigns().channel_status().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.channelStatus method");
        assert_eq!(
            req.path, "/v1/campaigns/channel-status",
            "campaigns.channelStatus path"
        );
        assert_eq!(req.body, None, "campaigns.channelStatus body");
    }
    client.campaigns().create(serde_json::json!({"name":"__a0_name__","channel":"__a0_channel__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","blocks":"__a0_blocks__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__","agentId":"__a0_agentId__","tags":"__a0_tags__","contactIds":"__a0_contactIds__","installIds":"__a0_installIds__","segmentId":"__a0_segmentId__","send":"__a0_send__","scheduledAt":"__a0_scheduledAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.create method");
        assert_eq!(req.path, "/v1/campaigns", "campaigns.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","channel":"__a0_channel__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","blocks":"__a0_blocks__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__","agentId":"__a0_agentId__","tags":"__a0_tags__","contactIds":"__a0_contactIds__","installIds":"__a0_installIds__","segmentId":"__a0_segmentId__","send":"__a0_send__","scheduledAt":"__a0_scheduledAt__"})
            ),
            "campaigns.create body"
        );
    }
    client.campaigns().create_template(serde_json::json!({"name":"__a0_name__","channel":"__a0_channel__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","blocks":"__a0_blocks__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.createTemplate method");
        assert_eq!(
            req.path, "/v1/campaign-templates",
            "campaigns.createTemplate path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","channel":"__a0_channel__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","blocks":"__a0_blocks__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__"})
            ),
            "campaigns.createTemplate body"
        );
    }
    client
        .campaigns()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "campaigns.delete method");
        assert_eq!(req.path, "/v1/campaigns/__a0__", "campaigns.delete path");
        assert_eq!(req.body, None, "campaigns.delete body");
    }
    client
        .campaigns()
        .delete_template(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "campaigns.deleteTemplate method");
        assert_eq!(
            req.path, "/v1/campaign-templates/__a0__",
            "campaigns.deleteTemplate path"
        );
        assert_eq!(req.body, None, "campaigns.deleteTemplate body");
    }
    client
        .campaigns()
        .duplicate(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.duplicate method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/duplicate",
            "campaigns.duplicate path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.duplicate body"
        );
    }
    client
        .campaigns()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.get method");
        assert_eq!(req.path, "/v1/campaigns/__a0__", "campaigns.get path");
        assert_eq!(req.body, None, "campaigns.get body");
    }
    client
        .campaigns()
        .list(Some(serde_json::json!({"archived":"__a0_archived__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.list method");
        assert_eq!(req.path, "/v1/campaigns?archived=1", "campaigns.list path");
        assert_eq!(req.body, None, "campaigns.list body");
    }
    client.campaigns().preview_audience(serde_json::json!({"campaignId":"__a0_campaignId__","channel":"__a0_channel__","tags":"__a0_tags__","contactIds":"__a0_contactIds__","installIds":"__a0_installIds__","segmentId":"__a0_segmentId__","totalCampaigns":"__a0_totalCampaigns__","draftCampaigns":"__a0_draftCampaigns__","totalSent":"__a0_totalSent__","totalOpened":"__a0_totalOpened__","totalClicked":"__a0_totalClicked__","activeCampaigns":"__a0_activeCampaigns__","campaignLimit":"__a0_campaignLimit__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.previewAudience method");
        assert_eq!(
            req.path, "/v1/campaigns/audience-preview?campaignId=__a0_campaignId__",
            "campaigns.previewAudience path"
        );
        assert_eq!(req.body, None, "campaigns.previewAudience body");
    }
    client.campaigns().recipients(serde_json::json!("__a0__"), Some(serde_json::json!({"status":"__a1_status__","page":"__a1_page__","perPage":"__a1_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.recipients method");
        assert_eq!(
            req.path,
            "/v1/campaigns/__a0__/recipients?status=__a1_status__&page=__a1_page__&perPage=__a1_perPage__",
            "campaigns.recipients path"
        );
        assert_eq!(req.body, None, "campaigns.recipients body");
    }
    client
        .campaigns()
        .refresh_approval(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.refreshApproval method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/refresh",
            "campaigns.refreshApproval path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.refreshApproval body"
        );
    }
    client.campaigns().retry(serde_json::json!("__a0__"), Some(serde_json::json!({"contactIds":"__a1_contactIds__","installIds":"__a1_installIds__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.retry method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/retry",
            "campaigns.retry path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactIds":"__a1_contactIds__","installIds":"__a1_installIds__"})
            ),
            "campaigns.retry body"
        );
    }
    client
        .campaigns()
        .send(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"scheduledAt":"__a1_scheduledAt__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.send method");
        assert_eq!(req.path, "/v1/campaigns/__a0__/send", "campaigns.send path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"scheduledAt":"__a1_scheduledAt__"})),
            "campaigns.send body"
        );
    }
    client.campaigns().send_test(serde_json::json!("__a0__"), serde_json::json!({"contactId":"__a1_contactId__","installId":"__a1_installId__","email":"__a1_email__","variant":"__a1_variant__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.sendTest method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/send-test",
            "campaigns.sendTest path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactId":"__a1_contactId__","installId":"__a1_installId__","email":"__a1_email__","variant":"__a1_variant__"})
            ),
            "campaigns.sendTest body"
        );
    }
    client.campaigns().send_test_draft(serde_json::json!({"channel":"__a0_channel__","name":"__a0_name__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__","agentId":"__a0_agentId__","contactId":"__a0_contactId__","installId":"__a0_installId__","email":"__a0_email__","variant":"__a0_variant__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.sendTestDraft method");
        assert_eq!(
            req.path, "/v1/campaigns/send-test",
            "campaigns.sendTestDraft path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"channel":"__a0_channel__","name":"__a0_name__","subject":"__a0_subject__","subjectB":"__a0_subjectB__","preheader":"__a0_preheader__","content":"__a0_content__","language":"__a0_language__","category":"__a0_category__","templateParams":"__a0_templateParams__","aiParams":"__a0_aiParams__","agentId":"__a0_agentId__","contactId":"__a0_contactId__","installId":"__a0_installId__","email":"__a0_email__","variant":"__a0_variant__"})
            ),
            "campaigns.sendTestDraft body"
        );
    }
    client.campaigns().stats().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.stats method");
        assert_eq!(req.path, "/v1/campaigns/stats", "campaigns.stats path");
        assert_eq!(req.body, None, "campaigns.stats body");
    }
    client
        .campaigns()
        .submit_for_approval(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.submitForApproval method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/submit",
            "campaigns.submitForApproval path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.submitForApproval body"
        );
    }
    client.campaigns().subscribe(serde_json::json!({"email":"__a0_email__","name":"__a0_name__","marketingConsent":"__a0_marketingConsent__","locale":"__a0_locale__","sourceUrl":"__a0_sourceUrl__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.subscribe method");
        assert_eq!(
            req.path, "/v1/campaigns/subscribe",
            "campaigns.subscribe path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"email":"__a0_email__","name":"__a0_name__","marketingConsent":"__a0_marketingConsent__","locale":"__a0_locale__","sourceUrl":"__a0_sourceUrl__"})
            ),
            "campaigns.subscribe body"
        );
    }
    client.campaigns().templates().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "campaigns.templates method");
        assert_eq!(
            req.path, "/v1/campaign-templates",
            "campaigns.templates path"
        );
        assert_eq!(req.body, None, "campaigns.templates body");
    }
    client
        .campaigns()
        .unarchive(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "campaigns.unarchive method");
        assert_eq!(
            req.path, "/v1/campaigns/__a0__/unarchive",
            "campaigns.unarchive path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "campaigns.unarchive body"
        );
    }
}

#[tokio::test]
async fn request_conformance_8() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.campaigns().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","subject":"__a1_subject__","subjectB":"__a1_subjectB__","preheader":"__a1_preheader__","content":"__a1_content__","blocks":"__a1_blocks__","language":"__a1_language__","category":"__a1_category__","templateParams":"__a1_templateParams__","aiParams":"__a1_aiParams__","agentId":"__a1_agentId__","tags":"__a1_tags__","contactIds":"__a1_contactIds__","installIds":"__a1_installIds__","segmentId":"__a1_segmentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "campaigns.update method");
        assert_eq!(req.path, "/v1/campaigns/__a0__", "campaigns.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","subject":"__a1_subject__","subjectB":"__a1_subjectB__","preheader":"__a1_preheader__","content":"__a1_content__","blocks":"__a1_blocks__","language":"__a1_language__","category":"__a1_category__","templateParams":"__a1_templateParams__","aiParams":"__a1_aiParams__","agentId":"__a1_agentId__","tags":"__a1_tags__","contactIds":"__a1_contactIds__","installIds":"__a1_installIds__","segmentId":"__a1_segmentId__"})
            ),
            "campaigns.update body"
        );
    }
    client.campaigns().update_template(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","channel":"__a1_channel__","subject":"__a1_subject__","subjectB":"__a1_subjectB__","preheader":"__a1_preheader__","content":"__a1_content__","blocks":"__a1_blocks__","language":"__a1_language__","category":"__a1_category__","templateParams":"__a1_templateParams__","aiParams":"__a1_aiParams__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "campaigns.updateTemplate method");
        assert_eq!(
            req.path, "/v1/campaign-templates/__a0__",
            "campaigns.updateTemplate path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","channel":"__a1_channel__","subject":"__a1_subject__","subjectB":"__a1_subjectB__","preheader":"__a1_preheader__","content":"__a1_content__","blocks":"__a1_blocks__","language":"__a1_language__","category":"__a1_category__","templateParams":"__a1_templateParams__","aiParams":"__a1_aiParams__"})
            ),
            "campaigns.updateTemplate body"
        );
    }
    client
        .cards()
        .create(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!(["__a2__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cards.create method");
        assert_eq!(req.path, "/v1/cards", "cards.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__","warp":"__a1__","inputs":[["__a2__"]]})),
            "cards.create body"
        );
    }
    client
        .cards()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "cards.delete method");
        assert_eq!(req.path, "/v1/cards/__a0__", "cards.delete path");
        assert_eq!(req.body, None, "cards.delete body");
    }
    client
        .cards()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "cards.list method");
        assert_eq!(req.path, "/v1/cards?agent=__a0__", "cards.list path");
        assert_eq!(req.body, None, "cards.list body");
    }
    client
        .cards()
        .toggle(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cards.toggle method");
        assert_eq!(req.path, "/v1/cards/__a0__/toggle", "cards.toggle path");
        assert_eq!(req.body, Some(serde_json::json!({})), "cards.toggle body");
    }
    client
        .cards()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!(["__a2__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "cards.update method");
        assert_eq!(req.path, "/v1/cards/__a0__", "cards.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"warp":"__a1__","inputs":[["__a2__"]]})),
            "cards.update body"
        );
    }
    client
        .cart()
        .add(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
            Some(
                serde_json::json!({"fresh":"__a3_fresh__","configuration":"__a3_configuration__"}),
            ),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.add method");
        assert_eq!(req.path, "/v1/cart/add", "cart.add path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1__","type":"__a0__","quantity":"__a2__","fresh":"__a3_fresh__","configuration":"__a3_configuration__"})
            ),
            "cart.add body"
        );
    }
    client
        .cart()
        .apply_coupon(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.applyCoupon method");
        assert_eq!(req.path, "/v1/cart/coupon", "cart.applyCoupon path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"code":"__a0__","team":"__a1__"})),
            "cart.applyCoupon body"
        );
    }
    client.cart().checkout_url().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.checkoutUrl method");
        assert_eq!(req.path, "/v1/cart/checkout", "cart.checkoutUrl path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "cart.checkoutUrl body"
        );
    }
    client.cart().clear().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.clear method");
        assert_eq!(req.path, "/v1/cart/clear", "cart.clear path");
        assert_eq!(req.body, Some(serde_json::json!({})), "cart.clear body");
    }
    client
        .cart()
        .get(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "cart.get method");
        assert_eq!(req.path, "/v1/cart?provider=__a0__", "cart.get path");
        assert_eq!(req.body, None, "cart.get body");
    }
    client
        .cart()
        .remove(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.remove method");
        assert_eq!(req.path, "/v1/cart/remove", "cart.remove path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"id":"__a1__","type":"__a0__","cartLineId":"__a2__"})),
            "cart.remove body"
        );
    }
    client.cart().remove_coupon().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.removeCoupon method");
        assert_eq!(req.path, "/v1/cart/coupon/remove", "cart.removeCoupon path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "cart.removeCoupon body"
        );
    }
    client
        .cart()
        .update_quantity(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            Some(serde_json::json!("__a3__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "cart.updateQuantity method");
        assert_eq!(req.path, "/v1/cart/quantity", "cart.updateQuantity path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1__","type":"__a0__","quantity":"__a2__","cartLineId":"__a3__"})
            ),
            "cart.updateQuantity body"
        );
    }
    client
        .challenges()
        .archive(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.archive method");
        assert_eq!(
            req.path, "/v1/challenges/__a0__/archive",
            "challenges.archive path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "challenges.archive body"
        );
    }
    client
        .challenges()
        .complete_context(
            serde_json::json!("__a0__"),
            serde_json::json!({"contact":"__a1_contact__","location":"__a1_location__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.completeContext method");
        assert_eq!(
            req.path, "/v1/challenge-contexts/__a0__/complete",
            "challenges.completeContext path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contact":"__a1_contact__","location":"__a1_location__"})),
            "challenges.completeContext body"
        );
    }
    client.challenges().create(serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","content":"__a0_content__","evaluation":"__a0_evaluation__","settings":"__a0_settings__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.create method");
        assert_eq!(req.path, "/v1/challenges", "challenges.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","content":"__a0_content__","evaluation":"__a0_evaluation__","settings":"__a0_settings__"})
            ),
            "challenges.create body"
        );
    }
    client
        .challenges()
        .current_participation(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.currentParticipation method");
        assert_eq!(
            req.path,
            "/v1/challenges/__a0__/participations/current?context=__a1__&contactId=__a2__",
            "challenges.currentParticipation path"
        );
        assert_eq!(req.body, None, "challenges.currentParticipation body");
    }
    client
        .challenges()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "challenges.delete method");
        assert_eq!(req.path, "/v1/challenges/__a0__", "challenges.delete path");
        assert_eq!(req.body, None, "challenges.delete body");
    }
    client.challenges().ensure_context(serde_json::json!({"team":"__a0_team__","type":"__a0_type__","key":"__a0_key__","name":"__a0_name__","contactId":"__a0_contactId__","meta":"__a0_meta__","reward":"__a0_reward__","challenges":"__a0_challenges__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.ensureContext method");
        assert_eq!(
            req.path, "/v1/challenge-contexts",
            "challenges.ensureContext path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","type":"__a0_type__","key":"__a0_key__","name":"__a0_name__","contactId":"__a0_contactId__","meta":"__a0_meta__","reward":"__a0_reward__","challenges":"__a0_challenges__"})
            ),
            "challenges.ensureContext body"
        );
    }
    client
        .challenges()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.get method");
        assert_eq!(req.path, "/v1/challenges/__a0__", "challenges.get path");
        assert_eq!(req.body, None, "challenges.get body");
    }
    client
        .challenges()
        .get_context(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.getContext method");
        assert_eq!(
            req.path, "/v1/challenge-contexts/__a0__",
            "challenges.getContext path"
        );
        assert_eq!(req.body, None, "challenges.getContext body");
    }
    client
        .challenges()
        .get_submission(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.getSubmission method");
        assert_eq!(
            req.path, "/v1/challenge-submissions/__a0__",
            "challenges.getSubmission path"
        );
        assert_eq!(req.body, None, "challenges.getSubmission body");
    }
    client.challenges().list(Some(serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.list method");
        assert_eq!(
            req.path,
            "/v1/challenges?id=__a0_id__&name=__a0_name__&slug=__a0_slug__&email=__a0_email__&page=__a0_page__&perPage=__a0_perPage__&search=__a0_search__&type=__a0_type__&status=__a0_status__&from=__a0_from__&to=__a0_to__&date=__a0_date__&limit=__a0_limit__&team=__a0_team__&userId=__a0_userId__&agentId=__a0_agentId__&value=__a0_value__",
            "challenges.list path"
        );
        assert_eq!(req.body, None, "challenges.list body");
    }
}

#[tokio::test]
async fn request_conformance_9() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.challenges().list_submissions(serde_json::json!("__a0__"), Some(serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.listSubmissions method");
        assert_eq!(
            req.path,
            "/v1/challenges/__a0__/submissions?id=__a1_id__&name=__a1_name__&slug=__a1_slug__&email=__a1_email__&page=__a1_page__&perPage=__a1_perPage__&search=__a1_search__&type=__a1_type__&status=__a1_status__&from=__a1_from__&to=__a1_to__&date=__a1_date__&limit=__a1_limit__&team=__a1_team__&userId=__a1_userId__&agentId=__a1_agentId__&value=__a1_value__",
            "challenges.listSubmissions path"
        );
        assert_eq!(req.body, None, "challenges.listSubmissions body");
    }
    client
        .challenges()
        .publish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.publish method");
        assert_eq!(
            req.path, "/v1/challenges/__a0__/publish",
            "challenges.publish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "challenges.publish body"
        );
    }
    client
        .challenges()
        .review_submission(
            serde_json::json!("__a0__"),
            serde_json::json!({"decision":"__a1_decision__","note":"__a1_note__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.reviewSubmission method");
        assert_eq!(
            req.path, "/v1/challenge-submissions/__a0__/review",
            "challenges.reviewSubmission path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"decision":"__a1_decision__","note":"__a1_note__"})),
            "challenges.reviewSubmission body"
        );
    }
    client
        .challenges()
        .start(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"context":"__a1_context__","contactId":"__a1_contactId__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.start method");
        assert_eq!(
            req.path, "/v1/challenges/__a0__/participations",
            "challenges.start path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"context":"__a1_context__","contactId":"__a1_contactId__"})),
            "challenges.start body"
        );
    }
    client
        .challenges()
        .submissions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "challenges.submissions method");
        assert_eq!(
            req.path, "/v1/challenge-participations/__a0__/submissions",
            "challenges.submissions path"
        );
        assert_eq!(req.body, None, "challenges.submissions body");
    }
    client.challenges().submit(serde_json::json!("__a0__"), serde_json::json!({"payload":"__a1_payload__","idempotencyKey":"__a1_idempotencyKey__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "challenges.submit method");
        assert_eq!(
            req.path, "/v1/challenge-participations/__a0__/submissions",
            "challenges.submit path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"payload":"__a1_payload__","idempotencyKey":"__a1_idempotencyKey__"})
            ),
            "challenges.submit body"
        );
    }
    client.challenges().update(serde_json::json!("__a0__"), serde_json::json!({"content":"__a1_content__","evaluation":"__a1_evaluation__","settings":"__a1_settings__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "challenges.update method");
        assert_eq!(req.path, "/v1/challenges/__a0__", "challenges.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"content":"__a1_content__","evaluation":"__a1_evaluation__","settings":"__a1_settings__"})
            ),
            "challenges.update body"
        );
    }
    client
        .changelog()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "changelog.get method");
        assert_eq!(
            req.path, "/v1/changelog?locale=__a0__",
            "changelog.get path"
        );
        assert_eq!(req.body, None, "changelog.get body");
    }
    client
        .changelog()
        .subscribe(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "changelog.subscribe method");
        assert_eq!(
            req.path, "/v1/changelog/subscribe",
            "changelog.subscribe path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"email":"__a0__"})),
            "changelog.subscribe body"
        );
    }
    client
        .characters()
        .create(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "characters.create method");
        assert_eq!(req.path, "/v1/agents/characters", "characters.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","name":"__a1__","system":"__a2__","bio":"__a3__"})
            ),
            "characters.create body"
        );
    }
    client
        .characters()
        .get_by_agent(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "characters.getByAgent method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/character",
            "characters.getByAgent path"
        );
        assert_eq!(req.body, None, "characters.getByAgent body");
    }
    client
        .characters()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "characters.update method");
        assert_eq!(
            req.path, "/v1/agents/characters/__a0__",
            "characters.update path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1__","system":"__a2__","bio":"__a3__"})),
            "characters.update body"
        );
    }
    client.contacts().add_activity(serde_json::json!("__a0__"), serde_json::json!({"type":"__a1_type__","description":"__a1_description__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.addActivity method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/activities",
            "contacts.addActivity path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"type":"__a1_type__","description":"__a1_description__","meta":"__a1_meta__"})
            ),
            "contacts.addActivity body"
        );
    }
    client
        .contacts()
        .audience_growth(Some(
            serde_json::json!({"from":"__a0_from__","to":"__a0_to__","interval":"__a0_interval__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.audienceGrowth method");
        assert_eq!(
            req.path,
            "/v1/contacts/audience-growth?from=__a0_from__&to=__a0_to__&interval=__a0_interval__",
            "contacts.audienceGrowth path"
        );
        assert_eq!(req.body, None, "contacts.audienceGrowth body");
    }
    client
        .contacts()
        .create(serde_json::json!({"name":"__a0_name__","wallets":"__a0_wallets__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.create method");
        assert_eq!(req.path, "/v1/contacts", "contacts.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a0_name__","wallets":"__a0_wallets__"})),
            "contacts.create body"
        );
    }
    client.contacts().create_relation(serde_json::json!("__a0__"), serde_json::json!({"relatedContactId":"__a1_relatedContactId__","type":"__a1_type__","notes":"__a1_notes__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.createRelation method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/relations",
            "contacts.createRelation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"relatedContactId":"__a1_relatedContactId__","type":"__a1_type__","notes":"__a1_notes__","meta":"__a1_meta__"})
            ),
            "contacts.createRelation body"
        );
    }
    client
        .contacts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "contacts.delete method");
        assert_eq!(req.path, "/v1/contacts/__a0__", "contacts.delete path");
        assert_eq!(req.body, None, "contacts.delete body");
    }
    client
        .contacts()
        .delete_activity(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "contacts.deleteActivity method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/activities/__a1__",
            "contacts.deleteActivity path"
        );
        assert_eq!(req.body, None, "contacts.deleteActivity body");
    }
    client
        .contacts()
        .delete_relation(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "contacts.deleteRelation method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/relations/__a1__",
            "contacts.deleteRelation path"
        );
        assert_eq!(req.body, None, "contacts.deleteRelation body");
    }
    client
        .contacts()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.get method");
        assert_eq!(req.path, "/v1/contacts/__a0__", "contacts.get path");
        assert_eq!(req.body, None, "contacts.get body");
    }
    client
        .contacts()
        .get_timeline(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.getTimeline method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/timeline?page=__a1__",
            "contacts.getTimeline path"
        );
        assert_eq!(req.body, None, "contacts.getTimeline body");
    }
    client
        .contacts()
        .lift_suppression(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "contacts.liftSuppression method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/suppressions/__a1__",
            "contacts.liftSuppression path"
        );
        assert_eq!(req.body, None, "contacts.liftSuppression body");
    }
    client
        .contacts()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.list method");
        assert_eq!(
            req.path,
            "/v1/contacts?filter%5Bsearch%5D=function+search%28%29+%7B+%5Bnative+code%5D+%7D",
            "contacts.list path"
        );
        assert_eq!(req.body, None, "contacts.list body");
    }
    client
        .contacts()
        .list_activities(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.listActivities method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/activities",
            "contacts.listActivities path"
        );
        assert_eq!(req.body, None, "contacts.listActivities body");
    }
    client
        .contacts()
        .list_relations(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.listRelations method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/relations",
            "contacts.listRelations path"
        );
        assert_eq!(req.body, None, "contacts.listRelations body");
    }
}

#[tokio::test]
async fn request_conformance_10() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .contacts()
        .merge(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.merge method");
        assert_eq!(req.path, "/v1/contacts/__a0__/merge", "contacts.merge path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"intoId":"__a1__"})),
            "contacts.merge body"
        );
    }
    client.contacts().send(serde_json::json!("__a0__"), serde_json::json!("__a1__"), Some(serde_json::json!("__a2__")), Some(serde_json::json!({"type":"__a3_type__","name":"__a3_name__","description":"__a3_description__","logoUrl":"__a3_logoUrl__","logoUrlDark":"__a3_logoUrlDark__","slug":"__a3_slug__","category":"__a3_category__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.send method");
        assert_eq!(req.path, "/v1/contacts/__a0__/send", "contacts.send path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"message":"__a1__","subject":"__a2__","integration":{"type":"__a3_type__","name":"__a3_name__","description":"__a3_description__","logoUrl":"__a3_logoUrl__","logoUrlDark":"__a3_logoUrlDark__","slug":"__a3_slug__","category":"__a3_category__"}})
            ),
            "contacts.send body"
        );
    }
    client
        .contacts()
        .set_property(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.setProperty method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/properties",
            "contacts.setProperty path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"key":"__a1__","value":"__a2__"})),
            "contacts.setProperty body"
        );
    }
    client.contacts().suppress(serde_json::json!("__a0__"), serde_json::json!({"channel":"__a1_channel__","reason":"__a1_reason__","note":"__a1_note__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contacts.suppress method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/suppressions",
            "contacts.suppress path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"channel":"__a1_channel__","reason":"__a1_reason__","note":"__a1_note__"})
            ),
            "contacts.suppress body"
        );
    }
    client.contacts().suppressions(Some(serde_json::json!({"channel":"__a0_channel__","reason":"__a0_reason__","search":"__a0_search__","page":"__a0_page__","perPage":"__a0_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contacts.suppressions method");
        assert_eq!(
            req.path,
            "/v1/contacts/suppressions?channel=__a0_channel__&reason=__a0_reason__&search=__a0_search__&page=__a0_page__&perPage=__a0_perPage__",
            "contacts.suppressions path"
        );
        assert_eq!(req.body, None, "contacts.suppressions body");
    }
    client.contacts().update_activity(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"type":"__a2_type__","description":"__a2_description__","meta":"__a2_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "contacts.updateActivity method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/activities/__a1__",
            "contacts.updateActivity path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"type":"__a2_type__","description":"__a2_description__","meta":"__a2_meta__"})
            ),
            "contacts.updateActivity body"
        );
    }
    client
        .contacts()
        .update_relation(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!({"type":"__a2_type__","notes":"__a2_notes__","meta":"__a2_meta__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "contacts.updateRelation method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/relations/__a1__",
            "contacts.updateRelation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"type":"__a2_type__","notes":"__a2_notes__","meta":"__a2_meta__"})
            ),
            "contacts.updateRelation body"
        );
    }
    client.contact_stages().create(serde_json::json!({"key":"__a0_key__","name":"__a0_name__","position":"__a0_position__","archived":"__a0_archived__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contactStages.create method");
        assert_eq!(req.path, "/v1/contacts/stages", "contactStages.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"key":"__a0_key__","name":"__a0_name__","position":"__a0_position__","archived":"__a0_archived__"})
            ),
            "contactStages.create body"
        );
    }
    client.contact_stages().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contactStages.list method");
        assert_eq!(req.path, "/v1/contacts/stages", "contactStages.list path");
        assert_eq!(req.body, None, "contactStages.list body");
    }
    client
        .contact_stages()
        .set_for_contact(
            serde_json::json!("__a0__"),
            serde_json::json!({"key":"__a1_key__","reason":"__a1_reason__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "contactStages.setForContact method");
        assert_eq!(
            req.path, "/v1/contacts/__a0__/stage",
            "contactStages.setForContact path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"key":"__a1_key__","reason":"__a1_reason__"})),
            "contactStages.setForContact body"
        );
    }
    client.contact_stages().update(serde_json::json!("__a0__"), serde_json::json!({"key":"__a1_key__","name":"__a1_name__","position":"__a1_position__","archived":"__a1_archived__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "contactStages.update method");
        assert_eq!(
            req.path, "/v1/contacts/stages/__a0__",
            "contactStages.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"key":"__a1_key__","name":"__a1_name__","position":"__a1_position__","archived":"__a1_archived__"})
            ),
            "contactStages.update body"
        );
    }
    client.content().create(serde_json::json!({"team":"__a0_team__","name":"__a0_name__","slug":"__a0_slug__","schema":"__a0_schema__","definition":"__a0_definition__","metadata":"__a0_metadata__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "content.create method");
        assert_eq!(req.path, "/v1/contents", "content.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","name":"__a0_name__","slug":"__a0_slug__","schema":"__a0_schema__","definition":"__a0_definition__","metadata":"__a0_metadata__"})
            ),
            "content.create body"
        );
    }
    client
        .content()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "content.get method");
        assert_eq!(req.path, "/v1/contents/__a0__", "content.get path");
        assert_eq!(req.body, None, "content.get body");
    }
    client
        .content()
        .get_public(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "content.getPublic method");
        assert_eq!(req.path, "/v1/content/__a0__", "content.getPublic path");
        assert_eq!(req.body, None, "content.getPublic body");
    }
    client
        .content()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "content.list method");
        assert_eq!(req.path, "/v1/contents?team=__a0__", "content.list path");
        assert_eq!(req.body, None, "content.list body");
    }
    client.content().patch(serde_json::json!("__a0__"), serde_json::json!({"expectedVersion":"__a1_expectedVersion__","patches":"__a1_patches__","origin":"__a1_origin__","publish":"__a1_publish__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "content.patch method");
        assert_eq!(req.path, "/v1/contents/__a0__", "content.patch path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"expectedVersion":"__a1_expectedVersion__","patches":"__a1_patches__","origin":"__a1_origin__","publish":"__a1_publish__"})
            ),
            "content.patch body"
        );
    }
    client
        .content()
        .preview(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "content.preview method");
        assert_eq!(
            req.path, "/v1/contents/__a0__/preview",
            "content.preview path"
        );
        assert_eq!(req.body, None, "content.preview body");
    }
    client
        .content()
        .publish(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "content.publish method");
        assert_eq!(
            req.path, "/v1/contents/__a0__/publish",
            "content.publish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"expectedVersion":"__a1__"})),
            "content.publish body"
        );
    }
    client
        .content()
        .rollback(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "content.rollback method");
        assert_eq!(
            req.path, "/v1/contents/__a0__/rollback/__a1__",
            "content.rollback path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"expectedVersion":"__a2__"})),
            "content.rollback body"
        );
    }
    client
        .content()
        .versions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "content.versions method");
        assert_eq!(
            req.path, "/v1/contents/__a0__/versions",
            "content.versions path"
        );
        assert_eq!(req.body, None, "content.versions body");
    }
    client.contracts().create(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), Some(serde_json::json!({"default":"__a3_default__","nft":"__a3_nft__","marketplace":"__a3_marketplace__","staking":"__a3_staking__","governance":"__a3_governance__","defi":"__a3_defi__","game":"__a3_game__","social":"__a3_social__","identity":"__a3_identity__","infra":"__a3_infra__"})), Some(serde_json::json!("__a4__")), Some(serde_json::json!("__a5__"))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.create method");
        assert_eq!(req.path, "/v1/contracts", "contracts.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","name":"__a1__","chain":"__a2__","category":{"default":"__a3_default__","nft":"__a3_nft__","marketplace":"__a3_marketplace__","staking":"__a3_staking__","governance":"__a3_governance__","defi":"__a3_defi__","game":"__a3_game__","social":"__a3_social__","identity":"__a3_identity__","infra":"__a3_infra__"},"public":"__a4__","description":"__a5__"})
            ),
            "contracts.create body"
        );
    }
    client
        .contracts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "contracts.delete method");
        assert_eq!(req.path, "/v1/contracts/__a0__", "contracts.delete path");
        assert_eq!(req.body, None, "contracts.delete body");
    }
    client
        .contracts()
        .deploy(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.deploy method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/deployment",
            "contracts.deploy path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"env":"__a1__","tx":"__a2__","type":"__a3__"})),
            "contracts.deploy body"
        );
    }
    client
        .contracts()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contracts.get method");
        assert_eq!(req.path, "/v1/contracts/__a0__", "contracts.get path");
        assert_eq!(req.body, None, "contracts.get body");
    }
    client
        .contracts()
        .get_code(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contracts.getCode method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/versions/__a1__/code",
            "contracts.getCode path"
        );
        assert_eq!(req.body, None, "contracts.getCode body");
    }
}

#[tokio::test]
async fn request_conformance_11() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .contracts()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contracts.list method");
        assert_eq!(
            req.path, "/v1/contracts?agent=__a0__",
            "contracts.list path"
        );
        assert_eq!(req.body, None, "contracts.list body");
    }
    client
        .contracts()
        .list_versions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "contracts.listVersions method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/versions",
            "contracts.listVersions path"
        );
        assert_eq!(req.body, None, "contracts.listVersions body");
    }
    client.contracts().prepare_verification(serde_json::json!("__a0__"), serde_json::json!({"env":"__a1_env__","sourceCode":"__a1_sourceCode__","dockerImage":"__a1_dockerImage__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.prepareVerification method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/verify/prepare",
            "contracts.prepareVerification path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"env":"__a1_env__","sourceCode":"__a1_sourceCode__","dockerImage":"__a1_dockerImage__"})
            ),
            "contracts.prepareVerification body"
        );
    }
    client
        .contracts()
        .reset_address(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.resetAddress method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/reset",
            "contracts.resetAddress path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"env":"__a1__"})),
            "contracts.resetAddress body"
        );
    }
    client
        .contracts()
        .set_address(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.setAddress method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/addresses",
            "contracts.setAddress path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"env":"__a1__","address":"__a2__"})),
            "contracts.setAddress body"
        );
    }
    client
        .contracts()
        .submit_verification(
            serde_json::json!("__a0__"),
            serde_json::json!({"env":"__a1_env__","signature":"__a1_signature__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.submitVerification method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/verify",
            "contracts.submitVerification path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"env":"__a1_env__","signature":"__a1_signature__"})),
            "contracts.submitVerification body"
        );
    }
    client
        .contracts()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"name":"__a1_name__","description":"__a1_description__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "contracts.update method");
        assert_eq!(req.path, "/v1/contracts/__a0__", "contracts.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1_name__","description":"__a1_description__"})),
            "contracts.update body"
        );
    }
    client
        .contracts()
        .upload_abi(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.uploadAbi method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/abi",
            "contracts.uploadAbi path"
        );
        assert_eq!(req.body, None, "contracts.uploadAbi body");
    }
    client
        .contracts()
        .upload_code(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "contracts.uploadCode method");
        assert_eq!(
            req.path, "/v1/contracts/__a0__/versions/__a1__/code",
            "contracts.uploadCode path"
        );
        assert_eq!(req.body, None, "contracts.uploadCode body");
    }
    client.coupons().create(serde_json::json!("__a0__"), serde_json::json!({"code":"__a1_code__","name":"__a1_name__","percent":"__a1_percent__","amount":"__a1_amount__","price":"__a1_price__","type":"__a1_type__","voucherValidityDays":"__a1_voucherValidityDays__","digital":"__a1_digital__","active":"__a1_active__","public":"__a1_public__","condition":"__a1_condition__","restrictedItems":"__a1_restrictedItems__","usesLeft":"__a1_usesLeft__","expiresAt":"__a1_expiresAt__","media":"__a1_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "coupons.create method");
        assert_eq!(req.path, "/v1/coupons", "coupons.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"code":"__a1_code__","name":"__a1_name__","percent":"__a1_percent__","amount":"__a1_amount__","price":"__a1_price__","type":"__a1_type__","voucherValidityDays":"__a1_voucherValidityDays__","digital":"__a1_digital__","active":"__a1_active__","public":"__a1_public__","condition":"__a1_condition__","restrictedItems":"__a1_restrictedItems__","usesLeft":"__a1_usesLeft__","expiresAt":"__a1_expiresAt__","media":"__a1_media__"})
            ),
            "coupons.create body"
        );
    }
    client
        .coupons()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "coupons.delete method");
        assert_eq!(req.path, "/v1/coupons/__a0__", "coupons.delete path");
        assert_eq!(req.body, None, "coupons.delete body");
    }
    client
        .coupons()
        .generate_voucher_pass(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "coupons.generateVoucherPass method");
        assert_eq!(
            req.path, "/v1/voucher/__a0__/__a1__/pass",
            "coupons.generateVoucherPass path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"platform":"__a2__"})),
            "coupons.generateVoucherPass body"
        );
    }
    client
        .coupons()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "coupons.get method");
        assert_eq!(req.path, "/v1/coupons/__a0__", "coupons.get path");
        assert_eq!(req.body, None, "coupons.get body");
    }
    client
        .coupons()
        .get_code(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "coupons.getCode method");
        assert_eq!(req.path, "/v1/coupon-codes/__a0__", "coupons.getCode path");
        assert_eq!(req.body, None, "coupons.getCode body");
    }
    client
        .coupons()
        .get_voucher(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "coupons.getVoucher method");
        assert_eq!(
            req.path, "/v1/voucher/__a0__/__a1__",
            "coupons.getVoucher path"
        );
        assert_eq!(req.body, None, "coupons.getVoucher body");
    }
    client.coupons().issue_codes(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"quantity":"__a2_quantity__","contactId":"__a2_contactId__","orderId":"__a2_orderId__","email":"__a2_email__","name":"__a2_name__","expiresAt":"__a2_expiresAt__","validForMinutes":"__a2_validForMinutes__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "coupons.issueCodes method");
        assert_eq!(
            req.path, "/v1/coupons/__a0__/codes",
            "coupons.issueCodes path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"quantity":"__a2_quantity__","contactId":"__a2_contactId__","orderId":"__a2_orderId__","email":"__a2_email__","name":"__a2_name__","expiresAt":"__a2_expiresAt__","validForMinutes":"__a2_validForMinutes__"})
            ),
            "coupons.issueCodes body"
        );
    }
    client
        .coupons()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"public":"__a1_public__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "coupons.list method");
        assert_eq!(req.path, "/v1/coupons?team=__a0__", "coupons.list path");
        assert_eq!(req.body, None, "coupons.list body");
    }
    client
        .coupons()
        .list_codes(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "coupons.listCodes method");
        assert_eq!(
            req.path, "/v1/coupons/__a0__/codes",
            "coupons.listCodes path"
        );
        assert_eq!(req.body, None, "coupons.listCodes body");
    }
    client.coupons().redeem_code(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"amount":"__a2_amount__","orderId":"__a2_orderId__","meetingId":"__a2_meetingId__","via":"__a2_via__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "coupons.redeemCode method");
        assert_eq!(
            req.path, "/v1/coupon-codes/__a0__/redeem",
            "coupons.redeemCode path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"amount":"__a2_amount__","orderId":"__a2_orderId__","meetingId":"__a2_meetingId__","via":"__a2_via__"})
            ),
            "coupons.redeemCode body"
        );
    }
    client.coupons().update(serde_json::json!("__a0__"), serde_json::json!({"code":"__a1_code__","name":"__a1_name__","percent":"__a1_percent__","amount":"__a1_amount__","price":"__a1_price__","type":"__a1_type__","voucherValidityDays":"__a1_voucherValidityDays__","digital":"__a1_digital__","active":"__a1_active__","public":"__a1_public__","condition":"__a1_condition__","restrictedItems":"__a1_restrictedItems__","usesLeft":"__a1_usesLeft__","expiresAt":"__a1_expiresAt__","media":"__a1_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "coupons.update method");
        assert_eq!(req.path, "/v1/coupons/__a0__", "coupons.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"code":"__a1_code__","name":"__a1_name__","percent":"__a1_percent__","amount":"__a1_amount__","price":"__a1_price__","type":"__a1_type__","voucherValidityDays":"__a1_voucherValidityDays__","digital":"__a1_digital__","active":"__a1_active__","public":"__a1_public__","condition":"__a1_condition__","restrictedItems":"__a1_restrictedItems__","usesLeft":"__a1_usesLeft__","expiresAt":"__a1_expiresAt__","media":"__a1_media__"})
            ),
            "coupons.update body"
        );
    }
    client
        .coupons()
        .void_code(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "coupons.voidCode method");
        assert_eq!(req.path, "/v1/coupon-codes/__a0__", "coupons.voidCode path");
        assert_eq!(req.body, None, "coupons.voidCode body");
    }
    client
        .courses()
        .archive(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.archive method");
        assert_eq!(
            req.path, "/v1/courses/__a0__/archive",
            "courses.archive path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "courses.archive body"
        );
    }
    client
        .courses()
        .complete_fake_upload(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.completeFakeUpload method");
        assert_eq!(
            req.path, "/v1/course-videos/__a0__/fake-upload",
            "courses.completeFakeUpload path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "courses.completeFakeUpload body"
        );
    }
    client
        .courses()
        .course_enrollments(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"limit":"__a1_limit__","page":"__a1_page__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.courseEnrollments method");
        assert_eq!(
            req.path, "/v1/courses/__a0__/enrollments?limit=__a1_limit__&page=__a1_page__",
            "courses.courseEnrollments path"
        );
        assert_eq!(req.body, None, "courses.courseEnrollments body");
    }
    client.courses().create(serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","content":"__a0_content__","productIds":"__a0_productIds__","settings":"__a0_settings__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.create method");
        assert_eq!(req.path, "/v1/courses", "courses.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","content":"__a0_content__","productIds":"__a0_productIds__","settings":"__a0_settings__"})
            ),
            "courses.create body"
        );
    }
}

#[tokio::test]
async fn request_conformance_12() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.courses().create_enrollment(serde_json::json!("__a0__"), serde_json::json!({"contactId":"__a1_contactId__","sourceType":"__a1_sourceType__","ttlDays":"__a1_ttlDays__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.createEnrollment method");
        assert_eq!(
            req.path, "/v1/courses/__a0__/enrollments",
            "courses.createEnrollment path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactId":"__a1_contactId__","sourceType":"__a1_sourceType__","ttlDays":"__a1_ttlDays__"})
            ),
            "courses.createEnrollment body"
        );
    }
    client.courses().create_video(Some(serde_json::json!({"team":"__a0_team__","filename":"__a0_filename__","mimeType":"__a0_mimeType__","sizeBytes":"__a0_sizeBytes__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.createVideo method");
        assert_eq!(req.path, "/v1/course-videos", "courses.createVideo path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","filename":"__a0_filename__","mimeType":"__a0_mimeType__","sizeBytes":"__a0_sizeBytes__"})
            ),
            "courses.createVideo body"
        );
    }
    client
        .courses()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "courses.delete method");
        assert_eq!(req.path, "/v1/courses/__a0__", "courses.delete path");
        assert_eq!(req.body, None, "courses.delete body");
    }
    client
        .courses()
        .delete_video(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "courses.deleteVideo method");
        assert_eq!(
            req.path, "/v1/course-videos/__a0__?force=1",
            "courses.deleteVideo path"
        );
        assert_eq!(req.body, None, "courses.deleteVideo body");
    }
    client
        .courses()
        .enrollments(Some(
            serde_json::json!({"team":"__a0_team__","limit":"__a0_limit__","page":"__a0_page__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.enrollments method");
        assert_eq!(
            req.path, "/v1/course-enrollments?team=__a0_team__&limit=__a0_limit__&page=__a0_page__",
            "courses.enrollments path"
        );
        assert_eq!(req.body, None, "courses.enrollments body");
    }
    client
        .courses()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.get method");
        assert_eq!(req.path, "/v1/courses/__a0__", "courses.get path");
        assert_eq!(req.body, None, "courses.get body");
    }
    client
        .courses()
        .get_video(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.getVideo method");
        assert_eq!(
            req.path, "/v1/course-videos/__a0__",
            "courses.getVideo path"
        );
        assert_eq!(req.body, None, "courses.getVideo body");
    }
    client.courses().list(Some(serde_json::json!({"team":"__a0_team__","status":"__a0_status__","search":"__a0_search__","limit":"__a0_limit__","page":"__a0_page__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.list method");
        assert_eq!(
            req.path,
            "/v1/courses?team=__a0_team__&status=__a0_status__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            "courses.list path"
        );
        assert_eq!(req.body, None, "courses.list body");
    }
    client
        .courses()
        .playback(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.playback method");
        assert_eq!(
            req.path, "/v1/course-enrollments/__a0__/lessons/__a1__/playback",
            "courses.playback path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "courses.playback body"
        );
    }
    client
        .courses()
        .publish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "courses.publish method");
        assert_eq!(
            req.path, "/v1/courses/__a0__/publish",
            "courses.publish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "courses.publish body"
        );
    }
    client
        .courses()
        .revoke_enrollment(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "courses.revokeEnrollment method");
        assert_eq!(
            req.path, "/v1/course-enrollments/__a0__",
            "courses.revokeEnrollment path"
        );
        assert_eq!(req.body, None, "courses.revokeEnrollment body");
    }
    client
        .courses()
        .show_enrollment(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "courses.showEnrollment method");
        assert_eq!(
            req.path, "/v1/course-enrollments/__a0__",
            "courses.showEnrollment path"
        );
        assert_eq!(req.body, None, "courses.showEnrollment body");
    }
    client.courses().update(serde_json::json!("__a0__"), serde_json::json!({"content":"__a1_content__","productIds":"__a1_productIds__","settings":"__a1_settings__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "courses.update method");
        assert_eq!(req.path, "/v1/courses/__a0__", "courses.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"content":"__a1_content__","productIds":"__a1_productIds__","settings":"__a1_settings__"})
            ),
            "courses.update body"
        );
    }
    client.courses().update_enrollment(serde_json::json!("__a0__"), serde_json::json!({"status":"__a1_status__","expiresAt":"__a1_expiresAt__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "courses.updateEnrollment method");
        assert_eq!(
            req.path, "/v1/course-enrollments/__a0__",
            "courses.updateEnrollment path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"status":"__a1_status__","expiresAt":"__a1_expiresAt__","meta":"__a1_meta__"})
            ),
            "courses.updateEnrollment body"
        );
    }
    client.courses().update_progress(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"positionSeconds":"__a2_positionSeconds__","percent":"__a2_percent__","completed":"__a2_completed__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "courses.updateProgress method");
        assert_eq!(
            req.path, "/v1/course-enrollments/__a0__/lessons/__a1__/progress",
            "courses.updateProgress path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"positionSeconds":"__a2_positionSeconds__","percent":"__a2_percent__","completed":"__a2_completed__"})
            ),
            "courses.updateProgress body"
        );
    }
    client.documents().create(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","content":"__a1_content__","blueprint":"__a1_blueprint__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "documents.create method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/documents",
            "documents.create path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a1_title__","content":"__a1_content__","blueprint":"__a1_blueprint__"})
            ),
            "documents.create body"
        );
    }
    client
        .documents()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "documents.delete method");
        assert_eq!(req.path, "/v1/documents/__a0__", "documents.delete path");
        assert_eq!(req.body, None, "documents.delete body");
    }
    client
        .documents()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "documents.get method");
        assert_eq!(req.path, "/v1/documents/__a0__", "documents.get path");
        assert_eq!(req.body, None, "documents.get body");
    }
    client
        .documents()
        .get_shared(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "documents.getShared method");
        assert_eq!(
            req.path, "/v1/documents/shared/__a0__?password=__a1__",
            "documents.getShared path"
        );
        assert_eq!(req.body, None, "documents.getShared body");
    }
    client
        .documents()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"search":"__a1_search__","archived":"__a1_archived__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "documents.list method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/documents?search=__a1_search__&archived=1",
            "documents.list path"
        );
        assert_eq!(req.body, None, "documents.list body");
    }
    client
        .documents()
        .train_from_url(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "documents.trainFromUrl method");
        assert_eq!(
            req.path, "/v1/documents/training/url",
            "documents.trainFromUrl path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__","url":"__a1__"})),
            "documents.trainFromUrl body"
        );
    }
    client.documents().update(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","content":"__a1_content__","public":"__a1_public__","archived":"__a1_archived__","password":"__a1_password__","clearPassword":"__a1_clearPassword__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "documents.update method");
        assert_eq!(req.path, "/v1/documents/__a0__", "documents.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a1_title__","content":"__a1_content__","public":"__a1_public__","archived":"__a1_archived__","password":"__a1_password__","clearPassword":"__a1_clearPassword__","meta":"__a1_meta__"})
            ),
            "documents.update body"
        );
    }
    client
        .documents()
        .upload_file(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!(["__a2__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "documents.uploadFile method");
        assert_eq!(
            req.path, "/v1/documents/upload",
            "documents.uploadFile path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__","name":"__a1__","document":[["__a2__"]]})),
            "documents.uploadFile body"
        );
    }
    client.elements().create(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","type":"__a1_type__","description":"__a1_description__","spec":"__a1_spec__","preview":"__a1_preview__","media":"__a1_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.create method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements",
            "elements.create path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","type":"__a1_type__","description":"__a1_description__","spec":"__a1_spec__","preview":"__a1_preview__","media":"__a1_media__"})
            ),
            "elements.create body"
        );
    }
    client
        .elements()
        .delete(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "elements.delete method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__",
            "elements.delete path"
        );
        assert_eq!(req.body, None, "elements.delete body");
    }
}

#[tokio::test]
async fn request_conformance_13() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .elements()
        .delete_variation(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "elements.deleteVariation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/__a2__",
            "elements.deleteVariation path"
        );
        assert_eq!(req.body, None, "elements.deleteVariation body");
    }
    client.elements().generate_spec(serde_json::json!("__a0__"), serde_json::json!({"description":"__a1_description__","imageUrl":"__a1_imageUrl__","imageDataUrl":"__a1_imageDataUrl__","type":"__a1_type__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.generateSpec method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/generate-spec",
            "elements.generateSpec path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"description":"__a1_description__","imageUrl":"__a1_imageUrl__","imageDataUrl":"__a1_imageDataUrl__","type":"__a1_type__"})
            ),
            "elements.generateSpec body"
        );
    }
    client.elements().generate_variation(serde_json::json!("__a0__"), serde_json::json!("__a1__"), Some(serde_json::json!({"label":"__a2_label__","overrides":"__a2_overrides__","aspectRatio":"__a2_aspectRatio__","mode":"__a2_mode__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.generateVariation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/generate-variation",
            "elements.generateVariation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"label":"__a2_label__","overrides":"__a2_overrides__","aspectRatio":"__a2_aspectRatio__","mode":"__a2_mode__"})
            ),
            "elements.generateVariation body"
        );
    }
    client
        .elements()
        .get(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "elements.get method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__",
            "elements.get path"
        );
        assert_eq!(req.body, None, "elements.get body");
    }
    client
        .elements()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "elements.list method");
        assert_eq!(req.path, "/v1/teams/__a0__/elements", "elements.list path");
        assert_eq!(req.body, None, "elements.list body");
    }
    client
        .elements()
        .regenerate_variation(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.regenerateVariation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/__a2__/regenerate",
            "elements.regenerateVariation path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "elements.regenerateVariation body"
        );
    }
    client
        .elements()
        .render(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!({"values":"__a2_values__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.render method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/render",
            "elements.render path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"values":"__a2_values__"})),
            "elements.render body"
        );
    }
    client
        .elements()
        .render_variation(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!({"values":"__a3_values__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "elements.renderVariation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/__a2__/render",
            "elements.renderVariation path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"values":"__a3_values__"})),
            "elements.renderVariation body"
        );
    }
    client
        .elements()
        .reorder_variations(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!(["__a2__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "elements.reorderVariations method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/reorder",
            "elements.reorderVariations path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"orderedIds":[["__a2__"]]})),
            "elements.reorderVariations body"
        );
    }
    client
        .elements()
        .set_variation_primary_image(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PUT",
            "elements.setVariationPrimaryImage method"
        );
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/__a2__/primary/__a3__",
            "elements.setVariationPrimaryImage path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "elements.setVariationPrimaryImage body"
        );
    }
    client.elements().update(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"name":"__a2_name__","type":"__a2_type__","description":"__a2_description__","spec":"__a2_spec__","preview":"__a2_preview__","media":"__a2_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "elements.update method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__",
            "elements.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a2_name__","type":"__a2_type__","description":"__a2_description__","spec":"__a2_spec__","preview":"__a2_preview__","media":"__a2_media__"})
            ),
            "elements.update body"
        );
    }
    client.elements().update_variation(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), serde_json::json!({"label":"__a3_label__","overrides":"__a3_overrides__","model":"__a3_model__","aspectRatio":"__a3_aspectRatio__","mode":"__a3_mode__","preview":"__a3_preview__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "elements.updateVariation method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/elements/__a1__/variations/__a2__",
            "elements.updateVariation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"label":"__a3_label__","overrides":"__a3_overrides__","model":"__a3_model__","aspectRatio":"__a3_aspectRatio__","mode":"__a3_mode__","preview":"__a3_preview__"})
            ),
            "elements.updateVariation body"
        );
    }
    client
        .entities()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!(["__a1__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "entities.get method");
        assert_eq!(
            req.path, "/v1/entities/__a0__?with=%5B%22__a1__%22%5D",
            "entities.get path"
        );
        assert_eq!(req.body, None, "entities.get body");
    }
    client
        .entities()
        .get_proposal(
            serde_json::json!("__a0__"),
            Some(serde_json::json!(["__a1__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "entities.getProposal method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__?with=%5B%22__a1__%22%5D",
            "entities.getProposal path"
        );
        assert_eq!(req.body, None, "entities.getProposal body");
    }
    client
        .entities()
        .list_proposals(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "entities.listProposals method");
        assert_eq!(
            req.path, "/v1/proposals?entity=__a0__&page=__a1__",
            "entities.listProposals path"
        );
        assert_eq!(req.body, None, "entities.listProposals body");
    }
    client.event_series().create(serde_json::json!({"title":"__a0_title__","timezone":"__a0_timezone__","startsOn":"__a0_startsOn__","durationMinutes":"__a0_durationMinutes__","body":"__a0_body__","endsOn":"__a0_endsOn__","visibility":"__a0_visibility__","media":"__a0_media__","rule":"__a0_rule__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "eventSeries.create method");
        assert_eq!(req.path, "/v1/event-series", "eventSeries.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a0_title__","timezone":"__a0_timezone__","startsOn":"__a0_startsOn__","durationMinutes":"__a0_durationMinutes__","body":"__a0_body__","endsOn":"__a0_endsOn__","visibility":"__a0_visibility__","media":"__a0_media__","rule":"__a0_rule__"})
            ),
            "eventSeries.create body"
        );
    }
    client
        .event_series()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "eventSeries.delete method");
        assert_eq!(
            req.path, "/v1/event-series/__a0__",
            "eventSeries.delete path"
        );
        assert_eq!(req.body, None, "eventSeries.delete body");
    }
    client
        .event_series()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "eventSeries.get method");
        assert_eq!(req.path, "/v1/event-series/__a0__", "eventSeries.get path");
        assert_eq!(req.body, None, "eventSeries.get body");
    }
    client.event_series().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "eventSeries.list method");
        assert_eq!(req.path, "/v1/event-series", "eventSeries.list path");
        assert_eq!(req.body, None, "eventSeries.list body");
    }
    client
        .event_series()
        .public_list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "eventSeries.publicList method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/event-series",
            "eventSeries.publicList path"
        );
        assert_eq!(req.body, None, "eventSeries.publicList body");
    }
    client.event_series().update(serde_json::json!("__a0__"), serde_json::json!({"totalUpdates":"__a1_totalUpdates__","activeUpdates":"__a1_activeUpdates__","dealsCount":"__a1_dealsCount__","eventsCount":"__a1_eventsCount__","newsCount":"__a1_newsCount__","articlesCount":"__a1_articlesCount__","jobsCount":"__a1_jobsCount__","publishedCount":"__a1_publishedCount__","draftCount":"__a1_draftCount__","archivedCount":"__a1_archivedCount__","creationHistory":"__a1_creationHistory__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "eventSeries.update method");
        assert_eq!(
            req.path, "/v1/event-series/__a0__",
            "eventSeries.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"totalUpdates":"__a1_totalUpdates__","activeUpdates":"__a1_activeUpdates__","dealsCount":"__a1_dealsCount__","eventsCount":"__a1_eventsCount__","newsCount":"__a1_newsCount__","articlesCount":"__a1_articlesCount__","jobsCount":"__a1_jobsCount__","publishedCount":"__a1_publishedCount__","draftCount":"__a1_draftCount__","archivedCount":"__a1_archivedCount__","creationHistory":"__a1_creationHistory__"})
            ),
            "eventSeries.update body"
        );
    }
    client.exports().catalog(serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "exports.catalog method");
        assert_eq!(req.path, "/v1/exports/catalog", "exports.catalog path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"})
            ),
            "exports.catalog body"
        );
    }
    client
        .exports()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "exports.get method");
        assert_eq!(req.path, "/v1/exports/__a0__", "exports.get path");
        assert_eq!(req.body, None, "exports.get body");
    }
    client.flows().create(serde_json::json!({"team":"__a0_team__","name":"__a0_name__","description":"__a0_description__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "flows.create method");
        assert_eq!(req.path, "/v1/flows", "flows.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","name":"__a0_name__","description":"__a0_description__"})
            ),
            "flows.create body"
        );
    }
    client
        .flows()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "flows.delete method");
        assert_eq!(req.path, "/v1/flows/__a0__", "flows.delete path");
        assert_eq!(req.body, None, "flows.delete body");
    }
}

#[tokio::test]
async fn request_conformance_14() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .flows()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "flows.get method");
        assert_eq!(req.path, "/v1/flows/__a0__?locale=__a1__", "flows.get path");
        assert_eq!(req.body, None, "flows.get body");
    }
    client.flows().list(Some(serde_json::json!({"locale":"__a0_locale__","page":"__a0_page__","team":"__a0_team__","all":"__a0_all__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "flows.list method");
        assert_eq!(
            req.path, "/v1/flows?locale=__a0_locale__&page=__a0_page__&team=__a0_team__&all=true",
            "flows.list path"
        );
        assert_eq!(req.body, None, "flows.list body");
    }
    client.flows().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","description":"__a1_description__","steps":"__a1_steps__","price":"__a1_price__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "flows.update method");
        assert_eq!(req.path, "/v1/flows/__a0__", "flows.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","description":"__a1_description__","steps":"__a1_steps__","price":"__a1_price__"})
            ),
            "flows.update body"
        );
    }
    client
        .follows()
        .create(serde_json::json!({"type":"__a0_type__","followable":"__a0_followable__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "follows.create method");
        assert_eq!(req.path, "/v1/follows", "follows.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"type":"__a0_type__","followable":"__a0_followable__"})),
            "follows.create body"
        );
    }
    client
        .follows()
        .delete(serde_json::json!({"type":"__a0_type__","followable":"__a0_followable__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "follows.delete method");
        assert_eq!(
            req.path, "/v1/follows?type=__a0_type__&followable=__a0_followable__",
            "follows.delete path"
        );
        assert_eq!(req.body, None, "follows.delete body");
    }
    client.follows().list(Some(serde_json::json!({"type":"__a0_type__","team":"__a0_team__","perPage":"__a0_perPage__","page":"__a0_page__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "follows.list method");
        assert_eq!(
            req.path,
            "/v1/follows?type=__a0_type__&team=__a0_team__&perPage=__a0_perPage__&page=__a0_page__",
            "follows.list path"
        );
        assert_eq!(req.body, None, "follows.list body");
    }
    client.funnels().create(serde_json::json!({"key":"__a0_key__","name":"__a0_name__","steps":"__a0_steps__","windowDays":"__a0_windowDays__","enabled":"__a0_enabled__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "funnels.create method");
        assert_eq!(req.path, "/v1/funnels", "funnels.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"key":"__a0_key__","name":"__a0_name__","steps":"__a0_steps__","windowDays":"__a0_windowDays__","enabled":"__a0_enabled__"})
            ),
            "funnels.create body"
        );
    }
    client
        .funnels()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "funnels.delete method");
        assert_eq!(req.path, "/v1/funnels/__a0__", "funnels.delete path");
        assert_eq!(req.body, None, "funnels.delete body");
    }
    client.funnels().events().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.events method");
        assert_eq!(req.path, "/v1/funnels/events", "funnels.events path");
        assert_eq!(req.body, None, "funnels.events body");
    }
    client
        .funnels()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.get method");
        assert_eq!(req.path, "/v1/funnels/__a0__", "funnels.get path");
        assert_eq!(req.body, None, "funnels.get body");
    }
    client.funnels().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.list method");
        assert_eq!(req.path, "/v1/funnels", "funnels.list path");
        assert_eq!(req.body, None, "funnels.list body");
    }
    client
        .funnels()
        .metrics(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"from":"__a1_from__","to":"__a1_to__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.metrics method");
        assert_eq!(
            req.path, "/v1/funnels/__a0__/metrics?from=__a1_from__&to=__a1_to__",
            "funnels.metrics path"
        );
        assert_eq!(req.body, None, "funnels.metrics body");
    }
    client
        .funnels()
        .runs(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"page":"__a1_page__","perPage":"__a1_perPage__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.runs method");
        assert_eq!(
            req.path, "/v1/funnels/__a0__/runs?page=__a1_page__&perPage=__a1_perPage__",
            "funnels.runs path"
        );
        assert_eq!(req.body, None, "funnels.runs body");
    }
    client
        .funnels()
        .site_events(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.siteEvents method");
        assert_eq!(
            req.path, "/v1/funnels/sites/__a0__/events",
            "funnels.siteEvents path"
        );
        assert_eq!(req.body, None, "funnels.siteEvents body");
    }
    client
        .funnels()
        .step_contacts(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "funnels.stepContacts method");
        assert_eq!(
            req.path, "/v1/funnels/__a0__/steps/__a1__/contacts",
            "funnels.stepContacts path"
        );
        assert_eq!(req.body, None, "funnels.stepContacts body");
    }
    client.funnels().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","steps":"__a1_steps__","windowDays":"__a1_windowDays__","enabled":"__a1_enabled__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "funnels.update method");
        assert_eq!(req.path, "/v1/funnels/__a0__", "funnels.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","steps":"__a1_steps__","windowDays":"__a1_windowDays__","enabled":"__a1_enabled__"})
            ),
            "funnels.update body"
        );
    }
    client.goals().create(serde_json::json!({"title":"__a0_title__","description":"__a0_description__","priority":"__a0_priority__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "goals.create method");
        assert_eq!(req.path, "/v1/goals", "goals.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a0_title__","description":"__a0_description__","priority":"__a0_priority__"})
            ),
            "goals.create body"
        );
    }
    client
        .goals()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "goals.delete method");
        assert_eq!(req.path, "/v1/goals/__a0__", "goals.delete path");
        assert_eq!(req.body, None, "goals.delete body");
    }
    client.goals().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "goals.list method");
        assert_eq!(req.path, "/v1/goals", "goals.list path");
        assert_eq!(req.body, None, "goals.list body");
    }
    client.goals().update(serde_json::json!("__a0__"), serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "goals.update method");
        assert_eq!(req.path, "/v1/goals/__a0__", "goals.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})
            ),
            "goals.update body"
        );
    }
    client.hooks().create(serde_json::json!("__a0__"), serde_json::json!({"source":"__a1_source__","payload":"__a1_payload__","recordedAt":"__a1_recordedAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "hooks.create method");
        assert_eq!(req.path, "/v1/hooks?agent=__a0__", "hooks.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"source":"__a1_source__","payload":"__a1_payload__","recordedAt":"__a1_recordedAt__"})
            ),
            "hooks.create body"
        );
    }
    client
        .hooks()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "hooks.list method");
        assert_eq!(req.path, "/v1/hooks?agent=__a0__", "hooks.list path");
        assert_eq!(req.body, None, "hooks.list body");
    }
    client
        .hooks()
        .remove_by_hook(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "hooks.removeByHook method");
        assert_eq!(
            req.path, "/v1/hooks?agent=__a0__&hookId=__a1__",
            "hooks.removeByHook path"
        );
        assert_eq!(req.body, None, "hooks.removeByHook body");
    }
    client
        .hooks()
        .remove_by_warp(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "hooks.removeByWarp method");
        assert_eq!(
            req.path, "/v1/hooks?agent=__a0__&warpIdentifier=__a1__",
            "hooks.removeByWarp path"
        );
        assert_eq!(req.body, None, "hooks.removeByWarp body");
    }
    client
        .hooks()
        .rotate_secret(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "hooks.rotateSecret method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/hooks/__a1__/secret/rotate",
            "hooks.rotateSecret path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "hooks.rotateSecret body"
        );
    }
}

#[tokio::test]
async fn request_conformance_15() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .hooks()
        .sample(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "hooks.sample method");
        assert_eq!(
            req.path, "/v1/hooks/sample?agent=__a0__&source=__a1__",
            "hooks.sample path"
        );
        assert_eq!(req.body, None, "hooks.sample body");
    }
    client
        .hooks()
        .secret(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "hooks.secret method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/hooks/__a1__/secret",
            "hooks.secret path"
        );
        assert_eq!(req.body, None, "hooks.secret body");
    }
    client
        .hooks()
        .toggle(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "hooks.toggle method");
        assert_eq!(
            req.path, "/v1/hooks/__a1__/toggle?agent=__a0__",
            "hooks.toggle path"
        );
        assert_eq!(req.body, Some(serde_json::json!({})), "hooks.toggle body");
    }
    client
        .hub()
        .subscribe(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "hub.subscribe method");
        assert_eq!(req.path, "/v1/hub/subscribe", "hub.subscribe path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"email":"__a0__","tag":"__a1__"})),
            "hub.subscribe body"
        );
    }
    client
        .ingestions()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "ingestions.delete method");
        assert_eq!(req.path, "/v1/ingestions/__a0__", "ingestions.delete path");
        assert_eq!(req.body, None, "ingestions.delete body");
    }
    client
        .ingestions()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ingestions.get method");
        assert_eq!(req.path, "/v1/ingestions/__a0__", "ingestions.get path");
        assert_eq!(req.body, None, "ingestions.get body");
    }
    client
        .ingestions()
        .list(Some(
            serde_json::json!({"page":"__a0_page__","size":"__a0_size__","agent":"__a0_agent__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "ingestions.list method");
        assert_eq!(
            req.path,
            "/v1/ingestions?public=true&page=__a0_page__&size=__a0_size__&agent=__a0_agent__",
            "ingestions.list path"
        );
        assert_eq!(req.body, None, "ingestions.list body");
    }
    client
        .ingestions()
        .publish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ingestions.publish method");
        assert_eq!(
            req.path, "/v1/ingestions/__a0__/publish",
            "ingestions.publish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "ingestions.publish body"
        );
    }
    client
        .ingestions()
        .unpublish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "ingestions.unpublish method");
        assert_eq!(
            req.path, "/v1/ingestions/__a0__/unpublish",
            "ingestions.unpublish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "ingestions.unpublish body"
        );
    }
    client
        .inquiries()
        .create(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "inquiries.create method");
        assert_eq!(req.path, "/v1/inquiries", "inquiries.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"content":"__a0__","type":"__a1__","message":"__a2__"})),
            "inquiries.create body"
        );
    }
    client.installs().claim(serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "installs.claim method");
        assert_eq!(req.path, "/v1/installs/claim", "installs.claim path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__"})
            ),
            "installs.claim body"
        );
    }
    client.installs().list(Some(serde_json::json!({"pushStatus":"__a0_pushStatus__","perPage":"__a0_perPage__","page":"__a0_page__","q":"__a0_q__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "installs.list method");
        assert_eq!(
            req.path,
            "/v1/installs?pushStatus=__a0_pushStatus__&perPage=__a0_perPage__&page=__a0_page__&q=__a0_q__",
            "installs.list path"
        );
        assert_eq!(req.body, None, "installs.list body");
    }
    client.installs().opt_out(serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__","pushStatus":"__a0_pushStatus__","platform":"__a0_platform__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "installs.optOut method");
        assert_eq!(req.path, "/v1/installs/opt-out", "installs.optOut path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__","pushStatus":"__a0_pushStatus__","platform":"__a0_platform__"})
            ),
            "installs.optOut body"
        );
    }
    client.installs().register(serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__","platform":"__a0_platform__","pushStatus":"__a0_pushStatus__","appBundleId":"__a0_appBundleId__","locale":"__a0_locale__","version":"__a0_version__","model":"__a0_model__","os":"__a0_os__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "installs.register method");
        assert_eq!(req.path, "/v1/installs", "installs.register path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"pushProvider":"__a0_pushProvider__","pushProviderRef":"__a0_pushProviderRef__","platform":"__a0_platform__","pushStatus":"__a0_pushStatus__","appBundleId":"__a0_appBundleId__","locale":"__a0_locale__","version":"__a0_version__","model":"__a0_model__","os":"__a0_os__"})
            ),
            "installs.register body"
        );
    }
    client
        .integrations()
        .confirm_device_push(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.confirmDevicePush method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__/confirm-push",
            "integrations.confirmDevicePush path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"eventIds":[["__a1__"]]})),
            "integrations.confirmDevicePush body"
        );
    }
    client
        .integrations()
        .connect_calendar(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.connectCalendar method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__/connect/__a1__",
            "integrations.connectCalendar path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.connectCalendar body"
        );
    }
    client
        .integrations()
        .connect_device_calendar(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "integrations.connectDeviceCalendar method"
        );
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__/connect/apple",
            "integrations.connectDeviceCalendar path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"timezone":"__a1__"})),
            "integrations.connectDeviceCalendar body"
        );
    }
    client.integrations().create_calendar_feed(serde_json::json!({"name":"__a0_name__","url":"__a0_url__","timezone":"__a0_timezone__","publish":"__a0_publish__","active":"__a0_active__","properties":"__a0_properties__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.createCalendarFeed method");
        assert_eq!(
            req.path, "/v1/calendar/feeds",
            "integrations.createCalendarFeed path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","url":"__a0_url__","timezone":"__a0_timezone__","publish":"__a0_publish__","active":"__a0_active__","properties":"__a0_properties__"})
            ),
            "integrations.createCalendarFeed body"
        );
    }
    client
        .integrations()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "integrations.delete method");
        assert_eq!(
            req.path, "/v1/integrations/__a0__",
            "integrations.delete path"
        );
        assert_eq!(req.body, None, "integrations.delete body");
    }
    client
        .integrations()
        .delete_calendar(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "integrations.deleteCalendar method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__",
            "integrations.deleteCalendar path"
        );
        assert_eq!(req.body, None, "integrations.deleteCalendar body");
    }
    client
        .integrations()
        .delete_calendar_feed(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "DELETE",
            "integrations.deleteCalendarFeed method"
        );
        assert_eq!(
            req.path, "/v1/calendar/feeds/__a0__",
            "integrations.deleteCalendarFeed path"
        );
        assert_eq!(req.body, None, "integrations.deleteCalendarFeed body");
    }
    client
        .integrations()
        .get_calendar_status(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "integrations.getCalendarStatus method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__",
            "integrations.getCalendarStatus path"
        );
        assert_eq!(req.body, None, "integrations.getCalendarStatus body");
    }
    client
        .integrations()
        .get_embed_status(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "integrations.getEmbedStatus method");
        assert_eq!(
            req.path, "/v1/integrations/embed/__a0__",
            "integrations.getEmbedStatus path"
        );
        assert_eq!(req.body, None, "integrations.getEmbedStatus body");
    }
    client
        .integrations()
        .get_x_status(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "integrations.getXStatus method");
        assert_eq!(
            req.path, "/v1/integrations/x/__a0__/status",
            "integrations.getXStatus path"
        );
        assert_eq!(req.body, None, "integrations.getXStatus body");
    }
    client
        .integrations()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "integrations.list method");
        assert_eq!(
            req.path, "/v1/integrations?agent=__a0__&page=__a1__",
            "integrations.list path"
        );
        assert_eq!(req.body, None, "integrations.list body");
    }
}

#[tokio::test]
async fn request_conformance_16() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.integrations().list_calendar_feeds().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "integrations.listCalendarFeeds method");
        assert_eq!(
            req.path, "/v1/calendar/feeds",
            "integrations.listCalendarFeeds path"
        );
        assert_eq!(req.body, None, "integrations.listCalendarFeeds body");
    }
    client.integrations().push_calendar_events(serde_json::json!("__a0__"), serde_json::json!({"events":"__a1_events__","syncWindowFrom":"__a1_syncWindowFrom__","syncWindowTo":"__a1_syncWindowTo__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.pushCalendarEvents method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__/push-events",
            "integrations.pushCalendarEvents path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"events":"__a1_events__","syncWindowFrom":"__a1_syncWindowFrom__","syncWindowTo":"__a1_syncWindowTo__"})
            ),
            "integrations.pushCalendarEvents body"
        );
    }
    client
        .integrations()
        .reconfigure_whats_app_webhook(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "integrations.reconfigureWhatsAppWebhook method"
        );
        assert_eq!(
            req.path, "/v1/integrations/whatsapp/__a0__/reconfigure",
            "integrations.reconfigureWhatsAppWebhook path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.reconfigureWhatsAppWebhook body"
        );
    }
    client
        .integrations()
        .rotate_snm_key(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.rotateSnmKey method");
        assert_eq!(
            req.path, "/v1/integrations/snm/__a0__/rotate-key",
            "integrations.rotateSnmKey path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.rotateSnmKey body"
        );
    }
    client
        .integrations()
        .setup_embed(
            serde_json::json!("__a0__"),
            Some(serde_json::json!(["__a1__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.setupEmbed method");
        assert_eq!(
            req.path, "/v1/integrations/embed/__a0__/setup",
            "integrations.setupEmbed path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"allowedDomains":[["__a1__"]]})),
            "integrations.setupEmbed body"
        );
    }
    client
        .integrations()
        .setup_x(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.setupX method");
        assert_eq!(
            req.path, "/v1/integrations/x/__a0__/setup",
            "integrations.setupX path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.setupX body"
        );
    }
    client.integrations().store_whats_app_embedded_signup(serde_json::json!("__a0__"), serde_json::json!({"code":"__a1_code__","phoneNumberId":"__a1_phoneNumberId__","businessAccountId":"__a1_businessAccountId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "integrations.storeWhatsAppEmbeddedSignup method"
        );
        assert_eq!(
            req.path, "/v1/integrations/whatsapp/__a0__/embedded-signup",
            "integrations.storeWhatsAppEmbeddedSignup path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"code":"__a1_code__","phoneNumberId":"__a1_phoneNumberId__","businessAccountId":"__a1_businessAccountId__"})
            ),
            "integrations.storeWhatsAppEmbeddedSignup body"
        );
    }
    client
        .integrations()
        .sync_calendar(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.syncCalendar method");
        assert_eq!(
            req.path, "/v1/integrations/calendar/__a0__/sync",
            "integrations.syncCalendar path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.syncCalendar body"
        );
    }
    client
        .integrations()
        .sync_calendar_feed(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.syncCalendarFeed method");
        assert_eq!(
            req.path, "/v1/calendar/feeds/__a0__/sync",
            "integrations.syncCalendarFeed path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.syncCalendarFeed body"
        );
    }
    client
        .integrations()
        .toggle(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.toggle method");
        assert_eq!(
            req.path, "/v1/integrations/__a0__/toggle",
            "integrations.toggle path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "integrations.toggle body"
        );
    }
    client
        .integrations()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"meta":"__a1_meta__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "integrations.update method");
        assert_eq!(
            req.path, "/v1/integrations/__a0__",
            "integrations.update path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"meta":"__a1_meta__"})),
            "integrations.update body"
        );
    }
    client.integrations().update_calendar_feed(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","url":"__a1_url__","timezone":"__a1_timezone__","publish":"__a1_publish__","active":"__a1_active__","properties":"__a1_properties__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PATCH",
            "integrations.updateCalendarFeed method"
        );
        assert_eq!(
            req.path, "/v1/calendar/feeds/__a0__",
            "integrations.updateCalendarFeed path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","url":"__a1_url__","timezone":"__a1_timezone__","publish":"__a1_publish__","active":"__a1_active__","properties":"__a1_properties__"})
            ),
            "integrations.updateCalendarFeed body"
        );
    }
    client.integrations().update_email_signature(serde_json::json!("__a0__"), serde_json::json!({"enabled":"__a1_enabled__","name":"__a1_name__","role":"__a1_role__","company":"__a1_company__","phone":"__a1_phone__","email":"__a1_email__","website":"__a1_website__","linkedin":"__a1_linkedin__","logoUrl":"__a1_logoUrl__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PUT",
            "integrations.updateEmailSignature method"
        );
        assert_eq!(
            req.path, "/v1/integrations/email/__a0__/signature",
            "integrations.updateEmailSignature path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"enabled":"__a1_enabled__","name":"__a1_name__","role":"__a1_role__","company":"__a1_company__","phone":"__a1_phone__","email":"__a1_email__","website":"__a1_website__","linkedin":"__a1_linkedin__","logoUrl":"__a1_logoUrl__"})
            ),
            "integrations.updateEmailSignature body"
        );
    }
    client
        .integrations()
        .upload_snm_inventory(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "integrations.uploadSnmInventory method");
        assert_eq!(
            req.path, "/v1/integrations/snm/__a0__/inventory/upload",
            "integrations.uploadSnmInventory path"
        );
        assert_eq!(req.body, None, "integrations.uploadSnmInventory body");
    }
    client
        .intents()
        .get_unseen(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "intents.getUnseen method");
        assert_eq!(
            req.path, "/v1/intents?agent=__a0__&unseen",
            "intents.getUnseen path"
        );
        assert_eq!(req.body, None, "intents.getUnseen body");
    }
    client.items().create(serde_json::json!({"title":"__a0_title__","source":"__a0_source__","description":"__a0_description__","bot":"__a0_bot__","priority":"__a0_priority__","tags":"__a0_tags__","dueDate":"__a0_dueDate__","goalId":"__a0_goalId__","status":"__a0_status__","agents":"__a0_agents__","contactIds":"__a0_contactIds__","assignedToIds":"__a0_assignedToIds__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "items.create method");
        assert_eq!(req.path, "/v1/items", "items.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a0_title__","source":"__a0_source__","description":"__a0_description__","bot":"__a0_bot__","priority":"__a0_priority__","tags":"__a0_tags__","dueDate":"__a0_dueDate__","goalId":"__a0_goalId__","status":"__a0_status__","agents":"__a0_agents__","contactIds":"__a0_contactIds__","assignedToIds":"__a0_assignedToIds__"})
            ),
            "items.create body"
        );
    }
    client
        .items()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "items.delete method");
        assert_eq!(req.path, "/v1/items/__a0__", "items.delete path");
        assert_eq!(req.body, None, "items.delete body");
    }
    client
        .items()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "items.get method");
        assert_eq!(req.path, "/v1/items/__a0__", "items.get path");
        assert_eq!(req.body, None, "items.get body");
    }
    client.items().list(Some(serde_json::json!({"status":"__a0_status__","priority":"__a0_priority__","dueToday":"__a0_dueToday__","scope":"__a0_scope__","tag":"__a0_tag__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "items.list method");
        assert_eq!(
            req.path,
            "/v1/items?status=__a0_status__&priority=__a0_priority__&dueToday=1&scope=__a0_scope__&tag=__a0_tag__",
            "items.list path"
        );
        assert_eq!(req.body, None, "items.list body");
    }
    client
        .items()
        .sort(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "items.sort method");
        assert_eq!(req.path, "/v1/items/sort", "items.sort path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__","itemIds":[["__a1__"]]})),
            "items.sort body"
        );
    }
    client.items().update(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","description":"__a1_description__","bot":"__a1_bot__","status":"__a1_status__","priority":"__a1_priority__","tags":"__a1_tags__","dueDate":"__a1_dueDate__","goalId":"__a1_goalId__","agents":"__a1_agents__","contactIds":"__a1_contactIds__","assignedToIds":"__a1_assignedToIds__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "items.update method");
        assert_eq!(req.path, "/v1/items/__a0__", "items.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a1_title__","description":"__a1_description__","bot":"__a1_bot__","status":"__a1_status__","priority":"__a1_priority__","tags":"__a1_tags__","dueDate":"__a1_dueDate__","goalId":"__a1_goalId__","agents":"__a1_agents__","contactIds":"__a1_contactIds__","assignedToIds":"__a1_assignedToIds__"})
            ),
            "items.update body"
        );
    }
    client.kv().append_entry(serde_json::json!({"field":"__a0_field__","value":"__a0_value__","label":"__a0_label__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "kv.appendEntry method");
        assert_eq!(req.path, "/v1/kv/entries/append", "kv.appendEntry path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"field":"__a0_field__","value":"__a0_value__","label":"__a0_label__"})
            ),
            "kv.appendEntry body"
        );
    }
    client.kv().create(serde_json::json!({"name":"__a0_name__","description":"__a0_description__","valueType":"__a0_valueType__","unit":"__a0_unit__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "kv.create method");
        assert_eq!(req.path, "/v1/kv", "kv.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","description":"__a0_description__","valueType":"__a0_valueType__","unit":"__a0_unit__"})
            ),
            "kv.create body"
        );
    }
    client
        .kv()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "kv.delete method");
        assert_eq!(req.path, "/v1/kv/__a0__", "kv.delete path");
        assert_eq!(req.body, None, "kv.delete body");
    }
    client.kv().entries(Some(serde_json::json!({"field":"__a0_field__","since":"__a0_since__","until":"__a0_until__","page":"__a0_page__","perPage":"__a0_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "kv.entries method");
        assert_eq!(
            req.path,
            "/v1/kv/entries?field=__a0_field__&since=__a0_since__&until=__a0_until__&page=__a0_page__&perPage=__a0_perPage__",
            "kv.entries path"
        );
        assert_eq!(req.body, None, "kv.entries body");
    }
}

#[tokio::test]
async fn request_conformance_17() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.kv().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "kv.list method");
        assert_eq!(req.path, "/v1/kv", "kv.list path");
        assert_eq!(req.body, None, "kv.list body");
    }
    client.kv().set_entry(serde_json::json!({"field":"__a0_field__","value":"__a0_value__","label":"__a0_label__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "kv.setEntry method");
        assert_eq!(req.path, "/v1/kv/entries", "kv.setEntry path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"field":"__a0_field__","value":"__a0_value__","label":"__a0_label__"})
            ),
            "kv.setEntry body"
        );
    }
    client
        .kv()
        .toggle(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "kv.toggle method");
        assert_eq!(req.path, "/v1/kv/toggle", "kv.toggle path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"field":"__a0__"})),
            "kv.toggle body"
        );
    }
    client
        .links()
        .create(serde_json::json!({"url":"__a0_url__","title":"__a0_title__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "links.create method");
        assert_eq!(req.path, "/v1/links", "links.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"url":"__a0_url__","title":"__a0_title__"})),
            "links.create body"
        );
    }
    client
        .links()
        .create_variation(
            serde_json::json!("__a0__"),
            serde_json::json!({"title":"__a1_title__","values":"__a1_values__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "links.createVariation method");
        assert_eq!(
            req.path, "/v1/links/__a0__/variations",
            "links.createVariation path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"title":"__a1_title__","values":"__a1_values__"})),
            "links.createVariation body"
        );
    }
    client.links().create_variation_batch(serde_json::json!("__a0__"), serde_json::json!({"placeholder":"__a1_placeholder__","labelTemplate":"__a1_labelTemplate__","from":"__a1_from__","to":"__a1_to__","values":"__a1_values__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "links.createVariationBatch method");
        assert_eq!(
            req.path, "/v1/links/__a0__/variations/batch",
            "links.createVariationBatch path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"placeholder":"__a1_placeholder__","labelTemplate":"__a1_labelTemplate__","from":"__a1_from__","to":"__a1_to__","values":"__a1_values__"})
            ),
            "links.createVariationBatch body"
        );
    }
    client
        .links()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "links.delete method");
        assert_eq!(req.path, "/v1/links/__a0__", "links.delete path");
        assert_eq!(req.body, None, "links.delete body");
    }
    client
        .links()
        .delete_variation(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "links.deleteVariation method");
        assert_eq!(
            req.path, "/v1/links/__a0__/variations/__a1__",
            "links.deleteVariation path"
        );
        assert_eq!(req.body, None, "links.deleteVariation body");
    }
    client
        .links()
        .list(Some(
            serde_json::json!({"type":"__a0_type__","active":"__a0_active__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "links.list method");
        assert_eq!(
            req.path, "/v1/links?type=__a0_type__&active=__a0_active__",
            "links.list path"
        );
        assert_eq!(req.body, None, "links.list body");
    }
    client.links().stats().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "links.stats method");
        assert_eq!(req.path, "/v1/links/stats", "links.stats path");
        assert_eq!(req.body, None, "links.stats body");
    }
    client.links().update(serde_json::json!("__a0__"), serde_json::json!({"totalLinks":"__a1_totalLinks__","activeLinks":"__a1_activeLinks__","totalScans":"__a1_totalScans__","scanHistory":"__a1_scanHistory__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "links.update method");
        assert_eq!(req.path, "/v1/links/__a0__", "links.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"totalLinks":"__a1_totalLinks__","activeLinks":"__a1_activeLinks__","totalScans":"__a1_totalScans__","scanHistory":"__a1_scanHistory__"})
            ),
            "links.update body"
        );
    }
    client
        .links()
        .variations(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "links.variations method");
        assert_eq!(
            req.path, "/v1/links/__a0__/variations",
            "links.variations path"
        );
        assert_eq!(req.body, None, "links.variations body");
    }
    client
        .loyalty()
        .adjust_points(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.adjustPoints method");
        assert_eq!(req.path, "/v1/loyalty/adjust", "loyalty.adjustPoints path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contactId":"__a0__","points":"__a1__","reason":"__a2__"})),
            "loyalty.adjustPoints body"
        );
    }
    client
        .loyalty()
        .collect(serde_json::json!({"team":"__a0_team__","key":"__a0_key__","code":"__a0_code__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.collect method");
        assert_eq!(req.path, "/v1/loyalty/collect", "loyalty.collect path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0_team__","key":"__a0_key__","code":"__a0_code__"})),
            "loyalty.collect body"
        );
    }
    client.loyalty().create_promotion(serde_json::json!({"name":"__a0_name__","type":"__a0_type__","value":"__a0_value__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","minSpendCents":"__a0_minSpendCents__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.createPromotion method");
        assert_eq!(
            req.path, "/v1/loyalty/promotions",
            "loyalty.createPromotion path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","type":"__a0_type__","value":"__a0_value__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","minSpendCents":"__a0_minSpendCents__"})
            ),
            "loyalty.createPromotion body"
        );
    }
    client.loyalty().create_reward(serde_json::json!({"type":"__a0_type__","name":"__a0_name__","pointsCost":"__a0_pointsCost__","config":"__a0_config__","sortOrder":"__a0_sortOrder__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.createReward method");
        assert_eq!(req.path, "/v1/loyalty/rewards", "loyalty.createReward path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"type":"__a0_type__","name":"__a0_name__","pointsCost":"__a0_pointsCost__","config":"__a0_config__","sortOrder":"__a0_sortOrder__"})
            ),
            "loyalty.createReward body"
        );
    }
    client.loyalty().create_tier(serde_json::json!({"name":"__a0_name__","minPoints":"__a0_minPoints__","pointsMultiplier":"__a0_pointsMultiplier__","color":"__a0_color__","benefits":"__a0_benefits__","label":"__a0_label__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.createTier method");
        assert_eq!(req.path, "/v1/loyalty/tiers", "loyalty.createTier path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","minPoints":"__a0_minPoints__","pointsMultiplier":"__a0_pointsMultiplier__","color":"__a0_color__","benefits":"__a0_benefits__","label":"__a0_label__"})
            ),
            "loyalty.createTier body"
        );
    }
    client
        .loyalty()
        .delete_promotion(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "loyalty.deletePromotion method");
        assert_eq!(
            req.path, "/v1/loyalty/promotions/__a0__",
            "loyalty.deletePromotion path"
        );
        assert_eq!(req.body, None, "loyalty.deletePromotion body");
    }
    client
        .loyalty()
        .delete_reward(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "loyalty.deleteReward method");
        assert_eq!(
            req.path, "/v1/loyalty/rewards/__a0__",
            "loyalty.deleteReward path"
        );
        assert_eq!(req.body, None, "loyalty.deleteReward body");
    }
    client
        .loyalty()
        .delete_tier(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "loyalty.deleteTier method");
        assert_eq!(
            req.path, "/v1/loyalty/tiers/__a0__",
            "loyalty.deleteTier path"
        );
        assert_eq!(req.body, None, "loyalty.deleteTier body");
    }
    client.loyalty().earn(serde_json::json!("__a0__"), Some(serde_json::json!({"spendCents":"__a1_spendCents__","items":"__a1_items__","category":"__a1_category__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.earn method");
        assert_eq!(req.path, "/v1/loyalty/earn", "loyalty.earn path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactId":"__a0__","spendCents":"__a1_spendCents__","items":"__a1_items__","category":"__a1_category__"})
            ),
            "loyalty.earn body"
        );
    }
    client
        .loyalty()
        .enroll(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.enroll method");
        assert_eq!(req.path, "/v1/loyalty/enroll", "loyalty.enroll path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contactId":"__a0__"})),
            "loyalty.enroll body"
        );
    }
    client
        .loyalty()
        .generate_pass(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.generatePass method");
        assert_eq!(
            req.path, "/v1/pass/__a0__/generate",
            "loyalty.generatePass path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"platform":"__a1__"})),
            "loyalty.generatePass body"
        );
    }
    client
        .loyalty()
        .get_account(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getAccount method");
        assert_eq!(
            req.path, "/v1/loyalty/accounts/__a0__",
            "loyalty.getAccount path"
        );
        assert_eq!(req.body, None, "loyalty.getAccount body");
    }
    client
        .loyalty()
        .get_pass(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getPass method");
        assert_eq!(req.path, "/v1/pass/__a0__", "loyalty.getPass path");
        assert_eq!(req.body, None, "loyalty.getPass body");
    }
}

#[tokio::test]
async fn request_conformance_18() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .loyalty()
        .get_program(Some(serde_json::json!({"team":"__a0_team__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getProgram method");
        assert_eq!(
            req.path, "/v1/loyalty/program?team=__a0_team__",
            "loyalty.getProgram path"
        );
        assert_eq!(req.body, None, "loyalty.getProgram body");
    }
    client.loyalty().get_promotions().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getPromotions method");
        assert_eq!(
            req.path, "/v1/loyalty/promotions",
            "loyalty.getPromotions path"
        );
        assert_eq!(req.body, None, "loyalty.getPromotions body");
    }
    client.loyalty().get_rewards().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getRewards method");
        assert_eq!(req.path, "/v1/loyalty/rewards", "loyalty.getRewards path");
        assert_eq!(req.body, None, "loyalty.getRewards body");
    }
    client.loyalty().get_tiers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getTiers method");
        assert_eq!(req.path, "/v1/loyalty/tiers", "loyalty.getTiers path");
        assert_eq!(req.body, None, "loyalty.getTiers body");
    }
    client
        .loyalty()
        .get_transaction_history(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getTransactionHistory method");
        assert_eq!(
            req.path, "/v1/loyalty/accounts/__a0__/history",
            "loyalty.getTransactionHistory path"
        );
        assert_eq!(req.body, None, "loyalty.getTransactionHistory body");
    }
    client.loyalty().get_wallet().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getWallet method");
        assert_eq!(req.path, "/v1/loyalty/wallet", "loyalty.getWallet path");
        assert_eq!(req.body, None, "loyalty.getWallet body");
    }
    client
        .loyalty()
        .get_wallet_history(serde_json::json!({"team":"__a0_team__","page":"__a0_page__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.getWalletHistory method");
        assert_eq!(
            req.path, "/v1/loyalty/wallet/__a0_team__/history?page=__a0_page__",
            "loyalty.getWalletHistory path"
        );
        assert_eq!(req.body, None, "loyalty.getWalletHistory body");
    }
    client
        .loyalty()
        .join(serde_json::json!({"team":"__a0_team__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.join method");
        assert_eq!(req.path, "/v1/loyalty/join", "loyalty.join path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0_team__"})),
            "loyalty.join body"
        );
    }
    client.loyalty().list_members().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "loyalty.listMembers method");
        assert_eq!(req.path, "/v1/loyalty/members", "loyalty.listMembers path");
        assert_eq!(req.body, None, "loyalty.listMembers body");
    }
    client
        .loyalty()
        .redeem(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.redeem method");
        assert_eq!(req.path, "/v1/loyalty/redeem", "loyalty.redeem path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contactId":"__a0__","rewardId":"__a1__"})),
            "loyalty.redeem body"
        );
    }
    client
        .loyalty()
        .stamp(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "loyalty.stamp method");
        assert_eq!(req.path, "/v1/loyalty/stamp", "loyalty.stamp path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"contactId":"__a0__"})),
            "loyalty.stamp body"
        );
    }
    client.loyalty().update_program(serde_json::json!({"name":"__a0_name__","settings":"__a0_settings__","collectPointsAdd":"__a0_collectPointsAdd__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "loyalty.updateProgram method");
        assert_eq!(
            req.path, "/v1/loyalty/program",
            "loyalty.updateProgram path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","settings":"__a0_settings__","collectPointsAdd":"__a0_collectPointsAdd__"})
            ),
            "loyalty.updateProgram body"
        );
    }
    client.loyalty().update_promotion(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","value":"__a1_value__","startsAt":"__a1_startsAt__","endsAt":"__a1_endsAt__","active":"__a1_active__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "loyalty.updatePromotion method");
        assert_eq!(
            req.path, "/v1/loyalty/promotions/__a0__",
            "loyalty.updatePromotion path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","value":"__a1_value__","startsAt":"__a1_startsAt__","endsAt":"__a1_endsAt__","active":"__a1_active__"})
            ),
            "loyalty.updatePromotion body"
        );
    }
    client.loyalty().update_reward(serde_json::json!("__a0__"), serde_json::json!({"type":"__a1_type__","name":"__a1_name__","pointsCost":"__a1_pointsCost__","config":"__a1_config__","sortOrder":"__a1_sortOrder__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "loyalty.updateReward method");
        assert_eq!(
            req.path, "/v1/loyalty/rewards/__a0__",
            "loyalty.updateReward path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"type":"__a1_type__","name":"__a1_name__","pointsCost":"__a1_pointsCost__","config":"__a1_config__","sortOrder":"__a1_sortOrder__"})
            ),
            "loyalty.updateReward body"
        );
    }
    client.loyalty().update_tier(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","minPoints":"__a1_minPoints__","pointsMultiplier":"__a1_pointsMultiplier__","color":"__a1_color__","benefits":"__a1_benefits__","label":"__a1_label__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "loyalty.updateTier method");
        assert_eq!(
            req.path, "/v1/loyalty/tiers/__a0__",
            "loyalty.updateTier path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","minPoints":"__a1_minPoints__","pointsMultiplier":"__a1_pointsMultiplier__","color":"__a1_color__","benefits":"__a1_benefits__","label":"__a1_label__"})
            ),
            "loyalty.updateTier body"
        );
    }
    client
        .mcp()
        .list_tool_calls(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "mcp.listToolCalls method");
        assert_eq!(
            req.path, "/v1/mcp/tool-calls?agent=__a0__&page=__a1__&integration=__a2__",
            "mcp.listToolCalls path"
        );
        assert_eq!(req.body, None, "mcp.listToolCalls body");
    }
    client
        .media()
        .delete(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "media.delete method");
        assert_eq!(req.path, "/v1/media/__a1__", "media.delete path");
        assert_eq!(req.body, None, "media.delete body");
    }
    client
        .media()
        .get(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "media.get method");
        assert_eq!(req.path, "/v1/media/__a1__", "media.get path");
        assert_eq!(req.body, None, "media.get body");
    }
    client
        .media()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"page":"__a1_page__","mime":"__a1_mime__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "media.list method");
        assert_eq!(
            req.path, "/v1/media?page=__a1_page__&mime=__a1_mime__",
            "media.list path"
        );
        assert_eq!(req.body, None, "media.list body");
    }
    client
        .media()
        .list_public(Some(
            serde_json::json!({"tags":"__a0_tags__","team":"__a0_team__","mime":"__a0_mime__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "media.listPublic method");
        assert_eq!(
            req.path, "/v1/media/public?tags=__a0_tags__&team=__a0_team__&mime=__a0_mime__",
            "media.listPublic path"
        );
        assert_eq!(req.body, None, "media.listPublic body");
    }
    client.media().update(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"name":"__a2_name__","copyright":"__a2_copyright__","aiGenerated":"__a2_aiGenerated__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "media.update method");
        assert_eq!(req.path, "/v1/media/__a1__", "media.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a2_name__","copyright":"__a2_copyright__","aiGenerated":"__a2_aiGenerated__"})
            ),
            "media.update body"
        );
    }
    client
        .media()
        .update_tags(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!(["__a2__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "media.updateTags method");
        assert_eq!(req.path, "/v1/media/__a1__/tags", "media.updateTags path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"tags":[["__a2__"]]})),
            "media.updateTags body"
        );
    }
    client
        .media()
        .upload(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "media.upload method");
        assert_eq!(req.path, "/v1/media", "media.upload path");
        assert_eq!(req.body, Some(serde_json::json!({})), "media.upload body");
    }
    client
        .meetings()
        .cancel(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"reason":"__a1_reason__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "meetings.cancel method");
        assert_eq!(
            req.path, "/v1/meetings/cancel/__a0__",
            "meetings.cancel path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"reason":"__a1_reason__"})),
            "meetings.cancel body"
        );
    }
    client
        .meetings()
        .finalize(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "meetings.finalize method");
        assert_eq!(
            req.path, "/v1/meetings/__a0__/finalize",
            "meetings.finalize path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"notify":"__a1__"})),
            "meetings.finalize body"
        );
    }
}

#[tokio::test]
async fn request_conformance_19() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .meetings()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "meetings.get method");
        assert_eq!(req.path, "/v1/meetings/__a0__", "meetings.get path");
        assert_eq!(req.body, None, "meetings.get body");
    }
    client
        .meetings()
        .get_summary(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "meetings.getSummary method");
        assert_eq!(
            req.path, "/v1/meetings/__a0__/summary",
            "meetings.getSummary path"
        );
        assert_eq!(req.body, None, "meetings.getSummary body");
    }
    client
        .meetings()
        .join(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "meetings.join method");
        assert_eq!(req.path, "/v1/meetings/join/__a0__", "meetings.join path");
        assert_eq!(req.body, None, "meetings.join body");
    }
    client
        .meetings()
        .list_calendar(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "meetings.listCalendar method");
        assert_eq!(
            req.path, "/v1/teams/demo/meetings/calendar?from=__a0__&to=__a1__",
            "meetings.listCalendar path"
        );
        assert_eq!(req.body, None, "meetings.listCalendar body");
    }
    client.meetings().list_upcoming().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "meetings.listUpcoming method");
        assert_eq!(
            req.path, "/v1/teams/demo/meetings/upcoming",
            "meetings.listUpcoming path"
        );
        assert_eq!(req.body, None, "meetings.listUpcoming body");
    }
    client.meetings().reschedule(serde_json::json!("__a0__"), serde_json::json!({"scheduledAt":"__a1_scheduledAt__","timezone":"__a1_timezone__","note":"__a1_note__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "meetings.reschedule method");
        assert_eq!(
            req.path, "/v1/meetings/reschedule/__a0__",
            "meetings.reschedule path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"scheduledAt":"__a1_scheduledAt__","timezone":"__a1_timezone__","note":"__a1_note__"})
            ),
            "meetings.reschedule body"
        );
    }
    client
        .meetings()
        .share(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "meetings.share method");
        assert_eq!(req.path, "/v1/meetings/__a0__/share", "meetings.share path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"recipients":[["__a1__"]]})),
            "meetings.share body"
        );
    }
    client
        .meetings()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
            Some(serde_json::json!(["__a3__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "meetings.update method");
        assert_eq!(req.path, "/v1/meetings/__a0__", "meetings.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1__","notify":"__a2__","speakers":[["__a3__"]]})),
            "meetings.update body"
        );
    }
    client.memories().add(serde_json::json!({"agentId":"__a0_agentId__","content":"__a0_content__","contactId":"__a0_contactId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "memories.add method");
        assert_eq!(
            req.path, "/v1/agents/__a0_agentId__/memories",
            "memories.add path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agentId":"__a0_agentId__","content":"__a0_content__","contactId":"__a0_contactId__"})
            ),
            "memories.add body"
        );
    }
    client
        .memories()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "memories.delete method");
        assert_eq!(req.path, "/v1/memories/__a0__", "memories.delete path");
        assert_eq!(req.body, None, "memories.delete body");
    }
    client
        .memories()
        .list(Some(
            serde_json::json!({"search":"__a0_search__","contactId":"__a0_contactId__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "memories.list method");
        assert_eq!(
            req.path, "/v1/memories?search=__a0_search__&contactId=__a0_contactId__",
            "memories.list path"
        );
        assert_eq!(req.body, None, "memories.list body");
    }
    client
        .memories()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"name":"__a1_name__","content":"__a1_content__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "memories.update method");
        assert_eq!(req.path, "/v1/memories/__a0__", "memories.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1_name__","content":"__a1_content__"})),
            "memories.update body"
        );
    }
    client
        .messages()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "messages.delete method");
        assert_eq!(req.path, "/v1/messages/__a0__", "messages.delete path");
        assert_eq!(req.body, None, "messages.delete body");
    }
    client
        .messages()
        .generate_audio(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "messages.generateAudio method");
        assert_eq!(
            req.path, "/v1/messages/__a0__/audio",
            "messages.generateAudio path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "messages.generateAudio body"
        );
    }
    client
        .messages()
        .list(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
            Some(serde_json::json!("__a3__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "messages.list method");
        assert_eq!(
            req.path, "/v1/messages?team=__a0__&room=__a1__&page=__a2__&perPage=__a3__",
            "messages.list path"
        );
        assert_eq!(req.body, None, "messages.list body");
    }
    client
        .messages()
        .pending_approvals(serde_json::json!(["__a0__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "messages.pendingApprovals method");
        assert_eq!(
            req.path, "/v1/messages/pending-approvals?teams%5B%5D=%5B%22__a0__%22%5D",
            "messages.pendingApprovals path"
        );
        assert_eq!(req.body, None, "messages.pendingApprovals body");
    }
    client
        .messages()
        .pending_media_imports(serde_json::json!(["__a0__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "messages.pendingMediaImports method");
        assert_eq!(
            req.path, "/v1/media-imports/pending?teams%5B%5D=%5B%22__a0__%22%5D",
            "messages.pendingMediaImports path"
        );
        assert_eq!(req.body, None, "messages.pendingMediaImports body");
    }
    client
        .messages()
        .search(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "messages.search method");
        assert_eq!(
            req.path, "/v1/messages/search?search=__a1__",
            "messages.search path"
        );
        assert_eq!(req.body, None, "messages.search body");
    }
    client.messages().store_feedback(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), serde_json::json!({"id":"__a3_id__","content":"__a3_content__","type":"__a3_type__","status":"__a3_status__","user":"__a3_user__","createdAt":"__a3_createdAt__","updatedAt":"__a3_updatedAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "messages.storeFeedback method");
        assert_eq!(req.path, "/v1/feedback", "messages.storeFeedback path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","message":"__a1__","positive":"__a2__","inquiry":"__a3_id__"})
            ),
            "messages.storeFeedback body"
        );
    }
    client
        .messages()
        .toggle_reaction(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "messages.toggleReaction method");
        assert_eq!(
            req.path, "/v1/messages/__a0__/reactions",
            "messages.toggleReaction path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"emoji":"__a1__"})),
            "messages.toggleReaction body"
        );
    }
    client.metrics().query(serde_json::json!({"source":"__a0_source__","resource":"__a0_resource__","from":"__a0_from__","to":"__a0_to__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "metrics.query method");
        assert_eq!(
            req.path,
            "/v1/metrics?source=__a0_source__&resource=__a0_resource__&from=__a0_from__&to=__a0_to__",
            "metrics.query path"
        );
        assert_eq!(req.body, None, "metrics.query body");
    }
    client
        .missions()
        .cancel(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "missions.cancel method");
        assert_eq!(req.path, "/v1/missions/__a0__", "missions.cancel path");
        assert_eq!(req.body, None, "missions.cancel body");
    }
    client.missions().create(serde_json::json!("__a0__"), serde_json::json!({"title":"__a1_title__","description":"__a1_description__","priority":"__a1_priority__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "missions.create method");
        assert_eq!(req.path, "/v1/missions", "missions.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","title":"__a1_title__","description":"__a1_description__","priority":"__a1_priority__"})
            ),
            "missions.create body"
        );
    }
    client
        .missions()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "missions.get method");
        assert_eq!(req.path, "/v1/missions/__a0__", "missions.get path");
        assert_eq!(req.body, None, "missions.get body");
    }
    client
        .missions()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "missions.list method");
        assert_eq!(
            req.path, "/v1/missions?agent=__a0__&page=__a1__",
            "missions.list path"
        );
        assert_eq!(req.body, None, "missions.list body");
    }
}

#[tokio::test]
async fn request_conformance_20() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .missions()
        .pause(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "missions.pause method");
        assert_eq!(req.path, "/v1/missions/__a0__", "missions.pause path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"paused"})),
            "missions.pause body"
        );
    }
    client
        .missions()
        .resume(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "missions.resume method");
        assert_eq!(req.path, "/v1/missions/__a0__", "missions.resume path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"status":"active"})),
            "missions.resume body"
        );
    }
    client
        .mobile()
        .delete_device(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "mobile.deleteDevice method");
        assert_eq!(
            req.path, "/v1/mobile/devices/__a0__",
            "mobile.deleteDevice path"
        );
        assert_eq!(req.body, None, "mobile.deleteDevice body");
    }
    client.mobile().list_devices().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "mobile.listDevices method");
        assert_eq!(req.path, "/v1/mobile/devices", "mobile.listDevices path");
        assert_eq!(req.body, None, "mobile.listDevices body");
    }
    client.mobile().register_device(serde_json::json!({"token":"__a0_token__","provider":"__a0_provider__","platform":"__a0_platform__","app":"__a0_app__","pushEnabled":"__a0_pushEnabled__","deviceId":"__a0_deviceId__","locale":"__a0_locale__","appVersion":"__a0_appVersion__","deviceModel":"__a0_deviceModel__","osVersion":"__a0_osVersion__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "mobile.registerDevice method");
        assert_eq!(req.path, "/v1/mobile/devices", "mobile.registerDevice path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"token":"__a0_token__","provider":"__a0_provider__","platform":"__a0_platform__","app":"__a0_app__","pushEnabled":"__a0_pushEnabled__","deviceId":"__a0_deviceId__","locale":"__a0_locale__","appVersion":"__a0_appVersion__","deviceModel":"__a0_deviceModel__","osVersion":"__a0_osVersion__"})
            ),
            "mobile.registerDevice body"
        );
    }
    client
        .mobile()
        .unregister_device(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "mobile.unregisterDevice method");
        assert_eq!(
            req.path, "/v1/mobile/devices/unregister",
            "mobile.unregisterDevice path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"token":"__a0__"})),
            "mobile.unregisterDevice body"
        );
    }
    client.notifications().get_agent_settings().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "notifications.getAgentSettings method");
        assert_eq!(
            req.path, "/v1/notifications/settings/agents",
            "notifications.getAgentSettings path"
        );
        assert_eq!(req.body, None, "notifications.getAgentSettings body");
    }
    client
        .notifications()
        .get_dismissed_push_keys()
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "GET",
            "notifications.getDismissedPushKeys method"
        );
        assert_eq!(
            req.path, "/v1/notifications/dismissed-push-keys",
            "notifications.getDismissedPushKeys path"
        );
        assert_eq!(req.body, None, "notifications.getDismissedPushKeys body");
    }
    client.notifications().get_settings().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "notifications.getSettings method");
        assert_eq!(
            req.path, "/v1/notifications/settings",
            "notifications.getSettings path"
        );
        assert_eq!(req.body, None, "notifications.getSettings body");
    }
    client.notifications().get_unread().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "notifications.getUnread method");
        assert_eq!(
            req.path, "/v1/notifications?unread",
            "notifications.getUnread path"
        );
        assert_eq!(req.body, None, "notifications.getUnread body");
    }
    client
        .notifications()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "notifications.list method");
        assert_eq!(
            req.path, "/v1/notifications?page=__a0__",
            "notifications.list path"
        );
        assert_eq!(req.body, None, "notifications.list body");
    }
    client
        .notifications()
        .toggle_agent(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "notifications.toggleAgent method");
        assert_eq!(
            req.path, "/v1/notifications/settings/agents",
            "notifications.toggleAgent path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__"})),
            "notifications.toggleAgent body"
        );
    }
    client
        .notifications()
        .update_settings(
            serde_json::json!("__a0__"),
            serde_json::json!({"uuid":"__a1_uuid__","name":"__a1_name__","avatar":"__a1_avatar__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "notifications.updateSettings method");
        assert_eq!(
            req.path, "/v1/notifications/settings",
            "notifications.updateSettings path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"ntype":"__a0__","nchannel":{"uuid":"__a1_uuid__","name":"__a1_name__","avatar":"__a1_avatar__"}})
            ),
            "notifications.updateSettings body"
        );
    }
    client
        .office()
        .get_snapshot(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "office.getSnapshot method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/office",
            "office.getSnapshot path"
        );
        assert_eq!(req.body, None, "office.getSnapshot body");
    }
    client
        .orders()
        .approve(
            serde_json::json!("__a0__"),
            Some(serde_json::json!(["__a1__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.approve method");
        assert_eq!(req.path, "/v1/orders/__a0__/approve", "orders.approve path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"items":[["__a1__"]]})),
            "orders.approve body"
        );
    }
    client
        .orders()
        .cancel(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.cancel method");
        assert_eq!(req.path, "/v1/orders/__a0__/cancel", "orders.cancel path");
        assert_eq!(req.body, Some(serde_json::json!({})), "orders.cancel body");
    }
    client
        .orders()
        .convert_to_order(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "orders.convertToOrder method");
        assert_eq!(req.path, "/v1/orders/__a0__", "orders.convertToOrder path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"type":"order"})),
            "orders.convertToOrder body"
        );
    }
    client.orders().create(serde_json::json!({"contactId":"__a0_contactId__","invoiceContactId":"__a0_invoiceContactId__","notes":"__a0_notes__","team":"__a0_team__","fresh":"__a0_fresh__","source":"__a0_source__","context":"__a0_context__","linkVariationId":"__a0_linkVariationId__","priceMode":"__a0_priceMode__","type":"__a0_type__","sendConfirmation":"__a0_sendConfirmation__","invoiceDate":"__a0_invoiceDate__","serviceDate":"__a0_serviceDate__","items":"__a0_items__","id":"__a0_id__","quantity":"__a0_quantity__","name":"__a0_name__","unitPrice":"__a0_unitPrice__","taxClassId":"__a0_taxClassId__","configuration":"__a0_configuration__","fulfillmentMethod":"__a0_fulfillmentMethod__","snapshotId":"__a0_snapshotId__","snapshotAccessToken":"__a0_snapshotAccessToken__","billingAddressId":"__a0_billingAddressId__","shippingAddressId":"__a0_shippingAddressId__","billingAddress":"__a0_billingAddress__","shippingAddress":"__a0_shippingAddress__","shippingRateId":"__a0_shippingRateId__","fulfillmentLocationId":"__a0_fulfillmentLocationId__","idempotencyKey":"__a0_idempotencyKey__","guest":"__a0_guest__","email":"__a0_email__","phone":"__a0_phone__","scheduledAt":"__a0_scheduledAt__","serviceSlug":"__a0_serviceSlug__","couponCode":"__a0_couponCode__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.create method");
        assert_eq!(req.path, "/v1/orders", "orders.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactId":"__a0_contactId__","invoiceContactId":"__a0_invoiceContactId__","notes":"__a0_notes__","team":"__a0_team__","fresh":"__a0_fresh__","source":"__a0_source__","context":"__a0_context__","linkVariationId":"__a0_linkVariationId__","priceMode":"__a0_priceMode__","type":"__a0_type__","sendConfirmation":"__a0_sendConfirmation__","invoiceDate":"__a0_invoiceDate__","serviceDate":"__a0_serviceDate__","items":"__a0_items__","id":"__a0_id__","quantity":"__a0_quantity__","name":"__a0_name__","unitPrice":"__a0_unitPrice__","taxClassId":"__a0_taxClassId__","configuration":"__a0_configuration__","fulfillmentMethod":"__a0_fulfillmentMethod__","snapshotId":"__a0_snapshotId__","snapshotAccessToken":"__a0_snapshotAccessToken__","billingAddressId":"__a0_billingAddressId__","shippingAddressId":"__a0_shippingAddressId__","billingAddress":"__a0_billingAddress__","shippingAddress":"__a0_shippingAddress__","shippingRateId":"__a0_shippingRateId__","fulfillmentLocationId":"__a0_fulfillmentLocationId__","idempotencyKey":"__a0_idempotencyKey__","guest":"__a0_guest__","email":"__a0_email__","phone":"__a0_phone__","scheduledAt":"__a0_scheduledAt__","serviceSlug":"__a0_serviceSlug__","couponCode":"__a0_couponCode__"})
            ),
            "orders.create body"
        );
    }
    client
        .orders()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "orders.delete method");
        assert_eq!(req.path, "/v1/orders/__a0__", "orders.delete path");
        assert_eq!(req.body, None, "orders.delete body");
    }
    client
        .orders()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "orders.get method");
        assert_eq!(req.path, "/v1/orders/__a0__", "orders.get path");
        assert_eq!(req.body, None, "orders.get body");
    }
    client
        .orders()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "orders.list method");
        assert_eq!(
            req.path,
            "/v1/orders?scope=mine&page=1&perPage=10&search=function+search%28%29+%7B+%5Bnative+code%5D+%7D",
            "orders.list path"
        );
        assert_eq!(req.body, None, "orders.list body");
    }
    client
        .orders()
        .notify(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.notify method");
        assert_eq!(req.path, "/v1/orders/__a0__/notify", "orders.notify path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"type":"__a1__","agentId":"__a2__"})),
            "orders.notify body"
        );
    }
    client
        .orders()
        .pay(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
            Some(serde_json::json!("__a3__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.pay method");
        assert_eq!(req.path, "/v1/orders/__a0__/pay", "orders.pay path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"provider":"__a1__","expectedRevision":"__a3__"})),
            "orders.pay body"
        );
    }
    client
        .orders()
        .preview_approval(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.previewApproval method");
        assert_eq!(
            req.path, "/v1/orders/__a0__/approval-preview",
            "orders.previewApproval path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"items":[["__a1__"]]})),
            "orders.previewApproval body"
        );
    }
    client
        .orders()
        .reorder(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "orders.reorder method");
        assert_eq!(req.path, "/v1/orders/__a0__/reorder", "orders.reorder path");
        assert_eq!(req.body, Some(serde_json::json!({})), "orders.reorder body");
    }
}

#[tokio::test]
async fn request_conformance_21() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.orders().update(serde_json::json!("__a0__"), serde_json::json!({"status":"__a1_status__","date":"__a1_date__","serviceDate":"__a1_serviceDate__","type":"__a1_type__","invoiceContactId":"__a1_invoiceContactId__","priceMode":"__a1_priceMode__","cancelReason":"__a1_cancelReason__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "orders.update method");
        assert_eq!(req.path, "/v1/orders/__a0__", "orders.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"status":"__a1_status__","date":"__a1_date__","serviceDate":"__a1_serviceDate__","type":"__a1_type__","invoiceContactId":"__a1_invoiceContactId__","priceMode":"__a1_priceMode__","cancelReason":"__a1_cancelReason__"})
            ),
            "orders.update body"
        );
    }
    client
        .orders()
        .update_items(
            serde_json::json!("__a0__"),
            serde_json::json!(["__a1__"]),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "orders.updateItems method");
        assert_eq!(
            req.path, "/v1/orders/__a0__/items",
            "orders.updateItems path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"items":[["__a1__"]]})),
            "orders.updateItems body"
        );
    }
    client
        .persona()
        .dismiss(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "persona.dismiss method");
        assert_eq!(req.path, "/v1/persona/dismiss", "persona.dismiss path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"questionKey":"__a0__"})),
            "persona.dismiss body"
        );
    }
    client
        .persona()
        .record_answer(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "persona.recordAnswer method");
        assert_eq!(req.path, "/v1/persona/answer", "persona.recordAnswer path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"questionKey":"__a0__","answer":[["__a1__"]]})),
            "persona.recordAnswer body"
        );
    }
    client.places().create(serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","name":"__a0_name__","tagline":"__a0_tagline__","description":"__a0_description__","lat":"__a0_lat__","lng":"__a0_lng__","altitudeM":"__a0_altitudeM__","address":"__a0_address__","postalCode":"__a0_postalCode__","city":"__a0_city__","country":"__a0_country__","timezone":"__a0_timezone__","category":"__a0_category__","tags":"__a0_tags__","website":"__a0_website__","phone":"__a0_phone__","openingHours":"__a0_openingHours__","meta":"__a0_meta__","active":"__a0_active__","bookable":"__a0_bookable__","currency":"__a0_currency__","public":"__a0_public__","publishedAt":"__a0_publishedAt__","cover":"__a0_cover__","gallery":"__a0_gallery__","audio":"__a0_audio__","models":"__a0_models__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "places.create method");
        assert_eq!(req.path, "/v1/places", "places.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","name":"__a0_name__","tagline":"__a0_tagline__","description":"__a0_description__","lat":"__a0_lat__","lng":"__a0_lng__","altitudeM":"__a0_altitudeM__","address":"__a0_address__","postalCode":"__a0_postalCode__","city":"__a0_city__","country":"__a0_country__","timezone":"__a0_timezone__","category":"__a0_category__","tags":"__a0_tags__","website":"__a0_website__","phone":"__a0_phone__","openingHours":"__a0_openingHours__","meta":"__a0_meta__","active":"__a0_active__","bookable":"__a0_bookable__","currency":"__a0_currency__","public":"__a0_public__","publishedAt":"__a0_publishedAt__","cover":"__a0_cover__","gallery":"__a0_gallery__","audio":"__a0_audio__","models":"__a0_models__"})
            ),
            "places.create body"
        );
    }
    client
        .places()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "places.delete method");
        assert_eq!(req.path, "/v1/places/__a0__", "places.delete path");
        assert_eq!(req.body, None, "places.delete body");
    }
    client.places().discover(Some(serde_json::json!({"city":"__a0_city__","category":"__a0_category__","cuisine":"__a0_cuisine__","tag":"__a0_tag__","search":"__a0_search__","limit":"__a0_limit__","page":"__a0_page__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "places.discover method");
        assert_eq!(
            req.path,
            "/v1/discover/places?city=__a0_city__&category=__a0_category__&cuisine=__a0_cuisine__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            "places.discover path"
        );
        assert_eq!(req.body, None, "places.discover body");
    }
    client
        .places()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"team":"__a1_team__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "places.get method");
        assert_eq!(
            req.path, "/v1/places/__a0__?team=__a1_team__",
            "places.get path"
        );
        assert_eq!(req.body, None, "places.get body");
    }
    client.places().import(serde_json::json!({"team":"__a0_team__","provider":"__a0_provider__","sourceId":"__a0_sourceId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "places.import method");
        assert_eq!(req.path, "/v1/places/import", "places.import path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","provider":"__a0_provider__","sourceId":"__a0_sourceId__"})
            ),
            "places.import body"
        );
    }
    client.places().list(Some(serde_json::json!({"team":"__a0_team__","city":"__a0_city__","tag":"__a0_tag__","search":"__a0_search__","limit":"__a0_limit__","page":"__a0_page__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "places.list method");
        assert_eq!(
            req.path,
            "/v1/places?team=__a0_team__&city=__a0_city__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            "places.list path"
        );
        assert_eq!(req.body, None, "places.list body");
    }
    client.places().providers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "places.providers method");
        assert_eq!(req.path, "/v1/places/providers", "places.providers path");
        assert_eq!(req.body, None, "places.providers body");
    }
    client.places().search(serde_json::json!({"team":"__a0_team__","provider":"__a0_provider__","query":"__a0_query__","language":"__a0_language__","region":"__a0_region__","limit":"__a0_limit__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "places.search method");
        assert_eq!(
            req.path,
            "/v1/places/search?team=__a0_team__&provider=__a0_provider__&query=__a0_query__&language=__a0_language__&region=__a0_region__&limit=__a0_limit__",
            "places.search path"
        );
        assert_eq!(req.body, None, "places.search body");
    }
    client.places().update(serde_json::json!("__a0__"), serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "places.update method");
        assert_eq!(req.path, "/v1/places/__a0__", "places.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})
            ),
            "places.update body"
        );
    }
    client
        .private_warps()
        .clear_execution(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "privateWarps.clearExecution method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/executions/__a1__",
            "privateWarps.clearExecution path"
        );
        assert_eq!(req.body, None, "privateWarps.clearExecution body");
    }
    client
        .private_warps()
        .clear_executions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "privateWarps.clearExecutions method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/executions",
            "privateWarps.clearExecutions path"
        );
        assert_eq!(req.body, None, "privateWarps.clearExecutions body");
    }
    client.private_warps().create(serde_json::json!({"brand":"__a0_brand__","definition":"__a0_definition__","title":"__a0_title__","description":"__a0_description__","extras":"__a0_extras__","notify":"__a0_notify__","public":"__a0_public__","form":"__a0_form__","store":"__a0_store__","agent":"__a0_agent__","optIn":"__a0_optIn__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.create method");
        assert_eq!(req.path, "/v1/warps", "privateWarps.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"brand":"__a0_brand__","definition":"__a0_definition__","title":"__a0_title__","description":"__a0_description__","extras":"__a0_extras__","notify":"__a0_notify__","public":"__a0_public__","form":"__a0_form__","store":"__a0_store__","agent":"__a0_agent__","optIn":"__a0_optIn__"})
            ),
            "privateWarps.create body"
        );
    }
    client.private_warps().create_brand_warp(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"name":"__a2_name__","title":"__a2_title__","description":"__a2_description__","definition":"__a2_definition__","extras":"__a2_extras__","agent":"__a2_agent__","form":"__a2_form__","store":"__a2_store__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.createBrandWarp method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__/warps",
            "privateWarps.createBrandWarp path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a2_name__","title":"__a2_title__","description":"__a2_description__","definition":"__a2_definition__","extras":"__a2_extras__","agent":"__a2_agent__","form":"__a2_form__","store":"__a2_store__"})
            ),
            "privateWarps.createBrandWarp body"
        );
    }
    client.private_warps().create_team_brand(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","description":"__a1_description__","public":"__a1_public__","source":"__a1_source__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.createTeamBrand method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands",
            "privateWarps.createTeamBrand path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","description":"__a1_description__","public":"__a1_public__","source":"__a1_source__"})
            ),
            "privateWarps.createTeamBrand body"
        );
    }
    client
        .private_warps()
        .delete_brand_warp(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "privateWarps.deleteBrandWarp method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__/warps/__a2__",
            "privateWarps.deleteBrandWarp path"
        );
        assert_eq!(req.body, None, "privateWarps.deleteBrandWarp body");
    }
    client
        .private_warps()
        .delete_team_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "privateWarps.deleteTeamBrand method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__",
            "privateWarps.deleteTeamBrand path"
        );
        assert_eq!(req.body, None, "privateWarps.deleteTeamBrand body");
    }
    client
        .private_warps()
        .destroy(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "privateWarps.destroy method");
        assert_eq!(req.path, "/v1/warps/__a0__", "privateWarps.destroy path");
        assert_eq!(req.body, None, "privateWarps.destroy body");
    }
    client
        .private_warps()
        .ensure_link(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.ensureLink method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/link",
            "privateWarps.ensureLink path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "privateWarps.ensureLink body"
        );
    }
    client.private_warps().execute(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]), Some(serde_json::json!("__a2__")), Some(serde_json::json!({"locale":"__a3_locale__","sourceUrl":"__a3_sourceUrl__","ipAddress":"__a3_ipAddress__","userAgent":"__a3_userAgent__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.execute method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/execute",
            "privateWarps.execute path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"inputs":[["__a1__"]],"room":"__a2__","context":{"locale":"__a3_locale__","sourceUrl":"__a3_sourceUrl__","ipAddress":"__a3_ipAddress__","userAgent":"__a3_userAgent__"}})
            ),
            "privateWarps.execute body"
        );
    }
    client
        .private_warps()
        .executions(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.executions method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/executions?page=__a1__&perPage=__a2__",
            "privateWarps.executions path"
        );
        assert_eq!(req.body, None, "privateWarps.executions body");
    }
    client
        .private_warps()
        .fetch_source_schema_from_url(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "privateWarps.fetchSourceSchemaFromUrl method"
        );
        assert_eq!(
            req.path, "/v1/schema/fetch-url",
            "privateWarps.fetchSourceSchemaFromUrl path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"url":"__a0__"})),
            "privateWarps.fetchSourceSchemaFromUrl body"
        );
    }
}

#[tokio::test]
async fn request_conformance_22() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .private_warps()
        .get_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.getBrand method");
        assert_eq!(
            req.path, "/v1/brands/__a0__?with=warps,external&locale=__a1__",
            "privateWarps.getBrand path"
        );
        assert_eq!(req.body, None, "privateWarps.getBrand body");
    }
    client
        .private_warps()
        .get_team_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.getTeamBrand method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__?with=warps,external",
            "privateWarps.getTeamBrand path"
        );
        assert_eq!(req.body, None, "privateWarps.getTeamBrand body");
    }
    client
        .private_warps()
        .install(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.install method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/install",
            "privateWarps.install path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "privateWarps.install body"
        );
    }
    client
        .private_warps()
        .join_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.joinBrand method");
        assert_eq!(req.path, "/v1/brands/join", "privateWarps.joinBrand path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"invite_code":"__a0__","team_slug":"__a1__"})),
            "privateWarps.joinBrand body"
        );
    }
    client.private_warps().list(Some(serde_json::json!({"brand":"__a0_brand__","creator":"__a0_creator__","primaryAddress":"__a0_primaryAddress__","status":"__a0_status__","form":"__a0_form__","store":"__a0_store__","page":"__a0_page__","perPage":"__a0_perPage__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.list method");
        assert_eq!(
            req.path,
            "/v1/warps?brand=__a0_brand__&creator=__a0_creator__&primaryAddress=__a0_primaryAddress__&status=__a0_status__&form=1&store=1&page=__a0_page__&perPage=__a0_perPage__",
            "privateWarps.list path"
        );
        assert_eq!(req.body, None, "privateWarps.list body");
    }
    client
        .private_warps()
        .list_brands(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"chain":"__a1_chain__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.listBrands method");
        assert_eq!(
            req.path, "/v1/brands?locale=__a0__&chain=__a1_chain__",
            "privateWarps.listBrands path"
        );
        assert_eq!(req.body, None, "privateWarps.listBrands body");
    }
    client
        .private_warps()
        .list_popular_brands(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.listPopularBrands method");
        assert_eq!(
            req.path, "/v1/brands/popular?locale=__a0__",
            "privateWarps.listPopularBrands path"
        );
        assert_eq!(req.body, None, "privateWarps.listPopularBrands body");
    }
    client
        .private_warps()
        .list_team_brands(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.listTeamBrands method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands",
            "privateWarps.listTeamBrands path"
        );
        assert_eq!(req.body, None, "privateWarps.listTeamBrands body");
    }
    client
        .private_warps()
        .lookup_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.lookupBrand method");
        assert_eq!(
            req.path, "/v1/brands/lookup?hash=__a0__&locale=__a1__",
            "privateWarps.lookupBrand path"
        );
        assert_eq!(req.body, None, "privateWarps.lookupBrand body");
    }
    client
        .private_warps()
        .preview_brand_invite(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.previewBrandInvite method");
        assert_eq!(
            req.path, "/v1/brands/preview?code=__a0__",
            "privateWarps.previewBrandInvite path"
        );
        assert_eq!(req.body, None, "privateWarps.previewBrandInvite body");
    }
    client
        .private_warps()
        .regenerate_brand_invite(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "privateWarps.regenerateBrandInvite method"
        );
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__/regenerate-invite",
            "privateWarps.regenerateBrandInvite path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "privateWarps.regenerateBrandInvite body"
        );
    }
    client
        .private_warps()
        .results(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.results method");
        assert_eq!(
            req.path, "/v1/warps/__a0__/results",
            "privateWarps.results path"
        );
        assert_eq!(req.body, None, "privateWarps.results body");
    }
    client
        .private_warps()
        .show(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "privateWarps.show method");
        assert_eq!(req.path, "/v1/warps/__a0__", "privateWarps.show path");
        assert_eq!(req.body, None, "privateWarps.show body");
    }
    client
        .private_warps()
        .sync(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "privateWarps.sync method");
        assert_eq!(req.path, "/v1/warps/sync/alias", "privateWarps.sync path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"tx":"__a0__"})),
            "privateWarps.sync body"
        );
    }
    client.private_warps().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","title":"__a1_title__","description":"__a1_description__","definition":"__a1_definition__","extras":"__a1_extras__","notify":"__a1_notify__","form":"__a1_form__","store":"__a1_store__","agent":"__a1_agent__","public":"__a1_public__","optIn":"__a1_optIn__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "privateWarps.update method");
        assert_eq!(req.path, "/v1/warps/__a0__", "privateWarps.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","title":"__a1_title__","description":"__a1_description__","definition":"__a1_definition__","extras":"__a1_extras__","notify":"__a1_notify__","form":"__a1_form__","store":"__a1_store__","agent":"__a1_agent__","public":"__a1_public__","optIn":"__a1_optIn__"})
            ),
            "privateWarps.update body"
        );
    }
    client.private_warps().update_brand_warp(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), serde_json::json!({"name":"__a3_name__","definition":"__a3_definition__","extras":"__a3_extras__","agent":"__a3_agent__","form":"__a3_form__","store":"__a3_store__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "privateWarps.updateBrandWarp method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__/warps/__a2__",
            "privateWarps.updateBrandWarp path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a3_name__","definition":"__a3_definition__","extras":"__a3_extras__","agent":"__a3_agent__","form":"__a3_form__","store":"__a3_store__"})
            ),
            "privateWarps.updateBrandWarp body"
        );
    }
    client.private_warps().update_team_brand(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"name":"__a2_name__","description":"__a2_description__","public":"__a2_public__","logo":"__a2_logo__","source":"__a2_source__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "privateWarps.updateTeamBrand method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/brands/__a1__",
            "privateWarps.updateTeamBrand path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a2_name__","description":"__a2_description__","public":"__a2_public__","logo":"__a2_logo__","source":"__a2_source__"})
            ),
            "privateWarps.updateTeamBrand body"
        );
    }
    client
        .products()
        .categories(Some(serde_json::json!({"team":"__a0_team__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.categories method");
        assert_eq!(
            req.path, "/v1/products/categories?team=__a0_team__",
            "products.categories path"
        );
        assert_eq!(req.body, None, "products.categories body");
    }
    client.products().create(serde_json::json!({"name":"__a0_name__","price":"__a0_price__","priceDisplay":"__a0_priceDisplay__","unit":"__a0_unit__","tags":"__a0_tags__","description":"__a0_description__","virtual":"__a0_virtual__","public":"__a0_public__","taxClassId":"__a0_taxClassId__","stock":"__a0_stock__","meta":"__a0_meta__","perishable":"__a0_perishable__"}), Some(serde_json::json!("__a1__"))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "products.create method");
        assert_eq!(req.path, "/v1/products?team=__a1__", "products.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0_name__","price":"__a0_price__","priceDisplay":"__a0_priceDisplay__","unit":"__a0_unit__","tags":"__a0_tags__","description":"__a0_description__","virtual":"__a0_virtual__","public":"__a0_public__","taxClassId":"__a0_taxClassId__","stock":"__a0_stock__","meta":"__a0_meta__","perishable":"__a0_perishable__"})
            ),
            "products.create body"
        );
    }
    client
        .products()
        .create_relation(
            serde_json::json!("__a0__"),
            serde_json::json!({"relatedProductId":"__a1_relatedProductId__","type":"__a1_type__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "products.createRelation method");
        assert_eq!(
            req.path, "/v1/products/__a0__/relations",
            "products.createRelation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"relatedProductId":"__a1_relatedProductId__","type":"__a1_type__"})
            ),
            "products.createRelation body"
        );
    }
    client.products().create_variation(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","sku":"__a1_sku__","barcode":"__a1_barcode__","price":"__a1_price__","type":"__a1_type__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "products.createVariation method");
        assert_eq!(
            req.path, "/v1/products/__a0__/variations",
            "products.createVariation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","sku":"__a1_sku__","barcode":"__a1_barcode__","price":"__a1_price__","type":"__a1_type__"})
            ),
            "products.createVariation body"
        );
    }
    client
        .products()
        .create_variation_external_reference(
            serde_json::json!("__a0__"),
            serde_json::json!({"source":"__a1_source__","externalId":"__a1_externalId__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "POST",
            "products.createVariationExternalReference method"
        );
        assert_eq!(
            req.path, "/v1/products/variations/__a0__/external-references",
            "products.createVariationExternalReference path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"source":"__a1_source__","externalId":"__a1_externalId__"})),
            "products.createVariationExternalReference body"
        );
    }
    client
        .products()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "products.delete method");
        assert_eq!(req.path, "/v1/products/__a0__", "products.delete path");
        assert_eq!(req.body, None, "products.delete body");
    }
    client
        .products()
        .delete_relation(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "products.deleteRelation method");
        assert_eq!(
            req.path, "/v1/products/__a0__/relations?relatedProductId=__a1__",
            "products.deleteRelation path"
        );
        assert_eq!(req.body, None, "products.deleteRelation body");
    }
    client
        .products()
        .delete_variation(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "products.deleteVariation method");
        assert_eq!(
            req.path, "/v1/products/variations/__a0__",
            "products.deleteVariation path"
        );
        assert_eq!(req.body, None, "products.deleteVariation body");
    }
}

#[tokio::test]
async fn request_conformance_23() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .products()
        .delete_variation_external_reference(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "DELETE",
            "products.deleteVariationExternalReference method"
        );
        assert_eq!(
            req.path, "/v1/products/variations/__a0__/external-references/__a1__",
            "products.deleteVariationExternalReference path"
        );
        assert_eq!(
            req.body, None,
            "products.deleteVariationExternalReference body"
        );
    }
    client
        .products()
        .facets(Some(serde_json::json!({"team":"__a0_team__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.facets method");
        assert_eq!(
            req.path, "/v1/products/facets?team=__a0_team__",
            "products.facets path"
        );
        assert_eq!(req.body, None, "products.facets body");
    }
    client
        .products()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.get method");
        assert_eq!(req.path, "/v1/products/__a0__", "products.get path");
        assert_eq!(req.body, None, "products.get body");
    }
    client
        .products()
        .get_variation(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.getVariation method");
        assert_eq!(
            req.path, "/v1/products/variations/__a0__",
            "products.getVariation path"
        );
        assert_eq!(req.body, None, "products.getVariation body");
    }
    client.products().list(Some(serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.list method");
        assert_eq!(
            req.path,
            "/v1/products?team=__a0_team__&page=__a0_page__&perPage=__a0_perPage__&search=__a0_search__",
            "products.list path"
        );
        assert_eq!(req.body, None, "products.list body");
    }
    client.products().list_all(Some(serde_json::json!({"id":"__a0_id__","name":"__a0_name__","slug":"__a0_slug__","email":"__a0_email__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","type":"__a0_type__","status":"__a0_status__","from":"__a0_from__","to":"__a0_to__","date":"__a0_date__","limit":"__a0_limit__","team":"__a0_team__","userId":"__a0_userId__","agentId":"__a0_agentId__","value":"__a0_value__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.listAll method");
        assert_eq!(
            req.path, "/v1/products?team=__a0_team__&all=1&search=__a0_search__",
            "products.listAll path"
        );
        assert_eq!(req.body, None, "products.listAll body");
    }
    client
        .products()
        .list_variation_external_references(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "GET",
            "products.listVariationExternalReferences method"
        );
        assert_eq!(
            req.path, "/v1/products/variations/__a0__/external-references",
            "products.listVariationExternalReferences path"
        );
        assert_eq!(
            req.body, None,
            "products.listVariationExternalReferences body"
        );
    }
    client.products().lookup_variation(serde_json::json!({"barcode":"__a0_barcode__","source":"__a0_source__","externalId":"__a0_externalId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "products.lookupVariation method");
        assert_eq!(
            req.path,
            "/v1/products/variations/lookup?barcode=__a0_barcode__&source=__a0_source__&externalId=__a0_externalId__",
            "products.lookupVariation path"
        );
        assert_eq!(req.body, None, "products.lookupVariation body");
    }
    client
        .products()
        .sort_variations(serde_json::json!(["__a0__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "products.sortVariations method");
        assert_eq!(
            req.path, "/v1/products/variations/sort",
            "products.sortVariations path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"ids":[["__a0__"]]})),
            "products.sortVariations body"
        );
    }
    client.products().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","priceDisplay":"__a1_priceDisplay__","unit":"__a1_unit__","tags":"__a1_tags__","description":"__a1_description__","settings":"__a1_settings__","meta":"__a1_meta__","perishable":"__a1_perishable__","active":"__a1_active__","public":"__a1_public__","virtual":"__a1_virtual__","taxClassId":"__a1_taxClassId__","media":"__a1_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "products.update method");
        assert_eq!(req.path, "/v1/products/__a0__", "products.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","priceDisplay":"__a1_priceDisplay__","unit":"__a1_unit__","tags":"__a1_tags__","description":"__a1_description__","settings":"__a1_settings__","meta":"__a1_meta__","perishable":"__a1_perishable__","active":"__a1_active__","public":"__a1_public__","virtual":"__a1_virtual__","taxClassId":"__a1_taxClassId__","media":"__a1_media__"})
            ),
            "products.update body"
        );
    }
    client.products().update_variation(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","barcode":"__a1_barcode__","price":"__a1_price__","active":"__a1_active__","hidden":"__a1_hidden__","type":"__a1_type__","settings":"__a1_settings__","media":"__a1_media__","preview":"__a1_preview__","stock":"__a1_stock__","batchTracked":"__a1_batchTracked__","weight":"__a1_weight__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "products.updateVariation method");
        assert_eq!(
            req.path, "/v1/products/variations/__a0__",
            "products.updateVariation path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","barcode":"__a1_barcode__","price":"__a1_price__","active":"__a1_active__","hidden":"__a1_hidden__","type":"__a1_type__","settings":"__a1_settings__","media":"__a1_media__","preview":"__a1_preview__","stock":"__a1_stock__","batchTracked":"__a1_batchTracked__","weight":"__a1_weight__"})
            ),
            "products.updateVariation body"
        );
    }
    client
        .products()
        .update_variation_external_reference(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!({"source":"__a2_source__","externalId":"__a2_externalId__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(
            req.method, "PUT",
            "products.updateVariationExternalReference method"
        );
        assert_eq!(
            req.path, "/v1/products/variations/__a0__/external-references/__a1__",
            "products.updateVariationExternalReference path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"source":"__a2_source__","externalId":"__a2_externalId__"})),
            "products.updateVariationExternalReference body"
        );
    }
    client
        .products()
        .update_volume_prices(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "products.updateVolumePrices method");
        assert_eq!(
            req.path, "/v1/products/__a0__/volume-prices",
            "products.updateVolumePrices path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"prices":[["__a1__"]]})),
            "products.updateVolumePrices body"
        );
    }
    client.projects().assist(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"draft":"__a2_draft__","intent":"__a2_intent__","projectId":"__a2_projectId__","selectedSkills":"__a2_selectedSkills__","outputPreset":"__a2_outputPreset__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "projects.assist method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/assist",
            "projects.assist path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"draft":"__a2_draft__","intent":"__a2_intent__","projectId":"__a2_projectId__","selectedSkills":"__a2_selectedSkills__","outputPreset":"__a2_outputPreset__","agentId":"__a1__"})
            ),
            "projects.assist body"
        );
    }
    client
        .projects()
        .delete(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "projects.delete method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/__a1__",
            "projects.delete path"
        );
        assert_eq!(req.body, None, "projects.delete body");
    }
    client
        .projects()
        .export_project(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "projects.exportProject method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/__a2__/export",
            "projects.exportProject path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agentId":"__a1__"})),
            "projects.exportProject body"
        );
    }
    client
        .projects()
        .get(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "projects.get method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/__a1__",
            "projects.get path"
        );
        assert_eq!(req.body, None, "projects.get body");
    }
    client
        .projects()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "projects.list method");
        assert_eq!(req.path, "/v1/teams/__a0__/projects", "projects.list path");
        assert_eq!(req.body, None, "projects.list body");
    }
    client.projects().orchestrate(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"message":"__a2_message__","projectId":"__a2_projectId__","history":"__a2_history__","selectedSkills":"__a2_selectedSkills__","elementIds":"__a2_elementIds__","outputPreset":"__a2_outputPreset__","outputType":"__a2_outputType__","sourceUrl":"__a2_sourceUrl__","nsfw":"__a2_nsfw__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "projects.orchestrate method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/studio",
            "projects.orchestrate path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"message":"__a2_message__","projectId":"__a2_projectId__","history":"__a2_history__","selectedSkills":"__a2_selectedSkills__","elementIds":"__a2_elementIds__","outputPreset":"__a2_outputPreset__","outputType":"__a2_outputType__","sourceUrl":"__a2_sourceUrl__","nsfw":"__a2_nsfw__","agentId":"__a1__"})
            ),
            "projects.orchestrate body"
        );
    }
    client
        .projects()
        .produce(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "projects.produce method");
        assert_eq!(
            req.path, "/v1/studio/projects/__a2__/produce",
            "projects.produce path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agentId":"__a1__","team":"__a0__"})),
            "projects.produce body"
        );
    }
    client
        .projects()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!({"script":"__a3_script__","outputAssets":"__a3_outputAssets__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "projects.update method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/projects/__a2__",
            "projects.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"script":"__a3_script__","outputAssets":"__a3_outputAssets__","agentId":"__a1__"})
            ),
            "projects.update body"
        );
    }
    client.proposals().add_item(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","description":"__a1_description__","required":"__a1_required__","quantity":"__a1_quantity__","minimumTermDays":"__a1_minimumTermDays__","choiceGroup":"__a1_choiceGroup__","position":"__a1_position__","price":"__a1_price__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.addItem method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/items",
            "proposals.addItem path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","description":"__a1_description__","required":"__a1_required__","quantity":"__a1_quantity__","minimumTermDays":"__a1_minimumTermDays__","choiceGroup":"__a1_choiceGroup__","position":"__a1_position__","price":"__a1_price__"})
            ),
            "proposals.addItem body"
        );
    }
    client
        .proposals()
        .analytics(Some(serde_json::json!({"range":"__a0_range__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "proposals.analytics method");
        assert_eq!(
            req.path, "/v1/proposals/analytics?range=__a0_range__",
            "proposals.analytics path"
        );
        assert_eq!(req.body, None, "proposals.analytics body");
    }
    client
        .proposals()
        .archive(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.archive method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/archive",
            "proposals.archive path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "proposals.archive body"
        );
    }
    client
        .proposals()
        .confirm(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!(["__a2__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.confirm method");
        assert_eq!(
            req.path, "/v1/proposals/shared/__a0__/confirm",
            "proposals.confirm path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"itemIds":[["__a2__"]]})),
            "proposals.confirm body"
        );
    }
}

#[tokio::test]
async fn request_conformance_24() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.proposals().create(serde_json::json!({"contactId":"__a0_contactId__","couponId":"__a0_couponId__","priceMode":"__a0_priceMode__","title":"__a0_title__","objective":"__a0_objective__","intro":"__a0_intro__","nextStep":"__a0_nextStep__","agreements":"__a0_agreements__","password":"__a0_password__","validUntil":"__a0_validUntil__","send":"__a0_send__","items":"__a0_items__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.create method");
        assert_eq!(req.path, "/v1/proposals", "proposals.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"contactId":"__a0_contactId__","couponId":"__a0_couponId__","priceMode":"__a0_priceMode__","title":"__a0_title__","objective":"__a0_objective__","intro":"__a0_intro__","nextStep":"__a0_nextStep__","agreements":"__a0_agreements__","password":"__a0_password__","validUntil":"__a0_validUntil__","send":"__a0_send__","items":"__a0_items__"})
            ),
            "proposals.create body"
        );
    }
    client
        .proposals()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "proposals.delete method");
        assert_eq!(req.path, "/v1/proposals/__a0__", "proposals.delete path");
        assert_eq!(req.body, None, "proposals.delete body");
    }
    client
        .proposals()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "proposals.get method");
        assert_eq!(req.path, "/v1/proposals/__a0__", "proposals.get path");
        assert_eq!(req.body, None, "proposals.get body");
    }
    client
        .proposals()
        .get_shared(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "proposals.getShared method");
        assert_eq!(
            req.path, "/v1/proposals/shared/__a0__",
            "proposals.getShared path"
        );
        assert_eq!(req.body, None, "proposals.getShared body");
    }
    client.proposals().list(Some(serde_json::json!({"page":"__a0_page__","perPage":"__a0_perPage__","includeArchived":"__a0_includeArchived__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "proposals.list method");
        assert_eq!(
            req.path,
            "/v1/proposals?page=__a0_page__&perPage=__a0_perPage__&includeArchived=__a0_includeArchived__",
            "proposals.list path"
        );
        assert_eq!(req.body, None, "proposals.list body");
    }
    client
        .proposals()
        .pricing(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!(["__a2__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.pricing method");
        assert_eq!(
            req.path, "/v1/proposals/shared/__a0__/pricing",
            "proposals.pricing path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"itemIds":[["__a2__"]]})),
            "proposals.pricing body"
        );
    }
    client
        .proposals()
        .publish(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "proposals.publish method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/publish",
            "proposals.publish path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "proposals.publish body"
        );
    }
    client
        .proposals()
        .remove_item(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "proposals.removeItem method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/items/__a1__",
            "proposals.removeItem path"
        );
        assert_eq!(req.body, None, "proposals.removeItem body");
    }
    client
        .proposals()
        .set_items(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "proposals.setItems method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/items",
            "proposals.setItems path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"items":[["__a1__"]]})),
            "proposals.setItems body"
        );
    }
    client.proposals().stats().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "proposals.stats method");
        assert_eq!(req.path, "/v1/proposals/stats", "proposals.stats path");
        assert_eq!(req.body, None, "proposals.stats body");
    }
    client.proposals().update(serde_json::json!("__a0__"), serde_json::json!({"couponId":"__a1_couponId__","priceMode":"__a1_priceMode__","title":"__a1_title__","objective":"__a1_objective__","intro":"__a1_intro__","nextStep":"__a1_nextStep__","agreements":"__a1_agreements__","password":"__a1_password__","validUntil":"__a1_validUntil__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "proposals.update method");
        assert_eq!(req.path, "/v1/proposals/__a0__", "proposals.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"couponId":"__a1_couponId__","priceMode":"__a1_priceMode__","title":"__a1_title__","objective":"__a1_objective__","intro":"__a1_intro__","nextStep":"__a1_nextStep__","agreements":"__a1_agreements__","password":"__a1_password__","validUntil":"__a1_validUntil__"})
            ),
            "proposals.update body"
        );
    }
    client.proposals().update_item(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!({"id":"__a2_id__","name":"__a2_name__","slug":"__a2_slug__","email":"__a2_email__","page":"__a2_page__","perPage":"__a2_perPage__","search":"__a2_search__","type":"__a2_type__","status":"__a2_status__","from":"__a2_from__","to":"__a2_to__","date":"__a2_date__","limit":"__a2_limit__","team":"__a2_team__","userId":"__a2_userId__","agentId":"__a2_agentId__","value":"__a2_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "proposals.updateItem method");
        assert_eq!(
            req.path, "/v1/proposals/__a0__/items/__a1__",
            "proposals.updateItem path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a2_id__","name":"__a2_name__","slug":"__a2_slug__","email":"__a2_email__","page":"__a2_page__","perPage":"__a2_perPage__","search":"__a2_search__","type":"__a2_type__","status":"__a2_status__","from":"__a2_from__","to":"__a2_to__","date":"__a2_date__","limit":"__a2_limit__","team":"__a2_team__","userId":"__a2_userId__","agentId":"__a2_agentId__","value":"__a2_value__"})
            ),
            "proposals.updateItem body"
        );
    }
    client.reminders().add(serde_json::json!({"agentId":"__a0_agentId__","text":"__a0_text__","scheduledAt":"__a0_scheduledAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "reminders.add method");
        assert_eq!(
            req.path, "/v1/agents/__a0_agentId__/reminders",
            "reminders.add path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agentId":"__a0_agentId__","text":"__a0_text__","scheduledAt":"__a0_scheduledAt__"})
            ),
            "reminders.add body"
        );
    }
    client
        .reminders()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "reminders.delete method");
        assert_eq!(req.path, "/v1/reminders/__a0__", "reminders.delete path");
        assert_eq!(req.body, None, "reminders.delete body");
    }
    client.reminders().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "reminders.list method");
        assert_eq!(req.path, "/v1/reminders", "reminders.list path");
        assert_eq!(req.body, None, "reminders.list body");
    }
    client
        .rooms()
        .create(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
            Some(serde_json::json!("__a4__")),
            Some(serde_json::json!("__a5__")),
            Some(serde_json::json!({"__a6_value__":"__a6__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "rooms.create method");
        assert_eq!(req.path, "/v1/rooms", "rooms.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","name":"__a1__","description":"__a2__","public":"__a3__","kind":"__a4__","archivedAt":"__a5__","meta":{"__a6_value__":{"__a6_value__":"__a6__"}}})
            ),
            "rooms.create body"
        );
    }
    client
        .rooms()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "rooms.delete method");
        assert_eq!(req.path, "/v1/rooms/__a0__", "rooms.delete path");
        assert_eq!(req.body, None, "rooms.delete body");
    }
    client
        .rooms()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "rooms.get method");
        assert_eq!(req.path, "/v1/rooms/__a0__", "rooms.get path");
        assert_eq!(req.body, None, "rooms.get body");
    }
    client.rooms().list(Some(serde_json::json!({"team":"__a0_team__","agent":"__a0_agent__","integration":"__a0_integration__","includeArchived":"__a0_includeArchived__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "rooms.list method");
        assert_eq!(
            req.path,
            "/v1/rooms?team=__a0_team__&agent=__a0_agent__&integration=__a0_integration__&includeArchived=__a0_includeArchived__",
            "rooms.list path"
        );
        assert_eq!(req.body, None, "rooms.list body");
    }
    client
        .rooms()
        .messages(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"perPage":"__a1_perPage__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "rooms.messages method");
        assert_eq!(
            req.path, "/v1/rooms/__a0__/messages?perPage=__a1_perPage__",
            "rooms.messages path"
        );
        assert_eq!(req.body, None, "rooms.messages body");
    }
    client.rooms().update(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","description":"__a1_description__","public":"__a1_public__","kind":"__a1_kind__","archivedAt":"__a1_archivedAt__","active":"__a1_active__","meta":"__a1_meta__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "rooms.update method");
        assert_eq!(req.path, "/v1/rooms/__a0__", "rooms.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1_name__","description":"__a1_description__","public":"__a1_public__","kind":"__a1_kind__","archivedAt":"__a1_archivedAt__","active":"__a1_active__","meta":"__a1_meta__"})
            ),
            "rooms.update body"
        );
    }
    client.routes().create(serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","name":"__a0_name__","tagline":"__a0_tagline__","description":"__a0_description__","tags":"__a0_tags__","public":"__a0_public__","publishedAt":"__a0_publishedAt__","meta":"__a0_meta__","cover":"__a0_cover__","gallery":"__a0_gallery__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "routes.create method");
        assert_eq!(req.path, "/v1/routes", "routes.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0_team__","slug":"__a0_slug__","name":"__a0_name__","tagline":"__a0_tagline__","description":"__a0_description__","tags":"__a0_tags__","public":"__a0_public__","publishedAt":"__a0_publishedAt__","meta":"__a0_meta__","cover":"__a0_cover__","gallery":"__a0_gallery__"})
            ),
            "routes.create body"
        );
    }
    client
        .routes()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "routes.delete method");
        assert_eq!(req.path, "/v1/routes/__a0__", "routes.delete path");
        assert_eq!(req.body, None, "routes.delete body");
    }
    client
        .routes()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"team":"__a1_team__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "routes.get method");
        assert_eq!(
            req.path, "/v1/routes/__a0__?team=__a1_team__",
            "routes.get path"
        );
        assert_eq!(req.body, None, "routes.get body");
    }
    client.routes().list(Some(serde_json::json!({"team":"__a0_team__","city":"__a0_city__","tag":"__a0_tag__","search":"__a0_search__","limit":"__a0_limit__","page":"__a0_page__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "routes.list method");
        assert_eq!(
            req.path,
            "/v1/routes?team=__a0_team__&city=__a0_city__&tag=__a0_tag__&search=__a0_search__&limit=__a0_limit__&page=__a0_page__",
            "routes.list path"
        );
        assert_eq!(req.body, None, "routes.list body");
    }
}

#[tokio::test]
async fn request_conformance_25() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client.routes().update(serde_json::json!("__a0__"), serde_json::json!({"places":"__a1_places__","expectedUpdatedAt":"__a1_expectedUpdatedAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "routes.update method");
        assert_eq!(req.path, "/v1/routes/__a0__", "routes.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"places":"__a1_places__","expectedUpdatedAt":"__a1_expectedUpdatedAt__"})
            ),
            "routes.update body"
        );
    }
    client
        .secrets()
        .clear(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "secrets.clear method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/secrets/__a1__",
            "secrets.clear path"
        );
        assert_eq!(req.body, None, "secrets.clear body");
    }
    client
        .secrets()
        .get_status(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "secrets.getStatus method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/secrets/status?keys=%5B%22__a1__%22%5D",
            "secrets.getStatus path"
        );
        assert_eq!(req.body, None, "secrets.getStatus body");
    }
    client
        .secrets()
        .set(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "secrets.set method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/secrets/__a1__",
            "secrets.set path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"value":"__a2__"})),
            "secrets.set body"
        );
    }
    client
        .segments()
        .contacts(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"page":"__a1_page__","perPage":"__a1_perPage__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "segments.contacts method");
        assert_eq!(
            req.path, "/v1/segments/__a0__/contacts?page=__a1_page__&perPage=__a1_perPage__",
            "segments.contacts path"
        );
        assert_eq!(req.body, None, "segments.contacts body");
    }
    client
        .segments()
        .count(serde_json::json!({"conditions":"__a0_conditions__","channel":"__a0_channel__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "segments.count method");
        assert_eq!(req.path, "/v1/segments/count", "segments.count path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"conditions":"__a0_conditions__","channel":"__a0_channel__"})),
            "segments.count body"
        );
    }
    client
        .segments()
        .create(serde_json::json!({"name":"__a0_name__","conditions":"__a0_conditions__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "segments.create method");
        assert_eq!(req.path, "/v1/segments", "segments.create path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a0_name__","conditions":"__a0_conditions__"})),
            "segments.create body"
        );
    }
    client
        .segments()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "segments.delete method");
        assert_eq!(req.path, "/v1/segments/__a0__", "segments.delete path");
        assert_eq!(req.body, None, "segments.delete body");
    }
    client
        .segments()
        .installs(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"page":"__a1_page__","perPage":"__a1_perPage__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "segments.installs method");
        assert_eq!(
            req.path, "/v1/segments/__a0__/installs?page=__a1_page__&perPage=__a1_perPage__",
            "segments.installs path"
        );
        assert_eq!(req.body, None, "segments.installs body");
    }
    client.segments().list().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "segments.list method");
        assert_eq!(req.path, "/v1/segments", "segments.list path");
        assert_eq!(req.body, None, "segments.list body");
    }
    client
        .segments()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"name":"__a1_name__","conditions":"__a1_conditions__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "segments.update method");
        assert_eq!(req.path, "/v1/segments/__a0__", "segments.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a1_name__","conditions":"__a1_conditions__"})),
            "segments.update body"
        );
    }
    client
        .services()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "services.delete method");
        assert_eq!(req.path, "/v1/services/__a0__", "services.delete path");
        assert_eq!(req.body, None, "services.delete body");
    }
    client
        .services()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "services.get method");
        assert_eq!(req.path, "/v1/services/__a0__", "services.get path");
        assert_eq!(req.body, None, "services.get body");
    }
    client.services().list(Some(serde_json::json!({"includePrivate":"__a0_includePrivate__","page":"__a0_page__","perPage":"__a0_perPage__","search":"__a0_search__","tags":"__a0_tags__","bookable":"__a0_bookable__","all":"__a0_all__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "services.list method");
        assert_eq!(
            req.path,
            "/v1/services?includePrivate=1&all=1&search=__a0_search__&tags=__a0_tags__&bookable=1",
            "services.list path"
        );
        assert_eq!(req.body, None, "services.list body");
    }
    client
        .services()
        .list_all(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "services.listAll method");
        assert_eq!(req.path, "/v1/services?all=1", "services.listAll path");
        assert_eq!(req.body, None, "services.listAll body");
    }
    client.services().store(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","price":"__a1_price__","priceDisplay":"__a1_priceDisplay__","durationMinutes":"__a1_durationMinutes__","description":"__a1_description__","digital":"__a1_digital__","public":"__a1_public__","bookable":"__a1_bookable__","taxClassId":"__a1_taxClassId__","pricingModel":"__a1_pricingModel__","settings":"__a1_settings__","order":"__a1_order__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "services.store method");
        assert_eq!(req.path, "/v1/services", "services.store path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0__","name":"__a1_name__","price":"__a1_price__","priceDisplay":"__a1_priceDisplay__","durationMinutes":"__a1_durationMinutes__","description":"__a1_description__","digital":"__a1_digital__","public":"__a1_public__","bookable":"__a1_bookable__","taxClassId":"__a1_taxClassId__","pricingModel":"__a1_pricingModel__","settings":"__a1_settings__","order":"__a1_order__"})
            ),
            "services.store body"
        );
    }
    client.services().update(serde_json::json!("__a0__"), serde_json::json!({"id":"__a1_id__","slug":"__a1_slug__","name":"__a1_name__","price":"__a1_price__","priceDisplay":"__a1_priceDisplay__","durationMinutes":"__a1_durationMinutes__","tags":"__a1_tags__","description":"__a1_description__","active":"__a1_active__","digital":"__a1_digital__","public":"__a1_public__","bookable":"__a1_bookable__","pricingModel":"__a1_pricingModel__","order":"__a1_order__","taxClassId":"__a1_taxClassId__","settings":"__a1_settings__","resourceRequirements":"__a1_resourceRequirements__","place":"__a1_place__","resourceKind":"__a1_resourceKind__","resourceId":"__a1_resourceId__","resourceLabel":"__a1_resourceLabel__","quantity":"__a1_quantity__","required":"__a1_required__","matchMode":"__a1_matchMode__","forms":"__a1_forms__","deposit":"__a1_deposit__","enabled":"__a1_enabled__","minGroupSize":"__a1_minGroupSize__","amount":"__a1_amount__","holdMinutes":"__a1_holdMinutes__","forfeitOnNoShow":"__a1_forfeitOnNoShow__","refundWindowHours":"__a1_refundWindowHours__","createdAt":"__a1_createdAt__","updatedAt":"__a1_updatedAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "services.update method");
        assert_eq!(req.path, "/v1/services/__a0__", "services.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1_id__","slug":"__a1_slug__","name":"__a1_name__","price":"__a1_price__","priceDisplay":"__a1_priceDisplay__","durationMinutes":"__a1_durationMinutes__","tags":"__a1_tags__","description":"__a1_description__","active":"__a1_active__","digital":"__a1_digital__","public":"__a1_public__","bookable":"__a1_bookable__","pricingModel":"__a1_pricingModel__","order":"__a1_order__","taxClassId":"__a1_taxClassId__","settings":"__a1_settings__","resourceRequirements":"__a1_resourceRequirements__","place":"__a1_place__","resourceKind":"__a1_resourceKind__","resourceId":"__a1_resourceId__","resourceLabel":"__a1_resourceLabel__","quantity":"__a1_quantity__","required":"__a1_required__","matchMode":"__a1_matchMode__","forms":"__a1_forms__","deposit":"__a1_deposit__","enabled":"__a1_enabled__","minGroupSize":"__a1_minGroupSize__","amount":"__a1_amount__","holdMinutes":"__a1_holdMinutes__","forfeitOnNoShow":"__a1_forfeitOnNoShow__","refundWindowHours":"__a1_refundWindowHours__","createdAt":"__a1_createdAt__","updatedAt":"__a1_updatedAt__"})
            ),
            "services.update body"
        );
    }
    client.shortcuts().create(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), Some(serde_json::json!({"description":"__a3_description__","inputs":"__a3_inputs__","chat":"__a3_chat__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "shortcuts.create method");
        assert_eq!(req.path, "/v1/shortcuts", "shortcuts.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","name":"__a1__","warp":"__a2__","description":"__a3_description__","inputs":"__a3_inputs__","chat":"__a3_chat__"})
            ),
            "shortcuts.create body"
        );
    }
    client
        .shortcuts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "shortcuts.delete method");
        assert_eq!(req.path, "/v1/shortcuts/__a0__", "shortcuts.delete path");
        assert_eq!(req.body, None, "shortcuts.delete body");
    }
    client
        .shortcuts()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "shortcuts.list method");
        assert_eq!(
            req.path, "/v1/shortcuts?agent=__a0__&page=__a1__",
            "shortcuts.list path"
        );
        assert_eq!(req.body, None, "shortcuts.list body");
    }
    client.shortcuts().update(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), Some(serde_json::json!({"description":"__a3_description__","inputs":"__a3_inputs__","chat":"__a3_chat__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "shortcuts.update method");
        assert_eq!(req.path, "/v1/shortcuts/__a0__", "shortcuts.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a1__","warp":"__a2__","description":"__a3_description__","inputs":"__a3_inputs__","chat":"__a3_chat__"})
            ),
            "shortcuts.update body"
        );
    }
    client
        .sites()
        .analytics_live(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"minutes":"__a1_minutes__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.analyticsLive method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics/live?minutes=__a1_minutes__",
            "sites.analyticsLive path"
        );
        assert_eq!(req.body, None, "sites.analyticsLive body");
    }
    client
        .sites()
        .analytics_share(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.analyticsShare method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics-share",
            "sites.analyticsShare path"
        );
        assert_eq!(req.body, None, "sites.analyticsShare body");
    }
    client.sites().brands().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.brands method");
        assert_eq!(req.path, "/v1/sites/brands", "sites.brands path");
        assert_eq!(req.body, None, "sites.brands body");
    }
    client.sites().create(serde_json::json!("__a0__"), serde_json::json!({"name":"__a1_name__","url":"__a1_url__","type":"__a1_type__","contactId":"__a1_contactId__","metricsSource":"__a1_metricsSource__","metricsResource":"__a1_metricsResource__","analyticsDomains":"__a1_analyticsDomains__","monthlyReport":"__a1_monthlyReport__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.create method");
        assert_eq!(req.path, "/v1/sites", "sites.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0__","name":"__a1_name__","url":"__a1_url__","type":"__a1_type__","contactId":"__a1_contactId__","metricsSource":"__a1_metricsSource__","metricsResource":"__a1_metricsResource__","analyticsDomains":"__a1_analyticsDomains__","monthlyReport":"__a1_monthlyReport__"})
            ),
            "sites.create body"
        );
    }
}

#[tokio::test]
async fn request_conformance_26() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .sites()
        .create_analytics_handoff(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.createAnalyticsHandoff method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics-handoff",
            "sites.createAnalyticsHandoff path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "sites.createAnalyticsHandoff body"
        );
    }
    client.sites().create_analytics_share(serde_json::json!("__a0__"), Some(serde_json::json!({"includeLive":"__a1_includeLive__","expiresInDays":"__a1_expiresInDays__","password":"__a1_password__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.createAnalyticsShare method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics-share",
            "sites.createAnalyticsShare path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"includeLive":"__a1_includeLive__","expiresInDays":"__a1_expiresInDays__","password":"__a1_password__"})
            ),
            "sites.createAnalyticsShare body"
        );
    }
    client
        .sites()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "sites.delete method");
        assert_eq!(req.path, "/v1/sites/__a0__", "sites.delete path");
        assert_eq!(req.body, None, "sites.delete body");
    }
    client
        .sites()
        .delete_analytics_share(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "sites.deleteAnalyticsShare method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/analytics-share",
            "sites.deleteAnalyticsShare path"
        );
        assert_eq!(req.body, None, "sites.deleteAnalyticsShare body");
    }
    client
        .sites()
        .event_metrics(
            serde_json::json!("__a0__"),
            serde_json::json!({"from":"__a1_from__","to":"__a1_to__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.eventMetrics method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/event-metrics?from=__a1_from__&to=__a1_to__",
            "sites.eventMetrics path"
        );
        assert_eq!(req.body, None, "sites.eventMetrics body");
    }
    client
        .sites()
        .event_properties(
            serde_json::json!("__a0__"),
            serde_json::json!({"from":"__a1_from__","to":"__a1_to__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.eventProperties method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/event-properties?from=__a1_from__&to=__a1_to__",
            "sites.eventProperties path"
        );
        assert_eq!(req.body, None, "sites.eventProperties body");
    }
    client
        .sites()
        .list(serde_json::json!({"team":"__a0_team__","monthlyReport":"__a0_monthlyReport__"}))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.list method");
        assert_eq!(
            req.path, "/v1/sites?team=__a0_team__&monthlyReport=__a0_monthlyReport__",
            "sites.list path"
        );
        assert_eq!(req.body, None, "sites.list body");
    }
    client
        .sites()
        .provision(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!({"settings":"__a2_settings__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.provision method");
        assert_eq!(
            req.path, "/v1/sites/__a1__/provision",
            "sites.provision path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"settings":"__a2_settings__"})),
            "sites.provision body"
        );
    }
    client
        .sites()
        .resolve(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.resolve method");
        assert_eq!(
            req.path, "/v1/sites/resolve?team=__a0__&brand=__a1__",
            "sites.resolve path"
        );
        assert_eq!(req.body, None, "sites.resolve body");
    }
    client
        .sites()
        .resolve_by_domain(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.resolveByDomain method");
        assert_eq!(
            req.path, "/v1/sites/resolve?domain=__a0__",
            "sites.resolveByDomain path"
        );
        assert_eq!(req.body, None, "sites.resolveByDomain body");
    }
    client
        .sites()
        .transfer(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.transfer method");
        assert_eq!(req.path, "/v1/sites/__a0__/transfer", "sites.transfer path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a1__"})),
            "sites.transfer body"
        );
    }
    client.sites().update(serde_json::json!("__a0__"), serde_json::json!({"customDomain":"__a1_customDomain__","enabled":"__a1_enabled__","modules":"__a1_modules__","settings":"__a1_settings__","name":"__a1_name__","url":"__a1_url__","type":"__a1_type__","contactId":"__a1_contactId__","metricsSource":"__a1_metricsSource__","metricsResource":"__a1_metricsResource__","analyticsDomains":"__a1_analyticsDomains__","monthlyReport":"__a1_monthlyReport__","uptime":"__a1_uptime__","uptimePath":"__a1_uptimePath__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "sites.update method");
        assert_eq!(req.path, "/v1/sites/__a0__", "sites.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"customDomain":"__a1_customDomain__","enabled":"__a1_enabled__","modules":"__a1_modules__","settings":"__a1_settings__","name":"__a1_name__","url":"__a1_url__","type":"__a1_type__","contactId":"__a1_contactId__","metricsSource":"__a1_metricsSource__","metricsResource":"__a1_metricsResource__","analyticsDomains":"__a1_analyticsDomains__","monthlyReport":"__a1_monthlyReport__","uptime":"__a1_uptime__","uptimePath":"__a1_uptimePath__"})
            ),
            "sites.update body"
        );
    }
    client
        .sites()
        .uptime(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "sites.uptime method");
        assert_eq!(req.path, "/v1/sites/__a0__/uptime", "sites.uptime path");
        assert_eq!(req.body, None, "sites.uptime body");
    }
    client
        .sites()
        .verify_custom_domain(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "sites.verifyCustomDomain method");
        assert_eq!(
            req.path, "/v1/sites/__a0__/custom-domain/verify",
            "sites.verifyCustomDomain path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "sites.verifyCustomDomain body"
        );
    }
    client.skills().create(serde_json::json!({"agent":"__a0_agent__","name":"__a0_name__","content":"__a0_content__","description":"__a0_description__","scope":"__a0_scope__","meta":"__a0_meta__","license":"__a0_license__","compatibility":"__a0_compatibility__","allowedTools":"__a0_allowedTools__","media":"__a0_media__","active":"__a0_active__","isPublic":"__a0_isPublic__","price":"__a0_price__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "skills.create method");
        assert_eq!(req.path, "/v1/skills", "skills.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0_agent__","name":"__a0_name__","content":"__a0_content__","description":"__a0_description__","scope":"__a0_scope__","meta":"__a0_meta__","license":"__a0_license__","compatibility":"__a0_compatibility__","allowedTools":"__a0_allowedTools__","media":"__a0_media__","active":"__a0_active__","isPublic":"__a0_isPublic__","price":"__a0_price__"})
            ),
            "skills.create body"
        );
    }
    client
        .skills()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "skills.delete method");
        assert_eq!(req.path, "/v1/skills/__a0__", "skills.delete path");
        assert_eq!(req.body, None, "skills.delete body");
    }
    client
        .skills()
        .export_skill(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "skills.exportSkill method");
        assert_eq!(
            req.path, "/v1/skills/__a0__/export",
            "skills.exportSkill path"
        );
        assert_eq!(req.body, None, "skills.exportSkill body");
    }
    client
        .skills()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "skills.get method");
        assert_eq!(req.path, "/v1/skills/__a0__", "skills.get path");
        assert_eq!(req.body, None, "skills.get body");
    }
    client
        .skills()
        .import_skill(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "skills.importSkill method");
        assert_eq!(req.path, "/v1/skills/import", "skills.importSkill path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__","content":"__a1__"})),
            "skills.importSkill body"
        );
    }
    client
        .skills()
        .list(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "skills.list method");
        assert_eq!(req.path, "/v1/skills?agent=__a0__", "skills.list path");
        assert_eq!(req.body, None, "skills.list body");
    }
    client
        .skills()
        .parse_file(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "skills.parseFile method");
        assert_eq!(req.path, "/v1/skills/parse", "skills.parseFile path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"content":"__a0__"})),
            "skills.parseFile body"
        );
    }
    client
        .skills()
        .toggle(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "skills.toggle method");
        assert_eq!(req.path, "/v1/skills/__a0__/toggle", "skills.toggle path");
        assert_eq!(req.body, Some(serde_json::json!({})), "skills.toggle body");
    }
    client.skills().update(serde_json::json!("__a0__"), serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "skills.update method");
        assert_eq!(req.path, "/v1/skills/__a0__", "skills.update path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"id":"__a1_id__","name":"__a1_name__","slug":"__a1_slug__","email":"__a1_email__","page":"__a1_page__","perPage":"__a1_perPage__","search":"__a1_search__","type":"__a1_type__","status":"__a1_status__","from":"__a1_from__","to":"__a1_to__","date":"__a1_date__","limit":"__a1_limit__","team":"__a1_team__","userId":"__a1_userId__","agentId":"__a1_agentId__","value":"__a1_value__"})
            ),
            "skills.update body"
        );
    }
    client
        .social_posts()
        .analytics(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "socialPosts.analytics method");
        assert_eq!(
            req.path, "/v1/social-posts/analytics?days=__a0__",
            "socialPosts.analytics path"
        );
        assert_eq!(req.body, None, "socialPosts.analytics body");
    }
    client.social_posts().best_times(Some(serde_json::json!({"platform":"__a0_platform__","accountId":"__a0_accountId__","limit":"__a0_limit__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "socialPosts.bestTimes method");
        assert_eq!(
            req.path,
            "/v1/social-posts/best-times?platform=__a0_platform__&accountId=__a0_accountId__&limit=__a0_limit__",
            "socialPosts.bestTimes path"
        );
        assert_eq!(req.body, None, "socialPosts.bestTimes body");
    }
}

#[tokio::test]
async fn request_conformance_27() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .social_posts()
        .cancel(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.cancel method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/cancel",
            "socialPosts.cancel path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "socialPosts.cancel body"
        );
    }
    client.social_posts().connections().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "socialPosts.connections method");
        assert_eq!(
            req.path, "/v1/social-posts/connections",
            "socialPosts.connections path"
        );
        assert_eq!(req.body, None, "socialPosts.connections body");
    }
    client.social_posts().create(serde_json::json!({"platform":"__a0_platform__","accountId":"__a0_accountId__","format":"__a0_format__","body":"__a0_body__","collaborators":"__a0_collaborators__","media":"__a0_media__","exportIds":"__a0_exportIds__","elementVariationId":"__a0_elementVariationId__","scheduledAt":"__a0_scheduledAt__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.create method");
        assert_eq!(req.path, "/v1/social-posts", "socialPosts.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"platform":"__a0_platform__","accountId":"__a0_accountId__","format":"__a0_format__","body":"__a0_body__","collaborators":"__a0_collaborators__","media":"__a0_media__","exportIds":"__a0_exportIds__","elementVariationId":"__a0_elementVariationId__","scheduledAt":"__a0_scheduledAt__"})
            ),
            "socialPosts.create body"
        );
    }
    client
        .social_posts()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "socialPosts.delete method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__",
            "socialPosts.delete path"
        );
        assert_eq!(req.body, None, "socialPosts.delete body");
    }
    client.social_posts().generate_caption(serde_json::json!({"platform":"__a0_platform__","exportId":"__a0_exportId__","elementVariationId":"__a0_elementVariationId__","hint":"__a0_hint__","agentId":"__a0_agentId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.generateCaption method");
        assert_eq!(
            req.path, "/v1/social-posts/generate-caption",
            "socialPosts.generateCaption path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"platform":"__a0_platform__","exportId":"__a0_exportId__","elementVariationId":"__a0_elementVariationId__","hint":"__a0_hint__","agentId":"__a0_agentId__"})
            ),
            "socialPosts.generateCaption body"
        );
    }
    client
        .social_posts()
        .get_shared(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "socialPosts.getShared method");
        assert_eq!(
            req.path, "/v1/social-posts/shared/__a0__",
            "socialPosts.getShared path"
        );
        assert_eq!(req.body, None, "socialPosts.getShared body");
    }
    client
        .social_posts()
        .list(Some(
            serde_json::json!({"status":"__a0_status__","platform":"__a0_platform__"}),
        ))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "socialPosts.list method");
        assert_eq!(
            req.path, "/v1/social-posts?status=__a0_status__&platform=__a0_platform__",
            "socialPosts.list path"
        );
        assert_eq!(req.body, None, "socialPosts.list body");
    }
    client
        .social_posts()
        .publish_now(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.publishNow method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/publish-now",
            "socialPosts.publishNow path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "socialPosts.publishNow body"
        );
    }
    client
        .social_posts()
        .retry(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.retry method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/retry",
            "socialPosts.retry path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "socialPosts.retry body"
        );
    }
    client
        .social_posts()
        .revoke_share(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "socialPosts.revokeShare method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/share",
            "socialPosts.revokeShare path"
        );
        assert_eq!(req.body, None, "socialPosts.revokeShare body");
    }
    client
        .social_posts()
        .schedule(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.schedule method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/schedule",
            "socialPosts.schedule path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"scheduledAt":"__a1__"})),
            "socialPosts.schedule body"
        );
    }
    client
        .social_posts()
        .share(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.share method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/share",
            "socialPosts.share path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "socialPosts.share body"
        );
    }
    client
        .social_posts()
        .sync_insights(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "socialPosts.syncInsights method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__/sync-insights",
            "socialPosts.syncInsights path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "socialPosts.syncInsights body"
        );
    }
    client.social_posts().update(serde_json::json!("__a0__"), serde_json::json!({"body":"__a1_body__","collaborators":"__a1_collaborators__","format":"__a1_format__","media":"__a1_media__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "socialPosts.update method");
        assert_eq!(
            req.path, "/v1/social-posts/__a0__",
            "socialPosts.update path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"body":"__a1_body__","collaborators":"__a1_collaborators__","format":"__a1_format__","media":"__a1_media__"})
            ),
            "socialPosts.update body"
        );
    }
    client.stats().get_gamification().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "stats.getGamification method");
        assert_eq!(req.path, "/v1/me/stats", "stats.getGamification path");
        assert_eq!(req.body, None, "stats.getGamification body");
    }
    client
        .store()
        .commissions(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.commissions method");
        assert_eq!(
            req.path, "/v1/billing/commissions?team=__a0__",
            "store.commissions path"
        );
        assert_eq!(req.body, None, "store.commissions body");
    }
    client
        .store()
        .earnings(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.earnings method");
        assert_eq!(
            req.path, "/v1/earnings?team=__a0__&page=__a1__",
            "store.earnings path"
        );
        assert_eq!(req.body, None, "store.earnings body");
    }
    client
        .store()
        .earnings_balance(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.earningsBalance method");
        assert_eq!(
            req.path, "/v1/earnings/balance?team=__a0__",
            "store.earningsBalance path"
        );
        assert_eq!(req.body, None, "store.earningsBalance body");
    }
    client
        .store()
        .get(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.get method");
        assert_eq!(
            req.path, "/v1/billing/catalog?locale=__a0__",
            "store.get path"
        );
        assert_eq!(req.body, None, "store.get body");
    }
    client
        .store()
        .payout_address(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.payoutAddress method");
        assert_eq!(
            req.path, "/v1/payouts/payout-address?team=__a0__",
            "store.payoutAddress path"
        );
        assert_eq!(req.body, None, "store.payoutAddress body");
    }
    client
        .store()
        .payouts(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.payouts method");
        assert_eq!(
            req.path, "/v1/payouts?team=__a0__&page=__a1__",
            "store.payouts path"
        );
        assert_eq!(req.body, None, "store.payouts body");
    }
    client.store().price_tiers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "store.priceTiers method");
        assert_eq!(req.path, "/v1/billing/price-tiers", "store.priceTiers path");
        assert_eq!(req.body, None, "store.priceTiers body");
    }
    client
        .store()
        .purchase(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "store.purchase method");
        assert_eq!(req.path, "/v1/billing/purchase", "store.purchase path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"entityType":"__a0__","entityId":"__a1__","paymentMethod":"__a2__"})
            ),
            "store.purchase body"
        );
    }
    client
        .store()
        .request_payout(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "store.requestPayout method");
        assert_eq!(req.path, "/v1/payouts", "store.requestPayout path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__"})),
            "store.requestPayout body"
        );
    }
    client
        .store()
        .update_payout_address(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "store.updatePayoutAddress method");
        assert_eq!(
            req.path, "/v1/payouts/payout-address",
            "store.updatePayoutAddress path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"team":"__a0__","payoutAddress":"__a1__","payoutChain":"__a2__"})
            ),
            "store.updatePayoutAddress body"
        );
    }
}

#[tokio::test]
async fn request_conformance_28() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .subscriptions()
        .cancel(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.cancel method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/cancel",
            "subscriptions.cancel path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "subscriptions.cancel body"
        );
    }
    client
        .subscriptions()
        .cancel_plan(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.cancelPlan method");
        assert_eq!(
            req.path, "/v1/billing/plans/cancel",
            "subscriptions.cancelPlan path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__"})),
            "subscriptions.cancelPlan body"
        );
    }
    client
        .subscriptions()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "subscriptions.get method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__",
            "subscriptions.get path"
        );
        assert_eq!(req.body, None, "subscriptions.get body");
    }
    client
        .subscriptions()
        .list(
            Some(serde_json::json!("__a0__")),
            Some(serde_json::json!({"shop":"__a1_shop__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "subscriptions.list method");
        assert_eq!(
            req.path, "/v1/subscriptions?shop=__a1_shop__",
            "subscriptions.list path"
        );
        assert_eq!(req.body, None, "subscriptions.list body");
    }
    client
        .subscriptions()
        .pause(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.pause method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/pause",
            "subscriptions.pause path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "subscriptions.pause body"
        );
    }
    client
        .subscriptions()
        .resume(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.resume method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/resume",
            "subscriptions.resume path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "subscriptions.resume body"
        );
    }
    client
        .subscriptions()
        .resume_delivery(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.resumeDelivery method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/resume-delivery",
            "subscriptions.resumeDelivery path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "subscriptions.resumeDelivery body"
        );
    }
    client
        .subscriptions()
        .resume_plan(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.resumePlan method");
        assert_eq!(
            req.path, "/v1/billing/plans/resume",
            "subscriptions.resumePlan path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"team":"__a0__"})),
            "subscriptions.resumePlan body"
        );
    }
    client
        .subscriptions()
        .skip(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "subscriptions.skip method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/skip",
            "subscriptions.skip path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "subscriptions.skip body"
        );
    }
    client
        .subscriptions()
        .stats(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "subscriptions.stats method");
        assert_eq!(
            req.path, "/v1/subscriptions/stats?team=__a0__",
            "subscriptions.stats path"
        );
        assert_eq!(req.body, None, "subscriptions.stats body");
    }
    client.subscriptions().update_delivery(serde_json::json!("__a0__"), serde_json::json!({"fulfillmentMethod":"__a1_fulfillmentMethod__","shippingAddressId":"__a1_shippingAddressId__","shippingRateId":"__a1_shippingRateId__","fulfillmentLocationId":"__a1_fulfillmentLocationId__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "subscriptions.updateDelivery method");
        assert_eq!(
            req.path, "/v1/subscriptions/__a0__/delivery",
            "subscriptions.updateDelivery path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"fulfillmentMethod":"__a1_fulfillmentMethod__","shippingAddressId":"__a1_shippingAddressId__","shippingRateId":"__a1_shippingRateId__","fulfillmentLocationId":"__a1_fulfillmentLocationId__"})
            ),
            "subscriptions.updateDelivery body"
        );
    }
    client
        .swarms()
        .finalize_execution(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!(["__a2__"])),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "swarms.finalizeExecution method");
        assert_eq!(
            req.path, "/v1/swarms/finalize-exec",
            "swarms.finalizeExecution path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"chain":"__a0__","tx":"__a1__","actions":[["__a2__"]]})),
            "swarms.finalizeExecution body"
        );
    }
    client
        .swarms()
        .finalize_proposal(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "swarms.finalizeProposal method");
        assert_eq!(
            req.path, "/v1/swarms/__a0__/entities/finalize-proposal",
            "swarms.finalizeProposal path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"tx":"__a1__","proposal":"__a2__"})),
            "swarms.finalizeProposal body"
        );
    }
    client
        .swarms()
        .finalize_signature(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "swarms.finalizeSignature method");
        assert_eq!(
            req.path, "/v1/swarms/__a0__/entities/finalize-signature",
            "swarms.finalizeSignature path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"tx":"__a1__","proposal":"__a2__"})),
            "swarms.finalizeSignature body"
        );
    }
    client
        .swarms()
        .list_agents(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "swarms.listAgents method");
        assert_eq!(
            req.path, "/v1/swarms/__a0__/agents",
            "swarms.listAgents path"
        );
        assert_eq!(req.body, None, "swarms.listAgents body");
    }
    client
        .swarms()
        .list_swarms(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "swarms.listSwarms method");
        assert_eq!(req.path, "/v1/swarms?team=__a0__", "swarms.listSwarms path");
        assert_eq!(req.body, None, "swarms.listSwarms body");
    }
    client
        .swarms()
        .store_proposal(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
            serde_json::json!(["__a4__"]),
            serde_json::json!(["__a5__"]),
            serde_json::json!(["__a6__"]),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "swarms.storeProposal method");
        assert_eq!(
            req.path, "/v1/swarms/__a1__/entities/proposals",
            "swarms.storeProposal path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","title":"__a2__","description":"__a3__","actions":[["__a4__"]],"attachments":[["__a5__"]],"poll":[["__a6__"]]})
            ),
            "swarms.storeProposal body"
        );
    }
    client
        .tags()
        .create(
            serde_json::json!("__a0__"),
            Some(
                serde_json::json!({"slug":"__a1_slug__","name":"__a1_name__","type":"__a1_type__"}),
            ),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "tags.create method");
        assert_eq!(req.path, "/v1/tags", "tags.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"name":"__a0__","type":{"slug":"__a1_slug__","name":"__a1_name__","type":"__a1_type__"}})
            ),
            "tags.create body"
        );
    }
    client
        .tags()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "tags.list method");
        assert_eq!(req.path, "/v1/tags?type=__a0__", "tags.list path");
        assert_eq!(req.body, None, "tags.list body");
    }
    client.tasks().create(serde_json::json!("__a0__"), serde_json::json!("__a1__"), serde_json::json!("__a2__"), Some(serde_json::json!({"cronExpression":"__a3_cronExpression__","inputs":"__a3_inputs__","maxRuns":"__a3_maxRuns__","startsAt":"__a3_startsAt__","endsAt":"__a3_endsAt__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "tasks.create method");
        assert_eq!(req.path, "/v1/tasks", "tasks.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","room":"__a1__","warp":"__a2__","cron_expression":"__a3_cronExpression__","inputs":"__a3_inputs__","max_runs":"__a3_maxRuns__","starts_at":"__a3_startsAt__","ends_at":"__a3_endsAt__"})
            ),
            "tasks.create body"
        );
    }
    client
        .tasks()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "tasks.delete method");
        assert_eq!(req.path, "/v1/tasks/__a0__", "tasks.delete path");
        assert_eq!(req.body, None, "tasks.delete body");
    }
    client
        .tasks()
        .list(
            serde_json::json!("__a0__"),
            Some(serde_json::json!("__a1__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "tasks.list method");
        assert_eq!(
            req.path, "/v1/tasks?agent=__a0__&page=__a1__",
            "tasks.list path"
        );
        assert_eq!(req.body, None, "tasks.list body");
    }
    client
        .tasks()
        .toggle(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "tasks.toggle method");
        assert_eq!(req.path, "/v1/tasks/__a0__/toggle", "tasks.toggle path");
        assert_eq!(req.body, Some(serde_json::json!({})), "tasks.toggle body");
    }
    client.updates().create(serde_json::json!({"title":"__a0_title__","type":"__a0_type__","kind":"__a0_kind__","body":"__a0_body__","imageUrl":"__a0_imageUrl__","media":"__a0_media__","linkUrl":"__a0_linkUrl__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","allDay":"__a0_allDay__","visibility":"__a0_visibility__","seriesId":"__a0_seriesId__","recurrenceId":"__a0_recurrenceId__","status":"__a0_status__","scheduledAt":"__a0_scheduledAt__","props":"__a0_props__"})).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "updates.create method");
        assert_eq!(req.path, "/v1/updates", "updates.create path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"title":"__a0_title__","type":"__a0_type__","kind":"__a0_kind__","body":"__a0_body__","imageUrl":"__a0_imageUrl__","media":"__a0_media__","linkUrl":"__a0_linkUrl__","startsAt":"__a0_startsAt__","endsAt":"__a0_endsAt__","allDay":"__a0_allDay__","visibility":"__a0_visibility__","seriesId":"__a0_seriesId__","recurrenceId":"__a0_recurrenceId__","status":"__a0_status__","scheduledAt":"__a0_scheduledAt__","props":"__a0_props__"})
            ),
            "updates.create body"
        );
    }
    client
        .updates()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "updates.delete method");
        assert_eq!(req.path, "/v1/updates/__a0__", "updates.delete path");
        assert_eq!(req.body, None, "updates.delete body");
    }
}

#[tokio::test]
async fn request_conformance_29() {
    let (base, rx) = mock_server(25);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .updates()
        .get(
            serde_json::json!("__a0__"),
            Some(serde_json::json!({"team":"__a1_team__"})),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "updates.get method");
        assert_eq!(
            req.path, "/v1/updates/__a0__?team=__a1_team__",
            "updates.get path"
        );
        assert_eq!(req.body, None, "updates.get body");
    }
    client
        .updates()
        .get_shared(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "updates.getShared method");
        assert_eq!(
            req.path, "/v1/updates/shared/__a0__",
            "updates.getShared path"
        );
        assert_eq!(req.body, None, "updates.getShared body");
    }
    client
        .updates()
        .list(Some(serde_json::json!("__a0__")))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "updates.list method");
        assert_eq!(req.path, "/v1/updates", "updates.list path");
        assert_eq!(req.body, None, "updates.list body");
    }
    client.updates().stats().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "updates.stats method");
        assert_eq!(req.path, "/v1/updates/stats", "updates.stats path");
        assert_eq!(req.body, None, "updates.stats body");
    }
    client
        .updates()
        .update(
            serde_json::json!("__a0__"),
            serde_json::json!({"cancelledAt":"__a1_cancelledAt__"}),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PATCH", "updates.update method");
        assert_eq!(req.path, "/v1/updates/__a0__", "updates.update path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"cancelledAt":"__a1_cancelledAt__"})),
            "updates.update body"
        );
    }
    client
        .upgrades()
        .accept(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "upgrades.accept method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/upgrades/__a1__/accept",
            "upgrades.accept path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "upgrades.accept body"
        );
    }
    client
        .upgrades()
        .get(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "upgrades.get method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/upgrades/__a1__",
            "upgrades.get path"
        );
        assert_eq!(req.body, None, "upgrades.get body");
    }
    client.upgrades().list_pending_by_agent(serde_json::json!("__a0__"), Some(serde_json::json!("__a1__")), Some(serde_json::json!({"id":"__a2_id__","entityType":"__a2_entityType__","sourceType":"__a2_sourceType__","agentUuid":"__a2_agentUuid__","originalContent":"__a2_originalContent__","proposedContent":"__a2_proposedContent__","status":"__a2_status__","changeReason":"__a2_changeReason__","diff":"__a2_diff__","proposedAt":"__a2_proposedAt__","respondedAt":"__a2_respondedAt__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "upgrades.listPendingByAgent method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/upgrades?entityType=__a1__&status=%5Bobject+Object%5D",
            "upgrades.listPendingByAgent path"
        );
        assert_eq!(req.body, None, "upgrades.listPendingByAgent body");
    }
    client
        .upgrades()
        .list_pending_by_team(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "upgrades.listPendingByTeam method");
        assert_eq!(
            req.path, "/v1/teams/__a0__/upgrades/pending",
            "upgrades.listPendingByTeam path"
        );
        assert_eq!(req.body, None, "upgrades.listPendingByTeam body");
    }
    client
        .upgrades()
        .propose(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            Some(serde_json::json!("__a3__")),
            Some(serde_json::json!("__a4__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "upgrades.propose method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/upgrades",
            "upgrades.propose path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"entityType":"__a1__","entityId":"__a4__","proposedContent":"__a2__","reason":"__a3__"})
            ),
            "upgrades.propose body"
        );
    }
    client
        .upgrades()
        .reject(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "upgrades.reject method");
        assert_eq!(
            req.path, "/v1/agents/__a0__/upgrades/__a1__/reject",
            "upgrades.reject path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "upgrades.reject body"
        );
    }
    client
        .users()
        .delete(Some(serde_json::json!({"type":"__a0_type__"})))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "users.delete method");
        assert_eq!(
            req.path, "/v1/me?type=__a0_type__&team=undefined",
            "users.delete path"
        );
        assert_eq!(req.body, None, "users.delete body");
    }
    client
        .users()
        .disconnect_social(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "users.disconnectSocial method");
        assert_eq!(
            req.path, "/v1/me/socials/__a0__",
            "users.disconnectSocial path"
        );
        assert_eq!(req.body, None, "users.disconnectSocial body");
    }
    client
        .users()
        .get_affiliate(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "users.getAffiliate method");
        assert_eq!(req.path, "/v1/affiliates/__a0__", "users.getAffiliate path");
        assert_eq!(req.body, None, "users.getAffiliate body");
    }
    client.users().get_affiliate_tiers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "users.getAffiliateTiers method");
        assert_eq!(
            req.path, "/v1/affiliates/tiers",
            "users.getAffiliateTiers path"
        );
        assert_eq!(req.body, None, "users.getAffiliateTiers body");
    }
    client.users().get_me().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "users.getMe method");
        assert_eq!(req.path, "/v1/me", "users.getMe path");
        assert_eq!(req.body, None, "users.getMe body");
    }
    client
        .users()
        .get_preference(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "users.getPreference method");
        assert_eq!(
            req.path, "/v1/me/preferences/__a0__",
            "users.getPreference path"
        );
        assert_eq!(req.body, None, "users.getPreference body");
    }
    client.users().resend_email_verification().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "users.resendEmailVerification method");
        assert_eq!(
            req.path, "/v1/me/resend-email-verification",
            "users.resendEmailVerification path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({})),
            "users.resendEmailVerification body"
        );
    }
    client
        .users()
        .store_affiliate(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "users.storeAffiliate method");
        assert_eq!(req.path, "/v1/affiliates", "users.storeAffiliate path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a0__","email":"__a1__","application":"__a2__"})),
            "users.storeAffiliate body"
        );
    }
    client
        .users()
        .update_email(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "users.updateEmail method");
        assert_eq!(req.path, "/v1/me/update-email", "users.updateEmail path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"email":"__a0__"})),
            "users.updateEmail body"
        );
    }
    client
        .users()
        .update_me(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "users.updateMe method");
        assert_eq!(req.path, "/v1/me/update", "users.updateMe path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"name":"__a0__","timezone":"__a1__"})),
            "users.updateMe body"
        );
    }
    client
        .users()
        .update_preference(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "PUT", "users.updatePreference method");
        assert_eq!(
            req.path, "/v1/me/preferences/__a0__",
            "users.updatePreference path"
        );
        assert_eq!(
            req.body,
            Some(serde_json::json!({"value":"__a1__"})),
            "users.updatePreference body"
        );
    }
    client
        .wallets()
        .delete(serde_json::json!("__a0__"), serde_json::json!("__a1__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "wallets.delete method");
        assert_eq!(
            req.path, "/v1/wallets?agent=__a0__&chain=__a1__",
            "wallets.delete path"
        );
        assert_eq!(req.body, None, "wallets.delete body");
    }
    client
        .wallets()
        .get_providers(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "wallets.getProviders method");
        assert_eq!(
            req.path, "/v1/wallets/providers?agent=__a0__",
            "wallets.getProviders path"
        );
        assert_eq!(req.body, None, "wallets.getProviders body");
    }
    client.wallets().list_ramp_providers().await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "wallets.listRampProviders method");
        assert_eq!(
            req.path, "/v1/ramp/providers",
            "wallets.listRampProviders path"
        );
        assert_eq!(req.body, None, "wallets.listRampProviders body");
    }
}

#[tokio::test]
async fn request_conformance_30() {
    let (base, rx) = mock_server(7);
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some("tok".into()),
        team: Some("demo".into()),
        base_url_override: Some(base),
        ..Default::default()
    })
    .unwrap();
    client
        .wallets()
        .sort(serde_json::json!("__a0__"), serde_json::json!(["__a1__"]))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "wallets.sort method");
        assert_eq!(req.path, "/v1/wallets/sort", "wallets.sort path");
        assert_eq!(
            req.body,
            Some(serde_json::json!({"agent":"__a0__","walletOrders":[["__a1__"]]})),
            "wallets.sort body"
        );
    }
    client
        .wallets()
        .store(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "wallets.store method");
        assert_eq!(req.path, "/v1/wallets", "wallets.store path");
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"agent":"__a0__","provider":"__a1__","chain":"__a2__","address":"__a3__"})
            ),
            "wallets.store body"
        );
    }
    client
        .workspace()
        .delete(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "DELETE", "workspace.delete method");
        assert_eq!(req.path, "/v1/workspaces/__a0__", "workspace.delete path");
        assert_eq!(req.body, None, "workspace.delete body");
    }
    client.workspace().files(serde_json::json!("__a0__"), Some(serde_json::json!({"path":"__a1_path__","offset":"__a1_offset__","limit":"__a1_limit__"}))).await.unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "workspace.files method");
        assert_eq!(
            req.path,
            "/v1/workspaces/__a0__/files?path=__a1_path__&offset=__a1_offset__&limit=__a1_limit__",
            "workspace.files path"
        );
        assert_eq!(req.body, None, "workspace.files body");
    }
    client
        .workspace()
        .get(serde_json::json!("__a0__"))
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "GET", "workspace.get method");
        assert_eq!(req.path, "/v1/workspaces?team=__a0__", "workspace.get path");
        assert_eq!(req.body, None, "workspace.get body");
    }
    client
        .workspace()
        .register(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            serde_json::json!("__a2__"),
            serde_json::json!("__a3__"),
            serde_json::json!("__a4__"),
            serde_json::json!("__a5__"),
            serde_json::json!("__a6__"),
            Some(serde_json::json!("__a7__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "workspace.register method");
        assert_eq!(
            req.path, "/v1/workspaces/register",
            "workspace.register path"
        );
        assert_eq!(
            req.body,
            Some(
                serde_json::json!({"deviceId":"__a1__","deviceName":"__a2__","deviceType":"__a3__","workspacePath":"__a4__","encryptionKeyHash":"__a5__","platformVersion":"__a6__","name":"__a7__","team":"__a0__"})
            ),
            "workspace.register body"
        );
    }
    client
        .workspace()
        .upload_file(
            serde_json::json!("__a0__"),
            serde_json::json!("__a1__"),
            Some(serde_json::json!("__a2__")),
        )
        .await
        .unwrap();
    {
        let req = rx.recv().unwrap();
        assert_eq!(req.method, "POST", "workspace.uploadFile method");
        assert_eq!(
            req.path, "/v1/workspaces/__a0__/files/upload",
            "workspace.uploadFile path"
        );
        assert_eq!(req.body, None, "workspace.uploadFile body");
    }
}
