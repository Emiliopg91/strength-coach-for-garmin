//! Authenticated Garmin Connect API client (OAuth2 bearer tokens).

use std::sync::Arc;

use bytes::Bytes;
use chrono::NaiveDate;
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use reqwest::multipart::{Form, Part};
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::{Serialize, de::DeserializeOwned};

use super::connectivity::Connectivity;
use super::error::{GarminError, Result};
use super::http::{self, Response};
use super::models::{
    ActivityDescriptionUpdate, ActivityDetails, ActivityEffortUpdate, ActivitySummary,
    DeviceSummary, ExerciseSets, UploadResponse, UserSettings, WorkoutSchedule,
    WorkoutScheduleExport, WorkoutScheduleRequest,
};
use super::tokens::OAuth2Token;

/// User agent for Connect API requests
const API_USER_AGENT: &str = "GCM-iOS-5.7.2.1";

#[derive(Clone)]
pub struct GarminClient {
    base_url: String,
    /// `Authorization` header of the token the client was created with
    authorization: String,
    connectivity: Arc<Connectivity>,
}

/// Base URL of the API of the given Garmin domain (`garmin.com` or `garmin.cn`).
pub fn api_base_url(domain: &str) -> String {
    format!("https://connectapi.{domain}")
}

/// Path of the schedule of the workout `workout_id` (to create) or the schedule `schedule_id` (to
/// read or delete). The schedule service keys both by the same segment.
pub fn workout_schedule_path(id: u64) -> String {
    format!("/workout-service/schedule/{}", id)
}

fn exercise_sets_path(id: u64) -> String {
    format!("/activity-service/activity/{}/exerciseSets", id)
}

impl GarminClient {
    /// Create an API client for the given Garmin domain (`garmin.com` or `garmin.cn`) that
    /// authenticates its requests with `token` and fails them at once while `connectivity` says
    /// Connect is unreachable.
    pub fn new(domain: &str, token: &OAuth2Token, connectivity: Arc<Connectivity>) -> Self {
        Self {
            base_url: api_base_url(domain),
            authorization: token.authorization_header(),
            connectivity,
        }
    }

    /// List activities, most recent first.
    pub async fn list_activities(&self, limit: u32, start: u32) -> Result<Vec<ActivitySummary>> {
        let path = format!(
            "/activitylist-service/activities/search/activities?limit={}&start={}",
            limit, start
        );
        self.get_json(&path).await
    }

    /// List the activities started from `from` to `to` (both included, in Connect's local days),
    /// most recent first.
    pub async fn search_activities(
        &self,
        from: NaiveDate,
        to: NaiveDate,
        limit: u32,
        start: u32,
    ) -> Result<Vec<ActivitySummary>> {
        let path = format!(
            "/activitylist-service/activities/search/activities?startDate={}&endDate={}&limit={}&start={}",
            from, to, limit, start
        );
        self.get_json(&path).await
    }

    pub async fn get_activity(&self, id: u64) -> Result<ActivityDetails> {
        self.get_json(&format!("/activity-service/activity/{}", id))
            .await
    }

    /// Replace the description (notes) of activity `id`, leaving the rest of it untouched.
    pub async fn update_activity_description(&self, id: u64, description: &str) -> Result<()> {
        let body = ActivityDescriptionUpdate {
            activity_id: id,
            description,
        };
        self.put_json(&format!("/activity-service/activity/{}", id), &body)
            .await
    }

    /// Update the perceived effort and feeling of the activity `effort.activity_id`.
    pub async fn update_activity_effort(&self, effort: &ActivityEffortUpdate) -> Result<()> {
        self.put_json(
            &format!("/activity-service/activity/{}", effort.activity_id),
            effort,
        )
        .await
    }

    /// Delete the activity `id`.
    pub async fn delete_activity(&self, id: u64) -> Result<()> {
        self.delete(&format!("/activity-service/activity/{}", id))
            .await
    }

    /// Upload the activity file `data` as `file_name`, which must end in `.fit`. A file Connect
    /// already has is rejected as a conflict, whose body still names the activity it duplicates.
    pub async fn upload_activity(&self, file_name: &str, data: &Bytes) -> Result<UploadResponse> {
        const PATH: &str = "/upload-service/upload";
        let build = |r: RequestBuilder| {
            let part = Part::bytes(data.to_vec()).file_name(file_name.to_string());
            r.multipart(Form::new().part("file", part))
        };
        match self.send(Method::POST, PATH, build).await {
            Ok(response) => Self::parse_json(PATH, &response),
            Err(GarminError::Api {
                status: 409,
                message,
            }) => serde_json::from_str(&message).map_err(|_| GarminError::Api {
                status: 409,
                message,
            }),
            Err(e) => Err(e),
        }
    }

    /// Get the sets of the strength activity `id`.
    pub async fn get_exercise_sets(&self, id: u64) -> Result<ExerciseSets> {
        self.get_json(&exercise_sets_path(id)).await
    }

    /// Replace every set of the strength activity `sets.activity_id` with `sets`.
    pub async fn update_exercise_sets(&self, sets: &ExerciseSets) -> Result<()> {
        self.put_json(&exercise_sets_path(sets.activity_id), sets)
            .await
    }

