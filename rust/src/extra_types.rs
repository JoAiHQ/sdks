//! Hand-written response models for endpoints where the TypeScript contract is
//! untyped or returns values that are not represented by a shared core type.
use serde::{Deserialize, Serialize};

/// Arbitrary JSON returned by pass-through endpoints (for example fetched ABI JSON).
pub type JsonValue = serde_json::Value;


/// Treats an explicit JSON `null` or empty array (PHP empty associative array) as the field's default.
pub fn null_or_empty_array_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    if value.is_null() || matches!(&value, serde_json::Value::Array(items) if items.is_empty()) {
        return Ok(T::default());
    }
    serde_json::from_value(value).map_err(serde::de::Error::custom)
}

/// Treats an explicit JSON `null` as the field's default value for required API fields.
pub fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdConversion {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub campaign_id: Option<String>,
    #[serde(default)]
    pub experiment_id: Option<String>,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub event_type: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub value_cents: Option<f64>,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub external_ref: Option<String>,
    #[serde(default)]
    pub click_id: Option<String>,
    #[serde(default)]
    pub matched_by: Option<String>,
    #[serde(default)]
    pub occurred_at: Option<String>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUploadedFile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "mimeType")]
    pub mime_type: String,
    #[serde(default)]
    pub size: f64,
    #[serde(default)]
    pub hash: String,
    #[serde(default, rename = "isEncrypted")]
    pub is_encrypted: bool,
    #[serde(default)]
    pub version: f64,
    #[serde(default, rename = "modifiedAt")]
    pub modified_at: String,
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
}

/// Binary media download returned by `MediaResource::download`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DownloadedMedia {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}
