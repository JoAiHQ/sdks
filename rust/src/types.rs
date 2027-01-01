//! Typed response models generated from the JoAi TypeScript SDK/core types.
#![allow(dead_code, clippy::all)]

pub use crate::extra_types::*;

use serde::{Deserialize, Serialize};

pub type AccountingSource = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Achievement {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub icon: String,
    #[serde(default, rename = "earnedAt")]
    pub earned_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: AdPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "externalAccountId"
    )]
    pub external_account_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdAccountStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub capabilities: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "lastSyncedAt")]
    pub last_synced_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type AdAccountStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(default, rename = "experimentId")]
    pub experiment_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: AdActionType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdActionStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub payload: std::collections::HashMap<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "payloadHash"
    )]
    pub payload_hash: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default, rename = "idempotencyKey")]
    pub idempotency_key: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub result: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, rename = "executedAt")]
    pub executed_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

pub type AdActionStatus = String;

pub type AdActionType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdAudience {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: AdPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: AdAudienceType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdAudienceStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: std::collections::HashMap<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "retentionDays"
    )]
    pub retention_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "refreshIntervalHours"
    )]
    pub refresh_interval_hours: f64,
    #[serde(default, rename = "platformAudienceId")]
    pub platform_audience_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "memberCount"
    )]
    pub member_count: f64,
    #[serde(default, rename = "lastSyncedAt")]
    pub last_synced_at: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type AdAudienceStatus = String;

pub type AdAudienceType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdCampaign {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountId"
    )]
    pub account_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub market: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub language: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub objective: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "conversionEvent"
    )]
    pub conversion_event: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdCampaignStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "dailyBudgetCents"
    )]
    pub daily_budget_cents: f64,
    #[serde(default, rename = "monthlyBudgetCents")]
    pub monthly_budget_cents: Option<f64>,
    #[serde(default, rename = "targetCpaCents")]
    pub target_cpa_cents: Option<f64>,
    #[serde(default, rename = "targetRoas")]
    pub target_roas: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, rename = "entryUrl")]
    pub entry_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "awarenessStage"
    )]
    pub awareness_stage: String,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(default, rename = "platformCampaignId")]
    pub platform_campaign_id: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "experimentsCount")]
    pub experiments_count: Option<f64>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type AdCampaignStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdCreative {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub concept: String,
    #[serde(default)]
    pub hook: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub headline: String,
    #[serde(default, rename = "primaryText")]
    pub primary_text: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "callToAction")]
    pub call_to_action: Option<String>,
    #[serde(default, rename = "destinationUrl")]
    pub destination_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "awarenessStage"
    )]
    pub awareness_stage: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default, rename = "claimsSource")]
    pub claims_source: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdCreativeStatus,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
    #[serde(default)]
    pub media: Option<Vec<Media>>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type AdCreativeStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Address {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: AddressType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "addressOne"
    )]
    pub address_one: String,
    #[serde(default, rename = "addressTwo")]
    pub address_two: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub city: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "zipCode"
    )]
    pub zip_code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub country: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isDefault"
    )]
    pub is_default: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub business: bool,
    #[serde(default, rename = "vatId")]
    pub vat_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isEU"
    )]
    pub is_eu: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isEEA"
    )]
    pub is_eea: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AddressSnapshot {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "addressOne"
    )]
    pub address_one: String,
    #[serde(default, rename = "addressTwo")]
    pub address_two: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub city: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "zipCode"
    )]
    pub zip_code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub country: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub business: bool,
    #[serde(default, rename = "vatId")]
    pub vat_id: Option<String>,
}

pub type AddressType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdEvent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "externalId")]
    pub external_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "eventName"
    )]
    pub event_name: AdEventName,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occurredAt"
    )]
    pub occurred_at: String,
    #[serde(default, rename = "visitorId")]
    pub visitor_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identified: bool,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "valueCents")]
    pub value_cents: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub referrer: Option<String>,
    #[serde(default, rename = "clickId")]
    pub click_id: Option<String>,
    #[serde(default, rename = "utmSource")]
    pub utm_source: Option<String>,
    #[serde(default, rename = "utmMedium")]
    pub utm_medium: Option<String>,
    #[serde(default, rename = "utmCampaign")]
    pub utm_campaign: Option<String>,
    #[serde(default, rename = "utmContent")]
    pub utm_content: Option<String>,
    #[serde(default, rename = "utmTerm")]
    pub utm_term: Option<String>,
    #[serde(default, rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(default, rename = "experimentId")]
    pub experiment_id: Option<String>,
    #[serde(default, rename = "adId")]
    pub ad_id: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

pub type AdEventName = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdExperiment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "campaignId"
    )]
    pub campaign_id: String,
    #[serde(default, rename = "campaignName")]
    pub campaign_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub concept: String,
    #[serde(default)]
    pub hypothesis: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdExperimentStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "budgetCents"
    )]
    pub budget_cents: f64,
    #[serde(default, rename = "targetCpaCents")]
    pub target_cpa_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minSpendCents"
    )]
    pub min_spend_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minConversions"
    )]
    pub min_conversions: f64,
    #[serde(default, rename = "decisionDate")]
    pub decision_date: Option<String>,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default, rename = "resultReason")]
    pub result_reason: Option<String>,
    #[serde(default, rename = "decidedAt")]
    pub decided_at: Option<String>,
    #[serde(default, rename = "policySnapshot")]
    pub policy_snapshot: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "platformAdSetId")]
    pub platform_ad_set_id: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub audiences: Option<Vec<AdExperimentAudienceLink>>,
    #[serde(default)]
    pub ads: Option<Vec<AdExperimentAd>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdExperimentAd {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "creativeId"
    )]
    pub creative_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: AdPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "landingUrl")]
    pub landing_url: Option<String>,
    #[serde(default, rename = "platformAdId")]
    pub platform_ad_id: Option<String>,
    #[serde(default, rename = "platformAdSetId")]
    pub platform_ad_set_id: Option<String>,
    #[serde(default)]
    pub creative: Option<AdCreative>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdExperimentAudienceLink {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: AdAudienceType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdAudienceStatus,
    #[serde(default, rename = "platformAudienceId")]
    pub platform_audience_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "linkType"
    )]
    pub link_type: String,
}

pub type AdExperimentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdOverview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "spendCents"
    )]
    pub spend_cents: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub impressions: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub clicks: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "platformConversions"
    )]
    pub platform_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "platformRevenueCents"
    )]
    pub platform_revenue_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ownConversions"
    )]
    pub own_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ownRevenueCents"
    )]
    pub own_revenue_cents: f64,
    #[serde(default, rename = "platformCpaCents")]
    pub platform_cpa_cents: Option<f64>,
    #[serde(default, rename = "ownCpaCents")]
    pub own_cpa_cents: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub accounts: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "activeExperiments"
    )]
    pub active_experiments: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub audiences: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "syncedAudiences"
    )]
    pub synced_audiences: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "retargetingEvents"
    )]
    pub retargeting_events: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pendingActions"
    )]
    pub pending_actions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "connectedPlatforms"
    )]
    pub connected_platforms: Vec<AdPlatform>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "killSwitch"
    )]
    pub kill_switch: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub policy: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdPerformanceRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "experimentId"
    )]
    pub experiment_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "experimentName"
    )]
    pub experiment_name: String,
    #[serde(default, rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(default, rename = "campaignName")]
    pub campaign_name: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "budgetCents"
    )]
    pub budget_cents: f64,
    #[serde(default, rename = "targetCpaCents")]
    pub target_cpa_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "spendCents"
    )]
    pub spend_cents: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub impressions: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub clicks: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "platformConversions"
    )]
    pub platform_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "platformRevenueCents"
    )]
    pub platform_revenue_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ownConversions"
    )]
    pub own_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ownRevenueCents"
    )]
    pub own_revenue_cents: f64,
    #[serde(default, rename = "platformCpaCents")]
    pub platform_cpa_cents: Option<f64>,
    #[serde(default, rename = "ownCpaCents")]
    pub own_cpa_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "conversionMismatch"
    )]
    pub conversion_mismatch: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
}

pub type AdPlatform = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdPolicy {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "autoPilotLevel"
    )]
    pub auto_pilot_level: AdPolicyLevel,
    #[serde(default, rename = "maxDailySpendCents")]
    pub max_daily_spend_cents: Option<f64>,
    #[serde(default, rename = "maxMonthlySpendCents")]
    pub max_monthly_spend_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxScaleStepPercent"
    )]
    pub max_scale_step_percent: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minChangeIntervalHours"
    )]
    pub min_change_interval_hours: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "testDays"
    )]
    pub test_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "killGraceDays"
    )]
    pub kill_grace_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minSpendCents"
    )]
    pub min_spend_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minConversions"
    )]
    pub min_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bannedWords"
    )]
    pub banned_words: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "approverIds"
    )]
    pub approver_ids: Vec<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "killSwitch"
    )]
    pub kill_switch: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub persisted: bool,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type AdPolicyLevel = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdProviderCredentialField {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdProviderDefinition {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: AdPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: AdPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AdProviderStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "credentialFields"
    )]
    pub credential_fields: Vec<AdProviderCredentialField>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub capabilities: std::collections::HashMap<String, bool>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub placements: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub objectives: Vec<String>,
    #[serde(default, rename = "oauthSupported")]
    pub oauth_supported: Option<bool>,
    #[serde(default, rename = "oauthConfigured")]
    pub oauth_configured: Option<bool>,
}

pub type AdProviderStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdRecommendation {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "experimentId"
    )]
    pub experiment_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "experimentName"
    )]
    pub experiment_name: String,
    #[serde(default, rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(default, rename = "campaignName")]
    pub campaign_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub recommendation: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "budgetCents"
    )]
    pub budget_cents: f64,
    #[serde(default, rename = "recommendedBudgetCents")]
    pub recommended_budget_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "spendCents"
    )]
    pub spend_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "platformConversions"
    )]
    pub platform_conversions: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ownConversions"
    )]
    pub own_conversions: f64,
    #[serde(default, rename = "targetCpaCents")]
    pub target_cpa_cents: Option<f64>,
    #[serde(default, rename = "ownCpaCents")]
    pub own_cpa_cents: Option<f64>,
    #[serde(default, rename = "decisionDate")]
    pub decision_date: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "decisionDue"
    )]
    pub decision_due: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdsDeleteAudience {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdsStartOAuth {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdsSyncAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rows: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Affiliate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tier: AffiliateTier,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub balance: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "payoutAddress"
    )]
    pub payout_address: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub application: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AffiliateStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "inviteLinkUrl"
    )]
    pub invite_link_url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: AffiliateSettings,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub clicks: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub coupons: Vec<Coupon>,
    #[serde(default)]
    pub user: Option<User>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AffiliateSettings {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minPayoutBalance"
    )]
    pub min_payout_balance: f64,
    #[serde(default, rename = "commissionExtraPercent")]
    pub commission_extra_percent: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "customerDiscountPercent"
    )]
    pub customer_discount_percent: f64,
}

pub type AffiliateStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AffiliateTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: AffiliateTierName,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "displayName"
    )]
    pub display_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub commission: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub threshold: f64,
}

pub type AffiliateTierName = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Agent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub avatar: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<Wallet>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: AgentSettings,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(default)]
    pub character: Option<AgentCharacter>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: Room,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub blueprint: Option<Blueprint>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentActionHistoryEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub outcome: String,
    #[serde(default, rename = "outcomeDetail")]
    pub outcome_detail: Option<String>,
    #[serde(default, rename = "warpIdentifier")]
    pub warp_identifier: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentCharacter {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub system: Option<String>,
    #[serde(default)]
    pub bio: Option<String>,
}

pub type AgentEngine = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentPrivate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub avatar: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<Wallet>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: AgentSettings,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "passwordSet"
    )]
    pub password_set: bool,
    #[serde(default, rename = "phoneNumber")]
    pub phone_number: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: Room,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub blueprint: Option<Blueprint>,
    #[serde(default, rename = "justCreated")]
    pub just_created: Option<bool>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentSettings {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub auto: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "model.url"
    )]
    pub model_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "voice.output"
    )]
    pub voice_output: bool,
    #[serde(default, rename = "voice.id")]
    pub voice_id: Option<String>,
    #[serde(default, rename = "voice.provider")]
    pub voice_provider: Option<String>,
    #[serde(default, rename = "voice.cloneId")]
    pub voice_clone_id: Option<String>,
    #[serde(default, rename = "voice.cloneName")]
    pub voice_clone_name: Option<String>,
    #[serde(default, rename = "agent.gender")]
    pub agent_gender: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "proactivity.enabled"
    )]
    pub proactivity_enabled: bool,
    #[serde(default, rename = "proactivity.quietHoursStart")]
    pub proactivity_quiet_hours_start: Option<f64>,
    #[serde(default, rename = "proactivity.quietHoursEnd")]
    pub proactivity_quiet_hours_end: Option<f64>,
    #[serde(default, rename = "proactivity.maxMessagesPerDay")]
    pub proactivity_max_messages_per_day: Option<f64>,
    #[serde(default, rename = "proactivity.timezone")]
    pub proactivity_timezone: Option<String>,
    #[serde(default, rename = "proactivity.blockedBehaviors")]
    pub proactivity_blocked_behaviors: Option<Vec<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engine: AgentEngine,
    #[serde(default, rename = "training.url")]
    pub training_url: Option<String>,
    #[serde(default, rename = "training.status")]
    pub training_status: Option<String>,
    #[serde(default, rename = "training.recrawlInterval")]
    pub training_recrawl_interval: Option<f64>,
    #[serde(default)]
    pub email_provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsGetSetting {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentSimple {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub team: Option<AgentSimpleTeam>,
    #[serde(default)]
    pub settings: Option<AgentSimpleSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentSimpleSettings {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub auto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentSimpleTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsListTrustedActions {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rules: Vec<AgentTrustedActionRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsRemoveTrustedAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rules: Vec<AgentTrustedActionRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsUpsertSetting {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsVerifyPassword {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsWalletKey {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "secKey"
    )]
    pub sec_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: AgentTeamSource,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: UserRole,
    #[serde(default, rename = "grantedAt")]
    pub granted_at: Option<String>,
}

pub type AgentTeamSource = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentTrustedActionRule {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hash: String,
    #[serde(default)]
    pub r#match: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub identifier: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub agent: Option<AiCostEntryAgent>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "inputTokens"
    )]
    pub input_tokens: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "outputTokens"
    )]
    pub output_tokens: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalTokens"
    )]
    pub total_tokens: f64,
    #[serde(default, rename = "costCents")]
    pub cost_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostEntryAgent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostsResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: AiCostsSummary,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub usages: AiCostsResponseUsages,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostsResponseUsages {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub data: Vec<AiCostEntry>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub pagination: AiCostsResponseUsagesPagination,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostsResponseUsagesPagination {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "currentPage"
    )]
    pub current_page: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lastPage"
    )]
    pub last_page: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "perPage"
    )]
    pub per_page: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostsSummary {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalCostCents"
    )]
    pub total_cost_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalTokens"
    )]
    pub total_tokens: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalRequests"
    )]
    pub total_requests: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byModel"
    )]
    pub by_model: std::collections::HashMap<String, AiCostsSummaryByModelValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiCostsSummaryByModelValue {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "costCents"
    )]
    pub cost_cents: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tokens: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Alert {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub event: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contract: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub agent: Option<Agent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalyticsConfiguration {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalyticsIdentity {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub token: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "expiresAt"
    )]
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiToken {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub teams: Vec<Team>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppendKvEntryResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entryCount"
    )]
    pub entry_count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isPublic"
    )]
    pub is_public: bool,
    #[serde(default, rename = "sourceUrl")]
    pub source_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "viewCount"
    )]
    pub view_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "signupCount"
    )]
    pub signup_count: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: IngestionStatus,
    #[serde(default, rename = "sourceType")]
    pub source_type: Option<String>,
    #[serde(default, rename = "sourceProvider")]
    pub source_provider: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub hook: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "primitivesCreated"
    )]
    pub primitives_created: std::collections::HashMap<String, f64>,
    #[serde(default)]
    pub extracted: Option<AppIngestionExtracted>,
    #[serde(default, rename = "failureReason")]
    pub failure_reason: Option<String>,
    #[serde(default, rename = "lastError")]
    pub last_error: Option<String>,
    #[serde(default, rename = "processedAt")]
    pub processed_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtracted {
    #[serde(default)]
    pub memories: Option<Vec<AppIngestionExtractedMemoriesItem>>,
    #[serde(default, rename = "actionItems")]
    pub action_items: Option<Vec<AppIngestionExtractedActionItemsItem>>,
    #[serde(default)]
    pub reminders: Option<Vec<AppIngestionExtractedRemindersItem>>,
    #[serde(default)]
    pub contacts: Option<Vec<AppIngestionExtractedContactsItem>>,
    #[serde(default)]
    pub goals: Option<Vec<AppIngestionExtractedGoalsItem>>,
    #[serde(default)]
    pub documents: Option<Vec<AppIngestionExtractedDocumentsItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedActionItemsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub thought: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default, rename = "dueDate")]
    pub due_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedContactsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub thought: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedDocumentsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub thought: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedGoalsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub thought: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedMemoriesItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub thought: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppIngestionExtractedRemindersItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(default)]
    pub thought: Option<String>,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentAvailability {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default)]
    pub service: Option<AppointmentAvailabilityService>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slots: Vec<AppointmentAvailabilitySlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentAvailabilityService {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "durationMinutes")]
    pub duration_minutes: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentAvailabilitySlot {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startAt"
    )]
    pub start_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endAt"
    )]
    pub end_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentUuid"
    )]
    pub agent_uuid: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentName"
    )]
    pub agent_name: String,
    #[serde(default, rename = "serviceSlug")]
    pub service_slug: Option<String>,
    #[serde(default, rename = "periodKey")]
    pub period_key: Option<String>,
    #[serde(default, rename = "periodName")]
    pub period_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentBooking {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scheduledAt"
    )]
    pub scheduled_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scheduledEndAt"
    )]
    pub scheduled_end_at: String,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, rename = "conferenceUrl")]
    pub conference_url: Option<String>,
    #[serde(default, rename = "conferenceProvider")]
    pub conference_provider: Option<String>,
    #[serde(default, rename = "inviteUrl")]
    pub invite_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "attendeeEmail")]
    pub attendee_email: Option<String>,
    #[serde(default, rename = "attendeeName")]
    pub attendee_name: Option<String>,
    #[serde(default)]
    pub configuration: Option<Configuration>,
    #[serde(default)]
    pub quantity: Option<f64>,
    #[serde(default, rename = "couponCodes")]
    pub coupon_codes: Option<Vec<MeetingCouponRedemption>>,
    #[serde(default, rename = "bookingStatus")]
    pub booking_status: Option<String>,
    #[serde(default, rename = "bookingPhone")]
    pub booking_phone: Option<String>,
    #[serde(default, rename = "bookingNotes")]
    pub booking_notes: Option<String>,
    #[serde(default, rename = "bookingSource")]
    pub booking_source: Option<String>,
    #[serde(default, rename = "paymentStatus")]
    pub payment_status: Option<String>,
    #[serde(default, rename = "paymentUrl")]
    pub payment_url: Option<String>,
    #[serde(default, rename = "paymentAmount")]
    pub payment_amount: Option<f64>,
    #[serde(default, rename = "paymentHoldExpiresAt")]
    pub payment_hold_expires_at: Option<String>,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(default, rename = "invoiceId")]
    pub invoice_id: Option<String>,
    #[serde(default, rename = "invoiceUrl")]
    pub invoice_url: Option<String>,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default)]
    pub resources: Option<Vec<AppointmentBookingResourcesItem>>,
    #[serde(default)]
    pub forms: Option<Vec<BookingResourceForm>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentBookingResourcesItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxCapacity"
    )]
    pub max_capacity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentPolicy {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub availability: Option<std::collections::HashMap<String, Vec<String>>>,
    #[serde(default, rename = "minNoticeMinutes")]
    pub min_notice_minutes: Option<f64>,
    #[serde(default, rename = "bufferMinutes")]
    pub buffer_minutes: Option<f64>,
    #[serde(default, rename = "maxDaysAhead")]
    pub max_days_ahead: Option<f64>,
    #[serde(default, rename = "slotIntervalMinutes")]
    pub slot_interval_minutes: Option<f64>,
    #[serde(default, rename = "blockedDates")]
    pub blocked_dates: Option<Vec<String>>,
    #[serde(default)]
    pub holidays: Option<Vec<String>>,
    #[serde(default, rename = "conferenceEnabled")]
    pub conference_enabled: Option<bool>,
    #[serde(default, rename = "serviceSelectionEnabled")]
    pub service_selection_enabled: Option<bool>,
    #[serde(default, rename = "paymentEnabled")]
    pub payment_enabled: Option<bool>,
    #[serde(default, rename = "bookingCapacity")]
    pub booking_capacity: Option<f64>,
    #[serde(default, rename = "bookingCapacityUnit")]
    pub booking_capacity_unit: Option<String>,
    #[serde(default, rename = "resourceMode")]
    pub resource_mode: Option<bool>,
    #[serde(default, rename = "bookingPeriods")]
    pub booking_periods: Option<Vec<BookingPeriod>>,
    #[serde(default, rename = "occupancyMinutes")]
    pub occupancy_minutes: Option<f64>,
    #[serde(default, rename = "occupancyMinutesByGroupSize")]
    pub occupancy_minutes_by_group_size:
        Option<Vec<AppointmentPolicyOccupancyMinutesByGroupSizeItem>>,
    #[serde(default, rename = "turnoverBufferMinutes")]
    pub turnover_buffer_minutes: Option<f64>,
    #[serde(default, rename = "maxGroupSize")]
    pub max_group_size: Option<f64>,
    #[serde(default, rename = "pacingIntervalMinutes")]
    pub pacing_interval_minutes: Option<f64>,
    #[serde(default, rename = "pacingMaxGuests")]
    pub pacing_max_guests: Option<f64>,
    #[serde(default, rename = "specialHours")]
    pub special_hours: Option<Vec<AppointmentSpecialHours>>,
    #[serde(default, rename = "waitlistAutoOffer")]
    pub waitlist_auto_offer: Option<bool>,
    #[serde(default, rename = "waitlistOfferExpiryMinutes")]
    pub waitlist_offer_expiry_minutes: Option<f64>,
    #[serde(default, rename = "syncHoursFromPlace")]
    pub sync_hours_from_place: Option<bool>,
    #[serde(default, rename = "placeHoursSyncedAt")]
    pub place_hours_synced_at: Option<String>,
    #[serde(default, rename = "requireApproval")]
    pub require_approval: Option<bool>,
    #[serde(default, rename = "notificationEmail")]
    pub notification_email: Option<String>,
    #[serde(default, rename = "cancellationNotice")]
    pub cancellation_notice: Option<String>,
    #[serde(default, rename = "emailClosing")]
    pub email_closing: Option<String>,
    #[serde(default, rename = "reminderOffsets")]
    pub reminder_offsets: Option<Vec<f64>>,
    #[serde(default, rename = "emailReminderOffsets")]
    pub email_reminder_offsets: Option<Vec<f64>>,
    #[serde(default, rename = "reminderChannels")]
    pub reminder_channels: Option<Vec<CampaignChannelId>>,
    #[serde(default, rename = "depositEnabled")]
    pub deposit_enabled: Option<bool>,
    #[serde(default, rename = "depositMinGroupSize")]
    pub deposit_min_group_size: Option<f64>,
    #[serde(default, rename = "depositAmount")]
    pub deposit_amount: Option<f64>,
    #[serde(default, rename = "depositHoldMinutes")]
    pub deposit_hold_minutes: Option<f64>,
    #[serde(default, rename = "depositForfeitOnNoShow")]
    pub deposit_forfeit_on_no_show: Option<bool>,
    #[serde(default, rename = "depositRefundWindowHours")]
    pub deposit_refund_window_hours: Option<f64>,
    #[serde(default)]
    pub agent: Option<Agent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentPolicyOccupancyMinutesByGroupSizeItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minGroupSize"
    )]
    pub min_group_size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occupancyMinutes"
    )]
    pub occupancy_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentRequest {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, rename = "requesterName")]
    pub requester_name: Option<String>,
    #[serde(default, rename = "requesterEmail")]
    pub requester_email: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, rename = "durationMinutes")]
    pub duration_minutes: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "failureReason")]
    pub failure_reason: Option<String>,
    #[serde(default, rename = "preferredWindows")]
    pub preferred_windows: Option<Vec<AppointmentRequestPreferredWindowsItem>>,
    #[serde(default)]
    pub service: Option<Service>,
    #[serde(default)]
    pub meeting: Option<Meeting>,
    #[serde(default)]
    pub agent: Option<Agent>,
    #[serde(default)]
    pub configuration: Option<Configuration>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentRequestPreferredWindowsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub start: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentsDeleteResourceBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentsDeleteTimeBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentSpecialHours {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub closed: bool,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub periods: Vec<AppointmentSpecialHoursPeriod>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentSpecialHoursPeriod {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub start: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub end: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lastBooking"
    )]
    pub last_booking: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "slotIntervalMinutes"
    )]
    pub slot_interval_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occupancyMinutes"
    )]
    pub occupancy_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxGroupSize"
    )]
    pub max_group_size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentStaff {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileImageUrl"
    )]
    pub profile_image_url: String,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppointmentTimeBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startAt"
    )]
    pub start_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endAt"
    )]
    pub end_at: String,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, rename = "staffId")]
    pub staff_id: Option<String>,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Artifact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ArtifactType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ArtifactStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub blocks: Option<Vec<ArtifactBlock>>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasPassword"
    )]
    pub has_password: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub links: Vec<ArtifactLink>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(default)]
    pub contact: Option<ArtifactContactSummary>,
    #[serde(default, rename = "deliveredAt")]
    pub delivered_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtifactBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ArtifactBlockType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub data: std::collections::HashMap<String, serde_json::Value>,
}

pub type ArtifactBlockType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtifactContactSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
}

pub type ArtifactDeliverIntegration = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtifactDelivery {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactId"
    )]
    pub contact_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub integration: ArtifactDeliverIntegration,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
    #[serde(default, rename = "artifactIds")]
    pub artifact_ids: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "deliveredAt"
    )]
    pub delivered_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtifactDeliveryPreview {
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub integration: ArtifactDeliverIntegration,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtifactLink {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default)]
    pub label: Option<String>,
}

pub type ArtifactStatus = String;