    /// Settings of the user, their personal data among them.
    pub async fn get_user_settings(&self) -> Result<UserSettings> {
        self.get_json("/userprofile-service/userprofile/user-settings")
            .await
    }

    /// List every device registered to the account.
    pub async fn list_devices(&self) -> Result<Vec<DeviceSummary>> {
        self.get_json("/device-service/deviceregistration/devices")
            .await
    }

    /// Delete the workout `id`.
    pub async fn delete_workout(&self, id: u64) -> Result<()> {
        self.delete(&format!("/workout-service/workout/{}", id))
            .await
    }

    /// Schedule the workout `workout_id` on `date`.
    pub async fn schedule_workout(
        &self,
        workout_id: u64,
        date: NaiveDate,
    ) -> Result<WorkoutSchedule> {
        let body = WorkoutScheduleRequest { date };
        self.post_json(&workout_schedule_path(workout_id), &body)
            .await
    }

    /// List the workouts scheduled from `start` on, within the window Connect picks (a month).
    pub async fn list_workout_schedules(&self, start: NaiveDate) -> Result<WorkoutScheduleExport> {
        let path = format!(
            "/workout-service/schedule/export/JSON?startDate={}",
            start.format("%Y-%m-%d")
        );
        self.get_json(&path).await
    }

    /// Delete the workout schedule `schedule_id`, leaving the workout itself untouched.
    pub async fn delete_workout_schedule(&self, schedule_id: u64) -> Result<()> {
        self.delete(&workout_schedule_path(schedule_id)).await
    }

    /// Make an authenticated GET request and deserialize the JSON response
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self.send(Method::GET, path, |r| r).await?;
        Self::parse_json(path, &response)
    }

    /// Like [`Self::get_json`], but the default of `T` when Connect answers with no body, as it
    /// does with 204 No Content for a range without data
    pub async fn get_json_or_default<T: DeserializeOwned + Default>(
        &self,
        path: &str,
    ) -> Result<T> {
        let response = self.send(Method::GET, path, |r| r).await?;
        if response.body.is_empty() {
            return Ok(T::default());
        }
        Self::parse_json(path, &response)
    }

    /// Make an authenticated POST request with a JSON body and deserialize the JSON response
    pub async fn post_json<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let response = self.send(Method::POST, path, |r| r.json(body)).await?;
        Self::parse_json(path, &response)
    }

    /// Make an authenticated PUT request with a JSON body, discarding the response body
    pub async fn put_json<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<()> {
        self.send(Method::PUT, path, |r| r.json(body)).await?;
        Ok(())
    }

    /// Make an authenticated DELETE request, discarding the response body
    pub async fn delete(&self, path: &str) -> Result<()> {
        self.send(Method::DELETE, path, |r| r).await?;
        Ok(())
    }

    /// Make an authenticated request that changes something, with a JSON body, and return what it
    /// answers, `None` if it isn't a `T`: the change is made anyway, so it's no error
    pub async fn change_json<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<Option<T>> {
        let response = self.send(method, path, |r| r.json(body)).await?;
        Ok(serde_json::from_slice(&response.body).ok())
    }

    /// Make an authenticated GET request and return raw bytes (for file downloads)
    pub async fn download(&self, path: &str) -> Result<Bytes> {
        let response = self.send(Method::GET, path, |r| r).await?;
        Ok(response.body)
    }

    fn parse_json<T: DeserializeOwned>(path: &str, response: &Response) -> Result<T> {
        serde_json::from_slice(&response.body).map_err(|e| {
            GarminError::invalid_response(format!(
                "Failed to parse JSON response from {} (status {}): {}; body preview: {}",
                path,
                response.status,
                e,
                response_preview(&response.text())
            ))
        })
    }

    /// Send an authenticated request to `path`, after `build` adds the body (if any)
    async fn send(
        &self,
        method: Method,
        path: &str,
        build: impl FnOnce(RequestBuilder) -> RequestBuilder,
    ) -> Result<Response> {
        self.connectivity
            .run(self.send_request(method, path, build))
            .await
    }

    async fn send_request(
        &self,
        method: Method,
        path: &str,
        build: impl FnOnce(RequestBuilder) -> RequestBuilder,
    ) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        let request = http::client()
            .request(method, &url)
            .header(USER_AGENT, API_USER_AGENT)
            .header(AUTHORIZATION, &self.authorization);
        let response = http::send(build(request)).await?;

        match response.status {
            StatusCode::OK
            | StatusCode::CREATED
            | StatusCode::ACCEPTED
            | StatusCode::NO_CONTENT => Ok(response),
            StatusCode::UNAUTHORIZED => Err(GarminError::NotAuthenticated),
            StatusCode::TOO_MANY_REQUESTS => Err(GarminError::RateLimited),
            StatusCode::NOT_FOUND => Err(GarminError::NotFound(url)),
            status => Err(GarminError::Api {
                status: status.as_u16(),
                message: response.text(),
            }),
        }
    }
}

fn response_preview(text: &str) -> String {
    const MAX_PREVIEW_CHARS: usize = 160;
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let preview = compact.chars().take(MAX_PREVIEW_CHARS).collect::<String>();
    if compact.chars().count() > MAX_PREVIEW_CHARS {
        format!("{}...", preview)
    } else if preview.is_empty() {
        "<empty>".to_string()
    } else {
        preview
    }
}
