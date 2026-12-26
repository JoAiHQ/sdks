use crate::Result;
use crate::resources::{Resource, unwrap_data};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use crate::types::{
    AuthApiTokenResponse, AuthAppTokenResponse, AuthConfirmCodeResponse, AuthLoginResponse,
    AuthNativeSessionResponse, AuthPortalSessionResponse, AuthUser, UserPrivate,
};
pub type AuthSimpleTeam = crate::types::AuthNativeSessionResponseTeam;
pub type AuthNativeSession = AuthNativeSessionResponse;
pub type AuthLogin = AuthLoginResponse;

fn typed<T: DeserializeOwned + Default>(raw: Value) -> Result<T> {
    let value = unwrap_data(raw);
    if value.is_null() {
        return Ok(T::default());
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Clone)]
pub struct AuthResource(pub Resource);

impl AuthResource {
    pub async fn exchange_native_session(&self, token: &str) -> Result<AuthNativeSessionResponse> {
        typed(
            self.0
                .post_json("auth/verify", json!({ "token": token }))
                .await?,
        )
    }
    pub async fn me(&self) -> Result<AuthUser> {
        typed(self.0.get_json("auth/me").await?)
    }
    pub async fn logout(&self) -> Result<()> {
        self.0.post_json("auth/logout", json!({})).await?;
        Ok(())
    }
    pub async fn send_code(&self, data: Value) -> Result<()> {
        self.0.post_json("auth/send-code", data).await?;
        Ok(())
    }
    pub async fn confirm_code(&self, data: Value) -> Result<AuthConfirmCodeResponse> {
        typed(self.0.post_json("auth/confirm-code", data).await?)
    }
    pub async fn request_email(
        &self,
        email: &str,
        redirect: Option<&str>,
        team: Option<&str>,
    ) -> Result<AuthLoginResponse> {
        let mut body = json!({ "email": email });
        if let Some(r) = redirect {
            body["redirect"] = json!(r);
        }
        if let Some(t) = team {
            body["team"] = json!(t);
        }
        typed(self.0.post_json("auth/email/request", body).await?)
    }
    pub async fn exchange_app_auth_code(
        &self,
        code: &str,
        redirect_uri: &str,
        code_verifier: &str,
    ) -> Result<AuthAppTokenResponse> {
        typed(
            self.0
                .post_json(
                    "auth/app/token",
                    json!({ "code": code, "redirect_uri": redirect_uri, "code_verifier": code_verifier }),
                )
                .await?,
        )
    }
    pub async fn create_api_token(&self) -> Result<AuthApiTokenResponse> {
        typed(self.0.post_json("auth/api-tokens", json!({})).await?)
    }
    pub async fn create_portal_session(&self, redirect: &str) -> Result<AuthPortalSessionResponse> {
        typed(
            self.0
                .post_json("auth/portal-sessions", json!({ "redirect": redirect }))
                .await?,
        )
    }
    pub async fn login_with_social_access_token(
        &self,
        provider: &str,
        access_token: &str,
    ) -> Result<AuthLoginResponse> {
        typed(
            self.0
                .post_json(
                    &format!("auth/social/{provider}/login"),
                    json!({ "accessToken": access_token }),
                )
                .await?,
        )
    }
    pub async fn verify_wallet(
        &self,
        access_token: &str,
        with_mobile_api_token: Option<bool>,
    ) -> Result<UserPrivate> {
        let mut body = json!({ "accessToken": access_token });
        if let Some(v) = with_mobile_api_token {
            body["withMobileApiToken"] = json!(v);
        }
        typed(self.0.post_json("auth/wallet/verify", body).await?)
    }
}
