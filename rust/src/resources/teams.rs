use crate::Result;
use crate::resources::Resource;
use serde_json::{Value, json};

#[derive(Clone)]
pub struct TeamsResource(pub Resource);

impl TeamsResource {
    pub async fn list(&self) -> Result<Value> {
        self.0.get_json("teams").await
    }
    pub async fn get(&self, slug: &str) -> Result<Value> {
        self.0.get_json(&format!("teams/{}", enc(slug))).await
    }
    pub async fn create(&self, data: Value) -> Result<Value> {
        self.0.post_json("teams", data).await
    }
    pub async fn update(&self, team_slug: &str, data: Value) -> Result<Value> {
        self.0
            .patch_json(&format!("teams/{}", enc(team_slug)), data)
            .await
    }
    pub async fn update_description(&self, team_slug: &str, description: Value) -> Result<Value> {
        self.0
            .patch_json(
                &format!("teams/{}", enc(team_slug)),
                json!({ "description": description }),
            )
            .await
    }
    pub async fn update_tagline(&self, team_slug: &str, tagline: Value) -> Result<Value> {
        self.0
            .patch_json(
                &format!("teams/{}", enc(team_slug)),
                json!({ "tagline": tagline }),
            )
            .await
    }
    pub async fn invite(&self, team_slug: &str, payload: Value) -> Result<Value> {
        self.0
            .post_json(&format!("teams/{}/invitations", enc(team_slug)), payload)
            .await
    }
    pub async fn invite_member(&self, team_slug: &str, email: &str, role: &str) -> Result<Value> {
        self.0
            .post_json(
                &format!("teams/{}/members/invite", enc(team_slug)),
                json!({ "email": email, "role": role }),
            )
            .await
    }
    pub async fn remove_member(&self, team_slug: &str, member_id: &str) -> Result<Value> {
        self.0
            .post_json(
                &format!("teams/{}/members/remove", enc(team_slug)),
                json!({ "member": member_id }),
            )
            .await
    }
    pub async fn update_member_role(
        &self,
        team_slug: &str,
        member_id: &str,
        role: &str,
    ) -> Result<Value> {
        self.0
            .post_json(
                &format!("teams/{}/members/role", enc(team_slug)),
                json!({ "member": member_id, "role": role }),
            )
            .await
    }
    pub async fn update_logo(&self, team_slug: &str, logo: Vec<String>) -> Result<Value> {
        self.0
            .post_json(
                &format!("teams/{}/logo", enc(team_slug)),
                json!({ "logo": logo }),
            )
            .await
    }
    pub async fn update_cover(&self, team_slug: &str, cover: Vec<String>) -> Result<Value> {
        self.0
            .post_json(
                &format!("teams/{}/cover", enc(team_slug)),
                json!({ "cover": cover }),
            )
            .await
    }
    pub async fn usage(&self, team_slug: &str) -> Result<Value> {
        self.0
            .get_json(&format!("teams/{}/usage", enc(team_slug)))
            .await
    }
    pub async fn feature_usage(&self, team_slug: &str, feature: &str) -> Result<Value> {
        self.0
            .get_json(&format!("teams/{}/usage/{}", enc(team_slug), enc(feature)))
            .await
    }
    pub async fn ai_costs(&self, team_slug: &str, page: Option<u32>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "teams/{}/usage/ai-costs?page={}",
                enc(team_slug),
                page.unwrap_or(1)
            ))
            .await
    }
    pub async fn topup_finalize(&self, tx: &str) -> Result<Value> {
        self.0
            .post_json("teams/finalize/topup", json!({ "tx": tx }))
            .await
    }
    pub async fn delete(&self, team_slug: &str) -> Result<Value> {
        self.0
            .delete_json(&format!("teams/{}", enc(team_slug)))
            .await
    }
    pub async fn list_members(&self, team_slug: &str) -> Result<Value> {
        self.0
            .get_json(&format!("teams/{}/members", enc(team_slug)))
            .await
    }
    pub async fn update_setting(&self, team_slug: &str, key: &str, value: Value) -> Result<Value> {
        self.0
            .put_json(
                &format!("teams/{}/settings/{}", enc(team_slug), enc(key)),
                json!({ "value": value }),
            )
            .await
    }
    pub async fn list_private(&self) -> Result<Value> {
        self.0.get_json("teams?me=true").await
    }
    pub async fn access_config(&self) -> Result<Value> {
        self.0.get_json("teams/access-config").await
    }
    pub async fn get_invite_by_token(&self, token: &str) -> Result<Value> {
        self.0
            .get_json(&format!("teams/invite/{}", enc(token)))
            .await
    }
    pub async fn accept_invite(&self, slug: &str) -> Result<Value> {
        self.0
            .post_json(&format!("teams/{}/members/accept", enc(slug)), json!({}))
            .await
    }
}

pub(crate) fn enc(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes())
        .collect::<String>()
        .replace("+", "%20")
}