pub type ArtifactType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegister {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub categories: Vec<AssetRegisterCategoryRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub assets: Vec<AssetRegisterAssetRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub totals: AssetRegisterMovements,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reconciliation: AssetRegisterReconciliation,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterAssetRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCost"
    )]
    pub opening_cost: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub additions: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub disposals: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCost"
    )]
    pub closing_cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCumulative"
    )]
    pub opening_cumulative: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub depreciation: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "disposalCumulative"
    )]
    pub disposal_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCumulative"
    )]
    pub closing_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingBookValue"
    )]
    pub opening_book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingBookValue"
    )]
    pub closing_book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assetId"
    )]
    pub asset_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "categoryLabel"
    )]
    pub category_label: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "acquiredOn"
    )]
    pub acquired_on: String,
    #[serde(default, rename = "disposedOn")]
    pub disposed_on: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: FixedAssetStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "residualValue"
    )]
    pub residual_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usefulLifeMonths"
    )]
    pub useful_life_months: f64,
    #[serde(default, rename = "remainingLifeMonths")]
    pub remaining_life_months: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depreciationMethod"
    )]
    pub depreciation_method: DepreciationMethod,
    #[serde(default, rename = "disposalProceeds")]
    pub disposal_proceeds: Option<f64>,
    #[serde(default, rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(default, rename = "accountCode")]
    pub account_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterCategoryRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCost"
    )]
    pub opening_cost: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub additions: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub disposals: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCost"
    )]
    pub closing_cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCumulative"
    )]
    pub opening_cumulative: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub depreciation: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "disposalCumulative"
    )]
    pub disposal_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCumulative"
    )]
    pub closing_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingBookValue"
    )]
    pub opening_book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingBookValue"
    )]
    pub closing_book_value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterMovements {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCost"
    )]
    pub opening_cost: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub additions: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub disposals: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCost"
    )]
    pub closing_cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingCumulative"
    )]
    pub opening_cumulative: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub depreciation: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "disposalCumulative"
    )]
    pub disposal_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingCumulative"
    )]
    pub closing_cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingBookValue"
    )]
    pub opening_book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "closingBookValue"
    )]
    pub closing_book_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterReconciliation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub accounts: Vec<AssetRegisterReconciliationAccount>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub depreciation: AssetRegisterReconciliationDepreciation,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub matches: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterReconciliationAccount {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountId"
    )]
    pub account_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub register: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub ledger: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub matches: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetRegisterReconciliationDepreciation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub register: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub ledger: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub matches: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudienceGrowthPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactsAdded"
    )]
    pub contacts_added: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subscribed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unsubscribed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub suppressed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudienceGrowthReport {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub interval: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub totals: AudienceGrowthReportTotals,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub series: Vec<AudienceGrowthPoint>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sources: Vec<AudienceGrowthReportSourcesItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudienceGrowthReportSourcesItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudienceGrowthReportTotals {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub audience: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactsAdded"
    )]
    pub contacts_added: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subscribed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unsubscribed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub suppressed: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "netGrowth"
    )]
    pub net_growth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuditLogEvent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "correlationId"
    )]
    pub correlation_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub action: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub event: String,
    #[serde(default, rename = "subjectType")]
    pub subject_type: Option<String>,
    #[serde(default, rename = "subjectId")]
    pub subject_id: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<f64>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "agentId")]
    pub agent_id: Option<String>,
    #[serde(default, rename = "approvedByUserId")]
    pub approved_by_user_id: Option<f64>,
    #[serde(default, rename = "approvedByUserName")]
    pub approved_by_user_name: Option<String>,
    #[serde(default, rename = "approvalId")]
    pub approval_id: Option<String>,
    #[serde(default, rename = "warpExecutionId")]
    pub warp_execution_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default)]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default, rename = "userAgent")]
    pub user_agent: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthApiTokenResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "plainTextToken"
    )]
    pub plain_text_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthAppTokenResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthConfirmCodeResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "authUrl"
    )]
    pub auth_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthLoginResponse {
    #[serde(default)]
    pub user: Option<UserPrivate>,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthNativeSessionResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub token: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub user: AuthUser,
    #[serde(default)]
    pub team: Option<AuthNativeSessionResponseTeam>,
    #[serde(default)]
    pub contact: Option<AuthUser>,
    #[serde(default)]
    pub table: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthNativeSessionResponseTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthPortalSessionResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthUser {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default, rename = "hasProfileImage")]
    pub has_profile_image: bool,
    #[serde(default, rename = "profileImageUrl")]
    pub profile_image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Automation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "triggerType"
    )]
    pub trigger_type: AutomationTriggerType,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "triggerConfig"
    )]
    pub trigger_config: AutomationTriggerConfig,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default)]
    pub agent: Option<AgentSimple>,
    #[serde(default)]
    pub actions: Option<Vec<AutomationAction>>,
    #[serde(default, rename = "activeEnrollmentsCount")]
    pub active_enrollments_count: Option<f64>,
    #[serde(default, rename = "completedEnrollmentsCount")]
    pub completed_enrollments_count: Option<f64>,
    #[serde(default, rename = "skippedEnrollmentsCount")]
    pub skipped_enrollments_count: Option<f64>,
    #[serde(default, rename = "erroredEnrollmentsCount")]
    pub errored_enrollments_count: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: AutomationActionType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub config: AutomationActionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationActionConfig {
    #[serde(default, rename = "delayMinutes")]
    pub delay_minutes: Option<f64>,
    #[serde(default, rename = "warpId")]
    pub warp_id: Option<String>,
    #[serde(default)]
    pub inputs: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub outputs: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub when: Option<Vec<AutomationActionConfigWhenItem>>,
    #[serde(default, rename = "thenPosition")]
    pub then_position: Option<f64>,
    #[serde(default, rename = "elsePosition")]
    pub else_position: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationActionConfigWhenItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub operator: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

pub type AutomationActionType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationAudiencePreview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sendable: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "willSkip"
    )]
    pub will_skip: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reasons: std::collections::HashMap<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sampleContactIds"
    )]
    pub sample_contact_ids: Vec<String>,
    #[serde(default)]
    pub channel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationEnrollment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "automationId"
    )]
    pub automation_id: String,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub contact: Option<AutomationEnrollmentContact>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: AutomationEnrollmentStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "currentPosition"
    )]
    pub current_position: f64,
    #[serde(default, rename = "enteredAt")]
    pub entered_at: Option<String>,
    #[serde(default, rename = "eligibleAt")]
    pub eligible_at: Option<String>,
    #[serde(default, rename = "sentAt")]
    pub sent_at: Option<String>,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default, rename = "skippedAt")]
    pub skipped_at: Option<String>,
    #[serde(default, rename = "skipReason")]
    pub skip_reason: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationEnrollmentContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

pub type AutomationEnrollmentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalAutomations"
    )]
    pub total_automations: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "enabledAutomations"
    )]
    pub enabled_automations: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "activeEnrollments"
    )]
    pub active_enrollments: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "emailsSent"
    )]
    pub emails_sent: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "completedEnrollments"
    )]
    pub completed_enrollments: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "erroredEnrollments"
    )]
    pub errored_enrollments: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationTriggerConfig {
    #[serde(default, rename = "propKey")]
    pub prop_key: Option<String>,
    #[serde(default, rename = "propValue")]
    pub prop_value: Option<AutomationTriggerConfigPropValue>,
    #[serde(default, rename = "segmentId")]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub birthday: Option<BirthdayTriggerConfig>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub trigger: Option<AutomationTriggerConfigTrigger>,
    #[serde(default, rename = "hookId")]
    pub hook_id: Option<String>,
    #[serde(default)]
    pub funnel: Option<String>,
    #[serde(default, rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub step: Option<String>,
    #[serde(default)]
    pub on: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AutomationTriggerConfigPropValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Boolean2(bool),
}

impl Default for AutomationTriggerConfigPropValue {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationTriggerConfigTrigger {
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub when: Option<Vec<AutomationTriggerConfigTriggerWhenItem>>,
    #[serde(default)]
    pub inputs: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationTriggerConfigTriggerWhenItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub operator: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

pub type AutomationTriggerType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackendWarpBrand {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<BackendWarpBrandDescription>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default, rename = "isPublic")]
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BackendWarpBrandDescription {
    String(String),
    Variant2(std::collections::HashMap<String, String>),
}

impl Default for BackendWarpBrandDescription {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackendWarpCreateResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default)]
    pub brand: Option<BackendWarpBrand>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub definition: WarpDefinition,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackendWarpUpdateResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub iban: String,
    #[serde(default)]
    pub bic: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: BankAccountProvider,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openingBalance"
    )]
    pub opening_balance: f64,
    #[serde(default, rename = "openingBalanceDate")]
    pub opening_balance_date: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "ledgerAccountId"
    )]
    pub ledger_account_id: String,
    #[serde(default, rename = "ledgerAccountCode")]
    pub ledger_account_code: Option<String>,
    #[serde(default, rename = "importMapping")]
    pub import_mapping: Option<std::collections::HashMap<String, String>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

pub type BankAccountProvider = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImport {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bankAccountId"
    )]
    pub bank_account_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, rename = "fileName")]
    pub file_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "importedCount"
    )]
    pub imported_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "skippedCount"
    )]
    pub skipped_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "duplicateCount"
    )]
    pub duplicate_count: f64,
    #[serde(default, rename = "createdBy")]
    pub created_by: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImporter {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub file: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub live: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImportIssue {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
    #[serde(default)]
    pub line: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImportPreview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub headers: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rows: Vec<BankImportRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub errors: Vec<BankImportIssue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warnings: Vec<BankImportIssue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skipped: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requiresMapping"
    )]
    pub requires_mapping: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImportResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub import: BankImport,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub errors: Vec<BankImportIssue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warnings: Vec<BankImportIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankImportRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookedAt"
    )]
    pub booked_at: String,
    #[serde(default, rename = "valueDate")]
    pub value_date: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, rename = "counterpartyName")]
    pub counterparty_name: Option<String>,
    #[serde(default, rename = "counterpartyIban")]
    pub counterparty_iban: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default, rename = "endToEndId")]
    pub end_to_end_id: Option<String>,
    #[serde(default, rename = "externalId")]
    pub external_id: Option<String>,
    #[serde(default, rename = "rawPayload")]
    pub raw_payload: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BankTransaction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bankAccountId"
    )]
    pub bank_account_id: String,
    #[serde(default, rename = "bankAccountName")]
    pub bank_account_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookedAt"
    )]
    pub booked_at: String,
    #[serde(default, rename = "valueDate")]
    pub value_date: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, rename = "counterpartyName")]
    pub counterparty_name: Option<String>,
    #[serde(default, rename = "counterpartyIban")]
    pub counterparty_iban: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default, rename = "endToEndId")]
    pub end_to_end_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "externalId"
    )]
    pub external_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: BankTransactionStatus,
    #[serde(default, rename = "rawPayload")]
    pub raw_payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

pub type BankTransactionStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchImportResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub received: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub review: Vec<BatchImportResultReviewItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub errors: Vec<BatchImportResultErrorsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchImportResultErrorsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub row: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchImportResultReviewItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchRecallRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fulfillmentLotId"
    )]
    pub fulfillment_lot_id: f64,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderReference"
    )]
    pub order_reference: String,
    #[serde(default, rename = "orderStatus")]
    pub order_status: Option<String>,
    #[serde(default, rename = "customerName")]
    pub customer_name: Option<String>,
    #[serde(default, rename = "customerEmail")]
    pub customer_email: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lotCode"
    )]
    pub lot_code: String,
    #[serde(default, rename = "batchId")]
    pub batch_id: Option<f64>,
    #[serde(default, rename = "bestBefore")]
    pub best_before: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, rename = "shippedAt")]
    pub shipped_at: Option<String>,
    #[serde(default, rename = "fulfillmentId")]
    pub fulfillment_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BillingCheckout {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BillingDisconnectPaymentAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub disconnected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BillingPayOrder {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BirthdayTriggerConfig {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "offsetDays"
    )]
    pub offset_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sendTime"
    )]
    pub send_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Blueprint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: BlueprintTeam,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: BlueprintSettings,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "documentCount"
    )]
    pub document_count: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub verified: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locales: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub screenshots: Vec<String>,
}

pub type BlueprintOnboardingStep = String;

pub type BlueprintRedirect = Option<String>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlueprintSettings {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<String>,
    #[serde(default)]
    pub character: Option<Character>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tasks: Vec<BlueprintTask>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub shortcuts: Vec<BlueprintShortcut>,
    #[serde(default, rename = "messages.initial")]
    pub messages_initial: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "messages.general"
    )]
    pub messages_general: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub onboarding: Vec<BlueprintOnboardingStep>,
    #[serde(default)]
    pub redirect: Option<BlueprintRedirect>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlueprintShortcut {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlueprintTask {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "cronExpression"
    )]
    pub cron_expression: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlueprintTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub logo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingArea {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sort: f64,
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingLayout {
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub areas: Vec<BookingArea>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub resources: Vec<BookingResource>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingPeriod {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub days: Vec<Weekday>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub start: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub end: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lastBooking"
    )]
    pub last_booking: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "slotIntervalMinutes"
    )]
    pub slot_interval_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occupancyMinutes"
    )]
    pub occupancy_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxGroupSize"
    )]
    pub max_group_size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingReport {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: BookingReportSummary,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byPeriod"
    )]
    pub by_period: Vec<BookingReportByPeriodItem>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bySource"
    )]
    pub by_source: Vec<BookingReportBySourceItem>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byDay"
    )]
    pub by_day: Vec<BookingReportByDayItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingReportByDayItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookings: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guests: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "noShows"
    )]
    pub no_shows: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingReportByPeriodItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookings: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guests: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingReportBySourceItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookings: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guests: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingReportSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookings: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guests: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cancelled: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "noShow"
    )]
    pub no_show: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub completed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub arrived: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "avgGroupSize"
    )]
    pub avg_group_size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "noShowRate"
    )]
    pub no_show_rate: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "cancellationRate"
    )]
    pub cancellation_rate: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occupancyRate"
    )]
    pub occupancy_rate: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "resourceCount"
    )]
    pub resource_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "openMinutes"
    )]
    pub open_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allocatedMinutes"
    )]
    pub allocated_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingResource {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kind: String,
    #[serde(default)]
    pub shape: Option<String>,
    #[serde(default)]
    pub rotation: Option<f64>,
    #[serde(default, rename = "areaId")]
    pub area_id: Option<String>,
    #[serde(default, rename = "areaName")]
    pub area_name: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minCapacity"
    )]
    pub min_capacity: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxCapacity"
    )]
    pub max_capacity: f64,
    #[serde(default, rename = "joinGroup")]
    pub join_group: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub combinable: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sort: f64,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingResourceBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "areaId")]
    pub area_id: Option<String>,
    #[serde(default, rename = "areaName")]
    pub area_name: Option<String>,
    #[serde(default, rename = "resourceId")]
    pub resource_id: Option<String>,
    #[serde(default, rename = "resourceLabel")]
    pub resource_label: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsAt"
    )]
    pub starts_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endsAt"
    )]
    pub ends_at: String,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookingResourceForm {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandBackend {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hash: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub logo: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub colors: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub urls: BrandBackendUrls,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locales: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warps: Vec<WarpBackend>,
    #[serde(default, rename = "isTeamOwned")]
    pub is_team_owned: Option<bool>,
    #[serde(default, rename = "isPublic")]
    pub is_public: Option<bool>,
    #[serde(default, rename = "inviteCode")]
    pub invite_code: Option<String>,
    #[serde(default)]
    pub source: Option<BrandSourceConfig>,
    #[serde(default)]
    pub contract: Option<String>,
    #[serde(default, rename = "isContractBrand")]
    pub is_contract_brand: Option<bool>,
    #[serde(default)]
    pub meta: Option<BrandBackendMeta>,
    #[serde(default)]
    pub external: Option<BrandBackendExternal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandBackendExternal {
    #[serde(default)]
    pub mcp: Option<String>,
    #[serde(default)]
    pub integrations: Option<BrandBackendExternalIntegrations>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandBackendExternalIntegrations {
    #[serde(default)]
    pub openai: Option<BrandIntegration>,
    #[serde(default)]
    pub grok: Option<BrandIntegration>,
    #[serde(default)]
    pub claude: Option<BrandIntegration>,
    #[serde(default)]
    pub codex: Option<BrandIntegration>,
    #[serde(default)]
    pub cursor: Option<BrandIntegration>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandBackendMeta {
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandBackendUrls {
    #[serde(default)]
    pub web: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandIntegration {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: BrandIntegrationProvider,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub available: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "primaryAction"
    )]
    pub primary_action: BrandIntegrationAction,
    #[serde(default, rename = "secondaryAction")]
    pub secondary_action: Option<BrandIntegrationAction>,
    #[serde(default, rename = "sourceUrl")]
    pub source_url: Option<String>,
    #[serde(default, rename = "fallbackUrl")]
    pub fallback_url: Option<String>,
    #[serde(default)]
    pub notes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandIntegrationAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: String,
}

pub type BrandIntegrationProvider = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandSiteConfig {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default)]
    pub auth: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "indexPath"
    )]
    pub index_path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub routes: Vec<SiteRoute>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandSourceConfig {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default)]
    pub chain: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub contract: Option<String>,
    #[serde(default)]
    pub endpoints: Option<Vec<String>>,
}

pub type BundleFulfillmentMode = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ByokProviderConfig {
    #[serde(default, rename = "apiKey")]
    pub api_key: Option<String>,
    #[serde(default, rename = "accessKey")]
    pub access_key: Option<String>,
    #[serde(default, rename = "secretKey")]
    pub secret_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ByokProviders {
    #[serde(default)]
    pub openai: Option<ByokProviderConfig>,
    #[serde(default)]
    pub anthropic: Option<ByokProviderConfig>,
    #[serde(default)]
    pub google: Option<ByokProviderConfig>,
    #[serde(default)]
    pub xai: Option<ByokProviderConfig>,
    #[serde(default)]
    pub klingai: Option<ByokProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CalendarFeed {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub publish: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub properties: std::collections::HashMap<String, String>,
    #[serde(default, rename = "lastSyncedAt")]
    pub last_synced_at: Option<String>,
    #[serde(default, rename = "lastErrorAt")]
    pub last_error_at: Option<String>,
    #[serde(default, rename = "lastError")]
    pub last_error: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CalendarFeedSyncResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub feed: CalendarFeed,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub created: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub updated: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub archived: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unchanged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CalendarStatus {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub connected: bool,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, rename = "providerDisplayName")]
    pub provider_display_name: Option<String>,
    #[serde(default, rename = "accountEmail")]
    pub account_email: Option<String>,
    #[serde(default, rename = "lastSynced")]
    pub last_synced: Option<String>,
    #[serde(default, rename = "tokenHealthy")]
    pub token_healthy: Option<bool>,
    #[serde(default, rename = "upcomingEvents")]
    pub upcoming_events: Option<Vec<CalendarStatusUpcomingEventsItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CalendarStatusUpcomingEventsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startAt"
    )]
    pub start_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endAt"
    )]
    pub end_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allDay"
    )]
    pub all_day: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Campaign {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub channel: CampaignChannelId,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default, rename = "subjectB")]
    pub subject_b: Option<String>,
    #[serde(default, rename = "variantStats")]
    pub variant_stats: Option<CampaignVariantStats>,
    #[serde(default)]
    pub preheader: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub blocks: Option<Vec<EmailBlock>>,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, rename = "openedCount")]
    pub opened_count: Option<f64>,
    #[serde(default, rename = "clickedCount")]
    pub clicked_count: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub approval: CampaignApproval,
    #[serde(default)]
    pub agent: Option<AgentSimple>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, rename = "segmentId")]
    pub segment_id: Option<String>,
    #[serde(default, rename = "contactIds")]
    pub contact_ids: Option<Vec<String>>,
    #[serde(default, rename = "installIds")]
    pub install_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CampaignStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalCount"
    )]
    pub total_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "remainingCount"
    )]
    pub remaining_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sentCount"
    )]
    pub sent_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "failedCount"
    )]
    pub failed_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "skippedCount"
    )]
    pub skipped_count: f64,
    #[serde(default, rename = "skipReasons")]
    pub skip_reasons: Option<CampaignSkipReasons>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignApproval {
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub placeholders: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "templateParams"
    )]
    pub template_params: std::collections::HashMap<String, String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "aiParams"
    )]
    pub ai_params: std::collections::HashMap<String, String>,
    #[serde(default, rename = "externalStatus")]
    pub external_status: Option<String>,
    #[serde(default, rename = "rejectionReason")]
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignAudiencePreview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sendable: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "willSkip"
    )]
    pub will_skip: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reasons: CampaignSkipReasons,
}

pub type CampaignChannelId = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignChannelStatus {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub channels: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignRecipient {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default, rename = "pushStatus")]
    pub push_status: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CampaignRecipientStatus,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, rename = "skipReason")]
    pub skip_reason: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub retryable: bool,
    #[serde(default, rename = "sentAt")]
    pub sent_at: Option<String>,
    #[serde(default, rename = "openedAt")]
    pub opened_at: Option<String>,
    #[serde(default, rename = "clickedAt")]
    pub clicked_at: Option<String>,
}

pub type CampaignRecipientStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignSkipReasons {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub pending_consent: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub opted_out: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub missing_channel: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub suppressed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub approval_skipped: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignsRetry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub retried: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalCampaigns"
    )]
    pub total_campaigns: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "draftCampaigns"
    )]
    pub draft_campaigns: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalSent"
    )]
    pub total_sent: f64,
    #[serde(default, rename = "totalOpened")]
    pub total_opened: Option<f64>,
    #[serde(default, rename = "totalClicked")]
    pub total_clicked: Option<f64>,
    #[serde(default, rename = "activeCampaigns")]
    pub active_campaigns: Option<f64>,
    #[serde(default, rename = "campaignLimit")]
    pub campaign_limit: Option<f64>,
}

pub type CampaignStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignSubscription {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignTemplate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub channel: CampaignChannelId,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default, rename = "subjectB")]
    pub subject_b: Option<String>,
    #[serde(default)]
    pub preheader: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub blocks: Option<Vec<EmailBlock>>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "templateParams"
    )]
    pub template_params: std::collections::HashMap<String, String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "aiParams"
    )]
    pub ai_params: std::collections::HashMap<String, String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignVariantStats {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub a: CampaignVariantStatsA,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub b: CampaignVariantStatsB,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignVariantStatsA {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sent: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub opened: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub clicked: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CampaignVariantStatsB {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sent: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub opened: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub clicked: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Card {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub inputs: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub order: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Cart {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub taxes: CartTaxes,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<CartItem>,
    #[serde(default)]
    pub coupon: Option<Coupon>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "couponDiscount"
    )]
    pub coupon_discount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CartCheckout {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CartItem {
    #[serde(default, rename = "cartLineId")]
    pub cart_line_id: Option<f64>,
    #[serde(default, rename = "bundleContents")]
    pub bundle_contents: Option<Vec<CartItemBundleContentsItem>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub configuration: Option<Configuration>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default)]
    pub product: Option<Product>,
    #[serde(default)]
    pub digital: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CartItemBundleContentsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CartTaxes {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Challenge {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub target: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub progress: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "progressPercent"
    )]
    pub progress_percent: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub completed: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "xpReward"
    )]
    pub xp_reward: f64,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeArContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "modelUrl"
    )]
    pub model_url: String,
    #[serde(default, rename = "usdzUrl")]
    pub usdz_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub fallback: ChallengeMedia,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub choices: Vec<ChallengeText>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeAudioContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "audioUrl"
    )]
    pub audio_url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub transcript: ChallengeText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub choices: Vec<ChallengeText>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeCodeContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeComparisonContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub before: ChallengeMedia,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub after: ChallengeMedia,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "beforeLabel"
    )]
    pub before_label: ChallengeText,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "afterLabel"
    )]
    pub after_label: ChallengeText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeCompletion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub context: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contact: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default)]
    pub location: Option<ChallengeCompletionLocation>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "verifiedAt"
    )]
    pub verified_at: String,
    #[serde(default)]
    pub award: Option<ChallengeCompletionAward>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeCompletionAward {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(default, rename = "lastError")]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeCompletionLocation {
    #[serde(default)]
    pub lat: Option<f64>,
    #[serde(default)]
    pub lng: Option<f64>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub accuracy: Option<f64>,
    #[serde(default)]
    pub timestamp: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChallengeContent {
    ChallengeQuizContent(ChallengeQuizContent),
    ChallengeAudioContent(ChallengeAudioContent),
    ChallengeArContent(ChallengeArContent),
    ChallengeCodeContent(ChallengeCodeContent),
    ChallengeOrderingContent(ChallengeOrderingContent),
    ChallengeImageSearchContent(ChallengeImageSearchContent),
    ChallengeComparisonContent(ChallengeComparisonContent),
    ChallengePhotoContent(ChallengePhotoContent),
    ChallengeReviewContent(ChallengeReviewContent),
}

impl Default for ChallengeContent {
    fn default() -> Self {
        Self::ChallengeQuizContent(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeContext {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub reward: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub contact: Option<String>,
    #[serde(default)]
    pub challenges: Option<Vec<ChallengeContextChallengesItem>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeContextChallengesItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "policy")]
pub enum ChallengeEvaluation {
    #[serde(rename = "choice")]
    Choice {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        answer: f64,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "code")]
    Code {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        answers: Vec<String>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "ordering")]
    Ordering {
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "correctOrder"
        )]
        correct_order: Vec<String>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "image_search")]
    ImageSearch {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        targets: Vec<ChallengeRecordEvaluationTargetsItem>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "self_report")]
    SelfReport,
    #[serde(rename = "review")]
    Review,
}

impl Default for ChallengeEvaluation {
    fn default() -> Self {
        Self::Choice {
            answer: Default::default(),
            max_attempts: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeImageSearchContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub image: ChallengeMedia,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ChallengeImageSearchContentItemsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeImageSearchContentItemsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: ChallengeText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeMedia {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub alt: ChallengeText,
    #[serde(default)]
    pub credit: Option<String>,
    #[serde(default, rename = "sourceUrl")]
    pub source_url: Option<String>,
    #[serde(default, rename = "licenseUrl")]
    pub license_url: Option<String>,
    #[serde(default)]
    pub resized: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeOrderingContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ChallengeOrderingContentItemsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeOrderingContentItemsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: ChallengeText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeParticipation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub challenge: String,
    #[serde(default, rename = "challengeSlug")]
    pub challenge_slug: Option<String>,
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub contact: Option<String>,
    #[serde(default)]
    pub version: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ChallengeParticipationStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub attempts: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startedAt"
    )]
    pub started_at: String,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default, rename = "lastSubmission")]
    pub last_submission: Option<ChallengeSubmission>,
}

pub type ChallengeParticipationStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengePhotoContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub instructions: ChallengeText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeQuizContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub choices: Vec<ChallengeText>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeRecord {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub version: Option<f64>,
    #[serde(default)]
    pub content: Option<ChallengeRecordContent>,
    #[serde(default)]
    pub evaluation: Option<ChallengeRecordEvaluation>,
    #[serde(default, rename = "currentVersion")]
    pub current_version: Option<ChallengeVersion>,
    #[serde(default, rename = "draftVersion")]
    pub draft_version: Option<ChallengeVersion>,
    #[serde(default)]
    pub versions: Option<Vec<ChallengeVersion>>,
    #[serde(default, rename = "pendingReviews")]
    pub pending_reviews: Option<f64>,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChallengeRecordContent {
    ChallengeQuizContent(ChallengeQuizContent),
    ChallengeAudioContent(ChallengeAudioContent),
    ChallengeArContent(ChallengeArContent),
    ChallengeCodeContent(ChallengeCodeContent),
    ChallengeOrderingContent(ChallengeOrderingContent),
    ChallengeImageSearchContent(ChallengeImageSearchContent),
    ChallengeComparisonContent(ChallengeComparisonContent),
    ChallengePhotoContent(ChallengePhotoContent),
    ChallengeReviewContent(ChallengeReviewContent),
}

impl Default for ChallengeRecordContent {
    fn default() -> Self {
        Self::ChallengeQuizContent(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "policy")]
pub enum ChallengeRecordEvaluation {
    #[serde(rename = "choice")]
    Choice {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        answer: f64,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "code")]
    Code {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        answers: Vec<String>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "ordering")]
    Ordering {
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "correctOrder"
        )]
        correct_order: Vec<String>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "image_search")]
    ImageSearch {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        targets: Vec<ChallengeRecordEvaluationTargetsItem>,
        #[serde(default, rename = "maxAttempts")]
        max_attempts: Option<f64>,
    },
    #[serde(rename = "self_report")]
    SelfReport,
    #[serde(rename = "review")]
    Review,
}

impl Default for ChallengeRecordEvaluation {
    fn default() -> Self {
        Self::Choice {
            answer: Default::default(),
            max_attempts: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeRecordEvaluationTargetsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub x: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub y: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub radius: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeReviewContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub prompt: ChallengeText,
    #[serde(default)]
    pub fact: Option<String>,
    #[serde(default)]
    pub preview: Option<ChallengeMedia>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default)]
    pub instructions: Option<ChallengeReviewContentInstructions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChallengeReviewContentInstructions {
    String(String),
    Record(std::collections::HashMap<String, String>),
}

impl Default for ChallengeReviewContentInstructions {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Challenges {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub daily: Vec<Challenge>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub weekly: Vec<Challenge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeSubmission {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub participation: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub attempt: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub result: ChallengeSubmissionResult,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub verification: ChallengeVerification,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub score: f64,
    #[serde(default)]
    pub feedback: Option<String>,
    #[serde(default)]
    pub contact: Option<ChallengeSubmissionContact>,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
    #[serde(default, rename = "resultData")]
    pub result_data: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "reviewedAt")]
    pub reviewed_at: Option<String>,
    #[serde(default, rename = "reviewNote")]
    pub review_note: Option<String>,
    #[serde(default, rename = "reviewedBy")]
    pub reviewed_by: Option<String>,
    #[serde(default)]
    pub reviews: Option<Vec<ChallengeSubmissionReviewsItem>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeSubmissionContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

pub type ChallengeSubmissionResult = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeSubmissionReviewsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub decision: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub reviewer: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChallengeText {
    String(String),
    Record(std::collections::HashMap<String, String>),
}

impl Default for ChallengeText {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

pub type ChallengeVerification = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeVersion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: ChallengeContent,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub evaluation: ChallengeEvaluation,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChangelogEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Character {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub system: String,
    #[serde(default)]
    pub bio: Option<CharacterBio>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CharacterBio {
    String(String),
    Variant2(std::collections::HashMap<String, String>),
}

impl Default for CharacterBio {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckoutPreview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub totals: CheckoutPreviewTotals,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckoutPreviewTotals {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shippingFee"
    )]
    pub shipping_fee: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default)]
    pub discount: Option<f64>,
    #[serde(default, rename = "couponCode")]
    pub coupon_code: Option<String>,
    #[serde(default)]
    pub tax: Option<f64>,
    #[serde(default, rename = "taxBreakdown")]
    pub tax_breakdown: Option<Vec<TaxBreakdownRow>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckoutSnapshot {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fulfillmentMethod"
    )]
    pub fulfillment_method: FulfillmentMethod,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub totals: CheckoutSnapshotTotals,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "expiresAt"
    )]
    pub expires_at: String,
    #[serde(default, rename = "accessToken")]
    pub access_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckoutSnapshotTotals {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shippingFee"
    )]
    pub shipping_fee: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default)]
    pub discount: Option<f64>,
    #[serde(default, rename = "couponCode")]
    pub coupon_code: Option<String>,
    #[serde(default)]
    pub tax: Option<f64>,
    #[serde(default, rename = "taxBreakdown")]
    pub tax_breakdown: Option<Vec<TaxBreakdownRow>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckoutValidateCoupon {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub discount: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "eligibleSubtotal"
    )]
    pub eligible_subtotal: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientProposal {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locale: String,
    #[serde(default)]
    pub team: Option<ProposalShareTeam>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, rename = "clientName")]
    pub client_name: Option<String>,
    #[serde(default, rename = "clientLogo")]
    pub client_logo: Option<String>,
    #[serde(default)]
    pub objective: Option<String>,
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default, rename = "nextStep")]
    pub next_step: Option<String>,
    #[serde(default)]
    pub agreements: Option<String>,
    #[serde(default, rename = "paymentMilestones")]
    pub payment_milestones: Option<Vec<ProposalPaymentMilestone>>,
    #[serde(default, rename = "validUntil")]
    pub valid_until: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ClientProposalStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceMode"
    )]
    pub price_mode: OrderPriceMode,
    #[serde(default)]
    pub coupon: Option<Coupon>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "couponItemIds"
    )]
    pub coupon_item_ids: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "selectedItemIds"
    )]
    pub selected_item_ids: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ProposalItem>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shareUrl"
    )]
    pub share_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactId"
    )]
    pub contact_id: String,
    #[serde(default)]
    pub contact: Option<Contact>,
    #[serde(default, rename = "couponId")]
    pub coupon_id: Option<String>,
    #[serde(default, rename = "quoteId")]
    pub quote_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasPassword"
    )]
    pub has_password: bool,
    #[serde(default, rename = "sentAt")]
    pub sent_at: Option<String>,
    #[serde(default, rename = "convertedAt")]
    pub converted_at: Option<String>,
}

