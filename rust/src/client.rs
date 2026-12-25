use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use reqwest::{Client, Method, Response};
use serde_json::Value;

use crate::error::{Error, Result};

pub const MAINNET_BASE_URL: &str = "https://api.joai.ai";
pub const TESTNET_BASE_URL: &str = "https://testnet-api.joai.ai";
pub const DEVNET_BASE_URL: &str = "https://devnet-api.joai.ai";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Env {
    Mainnet,
    Testnet,
    Devnet,
}

impl Env {
    pub fn base_url(self) -> &'static str {
        match self {
            Env::Mainnet => MAINNET_BASE_URL,
            Env::Testnet => TESTNET_BASE_URL,
            Env::Devnet => DEVNET_BASE_URL,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct JoAiClientConfig {
    pub api_token: Option<String>,
    pub team: Option<String>,
    pub env: Option<Env>,
    pub locale: Option<String>,
    pub agent_auth_key: Option<String>,
    pub base_url_override: Option<String>,
}

#[derive(Clone)]
pub struct JoAiClient {
    pub(crate) http: Client,
    pub(crate) base_url: String,
    pub(crate) api_token: Option<String>,
    pub(crate) team: Option<String>,
    pub(crate) locale: Option<String>,
    pub(crate) agent_auth_key: Option<String>,
    pub(crate) extra_headers: HashMap<String, String>,
    pub(crate) cache: Arc<RwLock<HashMap<String, Value>>>,
}

impl JoAiClient {
    pub fn auth(&self) -> crate::resources::AuthResource {
        crate::resources::AuthResource(crate::resources::Resource::new(Arc::new(self.clone())))
    }
    pub fn teams(&self) -> crate::resources::TeamsResource {
        crate::resources::TeamsResource(crate::resources::Resource::new(Arc::new(self.clone())))
    }
    pub fn staff(&self) -> crate::resources::StaffResource {
        crate::resources::StaffResource(crate::resources::Resource::new(Arc::new(self.clone())))
    }
}

impl std::fmt::Debug for JoAiClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JoAiClient")
            .field("base_url", &self.base_url)
            .field("has_api_token", &self.api_token.is_some())
            .field("team", &self.team)
            .finish()
    }
}

