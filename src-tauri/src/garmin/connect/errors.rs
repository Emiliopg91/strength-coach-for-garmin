use thiserror::Error;

use crate::garmin::connect::client::GarminError;

#[derive(Error, Debug)]
pub enum ConnectError {
    #[error("Error on OAuth2 login: {0}")]
    Login(#[source] GarminError),
    #[error("Login required")]
    LoginRequired(),
    #[error("Login Cancelled by user")]
    LoginCancelledByUser(),
    #[error("OAuth error: {0}")]
    OAuthRefresh(#[source] GarminError),
    #[error("Keyring error: {0}")]
    Keyring(#[from] keyring::Error),
    #[error("Token serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid timestamp: {0}")]
    InvalidTimestamp(u32),
    #[error("Error fetching activities: {0}")]
    FetchActivities(#[source] GarminError),
    #[error("Error fetching weight: {0}")]
    FetchWeight(#[source] GarminError),
    #[error("Error fetching the daily health metrics: {0}")]
    FetchHealth(#[source] GarminError),
    #[error("Error fetching the daily nutrition: {0}")]
    FetchNutrition(#[source] GarminError),
    #[error("Error with the food of Connect: {0}")]
    Foods(#[source] GarminError),
    #[error("Error fetching the user settings: {0}")]
    FetchUserSettings(#[source] GarminError),
    #[error("Error downloading activity '{0}': {1}")]
    DownloadActivity(u64, #[source] GarminError),
    #[error("Error unzipping activity '{0}': {1}")]
    UnzipActivity(u64, #[source] zip::result::ZipError),
    #[error("Error extracting activity '{0}': {1}")]
    ExtractActivity(u64, #[source] std::io::Error),
    #[error("Error joining extraction task for activity '{0}': {1}")]
    ExtractTask(u64, #[source] tokio::task::JoinError),
    #[error("Error fetching devices: {0}")]
    FetchDevices(#[source] GarminError),
    #[error("Error fetching workouts: {0}")]
    FetchWorkouts(#[source] GarminError),
    #[error("Error creating workout: {0}")]
    CreateWorkout(#[source] GarminError),
    #[error("Error updating workout '{0}': {1}")]
    UpdateWorkout(u64, #[source] GarminError),
    #[error("Error deleting workout '{0}': {1}")]
    DeleteWorkout(u64, #[source] GarminError),
    #[error("Error fetching activity '{0}': {1}")]
    FetchActivity(u64, #[source] GarminError),
    #[error("Error updating activity '{0}': {1}")]
    UpdateActivity(u64, #[source] GarminError),
    #[error("Error uploading activity '{0}': {1}")]
    UploadActivity(String, #[source] GarminError),
    #[error("Error deleting activity '{0}': {1}")]
    DeleteActivity(u64, #[source] GarminError),
    #[error("Error fetching exercise sets of activity '{0}': {1}")]
    FetchExerciseSets(u64, #[source] GarminError),
    #[error("Error updating exercise sets of activity '{0}': {1}")]
    UpdateExerciseSets(u64, #[source] GarminError),
    #[error("Error sending workout '{0}' to device '{1}': {2}")]
    SendWorkout(u64, u64, #[source] GarminError),
    #[error("Error scheduling workout '{0}' on {1}: {2}")]
    ScheduleWorkout(u64, chrono::NaiveDate, #[source] GarminError),
    #[error("Error fetching workout schedules: {0}")]
    FetchWorkoutSchedules(#[source] GarminError),
    #[error("Error deleting workout schedule '{0}': {1}")]
    DeleteWorkoutSchedule(u64, #[source] GarminError),
}

pub type Result<T> = std::result::Result<T, ConnectError>;