pub type ClientProposalStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CommissionAgreement {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "recipientTeam"
    )]
    pub recipient_team: CommissionAgreementRecipientTeam,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CommissionAgreementRecipientTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
}

pub type Configuration = std::collections::HashMap<String, serde_json::Value>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Contact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<Wallet>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub birthday: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub socials: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub props: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub settings: Option<ContactSettings>,
    #[serde(default)]
    pub consents: Option<Vec<ContactConsent>>,
    #[serde(default, rename = "lastActivityAt")]
    pub last_activity_at: Option<String>,
    #[serde(default)]
    pub health: Option<String>,
    #[serde(default)]
    pub stage: Option<ContactStage>,
    #[serde(default, rename = "nextFollowUpAt")]
    pub next_follow_up_at: Option<String>,
    #[serde(default, rename = "followUpNote")]
    pub follow_up_note: Option<String>,
    #[serde(default)]
    pub team: Option<Team>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactActivity {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ContactActivityType,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "agentName")]
    pub agent_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub author: Option<ContactActivityAuthor>,
    #[serde(default)]
    pub editable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactActivityAuthor {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
}

pub type ContactActivityType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactConsent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub purpose: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ContactConsentStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub email: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "consentText"
    )]
    pub consent_text: ContactConsentConsentText,
    #[serde(default, rename = "privacyUrl")]
    pub privacy_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: ContactConsentSource,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requestedAt"
    )]
    pub requested_at: String,
    #[serde(default, rename = "confirmedAt")]
    pub confirmed_at: Option<String>,
    #[serde(default, rename = "unsubscribedAt")]
    pub unsubscribed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactConsentConsentText {
    #[serde(default)]
    pub label: Option<ContactConsentConsentTextLabel>,
    #[serde(default)]
    pub description: Option<ContactConsentConsentTextDescription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContactConsentConsentTextDescription {
    String(String),
    Record(std::collections::HashMap<String, String>),
}

impl Default for ContactConsentConsentTextDescription {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContactConsentConsentTextLabel {
    String(String),
    Record(std::collections::HashMap<String, String>),
}

impl Default for ContactConsentConsentTextLabel {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactConsentSource {
    #[serde(default, rename = "formIdentifier")]
    pub form_identifier: Option<String>,
    #[serde(default, rename = "formTitle")]
    pub form_title: Option<ContactConsentSourceFormTitle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContactConsentSourceFormTitle {
    String(String),
    Record(std::collections::HashMap<String, String>),
}

impl Default for ContactConsentSourceFormTitle {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

pub type ContactConsentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactRelation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ContactRelationType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: ContactRelationCategory,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub direction: ContactRelationDirection,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contact: ContactRelationContact,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

pub type ContactRelationCategory = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactRelationContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}

pub type ContactRelationDirection = String;

pub type ContactRelationType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactSettings {
    #[serde(default, rename = "marketingOptOut")]
    pub marketing_opt_out: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactStage {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default)]
    pub count: Option<f64>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactSuppression {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "contactName")]
    pub contact_name: Option<String>,
    #[serde(default, rename = "contactEmail")]
    pub contact_email: Option<String>,
    #[serde(default, rename = "contactPhone")]
    pub contact_phone: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub channel: ContactSuppressionChannel,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: ContactSuppressionReason,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: ContactSuppressionSource,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(default, rename = "suppressedAt")]
    pub suppressed_at: Option<String>,
}

pub type ContactSuppressionChannel = String;

pub type ContactSuppressionReason = String;

pub type ContactSuppressionSource = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Content {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub schema: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub definition: ContentDefinition,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub version: Option<ContentVersion>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentDefinition {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub fields: Vec<ContentField>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentField {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ContentFieldType,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub required: Option<bool>,
}

pub type ContentFieldType = String;

pub type ContentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentVersion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ContentStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entries: Vec<ContentEntry>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "snapshotHash"
    )]
    pub snapshot_hash: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub origin: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Contract {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentId"
    )]
    pub agent_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: ContractCategoryName,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub addresses: std::collections::HashMap<String, Option<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub verified: bool,
    #[serde(default, rename = "dockerImage")]
    pub docker_image: Option<String>,
    #[serde(default, rename = "verificationTaskId")]
    pub verification_task_id: Option<std::collections::HashMap<String, String>>,
    #[serde(default, rename = "abiUrl")]
    pub abi_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "initArgs"
    )]
    pub init_args: std::collections::HashMap<String, Vec<String>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "upgradeArgs"
    )]
    pub upgrade_args: std::collections::HashMap<String, Vec<String>>,
    #[serde(default, rename = "codeMetadata")]
    pub code_metadata: Option<String>,
    #[serde(default)]
    pub errors: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub entity: Option<ContractEntity>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "versionsCount"
    )]
    pub versions_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type ContractCategoryName = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContractEntity {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub auto: bool,
    #[serde(default)]
    pub source: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContractsGetCode {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContractsPrepareVerification {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContractsSubmitVerification {
    #[serde(default, rename = "taskId")]
    pub task_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contract: Contract,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContractVersion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub env: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, rename = "txHash")]
    pub tx_hash: Option<String>,
    #[serde(default, rename = "codeHash")]
    pub code_hash: Option<String>,
    #[serde(default)]
    pub version: Option<f64>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasCode"
    )]
    pub has_code: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Coupon {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: CouponType,
    #[serde(default, rename = "voucherValidityDays")]
    pub voucher_validity_days: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub digital: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub percent: Option<f64>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub discount: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub condition: CouponCondition,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "restrictedItems"
    )]
    pub restricted_items: Vec<CouponRestrictedItem>,
    #[serde(default, rename = "usesLeft")]
    pub uses_left: Option<f64>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sellable: bool,
    #[serde(default, rename = "redemptionCount")]
    pub redemption_count: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponCode {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "couponId"
    )]
    pub coupon_id: String,
    #[serde(default, rename = "couponName")]
    pub coupon_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: CouponType,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default, rename = "usesLeft")]
    pub uses_left: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CouponCodeStatus,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "issuedAt")]
    pub issued_at: Option<String>,
    #[serde(default)]
    pub contact: Option<CouponCodeContact>,
    #[serde(default, rename = "redemptionsCount")]
    pub redemptions_count: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponCodeContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponCodeRedemption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uses: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub via: String,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(default, rename = "meetingId")]
    pub meeting_id: Option<String>,
    #[serde(default, rename = "redeemedBy")]
    pub redeemed_by: Option<f64>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

pub type CouponCodeStatus = String;

pub type CouponCondition = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponRestrictedItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: CouponRestrictedItemType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#ref: String,
}

pub type CouponRestrictedItemType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponsGenerateVoucherPass {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CouponsRedeemCode {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub redemption: CouponCodeRedemption,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: CouponCode,
}

pub type CouponType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseContent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sections: Vec<CourseSection>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseEnrollment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CourseEnrollmentStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceType"
    )]
    pub source_type: String,
    #[serde(default, rename = "sourceId")]
    pub source_id: Option<String>,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "revokedAt")]
    pub revoked_at: Option<String>,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default, rename = "lastAccessedAt")]
    pub last_accessed_at: Option<String>,
    #[serde(default, rename = "progressPercent")]
    pub progress_percent: Option<f64>,
    #[serde(default)]
    pub course: Option<CourseEnrollmentCourse>,
    #[serde(default)]
    pub contact: Option<CourseEnrollmentContact>,
    #[serde(default)]
    pub progress: Option<Vec<CourseProgress>>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseEnrollmentContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseEnrollmentCourse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sections: Vec<CourseSection>,
}

pub type CourseEnrollmentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseLesson {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: CourseLocalizedText,
    #[serde(default)]
    pub summary: Option<CourseLocalizedText>,
    #[serde(default, rename = "videoAssetId")]
    pub video_asset_id: Option<String>,
    #[serde(default, rename = "hasVideo")]
    pub has_video: Option<bool>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub blocks: Vec<CourseLessonBlock>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub release: CourseLessonRelease,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requiresChallengeCompletion"
    )]
    pub requires_challenge_completion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CourseLessonBlock {
    #[serde(rename = "text")]
    Text {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        content: CourseLocalizedText,
    },
    #[serde(rename = "challenge")]
    Challenge {
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "challengeId"
        )]
        challenge_id: String,
    },
    #[serde(rename = "resource")]
    Resource {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        label: CourseLocalizedText,
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "mediaId"
        )]
        media_id: String,
    },
}

impl Default for CourseLessonBlock {
    fn default() -> Self {
        Self::Text {
            content: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseLessonRelease {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "daysAfterEnrollment"
    )]
    pub days_after_enrollment: f64,
}

pub type CourseLocalizedText = std::collections::HashMap<String, String>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CoursePlayback {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lessonKey"
    )]
    pub lesson_key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub token: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "expiresAt"
    )]
    pub expires_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tracks: Vec<CourseVideoTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseProductSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: CourseLocalizedText,
    #[serde(default)]
    pub price: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseProgress {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lessonKey"
    )]
    pub lesson_key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CourseProgressStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "positionSeconds"
    )]
    pub position_seconds: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub percent: f64,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default, rename = "lastViewedAt")]
    pub last_viewed_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type CourseProgressStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseRecord {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "currentVersion")]
    pub current_version: Option<CourseVersion>,
    #[serde(default, rename = "draftVersion")]
    pub draft_version: Option<CourseVersion>,
    #[serde(default)]
    pub versions: Option<Vec<CourseVersion>>,
    #[serde(default)]
    pub products: Option<Vec<CourseProductSummary>>,
    #[serde(default, rename = "enrollmentCount")]
    pub enrollment_count: Option<f64>,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseSection {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lessons: Vec<CourseLesson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CoursesGet {
    CourseRecord(CourseRecord),
    PublicCourse(PublicCourse),
}

impl Default for CoursesGet {
    fn default() -> Self {
        Self::CourseRecord(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseVersion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: CourseContent,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseVideo {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CourseVideoStatus,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
    #[serde(default, rename = "sizeBytes")]
    pub size_bytes: Option<f64>,
    #[serde(default, rename = "durationSeconds")]
    pub duration_seconds: Option<f64>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default, rename = "thumbnailUrl")]
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub tracks: Option<Vec<CourseVideoTrack>>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub upload: Option<CourseVideoUpload>,
}

pub type CourseVideoStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseVideoTrack {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CourseVideoUpload {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub method: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub headers: std::collections::HashMap<String, String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
}

pub type DepreciationMethod = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationPreview {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rows: Vec<DepreciationPreviewRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub blockers: Vec<DepreciationPreviewBlocker>,
    #[serde(default)]
    pub run: Option<DepreciationRunSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationPreviewBlocker {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, rename = "assetId")]
    pub asset_id: Option<String>,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationPreviewRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assetId"
    )]
    pub asset_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "categoryLabel"
    )]
    pub category_label: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default)]
    pub months: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookValue"
    )]
    pub book_value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DepreciationRowStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationReopenResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub run: DepreciationRun,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reversal: LedgerEntry,
}

pub type DepreciationRowStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationRun {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sequence: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DepreciationRunStatus,
    #[serde(default, rename = "ledgerEntryId")]
    pub ledger_entry_id: Option<String>,
    #[serde(default, rename = "bookedAt")]
    pub booked_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rows: Vec<DepreciationRunRow>,
    #[serde(default)]
    pub entry: Option<LedgerEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationRunRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assetId"
    )]
    pub asset_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
}

pub type DepreciationRunStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DepreciationRunSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sequence: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DepreciationRunStatus,
    #[serde(default, rename = "ledgerEntryId")]
    pub ledger_entry_id: Option<String>,
    #[serde(default, rename = "bookedAt")]
    pub booked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeskUploadResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<DeskUploadResponseMediaItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeskUploadResponseMediaItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mime: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscoverPlace {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "placeSlug"
    )]
    pub place_slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default, rename = "postalCode")]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lat: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lng: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mapsUrl"
    )]
    pub maps_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "googleMapsUrl"
    )]
    pub google_maps_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "appleMapsUrl"
    )]
    pub apple_maps_url: String,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reviews: Vec<PlaceReview>,
    #[serde(default, rename = "reviewsSyncedAt")]
    pub reviews_synced_at: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "teamSlug"
    )]
    pub team_slug: String,
    #[serde(default, rename = "teamName")]
    pub team_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locale: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, rename = "placeCategory")]
    pub place_category: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cuisine: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canonicalBookingUrl"
    )]
    pub canonical_booking_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookingPath"
    )]
    pub booking_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisposalPreview {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assetId"
    )]
    pub asset_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "disposedOn"
    )]
    pub disposed_on: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub proceeds: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub vat: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "netProceeds"
    )]
    pub net_proceeds: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookValue"
    )]
    pub book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "finalDepreciation"
    )]
    pub final_depreciation: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "gainLoss"
    )]
    pub gain_loss: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, rename = "taxCodeId")]
    pub tax_code_id: Option<String>,
    #[serde(default, rename = "taxCode")]
    pub tax_code: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lines: Vec<DisposalPreviewLine>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub blockers: Vec<DisposalPreviewBlocker>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisposalPreviewBlocker {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisposalPreviewLine {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountId"
    )]
    pub account_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountCode"
    )]
    pub account_code: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountName"
    )]
    pub account_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub debit: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credit: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, rename = "taxCodeId")]
    pub tax_code_id: Option<String>,
    #[serde(default, rename = "taxBase")]
    pub tax_base: Option<f64>,
    #[serde(default, rename = "taxAmount")]
    pub tax_amount: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisposeFixedAssetResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub asset: FixedAsset,
    #[serde(default)]
    pub entry: Option<LedgerEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Document {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default, rename = "documentUrl")]
    pub document_url: Option<String>,
    #[serde(default, rename = "sourceUrl")]
    pub source_url: Option<String>,
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default, rename = "isPublic")]
    pub is_public: Option<bool>,
    #[serde(default, rename = "hasPassword")]
    pub has_password: Option<bool>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(default, rename = "signingStatus")]
    pub signing_status: Option<DocumentSigningStatus>,
    #[serde(default, rename = "sourceSha256")]
    pub source_sha256: Option<String>,
    #[serde(default, rename = "sourceMediaId")]
    pub source_media_id: Option<String>,
    #[serde(default, rename = "sealedMediaId")]
    pub sealed_media_id: Option<String>,
    #[serde(default)]
    pub signers: Option<Vec<DocumentSigner>>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type DocumentSigningStatus = String;
pub type DocumentSignerRole = String;
pub type DocumentSignerStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentSigner {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: DocumentSignerRole,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub email: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "signingOrder"
    )]
    pub signing_order: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DocumentSignerStatus,
    #[serde(default, rename = "signedAt")]
    pub signed_at: Option<String>,
    #[serde(default, rename = "signatureLevel")]
    pub signature_level: Option<String>,
    #[serde(default, rename = "signatureMethod")]
    pub signature_method: Option<String>,
    #[serde(default, rename = "walletRequired")]
    pub wallet_required: Option<bool>,
    #[serde(default, rename = "walletChain")]
    pub wallet_chain: Option<String>,
    #[serde(default, rename = "walletAddress")]
    pub wallet_address: Option<String>,
    #[serde(default, rename = "hasWalletSignature")]
    pub has_wallet_signature: Option<bool>,
    #[serde(default, rename = "walletMessageHash")]
    pub wallet_message_hash: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, rename = "hasActiveLink")]
    pub has_active_link: Option<bool>,
    #[serde(default, rename = "otpExpiresAt")]
    pub otp_expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicDocumentSigningState {
    pub document: PublicDocumentSigningDocument,
    pub signer: PublicDocumentSigningSigner,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub signers: Vec<PublicDocumentSigningSignerSummary>,
    #[serde(default, rename = "walletSigning")]
    pub wallet_signing: Option<PublicDocumentWalletSigning>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "previewUrl"
    )]
    pub preview_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sealedAvailable"
    )]
    pub sealed_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicDocumentSigningDocument {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "signingStatus"
    )]
    pub signing_status: DocumentSigningStatus,
    #[serde(default, rename = "sourceSha256")]
    pub source_sha256: Option<String>,
    #[serde(default, rename = "teamName")]
    pub team_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicDocumentSigningSigner {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub email: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: DocumentSignerRole,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DocumentSignerStatus,
    #[serde(default, rename = "signedAt")]
    pub signed_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "otpRequired"
    )]
    pub otp_required: bool,
    #[serde(default, rename = "emailOtpAvailable")]
    pub email_otp_available: Option<bool>,
    #[serde(default, rename = "walletRequired")]
    pub wallet_required: Option<bool>,
    #[serde(default, rename = "walletChain")]
    pub wallet_chain: Option<String>,
    #[serde(default, rename = "walletAddress")]
    pub wallet_address: Option<String>,
    #[serde(default, rename = "signatureMethod")]
    pub signature_method: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicDocumentWalletSigning {
    pub enabled: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WalletSignatureProof {
    pub chain: String,
    pub address: String,
    pub signature: String,
    #[serde(rename = "challengeId")]
    pub challenge_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WalletSigningChallengeInput {
    pub chain: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WalletSigningChallenge {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "challengeId"
    )]
    pub challenge_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "expiresAt"
    )]
    pub expires_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicDocumentSigningSignerSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: DocumentSignerRole,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DocumentSignerStatus,
    #[serde(default, rename = "signedAt")]
    pub signed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentSigningLinkResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentSigningOtpResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EarnResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactName"
    )]
    pub contact_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalPoints"
    )]
    pub total_points: f64,
    #[serde(default, rename = "tierName")]
    pub tier_name: Option<String>,
    #[serde(default)]
    pub multiplier: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Element {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ElementType,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub spec: Option<ElementSpec2>,
    #[serde(default)]
    pub preview: Option<ElementPreview>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub variations: Vec<ElementVariation>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementPreview {
    #[serde(default, rename = "mediaId")]
    pub media_id: Option<String>,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default, rename = "posterMediaId")]
    pub poster_media_id: Option<String>,
    #[serde(default)]
    pub aspect: Option<String>,
    #[serde(default)]
    pub r#loop: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementRenderResult {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "imageBase64"
    )]
    pub image_base64: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mimeType"
    )]
    pub mime_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ElementsGenerateSpec {
    ElementSpec(ElementSpec),
    TemplateSpec(TemplateSpec),
}

impl Default for ElementsGenerateSpec {
    fn default() -> Self {
        Self::ElementSpec(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementSpec {
    #[serde(default, rename = "baseColor")]
    pub base_color: Option<String>,
    #[serde(default)]
    pub material: Option<String>,
    #[serde(default)]
    pub texture: Option<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub finish: Option<String>,
    #[serde(default)]
    pub condition: Option<String>,
    #[serde(default)]
    pub setting: Option<String>,
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub surface: Option<String>,
    #[serde(default)]
    pub weather: Option<String>,
    #[serde(default, rename = "timeOfDay")]
    pub time_of_day: Option<String>,
    #[serde(default)]
    pub season: Option<String>,
    #[serde(default, rename = "lightingType")]
    pub lighting_type: Option<String>,
    #[serde(default, rename = "lightingColor")]
    pub lighting_color: Option<String>,
    #[serde(default, rename = "lightingDirection")]
    pub lighting_direction: Option<String>,
    #[serde(default)]
    pub mood: Option<String>,
    #[serde(default)]
    pub atmosphere: Option<String>,
    #[serde(default, rename = "colorPalette")]
    pub color_palette: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub rendering: Option<String>,
    #[serde(default, rename = "colorGrade")]
    pub color_grade: Option<String>,
    #[serde(default, rename = "shotType")]
    pub shot_type: Option<String>,
    #[serde(default, rename = "cameraAngle")]
    pub camera_angle: Option<String>,
    #[serde(default)]
    pub lens: Option<String>,
    #[serde(default, rename = "depthOfField")]
    pub depth_of_field: Option<String>,
    #[serde(default)]
    pub framing: Option<String>,
    #[serde(default)]
    pub avoid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ElementSpec2 {
    TemplateSpec(TemplateSpec),
    ElementSpec(ElementSpec),
}

impl Default for ElementSpec2 {
    fn default() -> Self {
        Self::TemplateSpec(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementsRegenerateVariation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
}

pub type ElementType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementVariation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub overrides: Option<ElementVariationOverrides>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "aspectRatio"
    )]
    pub aspect_ratio: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mode: TemplateMode,
    #[serde(default, rename = "primaryMediaId")]
    pub primary_media_id: Option<String>,
    #[serde(default, rename = "primaryImage")]
    pub primary_image: Option<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub images: Vec<Media>,
    #[serde(default)]
    pub preview: Option<ElementPreview>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ElementVariationOverrides {
    TemplateOverrides(TemplateOverrides),
    ElementSpec(ElementSpec),
}

impl Default for ElementVariationOverrides {
    fn default() -> Self {
        Self::TemplateOverrides(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmailBlock {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: EmailBlockType,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    pub align: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
    #[serde(default)]
    pub alt: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub price: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default, rename = "catalogId")]
    pub catalog_id: Option<String>,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub items: Option<Vec<EmailBlock>>,
}

pub type EmailBlockType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmailSignature {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub linkedin: Option<String>,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmbedStatus {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "integrationId"
    )]
    pub integration_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentName"
    )]
    pub agent_name: String,
    #[serde(default, rename = "agentAvatar")]
    pub agent_avatar: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allowedDomains"
    )]
    pub allowed_domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entity {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[serde(default, rename = "headerImageUrl")]
    pub header_image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub verified: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub private: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub template: EntityTemplate,
    #[serde(default)]
    pub specialization: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "justCreated"
    )]
    pub just_created: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub socials: (String, String),
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub features: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub governance: EntityGovernance,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub leaders: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub level: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credits: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "callerRoles"
    )]
    pub caller_roles: Vec<serde_json::Value>,
    #[serde(default)]
    pub parent: Option<Box<Entity>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub children: Vec<EntityChildrenItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub favorited: bool,
    #[serde(default)]
    pub pipeline: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub network: EntityChildrenItemNetwork,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kyc: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityChildrenItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[serde(default, rename = "headerImageUrl")]
    pub header_image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub verified: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub private: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub template: EntityTemplate,
    #[serde(default)]
    pub specialization: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "justCreated"
    )]
    pub just_created: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub socials: (String, String),
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub features: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub governance: EntityGovernance,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub leaders: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub level: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credits: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "callerRoles"
    )]
    pub caller_roles: Vec<serde_json::Value>,
    #[serde(default)]
    pub parent: Option<Box<Entity>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub children: Vec<Entity>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub favorited: bool,
    #[serde(default)]
    pub pipeline: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub network: EntityChildrenItemNetwork,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kyc: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityChildrenItemNetwork {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "displayName"
    )]
    pub display_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub env: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub urls: EntityChildrenItemNetworkUrls,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "chainId"
    )]
    pub chain_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "blockTimeMs"
    )]
    pub block_time_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityChildrenItemNetworkUrls {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub api: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub explorer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityGovernance {
    #[serde(default)]
    pub nft: Option<bool>,
    #[serde(default)]
    pub owned: Option<bool>,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tokenLocking"
    )]
    pub token_locking: bool,
    #[serde(default, rename = "tokenName")]
    pub token_name: Option<String>,
    #[serde(default, rename = "tokenDecimals")]
    pub token_decimals: Option<f64>,
    #[serde(default, rename = "minVoteWeight")]
    pub min_vote_weight: Option<String>,
    #[serde(default, rename = "minProposeWeight")]
    pub min_propose_weight: Option<String>,
    #[serde(default)]
    pub quorum: Option<String>,
    #[serde(default, rename = "votingPeriodMinutes")]
    pub voting_period_minutes: Option<f64>,
    #[serde(default)]
    pub plug: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rolesRestrictPropose"
    )]
    pub roles_restrict_propose: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "restrictedNonces"
    )]
    pub restricted_nonces: Vec<f64>,
    #[serde(default, rename = "earnStake")]
    pub earn_stake: Option<String>,
    #[serde(default, rename = "earnStakeNft")]
    pub earn_stake_nft: Option<bool>,
    #[serde(default, rename = "earnReward")]
    pub earn_reward: Option<String>,
    #[serde(default, rename = "earnLockTime")]
    pub earn_lock_time: Option<f64>,
}

pub type EntityTemplate = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EventSeries {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "durationMinutes"
    )]
    pub duration_minutes: f64,
    #[serde(default)]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsOn"
    )]
    pub starts_on: String,
    #[serde(default, rename = "endsOn")]
    pub ends_on: Option<String>,
    #[serde(default)]
    pub rule: Option<EventSeriesRule>,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EventSeriesRule {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kind: EventSeriesRuleKind,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub weekday: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub time: String,
    #[serde(default)]
    pub interval: Option<f64>,
    #[serde(default)]
    pub nth: Option<f64>,
}

