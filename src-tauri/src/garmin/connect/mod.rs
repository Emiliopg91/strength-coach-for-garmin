#[allow(dead_code, unused_imports)]
pub mod client;
pub mod errors;

pub mod activities;
pub(crate) mod credentials;
pub mod custom_foods;
pub mod custom_meals;
pub mod foods;
pub mod health;
pub mod nutrition;
mod profile;
pub mod recipes;
mod session;
mod weight;
pub mod workouts;

use std::{
    sync::{Arc, RwLock},
    time::Duration,
};

use chrono::NaiveDate;
use tauri_plugin_log::log::{error, warn};

pub use activities::{ActivityEffort, ConnectActivityEdits};
pub use session::ConnectPrompter;

use crate::garmin::connect::{
    client::{
        Connectivity, GLOBAL_DOMAIN, GarminClient, GarminError, NutritionLog, OAuth1Token,
        OAuth2Token, api_base_url,
    },
    errors::{ConnectError, Result},
};
use crate::utils::isolation::is_isolated;

const DOWNLOAD_CONCURRENCY: usize = 6;
const RETRY_ATTEMPTS: u32 = 4;
const RETRY_BASE_DELAY: Duration = Duration::from_secs(2);
const NETWORK_RETRY_ATTEMPTS: u32 = 2;
const NETWORK_RETRY_DELAY: Duration = Duration::from_millis(500);
const TOKEN_EXPIRY_MARGIN_SECS: i64 = 300;

/// Region and language of the food database, as chosen in Connect.
#[derive(Clone, Default)]
pub(crate) struct FoodLocale {
    pub(crate) region: Option<String>,
    pub(crate) language: Option<String>,
}

/// The logged user and their tokens.
#[derive(Default)]
struct Session {
    email: Option<String>,
    oauth1: Option<OAuth1Token>,
    oauth2: Option<OAuth2Token>,
    /// `None` until it's first needed
    food_locale: Option<FoodLocale>,
    /// The last food log known, to change it without asking for it again
    food_log: Option<(NaiveDate, NutritionLog)>,
}

impl Session {
    fn is_complete(&self) -> bool {
        self.email.is_some() && self.oauth1.is_some() && self.oauth2.is_some()
    }

    /// API client for the domain and token of the session, `None` without them.
    fn client(&self, connectivity: &Arc<Connectivity>) -> Option<GarminClient> {
        Some(GarminClient::new(
            &self.oauth1.as_ref()?.domain,
            self.oauth2.as_ref()?,
            connectivity.clone(),
        ))
    }
}

pub struct ConnectClient {
    /// Called with the logged user every time it changes.
    on_user_change: Box<dyn Fn(Option<String>) + Send + Sync>,
    prompter: Arc<dyn ConnectPrompter>,
    /// Only locked to read or replace its fields, never across a request
    session: RwLock<Session>,
    /// Held while logging in or out or refreshing the token, so concurrent calls needing it share a
    /// single refresh, or a single login prompt, instead of starting one each
    auth: tokio::sync::Mutex<()>,
    /// Held while reading or changing the favorite foods, as changing one takes it out for a moment
    favorites: tokio::sync::Mutex<()>,
    /// Whether Connect is reachable, kept up to date in the background
    connectivity: Arc<Connectivity>,
}

impl ConnectClient {
    /// Loads the stored session and starts checking in the background that Connect is reachable.
    pub fn new(
        on_user_change: impl Fn(Option<String>) + Send + Sync + 'static,
        prompter: impl ConnectPrompter + 'static,
    ) -> Self {
        let mut session = Session::load();
        // The entries from before profiles are only looked for while the profile lacks its own
        if !session.is_complete() && ConnectClient::migrate_legacy_keyring() {
            session = Session::load();
        }
        let connectivity = Arc::new(Connectivity::default());
        if !is_isolated() {
            let domain = session.oauth1.as_ref().map(|t| t.domain.as_str());
            let url = api_base_url(domain.unwrap_or(GLOBAL_DOMAIN));
            let connectivity = connectivity.clone();
            tauri::async_runtime::spawn(async move { connectivity.watch(&url).await });
        }

        Self {
            on_user_change: Box::new(on_user_change),
            prompter: Arc::new(prompter),
            session: RwLock::new(session),
            auth: tokio::sync::Mutex::new(()),
            favorites: tokio::sync::Mutex::new(()),
            connectivity,
        }
    }

    /// Whether a request can be tried now: a user is logged in and Connect isn't known to be down.
    pub fn is_available(&self) -> bool {
        self.logged_user().is_some() && self.connectivity.is_reachable()
    }

    /// Waits until Connect is reachable again after an outage, see `Connectivity::recovered`.
    pub async fn recovered(&self) {
        self.connectivity.recovered().await;
    }

    /// Leaves the session ready for requests, refreshing its token if needed. If Connect rejects it,
    /// the user is asked to log in again, and it fails with `LoginRequired` if they don't.
    pub async fn renew_session(&self) -> Result<()> {
        self.api_client().await.map(|_| ())
    }

    /// Whether requests can be made without refreshing the token.
    pub fn has_fresh_session(&self) -> bool {
        self.fresh_client().is_some()
    }

    /// Refreshes the token if needed and builds an API client for the domain of the account.
    async fn api_client(&self) -> Result<GarminClient> {
        if let Some(client) = self.fresh_client() {
            return Ok(client);
        }

        let _auth = self.auth.lock().await;
        // Another call may have refreshed the token while this one waited
        if let Some(client) = self.fresh_client() {
            return Ok(client);
        }
        self.refresh_token().await?;
        self.session
            .read()
            .unwrap()
            .client(&self.connectivity)
            .ok_or_else(ConnectError::LoginRequired)
    }

    /// API client for the stored token, `None` if there is none or it is about to expire.
    fn fresh_client(&self) -> Option<GarminClient> {
        let session = self.session.read().unwrap();
        // Refreshed ahead of the real expiration so the token does not run out mid-download
        session
            .oauth2
            .as_ref()
            .filter(|t| t.expires_at - TOKEN_EXPIRY_MARGIN_SECS > chrono::Utc::now().timestamp())?;
        session.client(&self.connectivity)
    }
}

/// Runs `op`, retrying it on transient errors. Those of the server are waited out with growing
/// delays; without network there is nothing to wait for, so a single quick retry is made and the
/// caller can go on without Connect.
async fn with_retry<T, F, Fut>(mut op: F) -> std::result::Result<T, GarminError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = std::result::Result<T, GarminError>>,
{
    let mut attempt = 1;
    loop {
        let err = match op().await {
            Ok(value) => return Ok(value),
            Err(e) => e,
        };
        let (attempts, delay) = match &err {
            GarminError::RateLimited => (RETRY_ATTEMPTS, RETRY_BASE_DELAY * 2_u32.pow(attempt - 1)),
            GarminError::Api { status, .. } if *status >= 500 => {
                (RETRY_ATTEMPTS, RETRY_BASE_DELAY * 2_u32.pow(attempt - 1))
            }
            GarminError::Http(e) if e.is_timeout() || e.is_connect() => {
                (NETWORK_RETRY_ATTEMPTS, NETWORK_RETRY_DELAY)
            }
            _ => return Err(err),
        };
        if attempt >= attempts {
            return Err(err);
        }
        warn!(
            "Transient Garmin error ({}), retrying in {:?} ({}/{})",
            err, delay, attempt, attempts
        );
        tokio::time::sleep(delay).await;
        attempt += 1;
    }
}

fn log_error(line: &str, err: ConnectError) -> ConnectError {
    error!("{}: {}", line, err);
    err
}
