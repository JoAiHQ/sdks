use crate::Result;
use crate::resources::Resource;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSimpleTeam {
    pub slug: String,
    pub name: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthNativeSession {
    pub token: String,
    pub user: AuthUser,
    #[serde(default)]
    pub team: Option<AuthSimpleTeam>,
    #[serde(default)]
    pub contact: Option<AuthUser>,
    #[serde(default)]
    pub table: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthLogin {
    #[serde(default)]
    pub user: Option<Value>,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Clone)]
pub struct AuthResource(pub Resource);

impl AuthResource {
    pub async fn exchange_native_session(&self, token: &str) -> Result<AuthNativeSession> {
        let raw = self
            .0
            .post_json("auth/verify", json!({ "token": token }))
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn me(&self) -> Result<AuthUser> {
        let raw = self.0.get_json("auth/me").await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn logout(&self) -> Result<()> {
        self.0.post_json("auth/logout", json!({})).await?;
        Ok(())
    }
    pub async fn send_code(&self, data: Value) -> Result<Value> {
        self.0.post_json("auth/send-code", data).await
    }
    pub async fn confirm_code(&self, data: Value) -> Result<Value> {
        self.0.post_json("auth/confirm-code", data).await
    }
    pub async fn request_email(
        &self,
        email: &str,
        redirect: Option<&str>,
        team: Option<&str>,
    ) -> Result<AuthLogin> {
        let mut body = json!({ "email": email });
        if let Some(r) = redirect {
            body["redirect"] = json!(r);
        }
        if let Some(t) = team {
            body["team"] = json!(t);
        }
        let raw = self.0.post_json("auth/email/request", body).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn exchange_app_auth_code(
        &self,
        code: &str,
        redirect_uri: &str,
        code_verifier: &str,
    ) -> Result<Value> {
        self.0.post_json("auth/app/token", json!({ "code": code, "redirect_uri": redirect_uri, "code_verifier": code_verifier })).await
    }
    pub async fn create_api_token(&self) -> Result<Value> {
        self.0.post_json("auth/api-tokens", json!({})).await
    }
    pub async fn create_portal_session(&self, redirect: &str) -> Result<Value> {
        self.0
            .post_json("auth/portal-sessions", json!({ "redirect": redirect }))
            .await
    }
    pub async fn login_with_social_access_token(
        &self,
        provider: &str,
        access_token: &str,
    ) -> Result<AuthLogin> {
        let raw = self
            .0
            .post_json(
                &format!("auth/social/{provider}/login"),
                json!({ "accessToken": access_token }),
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn verify_wallet(
        &self,
        access_token: &str,
        with_mobile_api_token: Option<bool>,
    ) -> Result<Value> {
        let mut body = json!({ "accessToken": access_token });
        if let Some(v) = with_mobile_api_token {
            body["withMobileApiToken"] = json!(v);
        }
        self.0.post_json("auth/wallet/verify", body).await
    }
}
