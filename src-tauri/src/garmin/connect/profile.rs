use tauri_plugin_log::log::info;

use super::{ConnectClient, log_error, with_retry};
use crate::{
    dao::user::{Gender, parse_birth_date},
    dto::user::UserData,
    garmin::connect::{
        client::UserSettingsData,
        errors::{ConnectError, Result},
    },
};

impl ConnectClient {
    /// What the profile of the user tells: gender, height and birth date, each `None` if not given.
    pub async fn user_data(&self) -> Result<UserData> {
        info!("Getting the user data...");
        let client = self.api_client().await?;
        let settings = with_retry(|| client.get_user_settings())
            .await
            .map_err(|e| {
                log_error(
                    "Error fetching the user settings",
                    ConnectError::FetchUserSettings(e),
                )
            })?;
        Ok(settings.user_data.into())
    }
}

impl From<UserSettingsData> for UserData {
    fn from(data: UserSettingsData) -> Self {
        Self {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: match data.gender.as_deref() {
                Some("MALE") => Some(Gender::Male),
                Some("FEMALE") => Some(Gender::Female),
                _ => None,
            },
            height: data
                .height
                .map(|cm| cm.round())
                .filter(|cm| *cm > 0.0 && *cm <= f64::from(u16::MAX))
                .map(|cm| cm as u16),
            birth_date: data
                .birth_date
                .and_then(|date| parse_birth_date(&date).ok().flatten()),
        }
    }
}