pub type EventSeriesRuleKind = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Experience {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub level: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "levelUpperLimit"
    )]
    pub level_upper_limit: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "levelProgressPercent"
    )]
    pub level_progress_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExportsCatalog {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub size: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "arrayBuffer"
    )]
    pub array_buffer: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bytes: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slice: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub stream: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAsset {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "categoryLabel"
    )]
    pub category_label: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: FixedAssetStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "acquiredOn"
    )]
    pub acquired_on: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "residualValue"
    )]
    pub residual_value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usefulLifeMonths"
    )]
    pub useful_life_months: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depreciationMethod"
    )]
    pub depreciation_method: DepreciationMethod,
    #[serde(default, rename = "assetAccountId")]
    pub asset_account_id: Option<String>,
    #[serde(default, rename = "assetAccountCode")]
    pub asset_account_code: Option<String>,
    #[serde(default, rename = "assetAccountName")]
    pub asset_account_name: Option<String>,
    #[serde(default, rename = "depreciationAccountId")]
    pub depreciation_account_id: Option<String>,
    #[serde(default, rename = "depreciationAccountCode")]
    pub depreciation_account_code: Option<String>,
    #[serde(default, rename = "depreciationAccountName")]
    pub depreciation_account_name: Option<String>,
    #[serde(default, rename = "accumulatedDepreciationAccountId")]
    pub accumulated_depreciation_account_id: Option<String>,
    #[serde(default, rename = "acquisitionLedgerEntryId")]
    pub acquisition_ledger_entry_id: Option<String>,
    #[serde(default, rename = "documentMediaId")]
    pub document_media_id: Option<String>,
    #[serde(default, rename = "vendorContactId")]
    pub vendor_contact_id: Option<String>,
    #[serde(default, rename = "vendorName")]
    pub vendor_name: Option<String>,
    #[serde(default, rename = "openingBookValue")]
    pub opening_book_value: Option<f64>,
    #[serde(default, rename = "depreciationStartsOn")]
    pub depreciation_starts_on: Option<String>,
    #[serde(default, rename = "remainingLifeMonths")]
    pub remaining_life_months: Option<f64>,
    #[serde(default, rename = "disposedOn")]
    pub disposed_on: Option<String>,
    #[serde(default, rename = "disposalProceeds")]
    pub disposal_proceeds: Option<f64>,
    #[serde(default, rename = "disposalLedgerEntryId")]
    pub disposal_ledger_entry_id: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, rename = "createdBy")]
    pub created_by: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookValue"
    )]
    pub book_value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "cumulativeDepreciation"
    )]
    pub cumulative_depreciation: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "annualDepreciation"
    )]
    pub annual_depreciation: f64,
    #[serde(default, rename = "depreciationStatus")]
    pub depreciation_status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canEdit"
    )]
    pub can_edit: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canDispose"
    )]
    pub can_dispose: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warnings: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub schedule: Vec<FixedAssetScheduleRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetAccountOption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: LedgerAccountType,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetCategoryOption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default, rename = "assetAccountId")]
    pub asset_account_id: Option<String>,
    #[serde(default, rename = "assetAccountCode")]
    pub asset_account_code: Option<String>,
    #[serde(default, rename = "depreciationAccountId")]
    pub depreciation_account_id: Option<String>,
    #[serde(default, rename = "depreciationAccountCode")]
    pub depreciation_account_code: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usefulLifeMonths"
    )]
    pub useful_life_months: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depreciationMethod"
    )]
    pub depreciation_method: DepreciationMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetImportPreview {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rows: Vec<FixedAssetImportRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "validCount"
    )]
    pub valid_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "duplicateCount"
    )]
    pub duplicate_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "errorCount"
    )]
    pub error_count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetImportResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub imported: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skipped: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub assets: Vec<FixedAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetImportRow {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub line: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "categoryLabel"
    )]
    pub category_label: String,
    #[serde(default, rename = "acquiredOn")]
    pub acquired_on: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "residualValue"
    )]
    pub residual_value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usefulLifeMonths"
    )]
    pub useful_life_months: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depreciationMethod"
    )]
    pub depreciation_method: DepreciationMethod,
    #[serde(default, rename = "depreciationStartsOn")]
    pub depreciation_starts_on: Option<String>,
    #[serde(default, rename = "openingBookValue")]
    pub opening_book_value: Option<f64>,
    #[serde(default, rename = "remainingLifeMonths")]
    pub remaining_life_months: Option<f64>,
    #[serde(default, rename = "vendorName")]
    pub vendor_name: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub valid: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub duplicate: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetOptions {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub categories: Vec<FixedAssetCategoryOption>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "gwgThreshold"
    )]
    pub gwg_threshold: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "prorateMonths"
    )]
    pub prorate_months: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "defaultCurrency"
    )]
    pub default_currency: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assetAccounts"
    )]
    pub asset_accounts: Vec<FixedAssetAccountOption>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depreciationAccounts"
    )]
    pub depreciation_accounts: Vec<FixedAssetAccountOption>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "depositAccounts"
    )]
    pub deposit_accounts: Vec<FixedAssetAccountOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FixedAssetScheduleRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default)]
    pub months: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub cumulative: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookValue"
    )]
    pub book_value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: DepreciationRowStatus,
    #[serde(default, rename = "bookedAt")]
    pub booked_at: Option<String>,
    #[serde(default, rename = "runId")]
    pub run_id: Option<String>,
    #[serde(default, rename = "ledgerEntryId")]
    pub ledger_entry_id: Option<String>,
}

pub type FixedAssetStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Flow {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: Box<Team>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: FlowCategory,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: FlowStatus,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub steps: Vec<FlowStep>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locales: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub screenshots: Vec<String>,
}

pub type FlowCategory = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FlowInputMapping {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceStepId"
    )]
    pub source_step_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceKey"
    )]
    pub source_key: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "targetInput"
    )]
    pub target_input: String,
    #[serde(default)]
    pub transform: Option<String>,
}

pub type FlowStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FlowStep {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "stepId"
    )]
    pub step_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub order: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, rename = "warpIdentifier")]
    pub warp_identifier: Option<String>,
    #[serde(default, rename = "dependsOn")]
    pub depends_on: Option<Vec<String>>,
    #[serde(default, rename = "inputMappings")]
    pub input_mappings: Option<Vec<FlowInputMapping>>,
    #[serde(default, rename = "staticInputs")]
    pub static_inputs: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub condition: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FollowsListItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "followerType"
    )]
    pub follower_type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub followable: Team,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Fulfillment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderId"
    )]
    pub order_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub method: FulfillmentMethod,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: FulfillmentStatus,
    #[serde(default, rename = "carrierCode")]
    pub carrier_code: Option<String>,
    #[serde(default, rename = "trackingNumber")]
    pub tracking_number: Option<String>,
    #[serde(default, rename = "trackingUrl")]
    pub tracking_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<FulfillmentItemsItem>,
    #[serde(default, rename = "shippedAt")]
    pub shipped_at: Option<String>,
    #[serde(default, rename = "readyForPickupAt")]
    pub ready_for_pickup_at: Option<String>,
    #[serde(default, rename = "deliveredAt")]
    pub delivered_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FulfillmentItemLot {
    #[serde(default, rename = "variationId")]
    pub variation_id: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "batchId"
    )]
    pub batch_id: f64,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default, rename = "lotCode")]
    pub lot_code: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FulfillmentItemsItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default)]
    pub lots: Option<Vec<FulfillmentItemLot>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FulfillmentLocation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "addressId")]
    pub address_id: Option<String>,
    #[serde(default)]
    pub address: Option<Address>,
    #[serde(default)]
    pub instructions: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
}

pub type FulfillmentMethod = String;

pub type FulfillmentStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Funnel {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "windowDays"
    )]
    pub window_days: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub steps: Vec<FunnelStep>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelMetrics {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub funnel: String,
    #[serde(default)]
    pub version: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "windowDays"
    )]
    pub window_days: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unassigned: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalRuns"
    )]
    pub total_runs: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "completedRuns"
    )]
    pub completed_runs: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "droppedRuns"
    )]
    pub dropped_runs: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub series: Vec<FunnelMetricsPoint>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub steps: Vec<FunnelStepMetric>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelMetricsPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub counts: std::collections::HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelRun {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "currentStepKey")]
    pub current_step_key: Option<String>,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default, rename = "lastStepAt")]
    pub last_step_at: Option<String>,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default, rename = "droppedAt")]
    pub dropped_at: Option<String>,
    #[serde(default)]
    pub contact: Option<FunnelRunContact>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub steps: Vec<FunnelRunStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelRunContact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelRunStep {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, rename = "enteredAt")]
    pub entered_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelsEvents {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub events: Vec<FunnelsEventsEventsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelsEventsEventsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub event: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelsSiteEvents {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub site: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub events: Vec<FunnelsSiteEventsEventsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelsSiteEventsEventsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub event: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelStep {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: FunnelStepType,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceKey"
    )]
    pub source_key: String,
    #[serde(default)]
    pub site: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub config: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunnelStepMetric {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: FunnelStepType,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceKey"
    )]
    pub source_key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub actors: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entered: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub exited: f64,
    #[serde(default, rename = "oldestDays")]
    pub oldest_days: Option<f64>,
    #[serde(default, rename = "conversionFromPrevious")]
    pub conversion_from_previous: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "conversionFromStart"
    )]
    pub conversion_from_start: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "dropOff"
    )]
    pub drop_off: f64,
    #[serde(default, rename = "medianSecondsFromPrevious")]
    pub median_seconds_from_previous: Option<f64>,
}

pub type FunnelStepType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GamificationData {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub stats: UserStats,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub experience: Experience,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub challenges: Challenges,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub achievements: Vec<Achievement>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "recentExperiences"
    )]
    pub recent_experiences: Vec<RecentExperience>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "nextMilestones"
    )]
    pub next_milestones: Vec<Milestone>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Goal {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: GoalStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub priority: GoalPriority,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub progress: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type GoalPriority = String;

pub type GoalStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Hook {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub contract: Option<String>,
    #[serde(default)]
    pub trigger: Option<HookTrigger>,
    #[serde(default, rename = "triggerEvent")]
    pub trigger_event: Option<String>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub headers: Option<std::collections::HashMap<String, String>>,
    #[serde(default, rename = "verifySsl")]
    pub verify_ssl: Option<bool>,
    #[serde(default)]
    pub timeout: Option<f64>,
    #[serde(default, rename = "maxRetries")]
    pub max_retries: Option<f64>,
    #[serde(default, rename = "lastTriggeredAt")]
    pub last_triggered_at: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub managed: bool,
    #[serde(default, rename = "warpIdentifier")]
    pub warp_identifier: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookSample {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default)]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "recordedAt")]
    pub recorded_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HooksRotateSecret {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HooksSecret {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookTrigger {
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub contract: Option<String>,
    #[serde(default)]
    pub when: Option<Vec<HookTriggerCondition>>,
    #[serde(default)]
    pub inputs: Option<std::collections::HashMap<String, HookTriggerInput>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookTriggerCondition {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub operator: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookTriggerInput {
    String(String),
    Object1(HookTriggerInputObject1),
    Object2(HookTriggerInputObject2),
}

impl Default for HookTriggerInput {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookTriggerInputObject1 {
    pub source: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookTriggerInputObject2 {
    pub source: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IngestionsPublish {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isPublic"
    )]
    pub is_public: bool,
}

pub type IngestionStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IngestionsUnpublish {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isPublic"
    )]
    pub is_public: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Inquiry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: InquiryType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: InquiryStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub user: User,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type InquiryStatus = String;

pub type InquiryType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Install {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: InstallPlatform,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pushProvider"
    )]
    pub push_provider: PushProvider,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pushProviderRef"
    )]
    pub push_provider_ref: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pushStatus"
    )]
    pub push_status: InstallPushStatus,
    #[serde(default, rename = "appBundleId")]
    pub app_bundle_id: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<String>,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "contactName")]
    pub contact_name: Option<String>,
    #[serde(default, rename = "lastSeenAt")]
    pub last_seen_at: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type InstallPlatform = String;

pub type InstallPushStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Integration {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: IntegrationType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub configured: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub meta: Option<IntegrationMeta>,
    #[serde(default)]
    pub details: Option<IntegrationConnectionDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationConnectionDetails {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: IntegrationType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<String>,
    #[serde(default, rename = "logoUrlDark")]
    pub logo_url_dark: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, rename = "phoneNumberId")]
    pub phone_number_id: Option<String>,
    #[serde(default, rename = "phoneNumber")]
    pub phone_number: Option<String>,
    #[serde(default, rename = "webhookUrl")]
    pub webhook_url: Option<String>,
    #[serde(default, rename = "webhookSecretKey")]
    pub webhook_secret_key: Option<String>,
    #[serde(default, rename = "apiKey")]
    pub api_key: Option<String>,
    #[serde(default, rename = "inventoryUrl")]
    pub inventory_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationMeta {
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub signature: Option<EmailSignature>,
    #[serde(default, rename = "hookSource")]
    pub hook_source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsConfirmDevicePush {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub confirmed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsConnectCalendar {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsConnectDeviceCalendar {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub connected: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "integrationId"
    )]
    pub integration_id: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsReconfigureWhatsAppWebhook {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reconfigured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsSetupX {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "integrationId"
    )]
    pub integration_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrationsSyncCalendar {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub synced: bool,
}

pub type IntegrationType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Intent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub inputs: Vec<String>,
    #[serde(default, rename = "seenAt")]
    pub seen_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Item {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub bot: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ItemStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub priority: ItemPriority,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, rename = "dueDate")]
    pub due_date: Option<String>,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default, rename = "goalId")]
    pub goal_id: Option<String>,
    #[serde(default)]
    pub order: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assignedAgents"
    )]
    pub assigned_agents: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assignedContacts"
    )]
    pub assigned_contacts: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "assignedToUserIds"
    )]
    pub assigned_to_user_ids: Vec<String>,
    #[serde(default, rename = "executionStatus")]
    pub execution_status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type ItemPriority = String;

pub type ItemStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KvEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: KvValue,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KvField {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "valueType"
    )]
    pub value_type: String,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entryCount"
    )]
    pub entry_count: f64,
    #[serde(default, rename = "lastValue")]
    pub last_value: Option<KvFieldLastValue>,
    #[serde(default, rename = "lastAt")]
    pub last_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KvFieldLastValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Boolean2(bool),
}

impl Default for KvFieldLastValue {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KvFieldWithEntries {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entries: Vec<KvEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KvValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Boolean2(bool),
}

impl Default for KvValue {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Kyc {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: KycStatus,
}

pub type KycStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: LedgerAccountType,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default, rename = "defaultTaxCodeId")]
    pub default_tax_code_id: Option<String>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
}

pub type LedgerAccountType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fiscalYear"
    )]
    pub fiscal_year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub number: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "bookedAt"
    )]
    pub booked_at: String,
    #[serde(default, rename = "documentDate")]
    pub document_date: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(default, rename = "documentMediaId")]
    pub document_media_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceType"
    )]
    pub source_type: LedgerEntrySourceType,
    #[serde(default, rename = "sourceId")]
    pub source_id: Option<String>,
    #[serde(default, rename = "reversesEntryId")]
    pub reverses_entry_id: Option<String>,
    #[serde(default, rename = "createdBy")]
    pub created_by: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: AccountingSource,
    #[serde(default, rename = "approvalReference")]
    pub approval_reference: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lines: Vec<LedgerEntryLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerEntryLine {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountId"
    )]
    pub account_id: String,
    #[serde(default, rename = "accountCode")]
    pub account_code: Option<String>,
    #[serde(default, rename = "accountName")]
    pub account_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub debit: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credit: f64,
    #[serde(default, rename = "taxCodeId")]
    pub tax_code_id: Option<String>,
    #[serde(default, rename = "taxCode")]
    pub tax_code: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxBase"
    )]
    pub tax_base: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxAmount"
    )]
    pub tax_amount: f64,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "originalAmount"
    )]
    pub original_amount: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "exchangeRate"
    )]
    pub exchange_rate: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
}

pub type LedgerEntrySourceType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerTaxCode {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kind: LedgerTaxCodeKind,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "vatReportFields"
    )]
    pub vat_report_fields: std::collections::HashMap<String, LedgerTaxCodeVatReportFieldsValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub system: bool,
}

pub type LedgerTaxCodeKind = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LedgerTaxCodeVatReportFieldsValue {
    Boolean(bool),
    Boolean2(bool),
    String(String),
    String2(String),
}

impl Default for LedgerTaxCodeVatReportFieldsValue {
    fn default() -> Self {
        Self::Boolean(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerVatSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub fields: std::collections::HashMap<String, LedgerVatSummaryField>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxCodes"
    )]
    pub tax_codes: Vec<LedgerVatSummaryTaxCode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerVatSummaryField {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub base: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LedgerVatSummaryTaxCode {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kind: LedgerTaxCodeKind,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub base: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Link {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shortUrl"
    )]
    pub short_url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scanCount"
    )]
    pub scan_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scanHistory"
    )]
    pub scan_history: LinkScanHistory,
    #[serde(default, rename = "lastScannedAt")]
    pub last_scanned_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkScanHistory {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub daily: Vec<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub geography: std::collections::HashMap<String, f64>,
    #[serde(default)]
    pub devices: Option<std::collections::HashMap<String, f64>>,
    #[serde(default, rename = "operatingSystems")]
    pub operating_systems: Option<std::collections::HashMap<String, f64>>,
    #[serde(default)]
    pub browsers: Option<std::collections::HashMap<String, f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalLinks"
    )]
    pub total_links: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "activeLinks"
    )]
    pub active_links: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalScans"
    )]
    pub total_scans: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scanHistory"
    )]
    pub scan_history: LinkScanHistory,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkVariation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "linkId"
    )]
    pub link_id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub values: std::collections::HashMap<String, String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shortUrl"
    )]
    pub short_url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scanCount"
    )]
    pub scan_count: f64,
    #[serde(default, rename = "lastScannedAt")]
    pub last_scanned_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contact: Contact,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lifetimePoints"
    )]
    pub lifetime_points: f64,
    #[serde(default)]
    pub tier: Option<LoyaltyAccountTier>,
    #[serde(default)]
    pub status: Option<LoyaltyStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyAccountTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub multiplier: f64,
}

pub type LoyaltyCollectCodeRotation = String;

pub type LoyaltyCollectLimit = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyCollectPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub limit: LoyaltyCollectLimit,
    #[serde(default, rename = "windowMinutes")]
    pub window_minutes: Option<f64>,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requiresCode"
    )]
    pub requires_code: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "codeRotation"
    )]
    pub code_rotation: LoyaltyCollectCodeRotation,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "codeToday")]
    pub code_today: Option<String>,
    #[serde(default, rename = "codeValidUntil")]
    pub code_valid_until: Option<String>,
    #[serde(default)]
    pub collected: Option<bool>,
    #[serde(default, rename = "collectedAt")]
    pub collected_at: Option<String>,
    #[serde(default, rename = "nextAvailableAt")]
    pub next_available_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyCollectResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub collected: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub already: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub joined: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub balance: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lifetimePoints"
    )]
    pub lifetime_points: f64,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default, rename = "nextAvailableAt")]
    pub next_available_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "collectPoint"
    )]
    pub collect_point: LoyaltyCollectResponseCollectPoint,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyCollectResponseCollectPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyGeneratePass {
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyJoinResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub joined: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub account: LoyaltyWalletAccount,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyNextTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pointsNeeded"
    )]
    pub points_needed: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyProgram {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: ProgramSettings,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardCount"
    )]
    pub reward_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tierCount"
    )]
    pub tier_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "memberCount"
    )]
    pub member_count: f64,
    #[serde(default)]
    pub rewards: Option<Vec<LoyaltyReward>>,
    #[serde(default)]
    pub tiers: Option<Vec<LoyaltyTier>>,
    #[serde(default, rename = "collectPoints")]
    pub collect_points: Option<Vec<LoyaltyCollectPoint>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyPromotion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsAt"
    )]
    pub starts_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endsAt"
    )]
    pub ends_at: String,
    #[serde(default, rename = "minSpendCents")]
    pub min_spend_cents: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyReward {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pointsCost"
    )]
    pub points_cost: f64,
    #[serde(default)]
    pub config: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sortOrder"
    )]
    pub sort_order: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyStatus {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactName"
    )]
    pub contact_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lifetimePoints"
    )]
    pub lifetime_points: f64,
    #[serde(default)]
    pub tier: Option<LoyaltyTierInfo>,
    #[serde(default, rename = "nextTier")]
    pub next_tier: Option<LoyaltyNextTier>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardReady"
    )]
    pub reward_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minPoints"
    )]
    pub min_points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pointsMultiplier"
    )]
    pub points_multiplier: f64,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub benefits: Option<Vec<LoyaltyTierBenefitsItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyTierBenefitsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyTierInfo {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub multiplier: f64,
    #[serde(default)]
    pub benefits: Option<Vec<LoyaltyTierInfoBenefitsItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyTierInfoBenefitsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyTransaction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "balanceAfter"
    )]
    pub balance_after: f64,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "collectPointId")]
    pub collect_point_id: Option<f64>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyUpdateProgram {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: ProgramSettings,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardCount"
    )]
    pub reward_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tierCount"
    )]
    pub tier_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "memberCount"
    )]
    pub member_count: f64,
    #[serde(default)]
    pub rewards: Option<Vec<LoyaltyReward>>,
    #[serde(default)]
    pub tiers: Option<Vec<LoyaltyTier>>,
    #[serde(default, rename = "collectPoints")]
    pub collect_points: Option<Vec<LoyaltyCollectPoint>>,
    #[serde(default, rename = "collectPointsAddVerified")]
    pub collect_points_add_verified: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyWalletAccount {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactId"
    )]
    pub contact_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: LoyaltyWalletAccountTeam,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub program: LoyaltyWalletAccountProgram,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lifetimePoints"
    )]
    pub lifetime_points: f64,
    #[serde(default)]
    pub tier: Option<LoyaltyWalletAccountTier>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rewards: Vec<LoyaltyReward>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyWalletAccountProgram {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: ProgramSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyWalletAccountTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoyaltyWalletAccountTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct McpToolCall {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "toolName"
    )]
    pub tool_name: String,
    #[serde(default, rename = "serverName")]
    pub server_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: McpToolCallStatus,
    #[serde(default, rename = "durationMs")]
    pub duration_ms: Option<f64>,
    #[serde(default, rename = "inputSummary")]
    pub input_summary: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "outputSummary")]
    pub output_summary: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, rename = "roomId")]
    pub room_id: Option<String>,
    #[serde(default, rename = "integrationId")]
    pub integration_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentUuid"
    )]
    pub agent_uuid: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

pub type McpToolCallStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Media {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mime: MediaMime,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub library: MediaLibraryAttributes,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub copyright: Option<String>,
    #[serde(default, rename = "aiGenerated")]
    pub ai_generated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaAttributes {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub order: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub preview_url: Option<String>,
    #[serde(default)]
    pub original_url: Option<String>,
    #[serde(default)]
    pub extension: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaDownload {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lastModified"
    )]
    pub last_modified: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "webkitRelativePath"
    )]
    pub webkit_relative_path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub size: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "arrayBuffer"
    )]
    pub array_buffer: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bytes: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slice: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub stream: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: serde_json::Value,
}

pub type MediaItems = std::collections::HashMap<String, MediaAttributes>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaLibraryAttributes {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub order: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub preview_url: Option<String>,
    #[serde(default)]
    pub original_url: Option<String>,
    #[serde(default)]
    pub extension: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
}

pub type MediaMime = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Meeting {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub room: Option<Room>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "inviteUrl"
    )]
    pub invite_url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: MeetingStatus,
    #[serde(default, rename = "conferenceProvider")]
    pub conference_provider: Option<String>,
    #[serde(default, rename = "conferenceUrl")]
    pub conference_url: Option<String>,
    #[serde(default, rename = "conferenceExternalId")]
    pub conference_external_id: Option<String>,
    #[serde(default)]
    pub configuration: Option<Configuration>,
    #[serde(default, rename = "captureMode")]
    pub capture_mode: Option<String>,
    #[serde(default, rename = "transcriptUrl")]
    pub transcript_url: Option<String>,
    #[serde(default, rename = "summaryUrl")]
    pub summary_url: Option<String>,
    #[serde(default)]
    pub participants: Option<Vec<MeetingParticipant>>,
    #[serde(default)]
    pub agent: Option<AgentSimple>,
    #[serde(default)]
    pub staff: Option<UserSimple>,
    #[serde(default, rename = "isAppointment")]
    pub is_appointment: Option<bool>,
    #[serde(default)]
    pub service: Option<Service>,
    #[serde(default, rename = "bookingStatus")]
    pub booking_status: Option<String>,
    #[serde(default)]
    pub quantity: Option<f64>,
    #[serde(default, rename = "bookingPhone")]
    pub booking_phone: Option<String>,
    #[serde(default, rename = "bookingNotes")]
    pub booking_notes: Option<String>,
    #[serde(default, rename = "bookingSource")]
    pub booking_source: Option<String>,
    #[serde(default, rename = "paymentStatus")]
    pub payment_status: Option<String>,
    #[serde(default, rename = "paymentUrl")]
    pub payment_url: Option<String>,
    #[serde(default, rename = "paymentAmount")]
    pub payment_amount: Option<f64>,
    #[serde(default, rename = "paymentHoldExpiresAt")]
    pub payment_hold_expires_at: Option<String>,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(default, rename = "invoiceId")]
    pub invoice_id: Option<String>,
    #[serde(default, rename = "invoiceUrl")]
    pub invoice_url: Option<String>,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default)]
    pub resources: Option<Vec<MeetingResourcesItem>>,
    #[serde(default, rename = "couponCodes")]
    pub coupon_codes: Option<Vec<MeetingCouponRedemption>>,
    #[serde(default)]
    pub contacts: Option<Vec<Contact>>,
    #[serde(default, rename = "speakerAssignments")]
    pub speaker_assignments: Option<Vec<MeetingSpeakerAssignment>>,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, rename = "scheduledEndAt")]
    pub scheduled_end_at: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, rename = "calendarEventId")]
    pub calendar_event_id: Option<f64>,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default, rename = "endedAt")]
    pub ended_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingCouponRedemption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingJoinInfo {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "inviteUrl"
    )]
    pub invite_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentName"
    )]
    pub agent_name: String,
    #[serde(default, rename = "agentUuid")]
    pub agent_uuid: Option<String>,
    #[serde(default)]
    pub quantity: Option<f64>,
    #[serde(default, rename = "placeSlug")]
    pub place_slug: Option<String>,
    #[serde(default, rename = "serviceSlug")]
    pub service_slug: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: MeetingJoinTeam,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: MeetingStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isPhysical"
    )]
    pub is_physical: bool,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, rename = "scheduledEndAt")]
    pub scheduled_end_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default, rename = "conferenceUrl")]
    pub conference_url: Option<String>,
    #[serde(default, rename = "conferenceProvider")]
    pub conference_provider: Option<String>,
    #[serde(default, rename = "endedAt")]
    pub ended_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canCancel"
    )]
    pub can_cancel: bool,
    #[serde(default, rename = "canReschedule")]
    pub can_reschedule: Option<bool>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub features: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingJoinTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingParticipant {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "profileImageUrl")]
    pub profile_image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingResourcesItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxCapacity"
    )]
    pub max_capacity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingSpeakerAssignment {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "speakerId"
    )]
    pub speaker_id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
}

pub type MeetingStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MeetingSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Memory {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "roomId")]
    pub room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Message {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: MessageRole,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credits: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub audio: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: MessageMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageMeta {
    #[serde(default)]
    pub tx: Option<String>,
    #[serde(default)]
    pub warp: Option<String>,
    #[serde(default)]
    pub inputs: Option<Vec<String>>,
    #[serde(default)]
    pub output: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "timeSavedSeconds")]
    pub time_saved_seconds: Option<f64>,
    #[serde(default, rename = "actionResponded")]
    pub action_responded: Option<bool>,
    #[serde(default)]
    pub reactions: Option<std::collections::HashMap<String, Vec<String>>>,
}

pub type MessageRole = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessagesGenerateAudio {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "audioUrl"
    )]
    pub audio_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessagesToggleReaction {
    #[serde(default)]
    pub reactions: Option<Reactions>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Metric {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unit: String,
    #[serde(default)]
    pub previous: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pageViews"
    )]
    pub page_views: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "uniqueVisitors"
    )]
    pub unique_visitors: f64,
}

pub type MetricSource = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricsResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: MetricSource,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub resource: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub metrics: Vec<Metric>,
    #[serde(default)]
    pub series: Option<Vec<MetricPoint>>,
    #[serde(default, rename = "topPaths")]
    pub top_paths: Option<Vec<MetricTopPath>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricTopPath {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pageViews"
    )]
    pub page_views: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Milestone {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: MilestoneType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub current: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub target: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub remaining: f64,
}

pub type MilestoneType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Mission {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: MissionStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub priority: MissionPriority,
    #[serde(default)]
    pub schedule: Option<MissionSchedule>,
    #[serde(default)]
    pub plan: Option<MissionPlan>,
    #[serde(default)]
    pub budget: Option<MissionBudget>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tickCount"
    )]
    pub tick_count: f64,
    #[serde(default, rename = "roomId")]
    pub room_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentId"
    )]
    pub agent_id: String,
    #[serde(default, rename = "supervisorId")]
    pub supervisor_id: Option<String>,
    #[serde(default, rename = "parentId")]
    pub parent_id: Option<String>,
    #[serde(default, rename = "childCount")]
    pub child_count: Option<f64>,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default, rename = "completedAt")]
    pub completed_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MissionBudget {
    #[serde(default, rename = "maxTokens")]
    pub max_tokens: Option<f64>,
    #[serde(default, rename = "maxCostCents")]
    pub max_cost_cents: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxIterationsPerTick"
    )]
    pub max_iterations_per_tick: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usedTokens"
    )]
    pub used_tokens: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "usedCostCents"
    )]
    pub used_cost_cents: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MissionPlan {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub strategy: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tickBehavior"
    )]
    pub tick_behavior: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "completionConditions"
    )]
    pub completion_conditions: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "reportingStrategy"
    )]
    pub reporting_strategy: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "availableTools"
    )]
    pub available_tools: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "needsSandbox"
    )]
    pub needs_sandbox: bool,
    #[serde(default, rename = "sandboxTemplate")]
    pub sandbox_template: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "needsWorkspace"
    )]
    pub needs_workspace: bool,
}

pub type MissionPriority = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MissionSchedule {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "intervalMs"
    )]
    pub interval_ms: f64,
    #[serde(default, rename = "maxTicks")]
    pub max_ticks: Option<f64>,
    #[serde(default, rename = "maxDurationMs")]
    pub max_duration_ms: Option<f64>,
}

pub type MissionStatus = String;

