//! Tracks whether Garmin Connect can be reached, so requests fail at once instead of waiting for
//! their timeouts and retries while it can't.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use tauri_plugin_log::log::{info, warn};
use tokio::sync::Notify;

use super::{
    error::{GarminError, Result},
    http,
};

/// Wait between checks while Connect is reachable. It can be long because a request
/// failing for an outage triggers a check right away.
const REACHABLE_INTERVAL: Duration = Duration::from_secs(60);
/// Wait between checks while it isn't, which is how long it takes to notice it is back.
const UNREACHABLE_INTERVAL: Duration = Duration::from_secs(5);
/// Wait before confirming a failed check, so a single lost request isn't taken for an outage.
const CONFIRM_DELAY: Duration = Duration::from_millis(500);

pub struct Connectivity {
    reachable: AtomicBool,
    /// Wakes `watch` up before its next check is due.
    check_now: Notify,
    /// Signalled when a check finds Connect reachable again.
    recovered: Notify,
}

impl Default for Connectivity {
    /// Reachable until a check says otherwise, so the first requests don't wait for it.
    fn default() -> Self {
        Self {
            reachable: AtomicBool::new(true),
            check_now: Notify::new(),
            recovered: Notify::new(),
        }
    }
}

impl Connectivity {
    pub fn is_reachable(&self) -> bool {
        self.reachable.load(Ordering::Relaxed)
    }

    /// Waits until Connect is reachable again after an outage. A recovery nobody was waiting for is
    /// kept for the next call, so it's meant for a single waiter.
    pub async fn recovered(&self) {
        self.recovered.notified().await;
    }

    /// Runs `request`, or fails with `Unreachable` without starting it if Connect can't be reached.
    pub async fn run<T>(&self, request: impl Future<Output = Result<T>>) -> Result<T> {
        if !self.is_reachable() {
            return Err(GarminError::Unreachable);
        }
        let res = request.await;
        if res.as_ref().is_err_and(is_outage) {
            self.check_now.notify_one();
        }
        res
    }

    /// Checks `url` for as long as the app runs.
    pub async fn watch(&self, url: &str) {
        loop {
            self.check(url).await;
            let interval = if self.is_reachable() {
                REACHABLE_INTERVAL
            } else {
                UNREACHABLE_INTERVAL
            };
            let _ = tokio::time::timeout(interval, self.check_now.notified()).await;
        }
    }

    /// Updates the flag with whether `url` answers.
    pub async fn check(&self, url: &str) {
        let was_reachable = self.is_reachable();
        let mut res = probe(url).await;
        if res.is_err() && was_reachable {
            tokio::time::sleep(CONFIRM_DELAY).await;
            res = probe(url).await;
        }

        self.reachable.store(res.is_ok(), Ordering::Relaxed);
        match res {
            Ok(()) if !was_reachable => {
                info!("Garmin Connect is reachable again");
                self.recovered.notify_one();
            }
            Err(e) if was_reachable => warn!("Garmin Connect is unreachable: {e}"),
            _ => {}
        }
    }
}

/// Requests `url` without authentication: any answer but a server error means Connect is up.
async fn probe(url: &str) -> Result<()> {
    let response = http::send(http::client().head(url)).await?;
    if response.status.is_server_error() {
        return Err(GarminError::Api {
            status: response.status.as_u16(),
            message: response.text(),
        });
    }
    Ok(())
}

/// Whether `err` may be due to Connect or the network being down, and not to the request itself.
fn is_outage(err: &GarminError) -> bool {
    match err {
        GarminError::Http(e) => e.is_connect() || e.is_timeout(),
        GarminError::Api { status, .. } => *status >= 500,
        _ => false,
    }
}