impl JoAiClient {
    pub fn new(config: JoAiClientConfig) -> Result<Self> {
        let base_url = config
            .base_url_override
            .unwrap_or_else(|| config.env.unwrap_or(Env::Mainnet).base_url().to_string())
            .trim_end_matches('/')
            .to_string();
        let http = Client::builder()
            .user_agent(concat!("joai-sdk-rust/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            http,
            base_url,
            api_token: config.api_token,
            team: config.team,
            locale: config.locale,
            agent_auth_key: config.agent_auth_key,
            extra_headers: HashMap::new(),
            cache: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub fn with_team(&self, team: Option<String>) -> Self {
        let mut clone = self.clone();
        clone.team = team;
        clone
    }

    pub fn with_token(&self, api_token: Option<String>) -> Self {
        let mut clone = self.clone();
        clone.api_token = api_token;
        clone
    }

    pub fn team(&self) -> Option<&str> {
        self.team.as_deref()
    }

    pub fn api_token(&self) -> Option<&str> {
        self.api_token.as_deref()
    }

    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.write() {
            cache.clear();
        }
    }

    /// Downloads an absolute asset URL returned by the API (such as a team logo) with a timeout
    /// and a byte limit. No backend auth headers are sent to asset hosts.
    pub async fn download_asset(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let response = self
            .http
            .get(url)
            .timeout(Duration::from_secs(5))
            .send()
            .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(Error::Api {
                status: status.as_u16(),
                message: format!("download failed with status {}", status.as_u16()),
                body: Value::Null,
            });
        }
        if response.content_length().is_some_and(|len| len > max_bytes) {
            return Err(Error::Message("asset too large".into()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() as u64 > max_bytes {
            return Err(Error::Message("asset too large".into()));
        }
        Ok(bytes.to_vec())
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub(crate) async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        headers: Option<&[(&str, String)]>,
    ) -> Result<(u16, Value)> {
        let mut url = format!("{}/v1/{}", self.base_url, path.trim_start_matches('/'));
        // path may already contain query
        if let Some(q_idx) = url.find('?') {
            let (base, query) = url.split_at(q_idx);
            url = format!("{}{}", base, query);
        }
        let mut req = self.http.request(method.clone(), &url);
        if let Some(token) = &self.api_token {
            req = req.bearer_auth(token);
        }
        if let Some(team) = &self.team {
            req = req.header("X-Team", team);
        }
        if let Some(locale) = &self.locale {
            req = req.header("Accept-Language", locale);
        }
        if let Some(key) = &self.agent_auth_key {
            req = req.header("X-Agent-Auth-Key", key);
        }
        for (k, v) in &self.extra_headers {
            req = req.header(k, v);
        }
        if let Some(extra) = headers {
            for (k, v) in extra {
                req = req.header(*k, v);
            }
        }
        if let Some(payload) = body {
            req = req.json(payload);
        }
        let response: Response = req.send().await?;
        let status = response.status();
        let text = response.text().await?;
        let json: Value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        if status.is_success() {
            Ok((status.as_u16(), json))
        } else {
            let message = json
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("request failed with status {}", status.as_u16()));
            Err(Error::Api {
                status: status.as_u16(),
                message,
                body: json,
            })
        }
    }

    pub(crate) async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value> {
        let (status, json) = self.request_raw(method, path, body, None).await?;
        if status == 204 {
            return Ok(Value::Null);
        }
        Ok(json)
    }

    pub(crate) async fn get(&self, path: &str) -> Result<Value> {
        self.request(Method::GET, path, None).await
    }
    pub(crate) async fn post(&self, path: &str, body: &Value) -> Result<Value> {
        self.request(Method::POST, path, Some(body)).await
    }
    pub(crate) async fn put(&self, path: &str, body: &Value) -> Result<Value> {
        self.request(Method::PUT, path, Some(body)).await
    }
    pub(crate) async fn patch(&self, path: &str, body: &Value) -> Result<Value> {
        self.request(Method::PATCH, path, Some(body)).await
    }
    pub(crate) async fn delete(&self, path: &str) -> Result<Value> {
        self.request(Method::DELETE, path, None).await
    }
    pub(crate) async fn download_bytes(
        &self,
        path: &str,
        extra_headers: &[(String, String)],
    ) -> Result<Vec<u8>> {
        let url = format!("{}/v1/{}", self.base_url, path.trim_start_matches('/'));
        let mut req = self.http.get(&url);
        if let Some(token) = &self.api_token {
            req = req.bearer_auth(token);
        }
        if let Some(team) = &self.team {
            req = req.header("X-Team", team);
        }
        for (k, v) in extra_headers {
            req = req.header(k, v);
        }
        let response = req.send().await?;
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(Error::Api {
                status: status.as_u16(),
                message: format!("download failed with status {}", status.as_u16()),
                body: Value::String(text),
            });
        }
        Ok(response.bytes().await?.to_vec())
    }

    pub(crate) async fn post_multipart(
        &self,
        path: &str,
        fields: &[(String, String)],
        file: Option<(String, String, Vec<u8>, String)>,
    ) -> Result<Value> {
        let url = format!("{}/v1/{}", self.base_url, path.trim_start_matches('/'));
        let mut form = reqwest::multipart::Form::new();
        for (key, value) in fields {
            form = form.text(key.clone(), value.clone());
        }
        if let Some((key, filename, bytes, mime)) = file {
            let part = reqwest::multipart::Part::bytes(bytes)
                .file_name(filename)
                .mime_str(&mime)
                .map_err(|e| Error::Message(e.to_string()))?;
            form = form.part(key, part);
        }
        let mut req = self.http.post(&url).multipart(form);
        if let Some(token) = &self.api_token {
            req = req.bearer_auth(token);
        }
        if let Some(team) = &self.team {
            req = req.header("X-Team", team);
        }
        let response = req.send().await?;
        let status = response.status();
        let text = response.text().await?;
        let json: Value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        if status.is_success() {
            Ok(json)
        } else {
            let message = json
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("request failed with status {}", status.as_u16()));
            Err(Error::Api {
                status: status.as_u16(),
                message,
                body: json,
            })
        }
    }
}