pub type NativeApp = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Notification {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: NotificationType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub agent: Option<NotificationAgent>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub time: String,
    #[serde(default, rename = "readAt")]
    pub read_at: Option<String>,
    #[serde(default, rename = "respondedAt")]
    pub responded_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub actions: Vec<NotificationAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub highlight: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationAgent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub avatar: String,
}

pub type NotificationChannel = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationSetting {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub channels: Vec<NotificationSettingChannelsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationSettingChannelsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: NotificationChannel,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isEnabled"
    )]
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationsGetAgentSettings {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mutedAgents"
    )]
    pub muted_agents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationsGetDismissedPushKeys {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "notificationKeys"
    )]
    pub notification_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationsToggleAgent {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mutedAgents"
    )]
    pub muted_agents: Vec<String>,
}

pub type NotificationType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OfficeAgent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub avatar: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "roomId"
    )]
    pub room_id: String,
    #[serde(default, rename = "lastActivityAt")]
    pub last_activity_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OfficeMember {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "profileImageUrl")]
    pub profile_image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: String,
    #[serde(default, rename = "lastActivityAt")]
    pub last_activity_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OfficeSnapshot {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "generatedAt"
    )]
    pub generated_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub agents: Vec<OfficeAgent>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub members: Vec<OfficeMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Order {
    #[serde(default, rename = "paidAt")]
    pub paid_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub resource: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: OrderType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, rename = "providerAccountId")]
    pub provider_account_id: Option<String>,
    #[serde(default, rename = "requiresConnectedAccount")]
    pub requires_connected_account: Option<bool>,
    #[serde(default, rename = "usesPlatformAccount")]
    pub uses_platform_account: Option<bool>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: OrderStatus,
    #[serde(default, rename = "paymentUrl")]
    pub payment_url: Option<String>,
    #[serde(default, rename = "invoiceUrl")]
    pub invoice_url: Option<String>,
    #[serde(default, rename = "deliveryNoteUrl")]
    pub delivery_note_url: Option<String>,
    #[serde(default, rename = "shippingLabelUrl")]
    pub shipping_label_url: Option<String>,
    #[serde(default, rename = "justCreated")]
    pub just_created: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "invoiceDate"
    )]
    pub invoice_date: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "serviceDate"
    )]
    pub service_date: String,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub contact: Option<Contact>,
    #[serde(default, rename = "invoiceContactId")]
    pub invoice_contact_id: Option<String>,
    #[serde(default, rename = "invoiceContact")]
    pub invoice_contact: Option<Contact>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub context: Option<OrderContext>,
    #[serde(default, rename = "paymentMode")]
    pub payment_mode: Option<String>,
    #[serde(default, rename = "bankTransfer")]
    pub bank_transfer: Option<OrderBankTransfer>,
    #[serde(default, rename = "paymentMethods")]
    pub payment_methods: Option<Vec<String>>,
    #[serde(default)]
    pub approval: Option<OrderApproval>,
    #[serde(default)]
    pub proposal: Option<SharedProposal>,
    #[serde(default, rename = "paymentMilestones")]
    pub payment_milestones: Option<Vec<OrderPaymentMilestone>>,
    #[serde(default, rename = "priceMode")]
    pub price_mode: Option<String>,
    #[serde(default, rename = "taxRate")]
    pub tax_rate: Option<f64>,
    #[serde(default, rename = "taxValue")]
    pub tax_value: Option<f64>,
    #[serde(default, rename = "netPrice")]
    pub net_price: Option<f64>,
    #[serde(default, rename = "taxBreakdown")]
    pub tax_breakdown: Option<Vec<TaxBreakdownRow>>,
    #[serde(default, rename = "linkVariationId")]
    pub link_variation_id: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, rename = "cancelReason")]
    pub cancel_reason: Option<String>,
    #[serde(default, rename = "refundedAmount")]
    pub refunded_amount: Option<f64>,
    #[serde(default)]
    pub meeting: Option<Meeting>,
    #[serde(default)]
    pub site: Option<Site>,
    #[serde(default, rename = "fulfillmentMethod")]
    pub fulfillment_method: Option<String>,
    #[serde(default, rename = "billingAddress")]
    pub billing_address: Option<AddressSnapshot>,
    #[serde(default, rename = "shippingAddress")]
    pub shipping_address: Option<AddressSnapshot>,
    #[serde(default, rename = "shippingRate")]
    pub shipping_rate: Option<ShippingRateSnapshot>,
    #[serde(default, rename = "fulfillmentLocation")]
    pub fulfillment_location: Option<OrderFulfillmentLocation>,
    #[serde(default, rename = "shippingFee")]
    pub shipping_fee: Option<f64>,
    #[serde(default)]
    pub fulfillments: Option<Vec<Fulfillment>>,
    #[serde(default)]
    pub returns: Option<Vec<Return>>,
    #[serde(default)]
    pub subscription: Option<Subscription>,
    #[serde(default)]
    pub configuration: Option<Vec<OrderConfigurationItem>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<OrderItem>,
    #[serde(default)]
    pub coupon: Option<Coupon>,
    #[serde(default)]
    pub plan: Option<Plan>,
    #[serde(default)]
    pub user: Option<UserPrivate>,
    #[serde(default)]
    pub team: Option<OrderTeam>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isSubscription"
    )]
    pub is_subscription: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderApproval {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub state: OrderApprovalState,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub revision: f64,
    #[serde(default, rename = "merchantConfirmedAt")]
    pub merchant_confirmed_at: Option<String>,
    #[serde(default, rename = "paymentRequestedAt")]
    pub payment_requested_at: Option<String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub changes: Option<OrderApprovalChanges>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderApprovalChanges {
    #[serde(default)]
    pub removed: Option<Vec<String>>,
    #[serde(default)]
    pub added: Option<Vec<OrderChangeItem>>,
    #[serde(default)]
    pub adjusted: Option<Vec<OrderChangeItem>>,
}

pub type OrderApprovalState = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderBankTransfer {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accountHolder"
    )]
    pub account_holder: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub iban: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bic: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderChangeItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderConfigurationItem {
    #[serde(default, rename = "itemId")]
    pub item_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub configuration: Configuration,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderContext {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFulfillmentComponentLots {
    #[serde(default, rename = "variationId")]
    pub variation_id: Option<f64>,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, rename = "unitsPerCase")]
    pub units_per_case: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reserved: Vec<OrderFulfillmentLot>,
    #[serde(default)]
    pub picked: Option<Vec<OrderFulfillmentComponentLotsPickedItem>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub available: Vec<OrderFulfillmentLot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFulfillmentComponentLotsPickedItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "batchId"
    )]
    pub batch_id: f64,
    #[serde(default)]
    pub quantity: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFulfillmentLocation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub instructions: Option<String>,
    #[serde(default)]
    pub address: Option<AddressSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFulfillmentLot {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "batchId"
    )]
    pub batch_id: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lotCode"
    )]
    pub lot_code: String,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default, rename = "bestBefore")]
    pub best_before: Option<String>,
    #[serde(default)]
    pub quantity: Option<f64>,
    #[serde(default)]
    pub available: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFulfillmentLots {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub components: Vec<OrderFulfillmentComponentLots>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderItem {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub barcode: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "unitPrice"
    )]
    pub unit_price: f64,
    #[serde(default, rename = "taxClassId")]
    pub tax_class_id: Option<String>,
    #[serde(default, rename = "taxClassName")]
    pub tax_class_name: Option<String>,
    #[serde(default, rename = "taxRate")]
    pub tax_rate: Option<f64>,
    #[serde(default, rename = "taxAmount")]
    pub tax_amount: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default)]
    pub digital: Option<bool>,
    #[serde(default)]
    pub perishable: Option<bool>,
    #[serde(default, rename = "sellerTeamSlug")]
    pub seller_team_slug: Option<String>,
    #[serde(default)]
    pub media: Option<Vec<Media>>,
}

pub type OrderPriceMode = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersNotify {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersPay {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersPreviewApproval {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<OrdersPreviewApprovalItemsItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub discount: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shippingFee"
    )]
    pub shipping_fee: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxBreakdown"
    )]
    pub tax_breakdown: Vec<OrdersPreviewApprovalTaxBreakdownItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersPreviewApprovalItemsItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, rename = "variationId")]
    pub variation_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "unitPrice"
    )]
    pub unit_price: f64,
    #[serde(default, rename = "taxRate")]
    pub tax_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersPreviewApprovalTaxBreakdownItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersReorder {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub added: Vec<OrdersReorderAddedItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skipped: Vec<OrdersReorderSkippedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersReorderAddedItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrdersReorderSkippedItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
}

pub type OrderStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OrderTeam {
    Team(Team),
    TeamPrivate(TeamPrivate),
}

impl Default for OrderTeam {
    fn default() -> Self {
        Self::Team(Default::default())
    }
}

pub type OrderType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaginatedResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub data: Vec<serde_json::Value>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub current_page: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub per_page: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub last_page: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Pass {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub contact: Contact,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: Team,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub benefit: Option<PassBenefit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PassBenefit {
    #[serde(default, rename = "pointName")]
    pub point_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub earning: PassBenefitEarning,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reward: PassBenefitReward,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PassBenefitEarning {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: f64,
    #[serde(default, rename = "minimumSpendCents")]
    pub minimum_spend_cents: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PassBenefitReward {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pointsCost"
    )]
    pub points_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaymentAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub connected: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "chargesEnabled"
    )]
    pub charges_enabled: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "payoutsEnabled"
    )]
    pub payouts_enabled: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "detailsSubmitted"
    )]
    pub details_submitted: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub requirements: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaymentAccountOnboarding {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PendingApprovalMessage {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: MessageRole,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub credits: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub audio: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: PendingApprovalMessageMeta,
    #[serde(default)]
    pub team: Option<PendingApprovalMessageTeam>,
    #[serde(default, rename = "agentProfile")]
    pub agent_profile: Option<PendingApprovalMessageAgentProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PendingApprovalMessageAgentProfile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PendingApprovalMessageMeta {
    #[serde(default)]
    pub tx: Option<String>,
    #[serde(default)]
    pub warp: Option<String>,
    #[serde(default)]
    pub inputs: Option<Vec<String>>,
    #[serde(default)]
    pub output: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "timeSavedSeconds")]
    pub time_saved_seconds: Option<f64>,
    #[serde(default, rename = "actionResponded")]
    pub action_responded: Option<bool>,
    #[serde(default)]
    pub reactions: Option<std::collections::HashMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PendingApprovalMessageTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PendingMediaImport {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "agentId"
    )]
    pub agent_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "roomId"
    )]
    pub room_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "messageId"
    )]
    pub message_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub action: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Place {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default)]
    pub tagline: Option<TranslatableValue>,
    #[serde(default)]
    pub description: Option<TranslatableValue>,
    #[serde(default)]
    pub content: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lat: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lng: f64,
    #[serde(default, rename = "altitudeM")]
    pub altitude_m: Option<f64>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default, rename = "postalCode")]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub primary: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookable: bool,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default, rename = "openingHours")]
    pub opening_hours: Option<serde_json::Value>,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reviews: Vec<PlaceReview>,
    #[serde(default, rename = "reviewsSyncedAt")]
    pub reviews_synced_at: Option<String>,
    #[serde(default, rename = "mapsUrl")]
    pub maps_url: Option<String>,
    #[serde(default, rename = "googleMapsUrl")]
    pub google_maps_url: Option<String>,
    #[serde(default, rename = "appleMapsUrl")]
    pub apple_maps_url: Option<String>,
    #[serde(default, rename = "canonicalBookingUrl")]
    pub canonical_booking_url: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default, rename = "coverMedia")]
    pub cover_media: Option<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gallery: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub audio: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub models: Vec<Media>,
    #[serde(default)]
    pub meta: Option<PlaceMeta>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guides: Vec<PlaceGuide>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceGuide {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rating: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxRating"
    )]
    pub max_rating: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guide: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub breakdown: Option<serde_json::Value>,
    #[serde(default, rename = "syncedAt")]
    pub synced_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceMeta {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default, rename = "mapsUrl")]
    pub maps_url: Option<String>,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<f64>,
    #[serde(default, rename = "businessStatus")]
    pub business_status: Option<String>,
    #[serde(default, rename = "imagePath")]
    pub image_path: Option<String>,
    #[serde(default, rename = "imageCopyright")]
    pub image_copyright: Option<String>,
    #[serde(default)]
    pub reviews: Option<Vec<PlaceReview>>,
    #[serde(default, rename = "reviewsSyncedAt")]
    pub reviews_synced_at: Option<String>,
    #[serde(default, rename = "googlePlaceId")]
    pub google_place_id: Option<String>,
    #[serde(default, rename = "googleBusinessProfileUrl")]
    pub google_business_profile_url: Option<String>,
    #[serde(default, rename = "applePlaceId")]
    pub apple_place_id: Option<String>,
    #[serde(default, rename = "appleBusinessConnectUrl")]
    pub apple_business_connect_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceProfile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default, rename = "postalCode")]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lat: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lng: f64,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, rename = "mapsUrl")]
    pub maps_url: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reviews: Vec<PlaceReview>,
    #[serde(default, rename = "reviewsSyncedAt")]
    pub reviews_synced_at: Option<String>,
    #[serde(default, rename = "openingHours")]
    pub opening_hours: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guides: Vec<PlaceGuide>,
    #[serde(default)]
    pub cover: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceProvider {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceProviderSearchResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceId"
    )]
    pub source_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub location: PlaceProviderSearchResultLocation,
    #[serde(default, rename = "businessStatus")]
    pub business_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceProviderSearchResultLocation {
    #[serde(default)]
    pub lat: Option<f64>,
    #[serde(default)]
    pub lng: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaceReview {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "authorName")]
    pub author_name: Option<String>,
    #[serde(default, rename = "authorUri")]
    pub author_uri: Option<String>,
    #[serde(default, rename = "authorPhotoUrl")]
    pub author_photo_url: Option<String>,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default, rename = "relativeTime")]
    pub relative_time: Option<String>,
    #[serde(default, rename = "publishTime")]
    pub publish_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Plan {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub resource: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceDisplay"
    )]
    pub price_display: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub interval: PlanInterval,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "intervalDisplay"
    )]
    pub interval_display: PlanInterval,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub features: Vec<PlanFeature>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub benefits: PlanBenefits,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub limits: PlanLimits,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub extras: PlanExtras,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: PlanMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanBenefit {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: TranslatableValue,
    #[serde(default)]
    pub tip: Option<TranslatableValue>,
    #[serde(default)]
    pub secondary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanBenefits {
    #[serde(default)]
    pub contacts: Option<PlanBenefit>,
    #[serde(default)]
    pub campaigns: Option<PlanBenefit>,
    #[serde(default)]
    pub automations: Option<PlanBenefit>,
    #[serde(default)]
    pub documents: Option<PlanBenefit>,
    #[serde(default)]
    pub general: Option<PlanBenefit>,
    #[serde(default)]
    pub messages: Option<PlanBenefit>,
    #[serde(default, rename = "team-members")]
    pub team_members: Option<PlanBenefit>,
    #[serde(default)]
    pub teams: Option<PlanBenefit>,
    #[serde(default)]
    pub support: Option<PlanBenefit>,
    #[serde(default)]
    pub agent: Option<PlanBenefit>,
    #[serde(default, rename = "auto-mode")]
    pub auto_mode: Option<PlanBenefit>,
    #[serde(default, rename = "cloud-sync")]
    pub cloud_sync: Option<PlanBenefit>,
    #[serde(default, rename = "wallet-cloud")]
    pub wallet_cloud: Option<PlanBenefit>,
    #[serde(default, rename = "wallet-cloud-premium")]
    pub wallet_cloud_premium: Option<PlanBenefit>,
    #[serde(default, rename = "wallet-multi")]
    pub wallet_multi: Option<PlanBenefit>,
    #[serde(default)]
    pub cards: Option<PlanBenefit>,
    #[serde(default)]
    pub alerts: Option<PlanBenefit>,
    #[serde(default, rename = "advanced-commands")]
    pub advanced_commands: Option<PlanBenefit>,
    #[serde(default)]
    pub tasks: Option<PlanBenefit>,
    #[serde(default)]
    pub integrations: Option<PlanBenefit>,
    #[serde(default, rename = "message-history")]
    pub message_history: Option<PlanBenefit>,
    #[serde(default)]
    pub memory: Option<PlanBenefit>,
    #[serde(default, rename = "voice-input")]
    pub voice_input: Option<PlanBenefit>,
    #[serde(default, rename = "voice-live")]
    pub voice_live: Option<PlanBenefit>,
    #[serde(default, rename = "image-gen")]
    pub image_gen: Option<PlanBenefit>,
    #[serde(default, rename = "video-gen")]
    pub video_gen: Option<PlanBenefit>,
    #[serde(default)]
    pub openclaw: Option<PlanBenefit>,
    #[serde(default)]
    pub skills: Option<PlanBenefit>,
    #[serde(default)]
    pub items: Option<PlanBenefit>,
    #[serde(default, rename = "context-length")]
    pub context_length: Option<PlanBenefit>,
    #[serde(default, rename = "workspace-storage")]
    pub workspace_storage: Option<PlanBenefit>,
    #[serde(default)]
    pub ingestions: Option<PlanBenefit>,
    #[serde(default, rename = "agent-email")]
    pub agent_email: Option<PlanBenefit>,
    #[serde(default, rename = "streak-freezes")]
    pub streak_freezes: Option<PlanBenefit>,
    #[serde(default)]
    pub byok: Option<PlanBenefit>,
    #[serde(default, rename = "phone-call")]
    pub phone_call: Option<PlanBenefit>,
    #[serde(default, rename = "phone-number")]
    pub phone_number: Option<PlanBenefit>,
    #[serde(default, rename = "meeting-bot")]
    pub meeting_bot: Option<PlanBenefit>,
    #[serde(default, rename = "custom-domain")]
    pub custom_domain: Option<PlanBenefit>,
    #[serde(default)]
    pub links: Option<PlanBenefit>,
    #[serde(default, rename = "store-fee-rate")]
    pub store_fee_rate: Option<PlanBenefit>,
    #[serde(default, rename = "store-fee-rate-physical")]
    pub store_fee_rate_physical: Option<PlanBenefit>,
    #[serde(default, rename = "tap-to-pay")]
    pub tap_to_pay: Option<PlanBenefit>,
    #[serde(default, rename = "social-posts")]
    pub social_posts: Option<PlanBenefit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanExtra {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "unitName"
    )]
    pub unit_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanExtras {
    #[serde(default)]
    pub contacts: Option<PlanExtra>,
    #[serde(default)]
    pub campaigns: Option<PlanExtra>,
    #[serde(default)]
    pub automations: Option<PlanExtra>,
    #[serde(default)]
    pub documents: Option<PlanExtra>,
    #[serde(default)]
    pub general: Option<PlanExtra>,
    #[serde(default)]
    pub messages: Option<PlanExtra>,
    #[serde(default, rename = "team-members")]
    pub team_members: Option<PlanExtra>,
    #[serde(default)]
    pub teams: Option<PlanExtra>,
    #[serde(default)]
    pub support: Option<PlanExtra>,
    #[serde(default)]
    pub agent: Option<PlanExtra>,
    #[serde(default, rename = "auto-mode")]
    pub auto_mode: Option<PlanExtra>,
    #[serde(default, rename = "cloud-sync")]
    pub cloud_sync: Option<PlanExtra>,
    #[serde(default, rename = "wallet-cloud")]
    pub wallet_cloud: Option<PlanExtra>,
    #[serde(default, rename = "wallet-cloud-premium")]
    pub wallet_cloud_premium: Option<PlanExtra>,
    #[serde(default, rename = "wallet-multi")]
    pub wallet_multi: Option<PlanExtra>,
    #[serde(default)]
    pub cards: Option<PlanExtra>,
    #[serde(default)]
    pub alerts: Option<PlanExtra>,
    #[serde(default, rename = "advanced-commands")]
    pub advanced_commands: Option<PlanExtra>,
    #[serde(default)]
    pub tasks: Option<PlanExtra>,
    #[serde(default)]
    pub integrations: Option<PlanExtra>,
    #[serde(default, rename = "message-history")]
    pub message_history: Option<PlanExtra>,
    #[serde(default)]
    pub memory: Option<PlanExtra>,
    #[serde(default, rename = "voice-input")]
    pub voice_input: Option<PlanExtra>,
    #[serde(default, rename = "voice-live")]
    pub voice_live: Option<PlanExtra>,
    #[serde(default, rename = "image-gen")]
    pub image_gen: Option<PlanExtra>,
    #[serde(default, rename = "video-gen")]
    pub video_gen: Option<PlanExtra>,
    #[serde(default)]
    pub openclaw: Option<PlanExtra>,
    #[serde(default)]
    pub skills: Option<PlanExtra>,
    #[serde(default)]
    pub items: Option<PlanExtra>,
    #[serde(default, rename = "context-length")]
    pub context_length: Option<PlanExtra>,
    #[serde(default, rename = "workspace-storage")]
    pub workspace_storage: Option<PlanExtra>,
    #[serde(default)]
    pub ingestions: Option<PlanExtra>,
    #[serde(default, rename = "agent-email")]
    pub agent_email: Option<PlanExtra>,
    #[serde(default, rename = "streak-freezes")]
    pub streak_freezes: Option<PlanExtra>,
    #[serde(default)]
    pub byok: Option<PlanExtra>,
    #[serde(default, rename = "phone-call")]
    pub phone_call: Option<PlanExtra>,
    #[serde(default, rename = "phone-number")]
    pub phone_number: Option<PlanExtra>,
    #[serde(default, rename = "meeting-bot")]
    pub meeting_bot: Option<PlanExtra>,
    #[serde(default, rename = "custom-domain")]
    pub custom_domain: Option<PlanExtra>,
    #[serde(default)]
    pub links: Option<PlanExtra>,
    #[serde(default, rename = "store-fee-rate")]
    pub store_fee_rate: Option<PlanExtra>,
    #[serde(default, rename = "store-fee-rate-physical")]
    pub store_fee_rate_physical: Option<PlanExtra>,
    #[serde(default, rename = "tap-to-pay")]
    pub tap_to_pay: Option<PlanExtra>,
    #[serde(default, rename = "social-posts")]
    pub social_posts: Option<PlanExtra>,
}

pub type PlanFeature = String;

pub type PlanInterval = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanLimits {
    #[serde(default)]
    pub contacts: Option<f64>,
    #[serde(default)]
    pub campaigns: Option<f64>,
    #[serde(default)]
    pub automations: Option<f64>,
    #[serde(default)]
    pub documents: Option<f64>,
    #[serde(default)]
    pub general: Option<f64>,
    #[serde(default)]
    pub messages: Option<f64>,
    #[serde(default, rename = "team-members")]
    pub team_members: Option<f64>,
    #[serde(default)]
    pub teams: Option<f64>,
    #[serde(default)]
    pub support: Option<f64>,
    #[serde(default)]
    pub agent: Option<f64>,
    #[serde(default, rename = "auto-mode")]
    pub auto_mode: Option<f64>,
    #[serde(default, rename = "cloud-sync")]
    pub cloud_sync: Option<f64>,
    #[serde(default, rename = "wallet-cloud")]
    pub wallet_cloud: Option<f64>,
    #[serde(default, rename = "wallet-cloud-premium")]
    pub wallet_cloud_premium: Option<f64>,
    #[serde(default, rename = "wallet-multi")]
    pub wallet_multi: Option<f64>,
    #[serde(default)]
    pub cards: Option<f64>,
    #[serde(default)]
    pub alerts: Option<f64>,
    #[serde(default, rename = "advanced-commands")]
    pub advanced_commands: Option<f64>,
    #[serde(default)]
    pub tasks: Option<f64>,
    #[serde(default)]
    pub integrations: Option<f64>,
    #[serde(default, rename = "message-history")]
    pub message_history: Option<f64>,
    #[serde(default)]
    pub memory: Option<f64>,
    #[serde(default, rename = "voice-input")]
    pub voice_input: Option<f64>,
    #[serde(default, rename = "voice-live")]
    pub voice_live: Option<f64>,
    #[serde(default, rename = "image-gen")]
    pub image_gen: Option<f64>,
    #[serde(default, rename = "video-gen")]
    pub video_gen: Option<f64>,
    #[serde(default)]
    pub openclaw: Option<f64>,
    #[serde(default)]
    pub skills: Option<f64>,
    #[serde(default)]
    pub items: Option<f64>,
    #[serde(default, rename = "context-length")]
    pub context_length: Option<f64>,
    #[serde(default, rename = "workspace-storage")]
    pub workspace_storage: Option<f64>,
    #[serde(default)]
    pub ingestions: Option<f64>,
    #[serde(default, rename = "agent-email")]
    pub agent_email: Option<f64>,
    #[serde(default, rename = "streak-freezes")]
    pub streak_freezes: Option<f64>,
    #[serde(default)]
    pub byok: Option<f64>,
    #[serde(default, rename = "phone-call")]
    pub phone_call: Option<f64>,
    #[serde(default, rename = "phone-number")]
    pub phone_number: Option<f64>,
    #[serde(default, rename = "meeting-bot")]
    pub meeting_bot: Option<f64>,
    #[serde(default, rename = "custom-domain")]
    pub custom_domain: Option<f64>,
    #[serde(default)]
    pub links: Option<f64>,
    #[serde(default, rename = "store-fee-rate")]
    pub store_fee_rate: Option<f64>,
    #[serde(default, rename = "store-fee-rate-physical")]
    pub store_fee_rate_physical: Option<f64>,
    #[serde(default, rename = "tap-to-pay")]
    pub tap_to_pay: Option<f64>,
    #[serde(default, rename = "social-posts")]
    pub social_posts: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanMeta {
    #[serde(default, rename = "appleProductId")]
    pub apple_product_id: Option<String>,
    #[serde(default, rename = "googleProductId")]
    pub google_product_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "trialPeriodDays"
    )]
    pub trial_period_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isLifetime"
    )]
    pub is_lifetime: bool,
}

pub type PricingModel = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Product {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub name: TranslatableValue,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub description: Option<TranslatableValue>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, rename = "priceDisplay")]
    pub price_display: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub unit: Option<TranslatableValue>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub public: Option<bool>,
    #[serde(default)]
    pub meta: Option<ProductMeta>,
    #[serde(default)]
    pub r#virtual: Option<bool>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default, rename = "taxClassId")]
    pub tax_class_id: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub variations: Vec<ProductVariation>,
    #[serde(default, rename = "relatedProducts")]
    pub related_products: Option<Vec<ProductRelation>>,
    #[serde(default)]
    pub rating: Option<ProductRating>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "volumePrices")]
    pub volume_prices: Option<Vec<VolumePrice>>,
    #[serde(default)]
    pub media: Option<Vec<Media>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductBatch {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, rename = "variationId")]
    pub variation_id: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "stockPool"
    )]
    pub stock_pool: StockPool,
    #[serde(default, rename = "fulfillmentLocationId")]
    pub fulfillment_location_id: Option<f64>,
    #[serde(default, rename = "fulfillmentLocationName")]
    pub fulfillment_location_name: Option<String>,
    #[serde(default, rename = "bestBefore")]
    pub best_before: Option<String>,
    #[serde(default, rename = "producedAt")]
    pub produced_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reserved: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub available: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ProductBatchStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "needsReview"
    )]
    pub needs_review: bool,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(default, rename = "externalSku")]
    pub external_sku: Option<String>,
    #[serde(default, rename = "externalLocation")]
    pub external_location: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub movements: Option<Vec<ProductBatchMovement>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductBatchMovement {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "balanceAfter"
    )]
    pub balance_after: f64,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<f64>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

pub type ProductBatchStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductBundle {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mode: BundleFulfillmentMode,
    #[serde(default, rename = "selectionMin")]
    pub selection_min: Option<f64>,
    #[serde(default, rename = "selectionMax")]
    pub selection_max: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sameLot"
    )]
    pub same_lot: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ProductBundleItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductBundleItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "componentVariationId"
    )]
    pub component_variation_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "componentSku"
    )]
    pub component_sku: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "componentName"
    )]
    pub component_name: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, rename = "selectionGroup")]
    pub selection_group: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceDelta"
    )]
    pub price_delta: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "autoIncluded"
    )]
    pub auto_included: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub digital: bool,
    #[serde(default, rename = "batchTracked")]
    pub batch_tracked: Option<bool>,
    #[serde(default)]
    pub available: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductCategories {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub categories: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasUntagged"
    )]
    pub has_untagged: bool,
}

