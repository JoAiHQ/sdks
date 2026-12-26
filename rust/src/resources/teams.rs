use crate::Result;
use crate::resources::{Resource, unwrap_data};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::HashMap;

pub use crate::types::{
    AiCostsResponse, PlaceProfile, TeamAccessCatalog, TeamAccessConfig, TeamFeatureAccess,
    TeamFeatureUsage, TeamInviteInfo, TeamMember, TeamPrivate, TeamUsage,
};

/// Authenticated team payloads mirror the API's `TeamPrivateResource`.
pub type Team = TeamPrivate;
/// A team's primary place profile.
pub type TeamPlace = PlaceProfile;
/// Resolved team feature access map.
pub type TeamAccess = TeamFeatureAccess;

impl TeamPrivate {
    /// Mirrors PWA `isNativeAppAccessible`: absent access data or key means allowed.
    pub fn can_access_native_app(&self, app: &str) -> bool {
        self.access
            .as_ref()
            .and_then(|access| access.native_apps.as_ref())
            .and_then(|apps| apps.as_map().get(app).copied())
            .unwrap_or(true)
    }

    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .any(|granted| granted == permission)
    }
}

impl crate::types::TeamFeatureAccessNativeApps {
    /// Returns only explicitly returned native-app flags keyed by API app name.
    pub fn as_map(&self) -> HashMap<String, bool> {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_object().cloned())
            .map(|map| {
                map.into_iter()
                    .filter_map(|(key, value)| value.as_bool().map(|enabled| (key, enabled)))
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn typed<T: DeserializeOwned + Default>(raw: Value) -> Result<T> {
    let value = unwrap_data(raw);
    if value.is_null() {
        return Ok(T::default());
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Clone)]
pub struct TeamsResource(pub Resource);

impl TeamsResource {
    pub async fn list(&self) -> Result<Vec<Team>> {
        typed(self.0.get_json("teams").await?)
    }
    pub async fn get(&self, slug: &str) -> Result<Team> {
        typed(self.0.get_json(&format!("teams/{}", enc(slug))).await?)
    }
    pub async fn create(&self, data: Value) -> Result<Team> {
        typed(self.0.post_json("teams", data).await?)
    }
    pub async fn update(&self, team_slug: &str, data: Value) -> Result<Team> {
        typed(
            self.0
                .patch_json(&format!("teams/{}", enc(team_slug)), data)
                .await?,
        )
    }
    pub async fn update_description(&self, team_slug: &str, description: Value) -> Result<Team> {
        typed(
            self.0
                .patch_json(
                    &format!("teams/{}", enc(team_slug)),
                    json!({ "description": description }),
                )
                .await?,
        )
    }
    pub async fn update_tagline(&self, team_slug: &str, tagline: Value) -> Result<Team> {
        typed(
            self.0
                .patch_json(
                    &format!("teams/{}", enc(team_slug)),
                    json!({ "tagline": tagline }),
                )
                .await?,
        )
    }
    pub async fn invite(&self, team_slug: &str, payload: Value) -> Result<()> {
        self.0
            .post_json(&format!("teams/{}/invitations", enc(team_slug)), payload)
            .await?;
        Ok(())
    }
    pub async fn invite_member(&self, team_slug: &str, email: &str, role: &str) -> Result<()> {
        self.0
            .post_json(
                &format!("teams/{}/members/invite", enc(team_slug)),
                json!({ "email": email, "role": role }),
            )
            .await?;
        Ok(())
    }
    pub async fn remove_member(&self, team_slug: &str, member_id: &str) -> Result<()> {
        self.0
            .post_json(
                &format!("teams/{}/members/remove", enc(team_slug)),
                json!({ "member": member_id }),
            )
            .await?;
        Ok(())
    }
    pub async fn update_member_role(
        &self,
        team_slug: &str,
        member_id: &str,
        role: &str,
    ) -> Result<()> {
        self.0
            .post_json(
                &format!("teams/{}/members/role", enc(team_slug)),
                json!({ "member": member_id, "role": role }),
            )
            .await?;
        Ok(())
    }
    pub async fn update_logo(&self, team_slug: &str, logo: Vec<String>) -> Result<Team> {
        typed(
            self.0
                .post_json(
                    &format!("teams/{}/logo", enc(team_slug)),
                    json!({ "logo": logo }),
                )
                .await?,
        )
    }
    pub async fn update_cover(&self, team_slug: &str, cover: Vec<String>) -> Result<Team> {
        typed(
            self.0
                .post_json(
                    &format!("teams/{}/cover", enc(team_slug)),
                    json!({ "cover": cover }),
                )
                .await?,
        )
    }
    pub async fn usage(&self, team_slug: &str) -> Result<TeamUsage> {
        typed(
            self.0
                .get_json(&format!("teams/{}/usage", enc(team_slug)))
                .await?,
        )
    }
    pub async fn feature_usage(&self, team_slug: &str, feature: &str) -> Result<TeamFeatureUsage> {
        typed(
            self.0
                .get_json(&format!("teams/{}/usage/{}", enc(team_slug), enc(feature)))
                .await?,
        )
    }
    pub async fn ai_costs(&self, team_slug: &str, page: Option<u32>) -> Result<AiCostsResponse> {
        typed(
            self.0
                .get_json(&format!(
                    "teams/{}/usage/ai-costs?page={}",
                    enc(team_slug),
                    page.unwrap_or(1)
                ))
                .await?,
        )
    }
    pub async fn topup_finalize(&self, tx: &str) -> Result<()> {
        self.0
            .post_json("teams/finalize/topup", json!({ "tx": tx }))
            .await?;
        Ok(())
    }
    pub async fn delete(&self, team_slug: &str) -> Result<()> {
        self.0
            .delete_json(&format!("teams/{}", enc(team_slug)))
            .await?;
        Ok(())
    }
    pub async fn list_members(&self, team_slug: &str) -> Result<Vec<TeamMember>> {
        typed(
            self.0
                .get_json(&format!("teams/{}/members", enc(team_slug)))
                .await?,
        )
    }
    pub async fn update_setting(&self, team_slug: &str, key: &str, value: Value) -> Result<Team> {
        typed(
            self.0
                .put_json(
                    &format!("teams/{}/settings/{}", enc(team_slug), enc(key)),
                    json!({ "value": value }),
                )
                .await?,
        )
    }
    pub async fn list_private(&self) -> Result<Vec<Team>> {
        typed(self.0.get_json("teams?me=true").await?)
    }
    pub async fn access_config(&self) -> Result<TeamAccessConfig> {
        typed(self.0.get_json("teams/access-config").await?)
    }
    pub async fn get_invite_by_token(&self, token: &str) -> Result<TeamInviteInfo> {
        typed(
            self.0
                .get_json(&format!("teams/invite/{}", enc(token)))
                .await?,
        )
    }
    pub async fn accept_invite(&self, slug: &str) -> Result<()> {
        self.0
            .post_json(&format!("teams/{}/members/accept", enc(slug)), json!({}))
            .await?;
        Ok(())
    }
}

pub(crate) fn enc(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes())
        .collect::<String>()
        .replace("+", "%20")
}
