use crate::Result;
use crate::resources::Resource;
use crate::resources::teams::enc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffShift {
    pub id: String,
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub staff_name: Option<String>,
    #[serde(default)]
    pub place_id: Option<String>,
    #[serde(default)]
    pub place_name: Option<String>,
    #[serde(default)]
    pub open: bool,
    pub starts_at: String,
    pub ends_at: String,
    #[serde(default)]
    pub note: Option<String>,
    pub status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffTimeEntry {
    pub id: String,
    pub user_id: String,
    #[serde(default)]
    pub place_id: Option<String>,
    #[serde(default)]
    pub place_name: Option<String>,
    #[serde(rename = "type")]
    pub entry_type: String,
    pub occurred_at: String,
    #[serde(default)]
    pub client_uuid: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffAbsenceType {
    pub id: String,
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub requires_document: bool,
    pub active: bool,
    #[serde(default)]
    pub sort: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffAbsence {
    pub id: String,
    pub user_id: String,
    pub absence_type_id: String,
    pub starts_on: String,
    pub ends_on: String,
    pub status: String,
    #[serde(default)]
    pub start_half_day: bool,
    #[serde(default)]
    pub end_half_day: bool,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub manager_comment: Option<String>,
    #[serde(default)]
    pub document_url: Option<String>,
    #[serde(default)]
    pub has_document: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffLeaveBalance {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub absence_type_id: Option<String>,
    #[serde(default)]
    pub absence_type_slug: Option<String>,
    #[serde(default)]
    pub absence_type_name: Option<String>,
    pub year: i32,
    pub entitlement: f64,
    pub carryover: f64,
    pub used: f64,
    pub remaining: f64,
    #[serde(default)]
    pub carryover_expires_on: Option<String>,
    #[serde(default)]
    pub carryover_expired: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffTimeCorrection {
    pub id: String,
    pub user_id: String,
    #[serde(default)]
    pub entry_id: Option<String>,
    #[serde(default)]
    pub requested_type: Option<String>,
    #[serde(default)]
    pub requested_occurred_at: Option<String>,
    #[serde(default)]
    pub requested_place_id: Option<String>,
    #[serde(default)]
    pub requested_place_name: Option<String>,
    pub reason: String,
    pub status: String,
    #[serde(default)]
    pub manager_comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffSettings {
    #[serde(default)]
    pub annual_vacation_days: f64,
    #[serde(default)]
    pub workdays: Vec<u8>,
    #[serde(default)]
    pub holidays: Vec<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub rounding_minutes: i64,
    #[serde(default)]
    pub weekly_overtime_threshold_minutes: i64,
    #[serde(default)]
    pub carryover_expiry: Option<String>,
}

#[derive(Clone)]
pub struct StaffResource(pub Resource);

impl StaffResource {
    fn team(&self, path: &str, team: &str) -> String {
        format!("teams/{}/staff/{}", enc(team), path)
    }

    pub async fn me_today(&self, date: Option<&str>) -> Result<Value> {
        let path = match date {
            Some(d) => format!("staff/me/today?date={}", enc(d)),
            None => "staff/me/today".to_string(),
        };
        self.0.get_json(&path).await
    }
    pub async fn me_profile(&self) -> Result<Value> {
        self.0.get_json("staff/me/profile").await
    }
    pub async fn me_shifts(&self, from: Option<&str>, to: Option<&str>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "staff/me/shifts{}",
                query(&[("from", from), ("to", to)])
            ))
            .await
    }
    pub async fn me_timesheet(&self, from: Option<&str>, to: Option<&str>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "staff/me/timesheet{}",
                query(&[("from", from), ("to", to)])
            ))
            .await
    }
    pub async fn me_clock(&self, data: Value) -> Result<StaffTimeEntry> {
        let raw = self.0.post_json("staff/me/time-entries", data).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn me_request_correction(&self, data: Value) -> Result<StaffTimeCorrection> {
        let raw = self.0.post_json("staff/me/time-corrections", data).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn me_absences(&self, year: Option<i32>) -> Result<Vec<StaffAbsence>> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        let raw = self.0.get_json(&format!("staff/me/absences{q}")).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn me_request_absence(&self, data: Value) -> Result<StaffAbsence> {
        let raw = self.0.post_json("staff/me/absences", data).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn me_cancel_absence(&self, id: &str) -> Result<()> {
        self.0
            .delete_json(&format!("staff/me/absences/{}", enc(id)))
            .await?;
        Ok(())
    }
    pub async fn me_leave_balances(&self, year: Option<i32>) -> Result<Value> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        self.0
            .get_json(&format!("staff/me/leave-balances{q}"))
            .await
    }
    pub async fn me_upload_absence_document(&self, id: &str, file: Value) -> Result<Value> {
        let path = format!("staff/me/absences/{}/document", enc(id));
        let upload = crate::resources::extras::file_from_value(&file);
        self.0.client.post_multipart(&path, &[], upload).await
    }
    pub async fn me_absence_document(&self, id: &str) -> Result<Vec<u8>> {
        let path = format!("staff/me/absences/{}/document", enc(id));
        self.0.client.download_bytes(&path, &[]).await
    }
    pub async fn me_cancel_time_correction(&self, id: &str) -> Result<()> {
        self.0
            .delete_json(&format!("staff/me/time-corrections/{}", enc(id)))
            .await?;
        Ok(())
    }
    pub async fn me_open_shifts(&self, from: Option<&str>, to: Option<&str>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "staff/me/open-shifts{}",
                query(&[("from", from), ("to", to)])
            ))
            .await
    }
    pub async fn me_claim_open_shift(&self, id: &str) -> Result<Value> {
        self.0
            .post_json(
                &format!("staff/me/open-shifts/{}/claim", enc(id)),
                json!({}),
            )
            .await
    }
    pub async fn me_shift_swaps(&self, status: Option<&str>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "staff/me/shift-swaps{}",
                query(&[("status", status)])
            ))
            .await
    }
    pub async fn me_request_shift_swap(&self, data: Value) -> Result<Value> {
        self.0.post_json("staff/me/shift-swaps", data).await
    }
    pub async fn me_cancel_shift_swap(&self, id: &str) -> Result<()> {
        self.0
            .delete_json(&format!("staff/me/shift-swaps/{}", enc(id)))
            .await?;
        Ok(())
    }
    pub async fn me_absence_types(&self) -> Result<Vec<StaffAbsenceType>> {
        let raw = self.0.get_json("staff/me/absence-types").await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn list_shifts(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("shifts", team),
                query(&[("from", from), ("to", to), ("userId", user_id)])
            ))
            .await
    }
    pub async fn create_shifts_bulk(&self, team: &str, data: Value) -> Result<Value> {
        self.0
            .post_json(&self.team("shifts/bulk", team), data)
            .await
    }
    pub async fn list_shift_templates(&self, team: &str) -> Result<Value> {
        self.0.get_json(&self.team("shift-templates", team)).await
    }
    pub async fn create_shift_template(&self, team: &str, data: Value) -> Result<Value> {
        self.0
            .post_json(&self.team("shift-templates", team), data)
            .await
    }
    pub async fn update_shift_template(&self, team: &str, id: &str, data: Value) -> Result<Value> {
        self.0
            .patch_json(
                &self.team(&format!("shift-templates/{}", enc(id)), team),
                data,
            )
            .await
    }
    pub async fn delete_shift_template(&self, team: &str, id: &str) -> Result<()> {
        self.0
            .delete_json(&self.team(&format!("shift-templates/{}", enc(id)), team))
            .await?;
        Ok(())
    }
    pub async fn apply_shift_template(&self, team: &str, id: &str, data: Value) -> Result<Value> {
        self.0
            .post_json(
                &self.team(&format!("shift-templates/{}/apply", enc(id)), team),
                data,
            )
            .await
    }
    pub async fn list_shift_swaps(&self, team: &str, status: Option<&str>) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("shift-swaps", team),
                query(&[("status", status)])
            ))
            .await
    }
    pub async fn approve_shift_swap(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<Value> {
        let body = comment
            .map(|c| json!({ "comment": c }))
            .unwrap_or_else(|| json!({}));
        self.0
            .post_json(
                &self.team(&format!("shift-swaps/{}/approve", enc(id)), team),
                body,
            )
            .await
    }
    pub async fn reject_shift_swap(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<Value> {
        self.0
            .post_json(
                &self.team(&format!("shift-swaps/{}/reject", enc(id)), team),
                json!({ "comment": comment }),
            )
            .await
    }
    pub async fn create_shift(&self, team: &str, data: Value) -> Result<StaffShift> {
        let raw = self.0.post_json(&self.team("shifts", team), data).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn update_shift(&self, team: &str, id: &str, data: Value) -> Result<StaffShift> {
        let raw = self
            .0
            .patch_json(&self.team(&format!("shifts/{}", enc(id)), team), data)
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn delete_shift(&self, team: &str, id: &str) -> Result<()> {
        self.0
            .delete_json(&self.team(&format!("shifts/{}", enc(id)), team))
            .await?;
        Ok(())
    }
    pub async fn list_time_entries(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("time-entries", team),
                query(&[("from", from), ("to", to), ("userId", user_id)])
            ))
            .await
    }
    pub async fn update_time_entry(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffTimeEntry> {
        let raw = self
            .0
            .patch_json(&self.team(&format!("time-entries/{}", enc(id)), team), data)
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn delete_time_entry(&self, team: &str, id: &str) -> Result<()> {
        self.0
            .delete_json(&self.team(&format!("time-entries/{}", enc(id)), team))
            .await?;
        Ok(())
    }
    pub async fn timesheet(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("timesheets", team),
                query(&[("from", from), ("to", to), ("userId", user_id)])
            ))
            .await
    }
    pub async fn export_timesheet(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("timesheets/export", team),
                query(&[("from", from), ("to", to), ("userId", user_id)])
            ))
            .await
    }
    pub async fn list_absence_types(&self, team: &str) -> Result<Vec<StaffAbsenceType>> {
        let raw = self.0.get_json(&self.team("absence-types", team)).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn create_absence_type(&self, team: &str, data: Value) -> Result<StaffAbsenceType> {
        let raw = self
            .0
            .post_json(&self.team("absence-types", team), data)
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn update_absence_type(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffAbsenceType> {
        let raw = self
            .0
            .patch_json(
                &self.team(&format!("absence-types/{}", enc(id)), team),
                data,
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn delete_absence_type(&self, team: &str, id: &str) -> Result<()> {
        self.0
            .delete_json(&self.team(&format!("absence-types/{}", enc(id)), team))
            .await?;
        Ok(())
    }
    pub async fn list_absences(
        &self,
        team: &str,
        status: Option<&str>,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("absences", team),
                query(&[
                    ("status", status),
                    ("from", from),
                    ("to", to),
                    ("userId", user_id)
                ])
            ))
            .await
    }
    pub async fn approve_absence(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffAbsence> {
        let body = comment
            .map(|c| json!({ "comment": c }))
            .unwrap_or_else(|| json!({}));
        let raw = self
            .0
            .post_json(
                &self.team(&format!("absences/{}/approve", enc(id)), team),
                body,
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn reject_absence(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffAbsence> {
        let raw = self
            .0
            .post_json(
                &self.team(&format!("absences/{}/reject", enc(id)), team),
                json!({ "comment": comment }),
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn cancel_absence(&self, team: &str, id: &str) -> Result<StaffAbsence> {
        let raw = self
            .0
            .delete_json(&self.team(&format!("absences/{}", enc(id)), team))
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn list_time_corrections(
        &self,
        team: &str,
        status: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Value> {
        self.0
            .get_json(&format!(
                "{}{}",
                self.team("time-corrections", team),
                query(&[("status", status), ("userId", user_id)])
            ))
            .await
    }
    pub async fn approve_time_correction(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffTimeCorrection> {
        let body = comment
            .map(|c| json!({ "comment": c }))
            .unwrap_or_else(|| json!({}));
        let raw = self
            .0
            .post_json(
                &self.team(&format!("time-corrections/{}/approve", enc(id)), team),
                body,
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn reject_time_correction(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffTimeCorrection> {
        let raw = self
            .0
            .post_json(
                &self.team(&format!("time-corrections/{}/reject", enc(id)), team),
                json!({ "comment": comment }),
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn settings(&self, team: &str) -> Result<StaffSettings> {
        let raw = self.0.get_json(&self.team("settings", team)).await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn update_settings(&self, team: &str, data: Value) -> Result<StaffSettings> {
        let raw = self
            .0
            .patch_json(&self.team("settings", team), data)
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn list_leave_balances(
        &self,
        team: &str,
        year: Option<i32>,
    ) -> Result<Vec<StaffLeaveBalance>> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        let raw = self
            .0
            .get_json(&format!("{}{q}", self.team("leave-balances", team)))
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
    pub async fn update_leave_balance(
        &self,
        team: &str,
        member_id: &str,
        data: Value,
    ) -> Result<StaffLeaveBalance> {
        let raw = self
            .0
            .put_json(
                &self.team(&format!("members/{}/leave-balance", enc(member_id)), team),
                data,
            )
            .await?;
        Ok(serde_json::from_value(raw)?)
    }
}

fn query(params: &[(&str, Option<&str>)]) -> String {
    let parts: Vec<String> = params
        .iter()
        .filter_map(|(k, v)| v.map(|v| format!("{}={}", enc(k), enc(v))))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("?{}", parts.join("&"))
    }
}