pub type ProductDetailKind = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductDetailRow {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: ProductDetailText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: ProductDetailText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductDetailSection {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: ProductDetailText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub kind: ProductDetailKind,
    #[serde(default)]
    pub text: Option<ProductDetailSectionText>,
    #[serde(default)]
    pub rows: Option<Vec<ProductDetailRow>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProductDetailSectionText {
    String(String),
    TranslatableValue(TranslatableValue),
}

impl Default for ProductDetailSectionText {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProductDetailText {
    String(String),
    TranslatableValue(TranslatableValue),
}

impl Default for ProductDetailText {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductDiscount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub original: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductFacets {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub categories: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, rename = "priceMin")]
    pub price_min: Option<f64>,
    #[serde(default, rename = "priceMax")]
    pub price_max: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductMeta {
    #[serde(default, rename = "googleProductCategory")]
    pub google_product_category: Option<f64>,
    #[serde(default)]
    pub brand: Option<String>,
    #[serde(default)]
    pub details: Option<Vec<ProductDetailSection>>,
    #[serde(default)]
    pub perishable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductPieces {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductRating {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub average: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductRelation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ProductRelationType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub variations: Vec<ProductVariation>,
}

pub type ProductRelationType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductVariation {
    #[serde(default)]
    pub resource: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(default)]
    pub barcode: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub name: TranslatableValue,
    #[serde(default)]
    pub r#type: Option<ProductVariationType>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub description: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default, rename = "pricingModel")]
    pub pricing_model: Option<String>,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub quantity: Option<f64>,
    #[serde(default)]
    pub media: Option<Vec<Media>>,
    #[serde(default)]
    pub preview: Option<Vec<Media>>,
    #[serde(default)]
    pub stock: Option<StockLevel>,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub preorder: Option<bool>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub hidden: Option<bool>,
    #[serde(default, rename = "availableAt")]
    pub available_at: Option<String>,
    #[serde(default)]
    pub order: Option<f64>,
    #[serde(default)]
    pub pieces: Option<ProductPieces>,
    #[serde(default)]
    pub discount: Option<ProductDiscount>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_or_empty_array_as_default"
    )]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub product: Option<Box<Product>>,
    #[serde(default)]
    pub meta: Option<ProductVariationMeta>,
    #[serde(default, rename = "externalReferences")]
    pub external_references: Option<Vec<ProductVariationExternalReference>>,
    #[serde(default, rename = "nativePriceStr")]
    pub native_price_str: Option<String>,
    #[serde(default, rename = "batchTracked")]
    pub batch_tracked: Option<bool>,
    #[serde(default)]
    pub bundle: Option<ProductBundle>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductVariationExternalReference {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: ProductVariationExternalSource,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "externalId"
    )]
    pub external_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type ProductVariationExternalSource = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductVariationMeta {
    #[serde(default, rename = "itemGroupId")]
    pub item_group_id: Option<String>,
    #[serde(default, rename = "appleProductId")]
    pub apple_product_id: Option<String>,
    #[serde(default, rename = "googleProductId")]
    pub google_product_id: Option<String>,
    #[serde(default)]
    pub gtin: Option<String>,
    #[serde(default)]
    pub mpn: Option<String>,
    #[serde(default)]
    pub condition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductVariationType {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProgramSettings {
    #[serde(default)]
    pub point_name: Option<String>,
    #[serde(default, rename = "accrual.type")]
    pub accrual_type: Option<String>,
    #[serde(default, rename = "accrual.value")]
    pub accrual_value: Option<f64>,
    #[serde(default, rename = "accrual.min_spend_cents")]
    pub accrual_min_spend_cents: Option<f64>,
    #[serde(default, rename = "accrual.exempt_items")]
    pub accrual_exempt_items: Option<Vec<String>>,
    #[serde(default, rename = "points.expire_months")]
    pub points_expire_months: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Project {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ProjectStatus,
    #[serde(default)]
    pub brief: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "outputPreset"
    )]
    pub output_preset: ProjectOutputPreset,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "outputType"
    )]
    pub output_type: ProjectOutputType,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "selectedSkills"
    )]
    pub selected_skills: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "targetPlatforms"
    )]
    pub target_platforms: Vec<String>,
    #[serde(default)]
    pub script: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub storyboard: Vec<ProjectShot>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "referenceImages"
    )]
    pub reference_images: Vec<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub clips: Option<ProjectClips>,
    #[serde(default)]
    pub template: Option<ProjectTemplate>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "generatedImages"
    )]
    pub generated_images: Vec<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "generatedVideos"
    )]
    pub generated_videos: Vec<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "generatedAudio"
    )]
    pub generated_audio: Vec<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub assembly: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub soundtrack: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "finalAsset")]
    pub final_asset: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub nsfw: bool,
    #[serde(default, rename = "studioState")]
    pub studio_state: Option<ProjectStudioState>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub revisions: Vec<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub elements: Vec<Element>,
    #[serde(default, rename = "latestExport")]
    pub latest_export: Option<ProjectExport>,
    #[serde(default)]
    pub team: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectCaptionStyle {
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default, rename = "fontSize")]
    pub font_size: Option<f64>,
    #[serde(default, rename = "primaryColor")]
    pub primary_color: Option<String>,
    #[serde(default, rename = "highlightColor")]
    pub highlight_color: Option<String>,
    #[serde(default)]
    pub position: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectClipCandidate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub excerpt: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startMs"
    )]
    pub start_ms: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endMs"
    )]
    pub end_ms: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "durationMs"
    )]
    pub duration_ms: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub score: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
    #[serde(default, rename = "platformFit")]
    pub platform_fit: Option<Vec<String>>,
    #[serde(default)]
    pub selected: Option<bool>,
    #[serde(default, rename = "viralityScore")]
    pub virality_score: Option<f64>,
    #[serde(default, rename = "thumbnailUrl")]
    pub thumbnail_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectClips {
    #[serde(default, rename = "sourceMedia")]
    pub source_media: Option<Vec<ProjectSourceMedia>>,
    #[serde(default, rename = "sourceUrl")]
    pub source_url: Option<String>,
    #[serde(default)]
    pub transcript: Option<ProjectTranscript>,
    #[serde(default)]
    pub candidates: Option<Vec<ProjectClipCandidate>>,
    #[serde(default)]
    pub selected: Option<Vec<ProjectSelectedClip>>,
    #[serde(default, rename = "captionStyle")]
    pub caption_style: Option<ProjectCaptionStyle>,
    #[serde(default, rename = "targetLanguage")]
    pub target_language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectExport {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub assets: Vec<ProjectExportAsset>,
    #[serde(default)]
    pub script: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "clientName")]
    pub client_name: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default, rename = "posterUrl")]
    pub poster_url: Option<String>,
    #[serde(default, rename = "contactSheetUrl")]
    pub contact_sheet_url: Option<String>,
    #[serde(default)]
    pub credits: Option<ProjectExportCredits>,
    #[serde(default)]
    pub rights: Option<ProjectExportRights>,
    #[serde(default, rename = "sourceFiles")]
    pub source_files: Option<Vec<ProjectExportAsset>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectExportAsset {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mimeType"
    )]
    pub mime_type: String,
    #[serde(default, rename = "thumbnailUrl")]
    pub thumbnail_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProjectExportCredits {
    String(String),
    Array(Vec<String>),
}

impl Default for ProjectExportCredits {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectExportResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub project: Project,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub export: ProjectExport,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "exportUrl"
    )]
    pub export_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProjectExportRights {
    String(String),
    Array(Vec<String>),
}

impl Default for ProjectExportRights {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectInputAssistResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default)]
    pub rationale: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
}

pub type ProjectOutputPreset = String;

pub type ProjectOutputType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectSelectedClip {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "candidateId")]
    pub candidate_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub excerpt: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startMs"
    )]
    pub start_ms: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endMs"
    )]
    pub end_ms: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "durationMs"
    )]
    pub duration_ms: f64,
    #[serde(default, rename = "captionsEnabled")]
    pub captions_enabled: Option<bool>,
    #[serde(default, rename = "captionText")]
    pub caption_text: Option<String>,
    #[serde(default, rename = "viralityScore")]
    pub virality_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectShot {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, rename = "subjectContext")]
    pub subject_context: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub camera: Option<String>,
    #[serde(default)]
    pub composition: Option<String>,
    #[serde(default, rename = "lensFocus")]
    pub lens_focus: Option<String>,
    #[serde(default)]
    pub ambiance: Option<String>,
    #[serde(default, rename = "audioCues")]
    pub audio_cues: Option<String>,
    #[serde(default)]
    pub dialogue: Option<String>,
    #[serde(default, rename = "negativePrompt")]
    pub negative_prompt: Option<String>,
    #[serde(default, rename = "platformConstraints")]
    pub platform_constraints: Option<String>,
    #[serde(default, rename = "durationSeconds")]
    pub duration_seconds: Option<f64>,
    #[serde(default, rename = "aspectRatio")]
    pub aspect_ratio: Option<String>,
    #[serde(default, rename = "renderMode")]
    pub render_mode: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default, rename = "referenceImages")]
    pub reference_images: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    #[serde(default, rename = "firstFrame")]
    pub first_frame: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "lastFrame")]
    pub last_frame: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "motionReference")]
    pub motion_reference: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectsOrchestrate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub project: Project,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectSourceMedia {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectsProduce {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
}

pub type ProjectStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStudioHistoryEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub role: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStudioQuestion {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub question: String,
    #[serde(default)]
    pub rationale: Option<String>,
    #[serde(default)]
    pub placeholder: Option<String>,
}

pub type ProjectStudioStage = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStudioState {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub stage: ProjectStudioStage,
    #[serde(default, rename = "assistantReply")]
    pub assistant_reply: Option<String>,
    #[serde(default)]
    pub questions: Option<Vec<ProjectStudioQuestion>>,
    #[serde(default)]
    pub summary: Option<ProjectStudioSummary>,
    #[serde(default, rename = "styleDirections")]
    pub style_directions: Option<Vec<ProjectStyleDirection>>,
    #[serde(default, rename = "autoSelectedSkills")]
    pub auto_selected_skills: Option<Vec<ProjectStudioStateAutoSelectedSkillsItem>>,
    #[serde(default)]
    pub conversation: Option<Vec<ProjectStudioHistoryEntry>>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStudioStateAutoSelectedSkillsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStudioSummary {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "shortSummary"
    )]
    pub short_summary: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub brief: String,
    #[serde(default, rename = "platformStrategy")]
    pub platform_strategy: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "outputPreset"
    )]
    pub output_preset: ProjectOutputPreset,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "targetPlatforms"
    )]
    pub target_platforms: Vec<String>,
    #[serde(default)]
    pub hook: Option<String>,
    #[serde(default)]
    pub voiceover: Option<String>,
    #[serde(default)]
    pub cta: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectStyleDirection {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lookAndFeel"
    )]
    pub look_and_feel: String,
    #[serde(default)]
    pub hook: Option<String>,
    #[serde(default)]
    pub cta: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "promptSeed"
    )]
    pub prompt_seed: String,
    #[serde(default, rename = "previewMedia")]
    pub preview_media: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectTemplate {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "elementVariationId"
    )]
    pub element_variation_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mode: TemplateMode,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub values: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectTranscript {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default, rename = "durationSeconds")]
    pub duration_seconds: Option<f64>,
    #[serde(default)]
    pub segments: Option<Vec<ProjectTranscriptSegment>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectTranscriptSegment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startMs"
    )]
    pub start_ms: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endMs"
    )]
    pub end_ms: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Proposal {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "chainId"
    )]
    pub chain_id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub proposer: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entity: Entity,
    #[serde(default)]
    pub upvotes: Option<String>,
    #[serde(default)]
    pub downvotes: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "approvePercent"
    )]
    pub approve_percent: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "quorumPercent"
    )]
    pub quorum_percent: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub weighted: bool,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ProposalStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub actions: Vec<ProposalAction>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub poll: serde_json::Value,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub permissions: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub guards: Vec<serde_json::Value>,
    #[serde(default)]
    pub signing: Option<ProposalSigning>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub attachments: MediaItems,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub processed: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub ended: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub finalizing: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub executable: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "justCreated"
    )]
    pub just_created: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tx: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contentHash"
    )]
    pub content_hash: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "actionsHash"
    )]
    pub actions_hash: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub trashed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalAction {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub destination: String,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub payments: Vec<ProposalActionPayment>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub arguments: Vec<String>,
    #[serde(default, rename = "targetUser")]
    pub target_user: Option<serde_json::Value>,
    #[serde(default, rename = "targetContract")]
    pub target_contract: Option<serde_json::Value>,
    #[serde(default)]
    pub ticket: Option<serde_json::Value>,
    #[serde(default)]
    pub bounty: Option<serde_json::Value>,
    #[serde(default)]
    pub guards: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalActionPayment {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tokenId"
    )]
    pub token_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "tokenNonce"
    )]
    pub token_nonce: f64,
    #[serde(default, rename = "tokenDecimals")]
    pub token_decimals: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalAnalytics {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub range: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub proposals: Vec<ProposalAnalyticsRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalAnalyticsRow {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "proposalId"
    )]
    pub proposal_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
    #[serde(default, rename = "lastViewedAt")]
    pub last_viewed_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub confirmed: f64,
    #[serde(default)]
    pub daily: Option<Vec<ProposalAnalyticsRowDailyItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalAnalyticsRowDailyItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
}

pub type PaymentMilestoneStatus = String;

pub type PaymentMilestoneTrigger = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalPaymentMilestone {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "percentageBasisPoints"
    )]
    pub percentage_basis_points: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub trigger: PaymentMilestoneTrigger,
    #[serde(default, rename = "triggerOffsetDays")]
    pub trigger_offset_days: Option<f64>,
    #[serde(default, rename = "dueDays")]
    pub due_days: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderPaymentMilestone {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "percentageBasisPoints"
    )]
    pub percentage_basis_points: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub trigger: PaymentMilestoneTrigger,
    #[serde(default, rename = "triggerOffsetDays")]
    pub trigger_offset_days: Option<f64>,
    #[serde(default, rename = "dueDays")]
    pub due_days: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "netCents"
    )]
    pub net_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxCents"
    )]
    pub tax_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "grossCents"
    )]
    pub gross_cents: f64,
    #[serde(default, rename = "taxBreakdown")]
    pub tax_breakdown: Vec<PaymentMilestoneTaxBreakdownRow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: PaymentMilestoneStatus,
    #[serde(default, rename = "triggeredAt")]
    pub triggered_at: Option<String>,
    #[serde(default, rename = "paidAt")]
    pub paid_at: Option<String>,
    #[serde(default, rename = "paymentOrder")]
    pub payment_order: Option<OrderPaymentMilestonePaymentOrder>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaymentMilestoneTaxBreakdownRow {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderPaymentMilestonePaymentOrder {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, rename = "paymentUrl")]
    pub payment_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, rename = "minimumTermDays")]
    pub minimum_term_days: Option<f64>,
    #[serde(default, rename = "choiceGroup")]
    pub choice_group: Option<String>,
    #[serde(default, rename = "requiresItemId")]
    pub requires_item_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pricingModel"
    )]
    pub pricing_model: PricingModel,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub snapshot: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalItemPricing {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub discount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gross: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "taxRate"
    )]
    pub tax_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalPricing {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub discount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gross: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceMode"
    )]
    pub price_mode: OrderPriceMode,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ProposalItemPricing>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub groups: Vec<ProposalPricingGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalPricingAmounts {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gross: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalPricingGroup {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subtotal: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub discount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub net: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gross: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pricingModel"
    )]
    pub pricing_model: PricingModel,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub regular: ProposalPricingAmounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalsDelete {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalShareTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub logo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalSigning {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub has: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub can: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProposalStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalCount"
    )]
    pub total_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sentCount"
    )]
    pub sent_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "convertedCount"
    )]
    pub converted_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pipelineValueCents"
    )]
    pub pipeline_value_cents: f64,
}

pub type ProposalStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicCourse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub version: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub summary: CourseLocalizedText,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sections: Vec<CourseSection>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub products: Vec<CourseProductSummary>,
    #[serde(default)]
    pub team: Option<PublicCourseTeam>,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicCourseTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PublicFormResults {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub fields: std::collections::HashMap<String, std::collections::HashMap<String, f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PurchaseResult {
    #[serde(default)]
    pub order_id: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub subscription_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PushCalendarEventsResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub synced: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pendingEvents"
    )]
    pub pending_events: Vec<PushCalendarEventsResponsePendingEventsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PushCalendarEventsResponsePendingEventsItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "externalId"
    )]
    pub external_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startAt"
    )]
    pub start_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endAt"
    )]
    pub end_at: String,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allDay"
    )]
    pub all_day: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
}

pub type PushProvider = String;

pub type RampProvider = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RampProviderInfo {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: RampProvider,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "displayName"
    )]
    pub display_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub logo: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chains: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub countries: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub assets: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
}

pub type Reactions = std::collections::HashMap<String, Vec<String>>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RecentExperience {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub points: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "earnedAt"
    )]
    pub earned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RedeemResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardName"
    )]
    pub reward_name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardType"
    )]
    pub reward_type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pointsCost"
    )]
    pub points_cost: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "remainingPoints"
    )]
    pub remaining_points: f64,
    #[serde(default, rename = "discountConfig")]
    pub discount_config: Option<RedeemResponseDiscountConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RedeemResponseDiscountConfig {
    String(String),
    Number(f64),
    Boolean(bool),
    Boolean2(bool),
    Array(Vec<serde_json::Value>),
    Variant6(std::collections::HashMap<String, serde_json::Value>),
}

impl Default for RedeemResponseDiscountConfig {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Reminder {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scheduledAt"
    )]
    pub scheduled_at: String,
    #[serde(default, rename = "dispatchedAt")]
    pub dispatched_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceBoardData {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub areas: Vec<BookingArea>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub resources: Vec<BookingResource>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookings: Vec<Meeting>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub waitlist: Vec<WaitlistEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Return {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderId"
    )]
    pub order_id: String,
    #[serde(default, rename = "fulfillmentId")]
    pub fulfillment_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ReturnStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
    #[serde(default, rename = "merchantNote")]
    pub merchant_note: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ReturnItemsItem>,
    #[serde(default, rename = "refundAmount")]
    pub refund_amount: Option<f64>,
    #[serde(default, rename = "suggestedRefundAmount")]
    pub suggested_refund_amount: Option<f64>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default)]
    pub order: Option<Box<Order>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReturnItemsItem {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderItemId"
    )]
    pub order_item_id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default)]
    pub condition: Option<String>,
    #[serde(default, rename = "deliveredLots")]
    pub delivered_lots: Option<Vec<ReturnItemsItemDeliveredLotsItem>>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "productBatchId")]
    pub product_batch_id: Option<f64>,
    #[serde(default, rename = "lotCode")]
    pub lot_code: Option<String>,
    #[serde(default, rename = "bestBefore")]
    pub best_before: Option<String>,
    #[serde(default)]
    pub disposition: Option<String>,
    #[serde(default, rename = "restockQuantity")]
    pub restock_quantity: Option<f64>,
    #[serde(default, rename = "inspectedAt")]
    pub inspected_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReturnItemsItemDeliveredLotsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lotCode"
    )]
    pub lot_code: String,
    #[serde(default, rename = "bestBefore")]
    pub best_before: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
}

pub type ReturnStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Room {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub default: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default, rename = "archivedAt")]
    pub archived_at: Option<String>,
    #[serde(default, rename = "streamToken")]
    pub stream_token: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub agent: AgentSimple,
    #[serde(default)]
    pub integration: Option<Integration>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Route {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub tagline: Option<TranslatableValue>,
    #[serde(default)]
    pub description: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tags: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default, rename = "coverMedia")]
    pub cover_media: Option<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub gallery: Vec<Media>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub places: Vec<RoutePlace>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutePlace {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default)]
    pub day: Option<f64>,
    #[serde(default, rename = "durationMinutes")]
    pub duration_minutes: Option<f64>,
    #[serde(default, rename = "legMode")]
    pub leg_mode: Option<String>,
    #[serde(default)]
    pub notes: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub challenges: Option<RoutePlaceChallenges>,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RoutePlaceChallenges {
    Array(Vec<String>),
    Object1(RoutePlaceChallengesObject1),
}

impl Default for RoutePlaceChallenges {
    fn default() -> Self {
        Self::Array(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutePlaceChallengesObject1 {
    pub kids: Vec<String>,
    pub adults: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecretsClear {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isSet"
    )]
    pub is_set: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecretsSet {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isSet"
    )]
    pub is_set: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Segment {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub conditions: SegmentConditions,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "campaignsCount"
    )]
    pub campaigns_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SegmentCondition {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: SegmentConditionType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: SegmentConditionValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SegmentConditions {
    Array(Vec<SegmentGroup>),
    Array2(Vec<SegmentCondition>),
}

impl Default for SegmentConditions {
    fn default() -> Self {
        Self::Array(Default::default())
    }
}

pub type SegmentConditionType = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SegmentConditionValue {
    String(String),
    Boolean(bool),
    Boolean2(bool),
}

impl Default for SegmentConditionValue {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SegmentCountResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
    #[serde(default)]
    pub reachable: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SegmentGroup {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#match: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub conditions: Vec<SegmentCondition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Service {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: TranslatableValue,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default, rename = "priceDisplay")]
    pub price_display: Option<String>,
    #[serde(default, rename = "durationMinutes")]
    pub duration_minutes: Option<f64>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub digital: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub bookable: bool,
    #[serde(default, rename = "pricingModel")]
    pub pricing_model: Option<String>,
    #[serde(default)]
    pub order: Option<f64>,
    #[serde(default, rename = "taxClassId")]
    pub tax_class_id: Option<String>,
    #[serde(default)]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, rename = "resourceRequirements")]
    pub resource_requirements: Option<Vec<ServiceResourceRequirementsItem>>,
    #[serde(default)]
    pub forms: Option<Vec<ServiceFormsItem>>,
    #[serde(default)]
    pub deposit: Option<ServiceDeposit>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceDeposit {
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default, rename = "minGroupSize")]
    pub min_group_size: Option<f64>,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default, rename = "holdMinutes")]
    pub hold_minutes: Option<f64>,
    #[serde(default, rename = "forfeitOnNoShow")]
    pub forfeit_on_no_show: Option<bool>,
    #[serde(default, rename = "refundWindowHours")]
    pub refund_window_hours: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceFormsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceResourceRequirementsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default, rename = "resourceKind")]
    pub resource_kind: Option<String>,
    #[serde(default, rename = "resourceId")]
    pub resource_id: Option<String>,
    #[serde(default, rename = "resourceLabel")]
    pub resource_label: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub required: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "matchMode"
    )]
    pub match_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SetKvEntryResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: KvValue,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SharedArtifact {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ArtifactType,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ArtifactStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub blocks: Option<Vec<ArtifactBlock>>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub links: Vec<ArtifactLink>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, rename = "posterUrl")]
    pub poster_url: Option<String>,
    #[serde(default, rename = "contactSheetUrl")]
    pub contact_sheet_url: Option<String>,
    #[serde(default)]
    pub credits: Option<SharedArtifactCredits>,
    #[serde(default)]
    pub rights: Option<SharedArtifactRights>,
    #[serde(default, rename = "sourceFiles")]
    pub source_files: Option<Vec<SharedArtifactSourceFilesItem>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasPassword"
    )]
    pub has_password: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: Team,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SharedArtifactCredits {
    String(String),
    Array(Vec<String>),
}

impl Default for SharedArtifactCredits {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SharedArtifactRights {
    String(String),
    Array(Vec<String>),
}

impl Default for SharedArtifactRights {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SharedArtifactSourceFilesItem {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub url: String,
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SharedProposal {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locale: String,
    #[serde(default)]
    pub team: Option<ProposalShareTeam>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default, rename = "clientName")]
    pub client_name: Option<String>,
    #[serde(default, rename = "clientLogo")]
    pub client_logo: Option<String>,
    #[serde(default)]
    pub objective: Option<String>,
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default, rename = "nextStep")]
    pub next_step: Option<String>,
    #[serde(default)]
    pub agreements: Option<String>,
    #[serde(default, rename = "paymentMilestones")]
    pub payment_milestones: Option<Vec<ProposalPaymentMilestone>>,
    #[serde(default, rename = "validUntil")]
    pub valid_until: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: ClientProposalStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceMode"
    )]
    pub price_mode: OrderPriceMode,
    #[serde(default)]
    pub coupon: Option<Coupon>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "couponItemIds"
    )]
    pub coupon_item_ids: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "selectedItemIds"
    )]
    pub selected_item_ids: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<ProposalItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SharedSocialPost {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: SocialPostPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: SocialPostStatus,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub collaborators: Option<Vec<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: Team,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShippingCarrierOption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShippingRate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default)]
    pub fee: Option<f64>,
    #[serde(default, rename = "freeShippingThreshold")]
    pub free_shipping_threshold: Option<f64>,
    #[serde(default, rename = "minOrderValue")]
    pub min_order_value: Option<f64>,
    #[serde(default, rename = "maxOrderValue")]
    pub max_order_value: Option<f64>,
    #[serde(default, rename = "minWeight")]
    pub min_weight: Option<f64>,
    #[serde(default, rename = "maxWeight")]
    pub max_weight: Option<f64>,
    #[serde(default, rename = "estimatedMinDays")]
    pub estimated_min_days: Option<f64>,
    #[serde(default, rename = "estimatedMaxDays")]
    pub estimated_max_days: Option<f64>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub position: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShippingRateSnapshot {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub price: f64,
    #[serde(default, rename = "estimatedMinDays")]
    pub estimated_min_days: Option<f64>,
    #[serde(default, rename = "estimatedMaxDays")]
    pub estimated_max_days: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShippingZone {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub countries: Vec<String>,
    #[serde(default, rename = "postalCodeRules")]
    pub postal_code_rules: Option<Vec<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rates: Vec<ShippingRate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Shortcut {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub inputs: Vec<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chat: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tag: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub agent: Option<Agent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Site {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: SiteType,
    #[serde(default, rename = "brandSlug")]
    pub brand_slug: Option<String>,
    #[serde(default, rename = "customDomain")]
    pub custom_domain: Option<String>,
    #[serde(default, rename = "customDomainVerifiedAt")]
    pub custom_domain_verified_at: Option<String>,
    #[serde(default, rename = "customDomainLastCheckedAt")]
    pub custom_domain_last_checked_at: Option<String>,
    #[serde(default, rename = "customDomainCheckFailures")]
    pub custom_domain_check_failures: Option<f64>,
    #[serde(default, rename = "customDomainVerificationRecordName")]
    pub custom_domain_verification_record_name: Option<String>,
    #[serde(default, rename = "customDomainVerificationRecordValue")]
    pub custom_domain_verification_record_value: Option<String>,
    #[serde(default, rename = "customDomainProvider")]
    pub custom_domain_provider: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default)]
    pub primary: Option<bool>,
    #[serde(default, rename = "contactId")]
    pub contact_id: Option<String>,
    #[serde(default, rename = "metricsSource")]
    pub metrics_source: Option<String>,
    #[serde(default, rename = "metricsResource")]
    pub metrics_resource: Option<String>,
    #[serde(default, rename = "analyticsDomains")]
    pub analytics_domains: Option<Vec<String>>,
    #[serde(default, rename = "analyticsKey")]
    pub analytics_key: Option<String>,
    #[serde(default, rename = "monthlyReport")]
    pub monthly_report: Option<bool>,
    #[serde(default, rename = "uptimeStatus")]
    pub uptime_status: Option<String>,
    #[serde(default, rename = "uptimeStatusChangedAt")]
    pub uptime_status_changed_at: Option<String>,
    #[serde(default, rename = "uptimePercentage")]
    pub uptime_percentage: Option<f64>,
    #[serde(default, rename = "uptimeEnabledAt")]
    pub uptime_enabled_at: Option<String>,
    #[serde(default, rename = "uptimePath")]
    pub uptime_path: Option<String>,
    #[serde(default)]
    pub team: Option<SiteTeam>,
    #[serde(default)]
    pub agent: Option<SiteAgent>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteAgent {
    #[serde(default)]
    pub uuid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteAnalyticsLive {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub site: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "uniqueVisitors"
    )]
    pub unique_visitors: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pageViews"
    )]
    pub page_views: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "topPaths"
    )]
    pub top_paths: Vec<SiteAnalyticsLivePath>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteAnalyticsLivePath {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pageViews"
    )]
    pub page_views: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteAnalyticsShare {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "includeLive"
    )]
    pub include_live: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "passwordProtected"
    )]
    pub password_protected: bool,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "lastViewedAt")]
    pub last_viewed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteBrand {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, rename = "configureRoute")]
    pub configure_route: Option<SiteBrandConfigureRoute>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteBrandConfigureRoute {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: std::collections::HashMap<String, String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventMetric {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub event: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "uniqueActors"
    )]
    pub unique_actors: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventMetricPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "uniqueActors"
    )]
    pub unique_actors: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventMetrics {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub app: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub total: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "uniqueActors"
    )]
    pub unique_actors: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub events: Vec<SiteEventMetric>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub series: Vec<SiteEventMetricPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventProperties {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub app: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub dimensions: SiteEventPropertiesDimensions,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventPropertiesDimensions {
    #[serde(default)]
    pub platform: Option<Vec<SiteEventPropertyValue>>,
    #[serde(default)]
    pub plan: Option<Vec<SiteEventPropertyValue>>,
    #[serde(default)]
    pub channel: Option<Vec<SiteEventPropertyValue>>,
    #[serde(default)]
    pub locale: Option<Vec<SiteEventPropertyValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteEventPropertyValue {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteRoute {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub nav: Option<bool>,
    #[serde(default, rename = "hiddenFields")]
    pub hidden_fields: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SitesCreateAnalyticsHandoff {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "expiresIn"
    )]
    pub expires_in: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub features: Option<Vec<TeamFeature>>,
}

pub type SiteType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptime {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: UptimeStatus,
    #[serde(default, rename = "statusChangedAt")]
    pub status_changed_at: Option<String>,
    #[serde(default, rename = "lastCheckedAt")]
    pub last_checked_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub percentages: SiteUptimePercentages,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub checks: Vec<SiteUptimeCheck>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hourly: Vec<SiteUptimeHour>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub daily: Vec<SiteUptimeDay>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub incidents: Vec<SiteUptimeIncident>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptimeCheck {
    #[serde(default, rename = "statusCode")]
    pub status_code: Option<f64>,
    #[serde(default, rename = "responseTimeMs")]
    pub response_time_ms: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptimeDay {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default)]
    pub percentage: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptimeHour {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hour: String,
    #[serde(default, rename = "responseTimeMs")]
    pub response_time_ms: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptimeIncident {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startedAt"
    )]
    pub started_at: String,
    #[serde(default, rename = "endedAt")]
    pub ended_at: Option<String>,
    #[serde(default, rename = "statusCode")]
    pub status_code: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteUptimePercentages {
    #[serde(default)]
    pub day: Option<f64>,
    #[serde(default)]
    pub week: Option<f64>,
    #[serde(default)]
    pub month: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Skill {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub compatibility: Option<String>,
    #[serde(default, rename = "allowedTools")]
    pub allowed_tools: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
    #[serde(default, rename = "sourcePath")]
    pub source_path: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub media: Option<Vec<Media>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub screenshots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillsExportSkill {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillsParseFile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub content: String,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SnmInventoryImportResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub received: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub matched: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub updated: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub unchanged: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skipped: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub ignored: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "batchDispatched"
    )]
    pub batch_dispatched: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub errors: Vec<SnmInventoryImportResultErrorsItem>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warnings: Vec<SnmInventoryImportResultWarningsItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SnmInventoryImportResultErrorsItem {
    #[serde(default)]
    pub line: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default, rename = "externalId")]
    pub external_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SnmInventoryImportResultWarningsItem {
    #[serde(default)]
    pub line: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialBot {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, rename = "phoneNumberId")]
    pub phone_number_id: Option<String>,
    #[serde(default, rename = "phoneNumber")]
    pub phone_number: Option<String>,
    #[serde(default, rename = "applicationId")]
    pub application_id: Option<String>,
    #[serde(default, rename = "appId")]
    pub app_id: Option<String>,
    #[serde(default, rename = "installationId")]
    pub installation_id: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPost {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: SocialPostPlatform,
    #[serde(default, rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: SocialPostStatus,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub collaborators: Option<Vec<String>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, rename = "externalId")]
    pub external_id: Option<String>,
    #[serde(default, rename = "permalinkUrl")]
    pub permalink_url: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub insights: Option<SocialPostInsights>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canEdit"
    )]
    pub can_edit: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canSchedule"
    )]
    pub can_schedule: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canPublishNow"
    )]
    pub can_publish_now: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canSyncInsights"
    )]
    pub can_sync_insights: bool,
    #[serde(default, rename = "lastInsightsError")]
    pub last_insights_error: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canCancel"
    )]
    pub can_cancel: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canRetry"
    )]
    pub can_retry: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canDelete"
    )]
    pub can_delete: bool,
    #[serde(default, rename = "shareUrl")]
    pub share_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "displayName"
    )]
    pub display_name: String,
    #[serde(default, rename = "avatarUrl")]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalytics {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub days: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub totals: SocialPostAnalyticsTotals,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byPlatform"
    )]
    pub by_platform: Vec<SocialPostAnalyticsPoint>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byAccount"
    )]
    pub by_account: Vec<SocialPostAnalyticsPoint>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byFormat"
    )]
    pub by_format: Vec<SocialPostAnalyticsPoint>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "byWeekdayHour"
    )]
    pub by_weekday_hour: Vec<SocialPostAnalyticsSlot>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub series: Vec<SocialPostAnalyticsSeriesPoint>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "topPosts"
    )]
    pub top_posts: Vec<SocialPostAnalyticsTopPost>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalyticsPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub posts: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub likes: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub comments: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reach: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engagement: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub average: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalyticsSeriesPoint {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub date: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub posts: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engagement: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalyticsSlot {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub weekday: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hour: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub posts: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engagement: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub average: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalyticsTopPost {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub body: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: SocialPostPlatform,
    #[serde(default, rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub format: SocialPostFormat,
    #[serde(default, rename = "publishedAt")]
    pub published_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub likes: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub comments: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reach: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engagement: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostAnalyticsTotals {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub posts: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub likes: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub comments: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reach: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub views: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub engagement: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostConnection {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: SocialPostPlatform,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub connected: bool,
    #[serde(default, rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub accounts: Vec<SocialPostAccount>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minImages"
    )]
    pub min_images: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxImages"
    )]
    pub max_images: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxBodyLength"
    )]
    pub max_body_length: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allowedMimeTypes"
    )]
    pub allowed_mime_types: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "allowsTextOnly"
    )]
    pub allows_text_only: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub formats: Vec<SocialPostFormat>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "collaboratorFormats"
    )]
    pub collaborator_formats: Vec<SocialPostFormat>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxCollaborators"
    )]
    pub max_collaborators: f64,
}

