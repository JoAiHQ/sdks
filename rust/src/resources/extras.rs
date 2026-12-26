//! Hand-written resource methods that are not plain JSON HTTP calls
//! (multipart uploads, binary downloads and local-only helpers).
use crate::Result;
use crate::extra_types::DownloadedMedia;
use crate::resources::{Resource, render_url, unwrap_data, value_string};
use crate::types::{AppIngestion, Message, StoreAgent, TranscriptionResponse, WarpUploadBackend};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn typed<T: DeserializeOwned + Default>(raw: Value) -> Result<T> {
    let value = unwrap_data(raw);
    if value.is_null() {
        return Ok(T::default());
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Clone)]
pub struct VoiceResource(pub Resource);

impl crate::JoAiClient {
    pub fn voice(&self) -> VoiceResource {
        VoiceResource(Resource::new(std::sync::Arc::new(self.clone())))
    }
}

impl super::api::AgentsResource {
    pub async fn get_public(&self, uuid: Value) -> Result<StoreAgent> {
        let url = render_url("agents/{uuid}", &[("{uuid}", value_string(&uuid))]);
        self.0.request_typed("GET", &url, None).await
    }
}

impl super::api::IngestionsResource {
    pub async fn get_shared(&self, share_token: Value) -> Result<AppIngestion> {
        let url = render_url(
            "ingestions/{share_token}",
            &[("{share_token}", value_string(&share_token))],
        );
        self.0.request_typed("GET", &url, None).await
    }
}

impl super::api::AnalyticsResource {
    pub async fn get_script_snippet(&self, site_key: Value) -> Result<String> {
        let key = value_string(&site_key);
        let base = self.0.client.base_url.trim_end_matches('/');
        Ok(format!(
            "<script async src=\"{base}/analytics/tracker.js\" data-site=\"{key}\"></script>"
        ))
    }
}

impl super::api::MediaResource {
    pub async fn download(
        &self,
        team: Value,
        media_id: Value,
        name: Value,
        mime: Value,
    ) -> Result<DownloadedMedia> {
        let path = render_url(
            "media/{media_id}/download",
            &[("{media_id}", value_string(&media_id))],
        );
        let bytes = self
            .0
            .client
            .download_bytes(&path, &[("X-Team".to_string(), value_string(&team))])
            .await?;
        Ok(DownloadedMedia {
            name: value_string(&name),
            mime: value_string(&mime),
            bytes,
        })
    }
}

impl super::api::MessagesResource {
    pub async fn attach_media(&self, message_id: Value, file: Value) -> Result<Message> {
        let path = render_url(
            "messages/{message_id}/media",
            &[("{message_id}", value_string(&message_id))],
        );
        let upload = file_from_value(&file);
        typed(self.0.client.post_multipart(&path, &[], upload).await?)
    }

    pub async fn complete_media_import(
        &self,
        message_id: Value,
        file: Option<Value>,
    ) -> Result<Message> {
        let path = render_url(
            "messages/{message_id}/media-import",
            &[("{message_id}", value_string(&message_id))],
        );
        let raw = match file {
            Some(value) => {
                self.0
                    .client
                    .post_multipart(&path, &[], file_from_value(&value))
                    .await?
            }
            None => {
                self.0
                    .request_dynamic("POST", &path, Some(json!({})))
                    .await?
            }
        };
        typed(raw)
    }
}

impl super::api::WarpsResource {
    pub async fn upload(
        &self,
        identifier: Value,
        field: Value,
        file: Value,
        locale: Option<Value>,
    ) -> Result<WarpUploadBackend> {
        let path = render_url(
            "warps/{identifier}/uploads",
            &[("{identifier}", value_string(&identifier))],
        );
        let mut fields = vec![("field".to_string(), value_string(&field))];
        if let Some(locale) = locale.filter(|v| !v.is_null()) {
            fields.push(("locale".to_string(), value_string(&locale)));
        }
        typed(
            self.0
                .client
                .post_multipart(&path, &fields, file_from_value(&file))
                .await?,
        )
    }
}

impl VoiceResource {
    pub async fn transcribe(
        &self,
        team_slug: Value,
        audio: Value,
        language: Option<Value>,
        prompt: Option<Value>,
    ) -> Result<TranscriptionResponse> {
        let mut fields = vec![("team".to_string(), value_string(&team_slug))];
        if let Some(language) = language.filter(|v| !v.is_null()) {
            fields.push(("language".to_string(), value_string(&language)));
        }
        if let Some(prompt) = prompt.filter(|v| !v.is_null()) {
            fields.push(("prompt".to_string(), value_string(&prompt)));
        }
        typed(
            self.0
                .client
                .post_multipart("transcribe", &fields, file_from_value(&audio))
                .await?,
        )
    }
}

pub(crate) fn file_from_value(value: &Value) -> Option<(String, String, Vec<u8>, String)> {
    // Accepts { name, mime, bytes } or { name, mime, text } in SDK calls.
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("upload.bin")
        .to_string();
    let mime = value
        .get("mime")
        .or_else(|| value.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream")
        .to_string();
    let bytes = if let Some(bytes) = value.get("bytes").and_then(Value::as_array) {
        bytes
            .iter()
            .filter_map(Value::as_u64)
            .map(|b| b as u8)
            .collect()
    } else if let Some(text) = value.get("text").and_then(Value::as_str) {
        text.as_bytes().to_vec()
    } else {
        Vec::new()
    };
    Some(("file".to_string(), name, bytes, mime))
}
