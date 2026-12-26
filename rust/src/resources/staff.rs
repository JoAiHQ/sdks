use crate::Result;
use crate::resources::teams::enc;
use crate::resources::{Resource, unwrap_data};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use crate::types::{
    StaffAbsence, StaffAbsenceStatus, StaffAbsenceType, StaffCorrectionStatus, StaffLeaveBalance,
    StaffMeLeaveBalances, StaffMeProfile, StaffSettings, StaffShift, StaffShiftBulkResult,
    StaffShiftStatus, StaffShiftSwap, StaffShiftSwapStatus, StaffShiftTemplate,
    StaffTimeCorrection, StaffTimeEntry, StaffTimeEntryType, StaffTimesheet, StaffToday,
};
pub type StaffLeaveBalances = StaffMeLeaveBalances;

fn typed<T: DeserializeOwned + Default>(raw: Value) -> Result<T> {
    let value = unwrap_data(raw);
    if value.is_null() {
        return Ok(T::default());
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Clone)]
pub struct StaffResource(pub Resource);

impl StaffResource {
    fn team(&self, path: &str, team: &str) -> String {
        format!("teams/{}/staff/{}", enc(team), path)
    }

    pub async fn me_today(&self, date: Option<&str>) -> Result<StaffToday> {
        let path = match date {
            Some(d) => format!("staff/me/today?date={}", enc(d)),
            None => "staff/me/today".to_string(),
        };
        typed(self.0.get_json(&path).await?)
    }
    pub async fn me_profile(&self) -> Result<StaffMeProfile> {
        typed(self.0.get_json("staff/me/profile").await?)
    }
    pub async fn me_shifts(&self, from: Option<&str>, to: Option<&str>) -> Result<Vec<StaffShift>> {
        typed(
            self.0
                .get_json(&format!(
                    "staff/me/shifts{}",
                    query(&[("from", from), ("to", to)])
                ))
                .await?,
        )
    }
    pub async fn me_timesheet(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<StaffTimesheet> {
        typed(
            self.0
                .get_json(&format!(
                    "staff/me/timesheet{}",
                    query(&[("from", from), ("to", to)])
                ))
                .await?,
        )
    }
    pub async fn me_clock(&self, data: Value) -> Result<StaffTimeEntry> {
        typed(self.0.post_json("staff/me/time-entries", data).await?)
    }
    pub async fn me_request_correction(&self, data: Value) -> Result<StaffTimeCorrection> {
        typed(self.0.post_json("staff/me/time-corrections", data).await?)
    }
    pub async fn me_absences(&self, year: Option<i32>) -> Result<Vec<StaffAbsence>> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        typed(self.0.get_json(&format!("staff/me/absences{q}")).await?)
    }
    pub async fn me_request_absence(&self, data: Value) -> Result<StaffAbsence> {
        typed(self.0.post_json("staff/me/absences", data).await?)
    }
    pub async fn me_cancel_absence(&self, id: &str) -> Result<()> {
        self.0
            .delete_json(&format!("staff/me/absences/{}", enc(id)))
            .await?;
        Ok(())
    }
    pub async fn me_leave_balances(&self, year: Option<i32>) -> Result<StaffMeLeaveBalances> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        typed(
            self.0
                .get_json(&format!("staff/me/leave-balances{q}"))
                .await?,
        )
    }
    pub async fn me_upload_absence_document(&self, id: &str, file: Value) -> Result<StaffAbsence> {
        let path = format!("staff/me/absences/{}/document", enc(id));
        let upload = crate::resources::extras::file_from_value(&file);
        typed(self.0.client.post_multipart(&path, &[], upload).await?)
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
    pub async fn me_open_shifts(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<StaffShift>> {
        typed(
            self.0
                .get_json(&format!(
                    "staff/me/open-shifts{}",
                    query(&[("from", from), ("to", to)])
                ))
                .await?,
        )
    }
    pub async fn me_claim_open_shift(&self, id: &str) -> Result<StaffShift> {
        typed(
            self.0
                .post_json(
                    &format!("staff/me/open-shifts/{}/claim", enc(id)),
                    json!({}),
                )
                .await?,
        )
    }
    pub async fn me_shift_swaps(&self, status: Option<&str>) -> Result<Vec<StaffShiftSwap>> {
        typed(
            self.0
                .get_json(&format!(
                    "staff/me/shift-swaps{}",
                    query(&[("status", status)])
                ))
                .await?,
        )
    }
    pub async fn me_request_shift_swap(&self, data: Value) -> Result<StaffShiftSwap> {
        typed(self.0.post_json("staff/me/shift-swaps", data).await?)
    }
    pub async fn me_cancel_shift_swap(&self, id: &str) -> Result<()> {
        self.0
            .delete_json(&format!("staff/me/shift-swaps/{}", enc(id)))
            .await?;
        Ok(())
    }
    pub async fn me_absence_types(&self) -> Result<Vec<StaffAbsenceType>> {
        typed(self.0.get_json("staff/me/absence-types").await?)
    }
    pub async fn list_shifts(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Vec<StaffShift>> {
        typed(
            self.0
                .get_json(&format!(
                    "{}{}",
                    self.team("shifts", team),
                    query(&[("from", from), ("to", to), ("userId", user_id)])
                ))
                .await?,
        )
    }
    pub async fn create_shifts_bulk(
        &self,
        team: &str,
        data: Value,
    ) -> Result<StaffShiftBulkResult> {
        typed(
            self.0
                .post_json(&self.team("shifts/bulk", team), data)
                .await?,
        )
    }
    pub async fn list_shift_templates(&self, team: &str) -> Result<Vec<StaffShiftTemplate>> {
        typed(self.0.get_json(&self.team("shift-templates", team)).await?)
    }
    pub async fn create_shift_template(
        &self,
        team: &str,
        data: Value,
    ) -> Result<StaffShiftTemplate> {
        typed(
            self.0
                .post_json(&self.team("shift-templates", team), data)
                .await?,
        )
    }
    pub async fn update_shift_template(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffShiftTemplate> {
        typed(
            self.0
                .patch_json(
                    &self.team(&format!("shift-templates/{}", enc(id)), team),
                    data,
                )
                .await?,
        )
    }
    pub async fn delete_shift_template(&self, team: &str, id: &str) -> Result<()> {
        self.0
            .delete_json(&self.team(&format!("shift-templates/{}", enc(id)), team))
            .await?;
        Ok(())
    }
    pub async fn apply_shift_template(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffShiftBulkResult> {
        typed(
            self.0
                .post_json(
                    &self.team(&format!("shift-templates/{}/apply", enc(id)), team),
                    data,
                )
                .await?,
        )
    }
    pub async fn list_shift_swaps(
        &self,
        team: &str,
        status: Option<&str>,
    ) -> Result<Vec<StaffShiftSwap>> {
        typed(
            self.0
                .get_json(&format!(
                    "{}{}",
                    self.team("shift-swaps", team),
                    query(&[("status", status)])
                ))
                .await?,
        )
    }
    pub async fn approve_shift_swap(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffShiftSwap> {
        let body = comment
            .map(|c| json!({ "comment": c }))
            .unwrap_or_else(|| json!({}));
        typed(
            self.0
                .post_json(
                    &self.team(&format!("shift-swaps/{}/approve", enc(id)), team),
                    body,
                )
                .await?,
        )
    }
    pub async fn reject_shift_swap(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffShiftSwap> {
        typed(
            self.0
                .post_json(
                    &self.team(&format!("shift-swaps/{}/reject", enc(id)), team),
                    json!({ "comment": comment }),
                )
                .await?,
        )
    }
    pub async fn create_shift(&self, team: &str, data: Value) -> Result<StaffShift> {
        typed(self.0.post_json(&self.team("shifts", team), data).await?)
    }
    pub async fn update_shift(&self, team: &str, id: &str, data: Value) -> Result<StaffShift> {
        typed(
            self.0
                .patch_json(&self.team(&format!("shifts/{}", enc(id)), team), data)
                .await?,
        )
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
    ) -> Result<Vec<StaffTimeEntry>> {
        typed(
            self.0
                .get_json(&format!(
                    "{}{}",
                    self.team("time-entries", team),
                    query(&[("from", from), ("to", to), ("userId", user_id)])
                ))
                .await?,
        )
    }
    pub async fn update_time_entry(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffTimeEntry> {
        typed(
            self.0
                .patch_json(&self.team(&format!("time-entries/{}", enc(id)), team), data)
                .await?,
        )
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
    ) -> Result<StaffTimesheet> {
        typed(
            self.0
                .get_json(&format!(
                    "{}{}",
                    self.team("timesheets", team),
                    query(&[("from", from), ("to", to), ("userId", user_id)])
                ))
                .await?,
        )
    }
    pub async fn export_timesheet(
        &self,
        team: &str,
        from: Option<&str>,
        to: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Vec<u8>> {
        let path = format!(
            "{}{}",
            self.team("timesheets/export", team),
            query(&[("from", from), ("to", to), ("userId", user_id)])
        );
        self.0.client.download_bytes(&path, &[]).await
    }
    pub async fn list_absence_types(&self, team: &str) -> Result<Vec<StaffAbsenceType>> {
        typed(self.0.get_json(&self.team("absence-types", team)).await?)
    }
    pub async fn create_absence_type(&self, team: &str, data: Value) -> Result<StaffAbsenceType> {
        typed(
            self.0
                .post_json(&self.team("absence-types", team), data)
                .await?,
        )
    }
    pub async fn update_absence_type(
        &self,
        team: &str,
        id: &str,
        data: Value,
    ) -> Result<StaffAbsenceType> {
        typed(
            self.0
                .patch_json(
                    &self.team(&format!("absence-types/{}", enc(id)), team),
                    data,
                )
                .await?,
        )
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
    ) -> Result<Vec<StaffAbsence>> {
        typed(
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
                .await?,
        )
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
        typed(
            self.0
                .post_json(
                    &self.team(&format!("absences/{}/approve", enc(id)), team),
                    body,
                )
                .await?,
        )
    }
    pub async fn reject_absence(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffAbsence> {
        typed(
            self.0
                .post_json(
                    &self.team(&format!("absences/{}/reject", enc(id)), team),
                    json!({ "comment": comment }),
                )
                .await?,
        )
    }
    pub async fn cancel_absence(&self, team: &str, id: &str) -> Result<StaffAbsence> {
        typed(
            self.0
                .delete_json(&self.team(&format!("absences/{}", enc(id)), team))
                .await?,
        )
    }
    pub async fn list_time_corrections(
        &self,
        team: &str,
        status: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<Vec<StaffTimeCorrection>> {
        typed(
            self.0
                .get_json(&format!(
                    "{}{}",
                    self.team("time-corrections", team),
                    query(&[("status", status), ("userId", user_id)])
                ))
                .await?,
        )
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
        typed(
            self.0
                .post_json(
                    &self.team(&format!("time-corrections/{}/approve", enc(id)), team),
                    body,
                )
                .await?,
        )
    }
    pub async fn reject_time_correction(
        &self,
        team: &str,
        id: &str,
        comment: Option<&str>,
    ) -> Result<StaffTimeCorrection> {
        typed(
            self.0
                .post_json(
                    &self.team(&format!("time-corrections/{}/reject", enc(id)), team),
                    json!({ "comment": comment }),
                )
                .await?,
        )
    }
    pub async fn settings(&self, team: &str) -> Result<StaffSettings> {
        typed(self.0.get_json(&self.team("settings", team)).await?)
    }
    pub async fn update_settings(&self, team: &str, data: Value) -> Result<StaffSettings> {
        typed(
            self.0
                .patch_json(&self.team("settings", team), data)
                .await?,
        )
    }
    pub async fn list_leave_balances(
        &self,
        team: &str,
        year: Option<i32>,
    ) -> Result<Vec<StaffLeaveBalance>> {
        let q = year.map(|y| format!("?year={y}")).unwrap_or_default();
        typed(
            self.0
                .get_json(&format!("{}{q}", self.team("leave-balances", team)))
                .await?,
        )
    }
    pub async fn update_leave_balance(
        &self,
        team: &str,
        member_id: &str,
        data: Value,
    ) -> Result<StaffLeaveBalance> {
        typed(
            self.0
                .put_json(
                    &self.team(&format!("members/{}/leave-balance", enc(member_id)), team),
                    data,
                )
                .await?,
        )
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