pub type SocialPostFormat = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostGeneratedCaption {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub body: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: SocialPostPlatform,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "maxLength"
    )]
    pub max_length: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostInsights {
    #[serde(default)]
    pub likes: Option<f64>,
    #[serde(default)]
    pub comments: Option<f64>,
    #[serde(default)]
    pub reach: Option<f64>,
    #[serde(default)]
    pub views: Option<f64>,
    #[serde(default)]
    pub saved: Option<f64>,
    #[serde(default)]
    pub shares: Option<f64>,
    #[serde(default)]
    pub replies: Option<f64>,
    #[serde(default, rename = "syncedAt")]
    pub synced_at: Option<String>,
}

pub type SocialPostPlatform = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialPostScheduleSlot {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scheduledAt"
    )]
    pub scheduled_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub score: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub source: String,
}

pub type SocialPostStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffAbsence {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "userId"
    )]
    pub user_id: String,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "absenceTypeId"
    )]
    pub absence_type_id: String,
    #[serde(default, rename = "absenceType")]
    pub absence_type: Option<StaffAbsenceType>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsOn"
    )]
    pub starts_on: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endsOn"
    )]
    pub ends_on: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startHalfDay"
    )]
    pub start_half_day: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endHalfDay"
    )]
    pub end_half_day: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: StaffAbsenceStatus,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, rename = "managerComment")]
    pub manager_comment: Option<String>,
    #[serde(default, rename = "documentUrl")]
    pub document_url: Option<String>,
    #[serde(default, rename = "hasDocument")]
    pub has_document: Option<bool>,
    #[serde(default, rename = "decidedAt")]
    pub decided_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

pub type StaffAbsenceStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffAbsenceType {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requiresDocument"
    )]
    pub requires_document: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sort: f64,
}

pub type StaffCorrectionStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffLeaveBalance {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "absenceTypeId")]
    pub absence_type_id: Option<String>,
    #[serde(default, rename = "absenceTypeSlug")]
    pub absence_type_slug: Option<String>,
    #[serde(default, rename = "absenceTypeName")]
    pub absence_type_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entitlement: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub carryover: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub used: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub remaining: f64,
    #[serde(default, rename = "carryoverExpiresOn")]
    pub carryover_expires_on: Option<String>,
    #[serde(default, rename = "carryoverExpired")]
    pub carryover_expired: Option<f64>,
    #[serde(default)]
    pub types: Option<Vec<StaffLeaveBalance>>,
    #[serde(default)]
    pub balances: Option<Vec<StaffLeaveBalance>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffMeLeaveBalances {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "userId")]
    pub user_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "absenceTypeId")]
    pub absence_type_id: Option<String>,
    #[serde(default, rename = "absenceTypeSlug")]
    pub absence_type_slug: Option<String>,
    #[serde(default, rename = "absenceTypeName")]
    pub absence_type_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub year: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entitlement: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub carryover: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub used: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub remaining: f64,
    #[serde(default, rename = "carryoverExpiresOn")]
    pub carryover_expires_on: Option<String>,
    #[serde(default, rename = "carryoverExpired")]
    pub carryover_expired: Option<f64>,
    #[serde(default)]
    pub types: Option<Vec<StaffLeaveBalance>>,
    #[serde(default)]
    pub balances: Option<Vec<StaffLeaveBalance>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffMeProfile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub user: StaffMeProfileUser,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: StaffMeProfileTeam,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffMeProfileTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffMeProfileUser {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffSettings {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "annualVacationDays"
    )]
    pub annual_vacation_days: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub workdays: Vec<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub holidays: Vec<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, rename = "roundingMinutes")]
    pub rounding_minutes: Option<f64>,
    #[serde(default, rename = "weeklyOvertimeThresholdMinutes")]
    pub weekly_overtime_threshold_minutes: Option<f64>,
    #[serde(default, rename = "carryoverExpiry")]
    pub carryover_expiry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffShift {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "teamId")]
    pub team_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "userId"
    )]
    pub user_id: String,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default, rename = "placeName")]
    pub place_name: Option<String>,
    #[serde(default)]
    pub open: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsAt"
    )]
    pub starts_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endsAt"
    )]
    pub ends_at: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: StaffShiftStatus,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffShiftBulkResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub created: Vec<StaffShift>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skipped: Vec<StaffShiftBulkResultSkippedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffShiftBulkResultSkippedItem {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startsAt"
    )]
    pub starts_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endsAt"
    )]
    pub ends_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
}

pub type StaffShiftStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffShiftSwap {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "shiftId")]
    pub shift_id: Option<String>,
    #[serde(default, rename = "offeredShiftId")]
    pub offered_shift_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "requestedBy"
    )]
    pub requested_by: String,
    #[serde(default, rename = "requesterName")]
    pub requester_name: Option<String>,
    #[serde(default, rename = "targetUserId")]
    pub target_user_id: Option<String>,
    #[serde(default, rename = "targetName")]
    pub target_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: StaffShiftSwapStatus,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, rename = "managerComment")]
    pub manager_comment: Option<String>,
    #[serde(default, rename = "decidedBy")]
    pub decided_by: Option<String>,
    #[serde(default, rename = "decidedAt")]
    pub decided_at: Option<String>,
    #[serde(default)]
    pub shift: Option<StaffShift>,
    #[serde(default, rename = "offeredShift")]
    pub offered_shift: Option<StaffShift>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

pub type StaffShiftSwapStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffShiftTemplate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default, rename = "placeName")]
    pub place_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "startTime"
    )]
    pub start_time: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "endTime"
    )]
    pub end_time: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub weekdays: Vec<f64>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimeCorrection {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "userId"
    )]
    pub user_id: String,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "entryId")]
    pub entry_id: Option<String>,
    #[serde(default, rename = "requestedType")]
    pub requested_type: Option<String>,
    #[serde(default, rename = "requestedOccurredAt")]
    pub requested_occurred_at: Option<String>,
    #[serde(default, rename = "requestedPlaceId")]
    pub requested_place_id: Option<String>,
    #[serde(default, rename = "requestedPlaceName")]
    pub requested_place_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub reason: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: StaffCorrectionStatus,
    #[serde(default, rename = "managerComment")]
    pub manager_comment: Option<String>,
    #[serde(default, rename = "decidedAt")]
    pub decided_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimeEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "userId"
    )]
    pub user_id: String,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default, rename = "placeName")]
    pub place_name: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: StaffTimeEntryType,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "occurredAt"
    )]
    pub occurred_at: String,
    #[serde(default, rename = "clientUuid")]
    pub client_uuid: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

pub type StaffTimeEntryType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheet {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub entries: Vec<StaffTimeEntry>,
    #[serde(default)]
    pub staff: Option<Vec<StaffTimesheetMember>>,
    #[serde(default)]
    pub members: Option<Vec<StaffTimesheetMember>>,
    #[serde(default)]
    pub summary: Option<StaffTimesheetSummary>,
    #[serde(default, rename = "workedMinutes")]
    pub worked_minutes: Option<f64>,
    #[serde(default, rename = "breakMinutes")]
    pub break_minutes: Option<f64>,
    #[serde(default, rename = "entriesCount")]
    pub entries_count: Option<f64>,
    #[serde(default, rename = "scheduledMinutes")]
    pub scheduled_minutes: Option<f64>,
    #[serde(default, rename = "varianceMinutes")]
    pub variance_minutes: Option<f64>,
    #[serde(default, rename = "overtimeMinutes")]
    pub overtime_minutes: Option<f64>,
    #[serde(default, rename = "absenceDays")]
    pub absence_days: Option<f64>,
    #[serde(default, rename = "holidayDays")]
    pub holiday_days: Option<f64>,
    #[serde(default)]
    pub rollups: Option<StaffTimesheetRollups>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheetMember {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "userId"
    )]
    pub user_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "staffName")]
    pub staff_name: Option<String>,
    #[serde(default, rename = "userName")]
    pub user_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "workedMinutes"
    )]
    pub worked_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "breakMinutes"
    )]
    pub break_minutes: f64,
    #[serde(default, rename = "entriesCount")]
    pub entries_count: Option<f64>,
    #[serde(default)]
    pub entries: Option<f64>,
    #[serde(default, rename = "scheduledMinutes")]
    pub scheduled_minutes: Option<f64>,
    #[serde(default, rename = "varianceMinutes")]
    pub variance_minutes: Option<f64>,
    #[serde(default, rename = "overtimeMinutes")]
    pub overtime_minutes: Option<f64>,
    #[serde(default, rename = "roundingMinutes")]
    pub rounding_minutes: Option<f64>,
    #[serde(default, rename = "absenceDays")]
    pub absence_days: Option<f64>,
    #[serde(default, rename = "holidayDays")]
    pub holiday_days: Option<f64>,
    #[serde(default)]
    pub rollups: Option<StaffTimesheetMemberRollups>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheetMemberRollups {
    #[serde(default)]
    pub daily: Option<Vec<StaffTimesheetRollup>>,
    #[serde(default)]
    pub weekly: Option<Vec<StaffTimesheetRollup>>,
    #[serde(default)]
    pub monthly: Option<Vec<StaffTimesheetRollup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheetRollup {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub from: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub to: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "workedMinutes"
    )]
    pub worked_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "breakMinutes"
    )]
    pub break_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entriesCount"
    )]
    pub entries_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "scheduledMinutes"
    )]
    pub scheduled_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "varianceMinutes"
    )]
    pub variance_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "overtimeMinutes"
    )]
    pub overtime_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "absenceDays"
    )]
    pub absence_days: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "holidayDays"
    )]
    pub holiday_days: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheetRollups {
    #[serde(default)]
    pub daily: Option<Vec<StaffTimesheetRollup>>,
    #[serde(default)]
    pub weekly: Option<Vec<StaffTimesheetRollup>>,
    #[serde(default)]
    pub monthly: Option<Vec<StaffTimesheetRollup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTimesheetSummary {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "workedMinutes"
    )]
    pub worked_minutes: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "breakMinutes"
    )]
    pub break_minutes: f64,
    #[serde(default)]
    pub entries: Option<f64>,
    #[serde(default, rename = "entriesCount")]
    pub entries_count: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffToday {
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: StaffTodayTeam,
    #[serde(default)]
    pub user: Option<StaffTodayUser>,
    #[serde(default)]
    pub profile: Option<StaffTodayProfile>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default, rename = "currentShift")]
    pub current_shift: Option<StaffShift>,
    #[serde(default, rename = "nextShift")]
    pub next_shift: Option<StaffShift>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "clockState"
    )]
    pub clock_state: String,
    #[serde(default, rename = "clockedIn")]
    pub clocked_in: Option<bool>,
    #[serde(default, rename = "onBreak")]
    pub on_break: Option<bool>,
    #[serde(default, rename = "currentEntry")]
    pub current_entry: Option<StaffTimeEntry>,
    #[serde(default, rename = "latestEntry")]
    pub latest_entry: Option<StaffTimeEntry>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default, rename = "workedMinutes")]
    pub worked_minutes: Option<f64>,
    #[serde(default, rename = "pendingAbsencesCount")]
    pub pending_absences_count: Option<f64>,
    #[serde(default, rename = "pendingCorrectionsCount")]
    pub pending_corrections_count: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pendingAbsences"
    )]
    pub pending_absences: Vec<StaffAbsence>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pendingCorrections"
    )]
    pub pending_corrections: Vec<StaffTimeCorrection>,
    #[serde(default, rename = "leaveBalance")]
    pub leave_balance: Option<StaffLeaveBalance>,
    #[serde(default)]
    pub balances: Option<Vec<StaffLeaveBalance>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: StaffSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTodayProfile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTodayTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StaffTodayUser {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StampResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "contactName"
    )]
    pub contact_name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub stamps: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "rewardReady"
    )]
    pub reward_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StockLevel {
    #[serde(default)]
    pub total: Option<f64>,
    #[serde(default)]
    pub available: Option<f64>,
    #[serde(default, rename = "batchTracked")]
    pub batch_tracked: Option<bool>,
}

pub type StockPool = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreAgent {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uuid: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<StoreAgentWalletsItem>,
    #[serde(default)]
    pub character: Option<StoreAgentCharacter>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: StoreInfo,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub screenshots: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mcpEndpoint"
    )]
    pub mcp_endpoint: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "a2aCard"
    )]
    pub a2a_card: String,
    #[serde(default)]
    pub blueprint: Option<Blueprint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreAgentCharacter {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub bio: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreAgentWalletsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreData {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub blueprints: Vec<Blueprint>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub skills: Vec<Skill>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub flows: Vec<Flow>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub creators: Vec<BrandBackend>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub agents: Vec<StoreAgent>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub forms: Vec<WarpBackend>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub items: Vec<StoreItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreInfo {
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub purchased: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub uses: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub pricing: StorePricing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum StoreItem {
    #[serde(rename = "agent")]
    Agent {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        item: StoreAgent,
    },
    #[serde(rename = "blueprint")]
    Blueprint {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        item: Box<Blueprint>,
    },
    #[serde(rename = "flow")]
    Flow {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        item: Box<Flow>,
    },
    #[serde(rename = "skill")]
    Skill {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        item: Box<Skill>,
    },
    #[serde(rename = "form")]
    Form {
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        item: WarpBackend,
    },
}

impl Default for StoreItem {
    fn default() -> Self {
        Self::Agent {
            item: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorePriceTier {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub sku: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "priceCents"
    )]
    pub price_cents: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorePricing {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub model: PricingModel,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default)]
    pub chain: Option<String>,
    #[serde(default, rename = "planSku")]
    pub plan_sku: Option<String>,
    #[serde(default, rename = "freeTier")]
    pub free_tier: Option<StorePricingFreeTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorePricingFreeTier {
    #[serde(default)]
    pub runs: Option<f64>,
    #[serde(default, rename = "trialDays")]
    pub trial_days: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorePurchaseResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub purchased: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pricePaid"
    )]
    pub price_paid: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entityType"
    )]
    pub entity_type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entityId"
    )]
    pub entity_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "paymentMethod"
    )]
    pub payment_method: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Streak {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub current: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub longest: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub multiplier: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "freezesAvailable"
    )]
    pub freezes_available: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Subscription {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "orderId"
    )]
    pub order_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "teamId"
    )]
    pub team_id: String,
    #[serde(default)]
    pub contact: Option<Contact>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: SubscriptionStatus,
    #[serde(default)]
    pub interval: Option<String>,
    #[serde(default, rename = "renewsAt")]
    pub renews_at: Option<String>,
    #[serde(default, rename = "cancelledAt")]
    pub cancelled_at: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
    #[serde(default)]
    pub delivery: Option<SubscriptionDelivery>,
    #[serde(default)]
    pub items: Option<Vec<SubscriptionItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubscriptionDelivery {
    #[serde(default, rename = "fulfillmentMethod")]
    pub fulfillment_method: Option<String>,
    #[serde(default, rename = "nextOrderAt")]
    pub next_order_at: Option<String>,
    #[serde(default, rename = "pausedAt")]
    pub paused_at: Option<String>,
    #[serde(default, rename = "shippingAddress")]
    pub shipping_address: Option<AddressSnapshot>,
    #[serde(default, rename = "shippingRate")]
    pub shipping_rate: Option<ShippingRateSnapshot>,
    #[serde(default, rename = "fulfillmentLocation")]
    pub fulfillment_location: Option<SubscriptionDeliveryFulfillmentLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubscriptionDeliveryFulfillmentLocation {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub instructions: Option<String>,
    #[serde(default)]
    pub address: Option<AddressSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubscriptionItem {
    #[serde(default)]
    pub name: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub quantity: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
}

pub type SubscriptionStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Swarm {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: SwarmChain,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "extId"
    )]
    pub ext_id: String,
    #[serde(default)]
    pub entity: Option<Entity>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: Room,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub users: Vec<User>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub agents: Vec<AgentPrivate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmChain {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "displayName"
    )]
    pub display_name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "chainId"
    )]
    pub chain_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "blockTime"
    )]
    pub block_time: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "addressHrp"
    )]
    pub address_hrp: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "defaultApiUrl"
    )]
    pub default_api_url: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "logoUrl"
    )]
    pub logo_url: SwarmChainLogoUrl,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "nativeToken"
    )]
    pub native_token: SwarmChainNativeToken,
    #[serde(default, rename = "minGasPrice")]
    pub min_gas_price: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SwarmChainLogoUrl {
    String(String),
    Object1(SwarmChainLogoUrlObject1),
}

impl Default for SwarmChainLogoUrl {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmChainLogoUrlObject1 {
    pub light: String,
    pub dark: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmChainNativeToken {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub symbol: String,
    #[serde(default)]
    pub amount: Option<serde_json::Value>,
    #[serde(default)]
    pub decimals: Option<f64>,
    #[serde(default, rename = "logoUrl")]
    pub logo_url: Option<SwarmChainNativeTokenLogoUrl>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub supply: Option<serde_json::Value>,
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default)]
    pub nft: Option<SwarmChainNativeTokenNft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SwarmChainNativeTokenLogoUrl {
    String(String),
    Object1(SwarmChainNativeTokenLogoUrlObject1),
}

impl Default for SwarmChainNativeTokenLogoUrl {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmChainNativeTokenLogoUrlObject1 {
    pub light: String,
    pub dark: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmChainNativeTokenNft {
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(default)]
    pub nonce: Option<serde_json::Value>,
    #[serde(default, rename = "mediaUrl")]
    pub media_url: Option<String>,
    #[serde(default, rename = "thumbnailUrl")]
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub attributes: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub royalties: Option<f64>,
    #[serde(default)]
    pub rank: Option<f64>,
    #[serde(default)]
    pub creator: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Tag {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default)]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Task {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "cronExpression")]
    pub cron_expression: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub room: Room,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub warp: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, rename = "lastRunAt")]
    pub last_run_at: Option<String>,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(default, rename = "maxRuns")]
    pub max_runs: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub runs: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub agent: Option<Agent>,
    #[serde(default)]
    pub inputs: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TaxBreakdownRow {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub net: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TaxClass {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub rate: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isDefault"
    )]
    pub is_default: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub position: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Team {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub personal: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: TeamCategory,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locale: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default)]
    pub meta: Option<TeamMeta>,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default)]
    pub guides: Option<Vec<PlaceGuide>>,
    #[serde(default)]
    pub features: Option<Vec<TeamFeature>>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub sites: Option<Vec<Site>>,
    #[serde(default)]
    pub tagline: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(default)]
    pub blueprints: Option<Vec<Blueprint>>,
    #[serde(default)]
    pub flows: Option<Vec<Flow>>,
    #[serde(default)]
    pub coupons: Option<Vec<Coupon>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamAccessCatalog {
    #[serde(default, rename = "nativeApps")]
    pub native_apps: Option<Vec<String>>,
    #[serde(default, rename = "agentSettings")]
    pub agent_settings: Option<Vec<String>>,
    #[serde(default, rename = "teamSettings")]
    pub team_settings: Option<Vec<String>>,
    #[serde(default, rename = "developerHub")]
    pub developer_hub: Option<Vec<String>>,
    #[serde(default)]
    pub areas: Option<Vec<String>>,
    #[serde(default)]
    pub commerce: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamAccessConfig {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "accessCatalog"
    )]
    pub access_catalog: TeamAccessCatalog,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamBrand {
    #[serde(default)]
    pub bg: Option<String>,
    #[serde(default)]
    pub fg: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default, rename = "bankAccountHolder")]
    pub bank_account_holder: Option<String>,
    #[serde(default, rename = "bankIban")]
    pub bank_iban: Option<String>,
    #[serde(default, rename = "bankBic")]
    pub bank_bic: Option<String>,
    #[serde(default, rename = "invoiceAddress")]
    pub invoice_address: Option<String>,
    #[serde(default, rename = "invoiceVat")]
    pub invoice_vat: Option<String>,
    #[serde(default, rename = "invoiceCity")]
    pub invoice_city: Option<String>,
    #[serde(default, rename = "invoiceZip")]
    pub invoice_zip: Option<String>,
    #[serde(default, rename = "invoiceCountry")]
    pub invoice_country: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
}

pub type TeamCategory = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamEarning {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "orderId")]
    pub order_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamEarningsBalance {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "pendingCents"
    )]
    pub pending_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "paidCents"
    )]
    pub paid_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalCents"
    )]
    pub total_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "availableCents"
    )]
    pub available_cents: f64,
}

