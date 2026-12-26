//! API resource modules.
pub mod api;
pub mod auth;
pub mod extras;
pub mod staff;
pub mod teams;

pub use auth::AuthResource;
pub use staff::StaffResource;
pub use teams::TeamsResource;

use crate::{JoAiClient, Result};
use std::sync::Arc;

/// Base handle shared by all resource objects.
#[derive(Clone)]
pub struct Resource {
    pub client: Arc<JoAiClient>,
}

impl Resource {
    pub fn new(client: Arc<JoAiClient>) -> Self {
        Self { client }
    }
    pub(crate) async fn get_json(&self, path: &str) -> Result<serde_json::Value> {
        self.client.get(path).await
    }
    pub(crate) async fn post_json(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value> {
        self.client.post(path, &body).await
    }
    pub(crate) async fn put_json(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value> {
        self.client.put(path, &body).await
    }
    pub(crate) async fn patch_json(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value> {
        self.client.patch(path, &body).await
    }
    pub(crate) async fn delete_json(&self, path: &str) -> Result<serde_json::Value> {
        self.client.delete(path).await
    }
    pub(crate) async fn request_typed<T: DeserializeOwned + Default>(
        &self,
        verb: &str,
        url: &str,
        body: Option<Value>,
    ) -> Result<T> {
        let value = self.request_dynamic(verb, url, body).await?;
        let unwrapped = unwrap_data(value);
        if unwrapped.is_null() {
            return Ok(T::default());
        }
        Ok(serde_json::from_value(unwrapped)?)
    }

    /// Executes a request whose response has no typed payload (void endpoints).
    pub(crate) async fn request_empty(
        &self,
        verb: &str,
        url: &str,
        body: Option<Value>,
    ) -> Result<()> {
        self.request_dynamic(verb, url, body).await?;
        Ok(())
    }
}

pub(crate) fn unwrap_data(value: Value) -> Value {
    match value {
        Value::Object(mut map) => map.remove("data").unwrap_or(Value::Object(map)),
        other => other,
    }
}

use crate::Error;
use serde::de::DeserializeOwned;
use serde_json::Value;

impl Resource {
    pub(crate) async fn request_dynamic(
        &self,
        verb: &str,
        url: &str,
        body: Option<Value>,
    ) -> Result<Value> {
        let method = match verb {
            "GET" => reqwest::Method::GET,
            "POST" => reqwest::Method::POST,
            "PUT" => reqwest::Method::PUT,
            "PATCH" => reqwest::Method::PATCH,
            "DELETE" => reqwest::Method::DELETE,
            other => return Err(Error::Message(format!("unsupported HTTP method {other}"))),
        };
        let (_, value) = self
            .client
            .request_raw(method, url, body.as_ref(), None)
            .await?;
        Ok(value)
    }
}

pub(crate) fn value_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

pub(crate) fn enc_value(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

pub(crate) fn render_url(template: &str, pairs: &[(&str, String)]) -> String {
    let replacement = |text: &str| -> String {
        let mut out = text.to_string();
        for (marker, value) in pairs {
            if out.contains(marker) {
                out = out.replace(marker, &enc_value(value));
            }
        }
        out
    };
    let Some((base, query)) = template.split_once('?') else {
        return replacement(template);
    };
    let kept: Vec<String> = query
        .split('&')
        .filter(|part| {
            let (_, value) = part.split_once('=').unwrap_or((part, ""));
            let marker = pairs.iter().find(|(marker, _)| value.contains(*marker));
            !matches!(marker, Some((_, v)) if v.is_empty())
        })
        .map(&replacement)
        .collect();
    let base = replacement(base);
    if kept.is_empty() {
        base
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

pub(crate) fn render_json(template: Value, pairs: &[(&str, Value)]) -> Value {
    match template {
        Value::String(text) => {
            if let Some((_, value)) = pairs.iter().find(|(marker, _)| *marker == text.as_str()) {
                return value.clone();
            }
            let mut out = text;
            for (marker, value) in pairs {
                if out.contains(marker) {
                    out = out.replace(marker, &value_string(value));
                }
            }
            Value::String(out)
        }
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| render_json(item, pairs))
                .collect(),
        ),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                let rendered = render_json(v, pairs);
                if !rendered.is_null() {
                    out.insert(k, rendered);
                }
            }
            Value::Object(out)
        }
        other => other,
    }
}