pub type TeamFeature = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamFeatureAccess {
    #[serde(default, rename = "nativeApps")]
    pub native_apps: Option<TeamFeatureAccessNativeApps>,
    #[serde(default, rename = "agentSettings")]
    pub agent_settings: Option<std::collections::HashMap<String, bool>>,
    #[serde(default, rename = "teamSettings")]
    pub team_settings: Option<std::collections::HashMap<String, bool>>,
    #[serde(default, rename = "developerHub")]
    pub developer_hub: Option<std::collections::HashMap<String, bool>>,
    #[serde(default)]
    pub areas: Option<std::collections::HashMap<String, bool>>,
    #[serde(default)]
    pub commerce: Option<std::collections::HashMap<String, bool>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamFeatureAccessNativeApps {
    #[serde(default)]
    pub board: Option<bool>,
    #[serde(default)]
    pub shop: Option<bool>,
    #[serde(default, rename = "smart-links")]
    pub smart_links: Option<bool>,
    #[serde(default)]
    pub contacts: Option<bool>,
    #[serde(default)]
    pub forms: Option<bool>,
    #[serde(default)]
    pub appointments: Option<bool>,
    #[serde(default)]
    pub workspace: Option<bool>,
    #[serde(default)]
    pub meeting: Option<bool>,
    #[serde(default, rename = "voice-dictation")]
    pub voice_dictation: Option<bool>,
    #[serde(default)]
    pub heartbeats: Option<bool>,
    #[serde(default)]
    pub wallets: Option<bool>,
    #[serde(default)]
    pub campaigns: Option<bool>,
    #[serde(default)]
    pub ads: Option<bool>,
    #[serde(default)]
    pub automations: Option<bool>,
    #[serde(default)]
    pub funnels: Option<bool>,
    #[serde(default)]
    pub news: Option<bool>,
    #[serde(default)]
    pub sites: Option<bool>,
    #[serde(default)]
    pub contracts: Option<bool>,
    #[serde(default)]
    pub artifacts: Option<bool>,
    #[serde(default)]
    pub social: Option<bool>,
    #[serde(default)]
    pub studio: Option<bool>,
    #[serde(default)]
    pub loyalty: Option<bool>,
    #[serde(default)]
    pub documents: Option<bool>,
    #[serde(default)]
    pub reviews: Option<bool>,
    #[serde(default)]
    pub accounting: Option<bool>,
    #[serde(default)]
    pub places: Option<bool>,
    #[serde(default)]
    pub routes: Option<bool>,
    #[serde(default)]
    pub challenges: Option<bool>,
    #[serde(default)]
    pub courses: Option<bool>,
    #[serde(default)]
    pub staff: Option<bool>,
    #[serde(default)]
    pub scan: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamFeatureUsage {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub current: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub limit: f64,
    #[serde(default)]
    pub reached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamInviteInfo {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamMember {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasProfileImage"
    )]
    pub has_profile_image: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileImageUrl"
    )]
    pub profile_image_url: String,
    #[serde(default, rename = "swarmRole")]
    pub swarm_role: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default, rename = "roleAcceptedAt")]
    pub role_accepted_at: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamMeta {
    #[serde(default, rename = "extra.messages")]
    pub extra_messages: Option<f64>,
    #[serde(default, rename = "limit.spending")]
    pub limit_spending: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default, rename = "extra.usage.enabled")]
    pub extra_usage_enabled: Option<bool>,
    #[serde(default, rename = "auto.reload.enabled")]
    pub auto_reload_enabled: Option<bool>,
    #[serde(default, rename = "auto.reload.threshold_cents")]
    pub auto_reload_threshold_cents: Option<f64>,
    #[serde(default, rename = "auto.reload.amount_cents")]
    pub auto_reload_amount_cents: Option<f64>,
    #[serde(default, rename = "llm.provider")]
    pub llm_provider: Option<String>,
    #[serde(default, rename = "byok.providers")]
    pub byok_providers: Option<ByokProviders>,
    #[serde(default, rename = "board.auto.enabled")]
    pub board_auto_enabled: Option<bool>,
    #[serde(default, rename = "board.auto.provider")]
    pub board_auto_provider: Option<String>,
    #[serde(default, rename = "payments.online")]
    pub payments_online: Option<bool>,
    #[serde(default, rename = "payments.coupons")]
    pub payments_coupons: Option<bool>,
    #[serde(default, rename = "shop.kiosk.enabled")]
    pub shop_kiosk_enabled: Option<bool>,
    #[serde(default, rename = "shop.stock.enabled")]
    pub shop_stock_enabled: Option<bool>,
    #[serde(default, rename = "shop.stock.low_threshold")]
    pub shop_stock_low_threshold: Option<f64>,
    #[serde(default, rename = "shop.batches.enabled")]
    pub shop_batches_enabled: Option<bool>,
    #[serde(default, rename = "shop.batches.min_shelf_life_days")]
    pub shop_batches_min_shelf_life_days: Option<f64>,
    #[serde(default, rename = "shop.reorder.enabled")]
    pub shop_reorder_enabled: Option<bool>,
    #[serde(default, rename = "shop.order_approval.enabled")]
    pub shop_order_approval_enabled: Option<bool>,
    #[serde(default, rename = "shop.order_approval.payment_days")]
    pub shop_order_approval_payment_days: Option<f64>,
    #[serde(default, rename = "shop.pickup.reminder_hours")]
    pub shop_pickup_reminder_hours: Option<f64>,
    #[serde(default, rename = "shop.legal.terms_url")]
    pub shop_legal_terms_url: Option<String>,
    #[serde(default, rename = "shop.legal.privacy_url")]
    pub shop_legal_privacy_url: Option<String>,
    #[serde(default, rename = "shop.legal.withdrawal_url")]
    pub shop_legal_withdrawal_url: Option<String>,
    #[serde(default, rename = "shop.legal.imprint_url")]
    pub shop_legal_imprint_url: Option<String>,
    #[serde(default, rename = "shop.legal.notice")]
    pub shop_legal_notice: Option<String>,
    #[serde(default, rename = "proposals.share_base_url")]
    pub proposals_share_base_url: Option<String>,
    #[serde(default, rename = "orders.notify_emails")]
    pub orders_notify_emails: Option<Vec<String>>,
    #[serde(default, rename = "orders.payment_reminders")]
    pub orders_payment_reminders: Option<bool>,
    #[serde(default, rename = "bookkeeping.method")]
    pub bookkeeping_method: Option<String>,
    #[serde(default, rename = "accounting.vat_filing_frequency")]
    pub accounting_vat_filing_frequency: Option<String>,
    #[serde(default, rename = "accounting.vat_filing_extension")]
    pub accounting_vat_filing_extension: Option<bool>,
    #[serde(default)]
    pub branding: Option<TeamBrand>,
    #[serde(default, rename = "contactPropertyMaskWarp")]
    pub contact_property_mask_warp: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: TeamMetaSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamMetaSettings {
    #[serde(default)]
    pub apps: Option<Vec<NativeApp>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamOrderStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "paidCents"
    )]
    pub paid_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "outstandingCents"
    )]
    pub outstanding_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canceledCents"
    )]
    pub canceled_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "awaitingConfirmationCount"
    )]
    pub awaiting_confirmation_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "awaitingPaymentCount"
    )]
    pub awaiting_payment_count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamPayout {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub amount: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default)]
    pub tx: Option<String>,
    #[serde(default, rename = "failureReason")]
    pub failure_reason: Option<String>,
    #[serde(default, rename = "processedAt")]
    pub processed_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamPayoutAddress {
    #[serde(default, rename = "payoutAddress")]
    pub payout_address: Option<String>,
    #[serde(default, rename = "payoutChain")]
    pub payout_chain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamPrivate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub personal: bool,
    #[serde(default)]
    pub description: Option<TranslatableValue>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub tagline: Option<TranslatableValue>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub balance: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locale: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub timezone: String,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub sites: Option<Vec<Site>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub subscription: TeamPrivateSubscription,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub meta: TeamMeta,
    #[serde(default)]
    pub place: Option<PlaceProfile>,
    #[serde(default)]
    pub guides: Option<Vec<PlaceGuide>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub branding: TeamBrand,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub category: TeamCategory,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "justCreated"
    )]
    pub just_created: bool,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default, rename = "roleCatalog")]
    pub role_catalog: Option<Vec<String>>,
    #[serde(default)]
    pub permissions: Option<Vec<UserPermission>>,
    #[serde(default)]
    pub access: Option<TeamFeatureAccess>,
    #[serde(default, rename = "accessCatalog")]
    pub access_catalog: Option<TeamAccessCatalog>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamPrivateSubscription {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub premium: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub lifetime: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub plan: Plan,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub payer: Option<User>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "gracePeriod"
    )]
    pub grace_period: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "autoRenew"
    )]
    pub auto_renew: bool,
    #[serde(default, rename = "cycleEndsAt")]
    pub cycle_ends_at: Option<String>,
    #[serde(default, rename = "resetsAt")]
    pub resets_at: Option<String>,
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(default, rename = "renewedAt")]
    pub renewed_at: Option<String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamSubscriptionStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "activeCount"
    )]
    pub active_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "monthlyRecurringCents"
    )]
    pub monthly_recurring_cents: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "newThisMonthCount"
    )]
    pub new_this_month_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "canceledThisMonthCount"
    )]
    pub canceled_this_month_count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamUsage {
    #[serde(default)]
    pub contacts: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub campaigns: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub automations: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub documents: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub general: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub messages: Option<TeamFeatureUsage>,
    #[serde(default, rename = "team-members")]
    pub team_members: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub teams: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub support: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub agent: Option<TeamFeatureUsage>,
    #[serde(default, rename = "auto-mode")]
    pub auto_mode: Option<TeamFeatureUsage>,
    #[serde(default, rename = "cloud-sync")]
    pub cloud_sync: Option<TeamFeatureUsage>,
    #[serde(default, rename = "wallet-cloud")]
    pub wallet_cloud: Option<TeamFeatureUsage>,
    #[serde(default, rename = "wallet-cloud-premium")]
    pub wallet_cloud_premium: Option<TeamFeatureUsage>,
    #[serde(default, rename = "wallet-multi")]
    pub wallet_multi: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub cards: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub alerts: Option<TeamFeatureUsage>,
    #[serde(default, rename = "advanced-commands")]
    pub advanced_commands: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub tasks: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub integrations: Option<TeamFeatureUsage>,
    #[serde(default, rename = "message-history")]
    pub message_history: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub memory: Option<TeamFeatureUsage>,
    #[serde(default, rename = "voice-input")]
    pub voice_input: Option<TeamFeatureUsage>,
    #[serde(default, rename = "voice-live")]
    pub voice_live: Option<TeamFeatureUsage>,
    #[serde(default, rename = "image-gen")]
    pub image_gen: Option<TeamFeatureUsage>,
    #[serde(default, rename = "video-gen")]
    pub video_gen: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub openclaw: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub skills: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub items: Option<TeamFeatureUsage>,
    #[serde(default, rename = "context-length")]
    pub context_length: Option<TeamFeatureUsage>,
    #[serde(default, rename = "workspace-storage")]
    pub workspace_storage: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub ingestions: Option<TeamFeatureUsage>,
    #[serde(default, rename = "agent-email")]
    pub agent_email: Option<TeamFeatureUsage>,
    #[serde(default, rename = "streak-freezes")]
    pub streak_freezes: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub byok: Option<TeamFeatureUsage>,
    #[serde(default, rename = "phone-call")]
    pub phone_call: Option<TeamFeatureUsage>,
    #[serde(default, rename = "phone-number")]
    pub phone_number: Option<TeamFeatureUsage>,
    #[serde(default, rename = "meeting-bot")]
    pub meeting_bot: Option<TeamFeatureUsage>,
    #[serde(default, rename = "custom-domain")]
    pub custom_domain: Option<TeamFeatureUsage>,
    #[serde(default)]
    pub links: Option<TeamFeatureUsage>,
    #[serde(default, rename = "store-fee-rate")]
    pub store_fee_rate: Option<TeamFeatureUsage>,
    #[serde(default, rename = "store-fee-rate-physical")]
    pub store_fee_rate_physical: Option<TeamFeatureUsage>,
    #[serde(default, rename = "tap-to-pay")]
    pub tap_to_pay: Option<TeamFeatureUsage>,
    #[serde(default, rename = "social-posts")]
    pub social_posts: Option<TeamFeatureUsage>,
    #[serde(default, rename = "extraUsageEnabled")]
    pub extra_usage_enabled: Option<bool>,
    #[serde(default, rename = "currentSpending")]
    pub current_spending: Option<f64>,
    #[serde(default, rename = "walletCloudUsed")]
    pub wallet_cloud_used: Option<f64>,
    #[serde(default, rename = "walletCloudPremiumUsed")]
    pub wallet_cloud_premium_used: Option<f64>,
    #[serde(default, rename = "spendingLimit")]
    pub spending_limit: Option<f64>,
    #[serde(default, rename = "cycleEndsAt")]
    pub cycle_ends_at: Option<String>,
    #[serde(default, rename = "resetsAt")]
    pub resets_at: Option<String>,
    #[serde(default, rename = "autoReload")]
    pub auto_reload: Option<TeamUsageAutoReload>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamUsageAutoReload {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default, rename = "thresholdCents")]
    pub threshold_cents: Option<f64>,
    #[serde(default, rename = "amountCents")]
    pub amount_cents: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateCondition {
    #[serde(default)]
    pub has: Option<String>,
    #[serde(default)]
    pub missing: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateField {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: ContentFieldType,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub required: Option<bool>,
    #[serde(default, rename = "maxLength")]
    pub max_length: Option<f64>,
    #[serde(default)]
    pub credit: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateFit {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub width: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub min: f64,
    #[serde(default)]
    pub steps: Option<Vec<TemplateFitStep>>,
    #[serde(default)]
    pub em: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateFitStep {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub over: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "fontSize"
    )]
    pub font_size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateFont {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub family: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub src: String,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub style: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateImageGrade {
    #[serde(default)]
    pub brightness: Option<TemplateImageGradeBrightness>,
    #[serde(default)]
    pub contrast: Option<TemplateImageGradeContrast>,
    #[serde(default)]
    pub saturate: Option<TemplateImageGradeSaturate>,
    #[serde(default)]
    pub grayscale: Option<TemplateImageGradeGrayscale>,
    #[serde(default)]
    pub tint: Option<String>,
    #[serde(default, rename = "tintOpacity")]
    pub tint_opacity: Option<TemplateImageGradeTintOpacity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateImageGradeBrightness {
    String(String),
    Number(f64),
}

impl Default for TemplateImageGradeBrightness {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateImageGradeContrast {
    String(String),
    Number(f64),
}

impl Default for TemplateImageGradeContrast {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateImageGradeGrayscale {
    String(String),
    Number(f64),
}

impl Default for TemplateImageGradeGrayscale {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateImageGradeSaturate {
    String(String),
    Number(f64),
}

impl Default for TemplateImageGradeSaturate {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateImageGradeTintOpacity {
    String(String),
    Number(f64),
}

impl Default for TemplateImageGradeTintOpacity {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

pub type TemplateMode = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TemplateNode {
    #[serde(rename = "box")]
    Box {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default)]
        children: Option<Vec<TemplateNode>>,
    },
    #[serde(rename = "text")]
    Text {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
        #[serde(default, rename = "maxLines")]
        max_lines: Option<f64>,
        #[serde(default)]
        fit: Option<TemplateFit>,
        #[serde(default)]
        wrap: Option<String>,
    },
    #[serde(rename = "image")]
    Image {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        src: String,
        #[serde(default)]
        grade: Option<TemplateImageGrade>,
    },
    #[serde(rename = "path")]
    Path {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        d: String,
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "viewBox"
        )]
        view_box: String,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default, rename = "strokeWidth")]
        stroke_width: Option<TemplateNodeStrokeWidth>,
        #[serde(default, rename = "strokeDasharray")]
        stroke_dasharray: Option<String>,
        #[serde(default)]
        fill: Option<String>,
    },
    #[serde(rename = "credit")]
    Credit {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
    },
}

impl Default for TemplateNode {
    fn default() -> Self {
        Self::Box {
            style: Default::default(),
            when: Default::default(),
            children: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateNodeStrokeWidth {
    String(String),
    Number(f64),
}

impl Default for TemplateNodeStrokeWidth {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateOverrides {
    #[serde(default)]
    pub size: Option<TemplateSpecSize>,
    #[serde(default)]
    pub tokens: Option<TemplateSpecTokens>,
    #[serde(default)]
    pub fields: Option<Vec<TemplateField>>,
    #[serde(default)]
    pub fonts: Option<Vec<TemplateFont>>,
    #[serde(default)]
    pub sample: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub root: Option<TemplateOverridesRoot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TemplateOverridesRoot {
    #[serde(rename = "box")]
    Box {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default)]
        children: Option<Vec<TemplateNode>>,
    },
    #[serde(rename = "text")]
    Text {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
        #[serde(default, rename = "maxLines")]
        max_lines: Option<f64>,
        #[serde(default)]
        fit: Option<TemplateFit>,
        #[serde(default)]
        wrap: Option<String>,
    },
    #[serde(rename = "image")]
    Image {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        src: String,
        #[serde(default)]
        grade: Option<TemplateImageGrade>,
    },
    #[serde(rename = "path")]
    Path {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        d: String,
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "viewBox"
        )]
        view_box: String,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default, rename = "strokeWidth")]
        stroke_width: Option<TemplateOverridesRootStrokeWidth>,
        #[serde(default, rename = "strokeDasharray")]
        stroke_dasharray: Option<String>,
        #[serde(default)]
        fill: Option<String>,
    },
    #[serde(rename = "credit")]
    Credit {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
    },
}

impl Default for TemplateOverridesRoot {
    fn default() -> Self {
        Self::Box {
            style: Default::default(),
            when: Default::default(),
            children: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateOverridesRootStrokeWidth {
    String(String),
    Number(f64),
}

impl Default for TemplateOverridesRootStrokeWidth {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateSpec {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub version: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub size: TemplateSpecSize,
    #[serde(default)]
    pub tokens: Option<TemplateSpecTokens>,
    #[serde(default)]
    pub fields: Option<Vec<TemplateField>>,
    #[serde(default)]
    pub fonts: Option<Vec<TemplateFont>>,
    #[serde(default)]
    pub sample: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub root: Option<TemplateSpecRoot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TemplateSpecRoot {
    #[serde(rename = "box")]
    Box {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default)]
        children: Option<Vec<TemplateNode>>,
    },
    #[serde(rename = "text")]
    Text {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
        #[serde(default, rename = "maxLines")]
        max_lines: Option<f64>,
        #[serde(default)]
        fit: Option<TemplateFit>,
        #[serde(default)]
        wrap: Option<String>,
    },
    #[serde(rename = "image")]
    Image {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        src: String,
        #[serde(default)]
        grade: Option<TemplateImageGrade>,
    },
    #[serde(rename = "path")]
    Path {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        d: String,
        #[serde(
            default,
            deserialize_with = "crate::types::null_as_default",
            rename = "viewBox"
        )]
        view_box: String,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default, rename = "strokeWidth")]
        stroke_width: Option<TemplateSpecRootStrokeWidth>,
        #[serde(default, rename = "strokeDasharray")]
        stroke_dasharray: Option<String>,
        #[serde(default)]
        fill: Option<String>,
    },
    #[serde(rename = "credit")]
    Credit {
        #[serde(default)]
        style: Option<TemplateStyle>,
        #[serde(default)]
        when: Option<TemplateCondition>,
        #[serde(default, deserialize_with = "crate::types::null_as_default")]
        text: String,
    },
}

impl Default for TemplateSpecRoot {
    fn default() -> Self {
        Self::Box {
            style: Default::default(),
            when: Default::default(),
            children: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateSpecRootStrokeWidth {
    String(String),
    Number(f64),
}

impl Default for TemplateSpecRootStrokeWidth {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateSpecSize {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub width: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateSpecTokens {
    #[serde(default)]
    pub light: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub dark: Option<std::collections::HashMap<String, String>>,
}

pub type TemplateStyle = std::collections::HashMap<String, TemplateStyleValue>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateStyleValue {
    String(String),
    Number(f64),
}

impl Default for TemplateStyleValue {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TerminalConnectionToken {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub secret: String,
    #[serde(default, rename = "locationId")]
    pub location_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "connectedAccountId"
    )]
    pub connected_account_id: String,
    #[serde(default, rename = "appId")]
    pub app_id: Option<String>,
    #[serde(default, rename = "webhookUrl")]
    pub webhook_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TerminalPaymentIntent {
    #[serde(default, rename = "clientSecret")]
    pub client_secret: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "paymentIntentId"
    )]
    pub payment_intent_id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "connectedAccountId"
    )]
    pub connected_account_id: String,
    #[serde(default)]
    pub payload: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToggleKvFieldResult {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub value: KvValue,
    #[serde(default)]
    pub previous: Option<ToggleKvFieldResultPrevious>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToggleKvFieldResultPrevious {
    String(String),
    Number(f64),
    Boolean(bool),
    Boolean2(bool),
}

impl Default for ToggleKvFieldResultPrevious {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TranscriptionResponse {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub text: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
}

pub type TranslatableValue = std::collections::HashMap<String, String>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Update {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default, rename = "previewToken")]
    pub preview_token: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub r#type: UpdateType,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: UpdateStatus,
    #[serde(default, rename = "scheduledAt")]
    pub scheduled_at: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub media: Vec<Media>,
    #[serde(default, rename = "linkUrl")]
    pub link_url: Option<String>,
    #[serde(default, rename = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, rename = "endsAt")]
    pub ends_at: Option<String>,
    #[serde(default, rename = "allDay")]
    pub all_day: Option<bool>,
    #[serde(default)]
    pub visibility: Option<String>,
    #[serde(default, rename = "seriesId")]
    pub series_id: Option<String>,
    #[serde(default)]
    pub generated: Option<bool>,
    #[serde(default, rename = "cancelledAt")]
    pub cancelled_at: Option<String>,
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub props: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "updatedAt"
    )]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalUpdates"
    )]
    pub total_updates: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "activeUpdates"
    )]
    pub active_updates: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "dealsCount"
    )]
    pub deals_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "eventsCount"
    )]
    pub events_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "newsCount"
    )]
    pub news_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "articlesCount"
    )]
    pub articles_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "jobsCount"
    )]
    pub jobs_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "publishedCount"
    )]
    pub published_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "draftCount"
    )]
    pub draft_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "archivedCount"
    )]
    pub archived_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "creationHistory"
    )]
    pub creation_history: Vec<f64>,
}

pub type UpdateStatus = String;

pub type UpdateType = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Upgrade {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "entityType"
    )]
    pub entity_type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "sourceType"
    )]
    pub source_type: UpgradeSourceType,
    #[serde(default, rename = "agentUuid")]
    pub agent_uuid: Option<String>,
    #[serde(default, rename = "originalContent")]
    pub original_content: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "proposedContent"
    )]
    pub proposed_content: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: UpgradeStatus,
    #[serde(default, rename = "changeReason")]
    pub change_reason: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub diff: UpgradeDiff,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "proposedAt"
    )]
    pub proposed_at: String,
    #[serde(default, rename = "respondedAt")]
    pub responded_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpgradeDiff {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub original: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub proposed: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasChanges"
    )]
    pub has_changes: bool,
}

pub type UpgradeSourceType = String;

pub type UpgradeStatus = String;

pub type UptimeStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct User {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasProfileImage"
    )]
    pub has_profile_image: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileImageUrl"
    )]
    pub profile_image_url: String,
    #[serde(default, rename = "swarmRole")]
    pub swarm_role: Option<String>,
}

pub type UserInterest = String;

pub type UserMode = String;

pub type UserPermission = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserPrivate {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub email: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasVerifiedEmail"
    )]
    pub has_verified_email: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub balance: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wallets: Vec<Wallet>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "hasProfileImage"
    )]
    pub has_profile_image: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileImageUrl"
    )]
    pub profile_image_url: String,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub socials: Vec<UserSocialAccount>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "justCreated"
    )]
    pub just_created: bool,
    #[serde(default)]
    pub affiliate: Option<Affiliate>,
    #[serde(default)]
    pub kyc: Option<Kyc>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub settings: UserSettings,
    #[serde(default)]
    pub contacts: Option<Vec<Contact>>,
}

pub type UserRole = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSettings {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mode: UserMode,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub interests: Vec<UserInterest>,
    #[serde(default)]
    pub hotkeys: Option<std::collections::HashMap<String, String>>,
    #[serde(default, rename = "payout.address")]
    pub payout_address: Option<String>,
    #[serde(default, rename = "payout.chain")]
    pub payout_chain: Option<String>,
    #[serde(default, rename = "voice.playback-mode")]
    pub voice_playback_mode: Option<String>,
    #[serde(default, rename = "voice.corrections")]
    pub voice_corrections: Option<Vec<UserSettingsVoiceCorrectionsItem>>,
    #[serde(default, rename = "warp.notifications")]
    pub warp_notifications:
        Option<std::collections::HashMap<String, std::collections::HashMap<String, bool>>>,
    #[serde(default, rename = "withdrawal.waiver.accepted-at")]
    pub withdrawal_waiver_accepted_at: Option<String>,
    #[serde(default, rename = "active.team")]
    pub active_team: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSettingsVoiceCorrectionsItem {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub wrong: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub correct: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsersGetPreference {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub key: String,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSimple {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileImageUrl"
    )]
    pub profile_image_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSocialAccount {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub platform: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub username: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "profileUrl"
    )]
    pub profile_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserStats {
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalMessages"
    )]
    pub total_messages: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalWarpsExecuted"
    )]
    pub total_warps_executed: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalTasksExecuted"
    )]
    pub total_tasks_executed: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalChallengesCompleted"
    )]
    pub total_challenges_completed: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "timeSaved"
    )]
    pub time_saved: UserStatsTimeSaved,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "avgResponseTime"
    )]
    pub avg_response_time: UserStatsAvgResponseTime,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub streak: Streak,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserStatsAvgResponseTime {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub seconds: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserStatsTimeSaved {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub seconds: f64,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VolumePrice {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "minQty"
    )]
    pub min_qty: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "unitPrice"
    )]
    pub unit_price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Voucher {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub code: String,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: CouponCodeStatus,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "couponName")]
    pub coupon_name: Option<String>,
    #[serde(default, rename = "imageUrl")]
    pub image_url: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub currency: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub team: VoucherTeam,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VoucherTeam {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub slug: String,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WaitlistEntry {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default, rename = "placeSlug")]
    pub place_slug: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "guestName"
    )]
    pub guest_name: String,
    #[serde(default, rename = "guestEmail")]
    pub guest_email: Option<String>,
    #[serde(default, rename = "guestPhone")]
    pub guest_phone: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "groupSize"
    )]
    pub group_size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "preferredDate"
    )]
    pub preferred_date: String,
    #[serde(default, rename = "preferredFrom")]
    pub preferred_from: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "offeredAt")]
    pub offered_at: Option<String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "offerScheduledAt")]
    pub offer_scheduled_at: Option<String>,
    #[serde(default, rename = "meetingId")]
    pub meeting_id: Option<String>,
    #[serde(default, rename = "manageUrl")]
    pub manage_url: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WaitlistOffer {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, rename = "placeId")]
    pub place_id: Option<String>,
    #[serde(default, rename = "placeSlug")]
    pub place_slug: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "guestName"
    )]
    pub guest_name: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "groupSize"
    )]
    pub group_size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "preferredDate"
    )]
    pub preferred_date: String,
    #[serde(default, rename = "preferredFrom")]
    pub preferred_from: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default, rename = "offeredAt")]
    pub offered_at: Option<String>,
    #[serde(default, rename = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, rename = "offerScheduledAt")]
    pub offer_scheduled_at: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, rename = "canAcceptOffer")]
    pub can_accept_offer: Option<bool>,
    #[serde(default, rename = "canCancel")]
    pub can_cancel: Option<bool>,
    #[serde(default, rename = "manageUrl")]
    pub manage_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Wallet {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub chain: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub provider: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub address: String,
    #[serde(default, rename = "privateKey")]
    pub private_key: Option<String>,
    #[serde(default)]
    pub mnemonic: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpBackend {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub hash: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: String,
    #[serde(default)]
    pub chain: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub alias: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub title: WarpBackendTitle,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: WarpBackendDescription,
    #[serde(default)]
    pub preview: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub creator: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: WarpBackendStatus,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub active: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub featured: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub form: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub store: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub public: bool,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub executions: f64,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, rename = "primaryAddress")]
    pub primary_address: Option<String>,
    #[serde(default, rename = "primaryFunc")]
    pub primary_func: Option<String>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub locales: Vec<String>,
    #[serde(default)]
    pub brand: Option<Box<BrandBackend>>,
    #[serde(default)]
    pub team: Option<Team>,
    #[serde(default)]
    pub definition: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub extras: Option<WarpExtras>,
    #[serde(default)]
    pub notify: Option<Vec<String>>,
    #[serde(default)]
    pub agent: Option<AgentSimple>,
    #[serde(default)]
    pub link: Option<Link>,
    #[serde(default, rename = "executionHistory")]
    pub execution_history: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WarpBackendDescription {
    String(String),
    Variant2(std::collections::HashMap<String, String>),
}

impl Default for WarpBackendDescription {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

pub type WarpBackendStatus = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WarpBackendTitle {
    String(String),
    Variant2(std::collections::HashMap<String, String>),
}

impl Default for WarpBackendTitle {
    fn default() -> Self {
        Self::String(Default::default())
    }
}

pub type WarpDefinition = std::collections::HashMap<String, serde_json::Value>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpExecutionBackend {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub inputs: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub status: String,
    #[serde(default)]
    pub result: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub agent: Option<AgentSimple>,
    #[serde(default)]
    pub uploads: Option<Vec<WarpUploadBackend>>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpExtras {
    #[serde(default)]
    pub keywords: Option<std::collections::HashMap<String, Vec<String>>>,
    #[serde(default, rename = "useCases")]
    pub use_cases: Option<std::collections::HashMap<String, Vec<String>>>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub faq: Option<std::collections::HashMap<String, Vec<WarpExtrasFaq>>>,
    #[serde(default, rename = "optIn")]
    pub opt_in: Option<WarpExtrasOptIn>,
    #[serde(default)]
    pub results: Option<WarpExtrasResults>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpExtrasFaq {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub question: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub answer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpExtrasOptIn {
    #[serde(default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpExtrasResults {
    #[serde(default)]
    pub public: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpsInstall {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpsPreviewBrandInvite {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub description: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub logo: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub colors: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpsRegenerateBrandInvite {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub invite_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarpUploadBackend {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub id: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub mime: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "downloadUrl"
    )]
    pub download_url: String,
}

pub type Weekday = String;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceCloudFile {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub path: String,
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "mimeType"
    )]
    pub mime_type: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "isEncrypted"
    )]
    pub is_encrypted: bool,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "modifiedAt"
    )]
    pub modified_at: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceInfo {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "teamId")]
    pub team_id: Option<String>,
    #[serde(default, rename = "deviceType")]
    pub device_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "workspacePath"
    )]
    pub workspace_path: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "createdAt"
    )]
    pub created_at: String,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "filesCount"
    )]
    pub files_count: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "totalSize"
    )]
    pub total_size: f64,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "lastSyncAt"
    )]
    pub last_sync_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct XIntegrationStatus {
    #[serde(default, deserialize_with = "crate::types::null_as_default")]
    pub enabled: bool,
    #[serde(default, rename = "integrationId")]
    pub integration_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::types::null_as_default",
        rename = "xAccountLinked"
    )]
    pub x_account_linked: bool,
    #[serde(default, rename = "currentAgentName")]
    pub current_agent_name: Option<String>,
}
