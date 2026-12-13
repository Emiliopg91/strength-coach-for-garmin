use futures_util::future::BoxFuture;
use serde::{Serialize, de::DeserializeOwned};
use tauri_plugin_log::log::{info, warn};

use super::{ConnectClient, Session, log_error, with_retry};
use crate::{
    garmin::connect::{
        client::{GarminError, SsoClient},
        errors::{ConnectError, Result},
    },
    utils::{constants, isolation::is_isolated},
};

/// Keyring keys, stored prefixed with the profile name (see `keyring_entry`). Before profiles they
/// were stored as is.
pub(super) const KEYRING_EMAIL: &str = "garmin-email";
pub(super) const KEYRING_OAUTH1: &str = "garmin-oauth1";
pub(super) const KEYRING_OAUTH2: &str = "garmin-oauth2";

/// Asks the user for the inputs a Garmin Connect login needs. Each future resolves to `None` if
/// the user cancels.
pub trait ConnectPrompter: Send + Sync {
    /// Email and password, with the email of the last attempt and the error it failed with.
    fn credentials(
        &self,
        email: Option<String>,
        error: Option<String>,
    ) -> BoxFuture<'static, Option<(String, String)>>;

    /// MFA verification code, sent through `method` (e.g. `email`).
    fn mfa_code(&self, method: String) -> BoxFuture<'static, Option<String>>;
}

impl Session {
    /// Session stored in the keyring of the current profile. Each read opens its own connection to
    /// the keyring and the app waits for them to start, so the tokens are read at once; after the
    /// email, as a locked keyring is unlocked by the first read and must not ask the user twice.
    pub(super) fn load() -> Self {
        let email = ConnectClient::read_keyring(KEYRING_EMAIL).unwrap_or(None);
        let (oauth1, oauth2) = std::thread::scope(|scope| {
            let oauth1 =
                scope.spawn(|| ConnectClient::read_keyring(KEYRING_OAUTH1).unwrap_or(None));
            let oauth2 = ConnectClient::read_keyring(KEYRING_OAUTH2).unwrap_or(None);
            (oauth1.join().expect("Keyring thread panicked"), oauth2)
        });
        Self {
            email,
            oauth1,
            oauth2,
        }
    }
}

impl ConnectClient {
    pub fn logged_user(&self) -> Option<String> {
        self.session.read().unwrap().email.clone()
    }

    pub async fn disconnect(&self) -> Result<()> {
        let _auth = self.auth.lock().await;
        Self::delete_keyring(KEYRING_OAUTH2).await?;
        self.session.write().unwrap().oauth2 = None;
        Self::delete_keyring(KEYRING_OAUTH1).await?;
        self.session.write().unwrap().oauth1 = None;
        Self::delete_keyring(KEYRING_EMAIL).await?;
        self.session.write().unwrap().email = None;

        (self.on_user_change)(None);

        Ok(())
    }

    /// Must be called with `auth` held.
    async fn login(&self, email: &str, password: &str) -> Result<()> {
        info!("Logging in Garmin Connect for user {}...", email);
        let sso = SsoClient::new()
            .map_err(|e| log_error("Error creating SSO client", ConnectError::Login(e)))?;

        let prompter = self.prompter.clone();
        let (oauth1, oauth2) = self
            .connectivity
            .run(sso.login(
                email,
                password,
                Some(move |method: String| {
                    info!("Garmin Connect requested MFA via {}", method);
                    prompter.mfa_code(method)
                }),
            ))
            .await
            .map_err(|e| match e {
                GarminError::MfaCancelled => {
                    warn!("Garmin Connect MFA cancelled by the user");
                    ConnectError::LoginCancelledByUser()
                }
                e => log_error("Error logging in", ConnectError::Login(e)),
            })?;

        Self::write_keyring(KEYRING_EMAIL, &email.to_string()).await?;
        Self::write_keyring(KEYRING_OAUTH1, &oauth1).await?;
        Self::write_keyring(KEYRING_OAUTH2, &oauth2).await?;
        *self.session.write().unwrap() = Session {
            email: Some(email.to_string()),
            oauth1: Some(oauth1),
            oauth2: Some(oauth2),
        };

        info!("Logged in succesfully");
        (self.on_user_change)(Some(email.to_string()));

        Ok(())
    }

    /// Asks for the credentials until the login succeeds or the user cancels.
    pub async fn prompt_login(&self) -> Result<()> {
        let _auth = self.auth.lock().await;
        self.login_with_prompts().await
    }

    /// `prompt_login`, to be called with `auth` held.
    async fn login_with_prompts(&self) -> Result<()> {
        let mut email = self.logged_user();
        let mut error = None;
        loop {
            let Some((entered_email, password)) =
                self.prompter.credentials(email.take(), error.take()).await
            else {
                warn!("Garmin Connect login cancelled by the user");
                return Err(ConnectError::LoginCancelledByUser());
            };

            match self.login(&entered_email, &password).await {
                Ok(()) => return Ok(()),
                Err(e @ ConnectError::LoginCancelledByUser()) => return Err(e),
                // Shown on the next prompt, along with the email to retry with
                Err(e) => {
                    email = Some(entered_email);
                    error = Some(e.to_string());
                }
            }
        }
    }

    /// Gets a new token, asking for a new login if the session was rejected. Must be called with
    /// `auth` held.
    pub(super) async fn refresh_token(&self) -> Result<()> {
        // Never logged in: the login is only started on demand from the settings
        let oauth1 = self.session.read().unwrap().oauth1.clone();
        let Some(oauth1) = &oauth1 else {
            return Err(ConnectError::LoginRequired());
        };

        info!("Refreshing OAuth2 token...");
        {
            let sso = SsoClient::with_domain(oauth1.domain.clone()).map_err(|e| {
                log_error("Error creating SSO client", ConnectError::OAuthRefresh(e))
            })?;
            match with_retry(|| self.connectivity.run(sso.refresh_oauth2(oauth1))).await {
                Ok(oauth2) => {
                    Self::write_keyring(KEYRING_OAUTH2, &oauth2).await?;
                    self.session.write().unwrap().oauth2 = Some(oauth2);

                    info!("Token refreshed successfully");

                    return Ok(());
                }
                Err(e @ (GarminError::Authentication(_) | GarminError::NotAuthenticated)) => {
                    // OAuth1 token likely expired or revoked: ask for a new login, which
                    // overwrites the stored tokens on success and keeps them if cancelled
                    warn!("Stored Garmin session was rejected ({}), login required", e);
                }
                Err(e) => {
                    return Err(log_error(
                        "Error refreshing OAuth2 token",
                        ConnectError::OAuthRefresh(e),
                    ));
                }
            }
        }

        match self.login_with_prompts().await {
            Ok(_) => Ok(()),
            Err(_) => Err(ConnectError::LoginRequired()),
        }
    }

    /// Moves the pre-profiles keyring entries to the current profile's keys, unless it already
    /// has its own. Runs once per entry: the legacy one is deleted after the copy. Returns whether
    /// any was moved.
    pub(super) fn migrate_legacy_keyring() -> bool {
        if is_isolated() {
            return false;
        }

        let mut migrated = false;
        for key in [KEYRING_EMAIL, KEYRING_OAUTH1, KEYRING_OAUTH2] {
            match Self::migrate_keyring_entry(key) {
                Ok(moved) => migrated |= moved,
                Err(e) => warn!("Could not migrate keyring entry '{key}' to the profile: {e}"),
            }
        }
        migrated
    }

    /// Returns whether the entry was moved.
    fn migrate_keyring_entry(key: &str) -> Result<bool> {
        let legacy_entry = keyring::Entry::new(&constants::APP_NAME, key)?;
        let value = match legacy_entry.get_password() {
            Ok(value) => value,
            Err(keyring::Error::NoEntry) => return Ok(false),
            Err(e) => return Err(ConnectError::Keyring(e)),
        };

        let entry = Self::keyring_entry(key)?;
        let moved = match entry.get_password() {
            Ok(_) => {
                warn!("Not migrating keyring entry '{key}': the profile already has it");
                false
            }
            Err(keyring::Error::NoEntry) => {
                entry.set_password(&value)?;
                info!("Migrated keyring entry '{key}' to the profile");
                true
            }
            Err(e) => return Err(ConnectError::Keyring(e)),
        };
        // It was copied anyway: a failure only leaves the old one behind
        if let Err(e) = legacy_entry.delete_credential() {
            warn!("Could not delete the old keyring entry '{key}': {e}");
        }
        Ok(moved)
    }

    /// Moves the keyring entries of profile `from` to profile `to`, for when a profile is renamed.
    /// The entries of `to` end up mirroring those of `from`, which are only deleted once all of
    /// them were copied. On error the entries of `from` are kept, and those of `to` already written
    /// are deleted again, so the move can be retried or undone with the profiles swapped.
    ///
    /// On success it returns the `auth` lock, to be held until the app restarts on `to`: until then
    /// a token refresh or a login would write the entries of the profile this process started on,
    /// `from`, again.
    pub async fn move_keyring_profile(
        &self,
        from: &str,
        to: &str,
    ) -> Result<tokio::sync::MutexGuard<'_, ()>> {
        let auth = self.auth.lock().await;
        if is_isolated() {
            return Ok(auth);
        }

        let (from, to) = (from.to_string(), to.to_string());
        tokio::task::spawn_blocking(move || {
            let keys = [KEYRING_EMAIL, KEYRING_OAUTH1, KEYRING_OAUTH2];

            for (i, key) in keys.iter().enumerate() {
                if let Err(e) = Self::copy_keyring_entry(&from, &to, key) {
                    for written in &keys[..i] {
                        if let Err(e) = Self::delete_keyring_entry(&to, written) {
                            warn!(
                                "Could not undo keyring entry '{written}' of profile '{to}': {e}"
                            );
                        }
                    }
                    return Err(e);
                }
            }

            for key in keys {
                if let Err(e) = Self::delete_keyring_entry(&from, key) {
                    warn!("Could not delete keyring entry '{key}' of profile '{from}': {e}");
                }
            }

            info!("Moved keyring entries of profile '{from}' to '{to}'");
            Ok(())
        })
        .await
        .expect("Keyring task panicked")?;

        Ok(auth)
    }

    /// Sets entry `key` of profile `to` to that of `from`, deleting it if `from` has none.
    fn copy_keyring_entry(from: &str, to: &str, key: &str) -> Result<()> {
        let value = match Self::profile_keyring_entry(from, key)?.get_password() {
            Ok(value) => value,
            Err(keyring::Error::NoEntry) => return Self::delete_keyring_entry(to, key),
            Err(e) => {
                return Err(log_error(
                    &format!("Error reading key '{key}' of profile '{from}'"),
                    ConnectError::Keyring(e),
                ));
            }
        };

        Self::profile_keyring_entry(to, key)?
            .set_password(&value)
            .map_err(|e| {
                log_error(
                    &format!("Error writing key '{key}' of profile '{to}'"),
                    ConnectError::Keyring(e),
                )
            })
    }

    fn delete_keyring_entry(profile: &str, key: &str) -> Result<()> {
        match Self::profile_keyring_entry(profile, key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(log_error(
                &format!("Error deleting key '{key}' of profile '{profile}'"),
                ConnectError::Keyring(e),
            )),
        }
    }

    pub(super) fn read_keyring<T: DeserializeOwned>(key: &str) -> Result<Option<T>> {
        if is_isolated() {
            return Ok(None);
        }

        let entry = Self::keyring_entry(key)?;
        match entry.get_password() {
            Ok(json) => Ok(Some(serde_json::from_str(&json).map_err(|e| {
                log_error(
                    &format!("Error deserializing token '{}'", key),
                    ConnectError::Serialization(e),
                )
            })?)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(log_error(
                &format!("Error reading token '{}' from keyring", key),
                ConnectError::Keyring(e),
            )),
        }
    }

    /// Keyring calls go through D-Bus and can wait on the user unlocking it, so they run on the
    /// blocking thread pool.
    async fn write_keyring<T: Serialize>(key: &'static str, value: &T) -> Result<()> {
        if is_isolated() {
            return Ok(());
        }

        let json = serde_json::to_string(value).map_err(|e| {
            log_error(
                &format!("Error serializing key '{}'", key),
                ConnectError::Serialization(e),
            )
        })?;
        tokio::task::spawn_blocking(move || {
            Self::keyring_entry(key)?.set_password(&json).map_err(|e| {
                log_error(
                    &format!("Error writing key '{}' to keyring", key),
                    ConnectError::Keyring(e),
                )
            })
        })
        .await
        .expect("Keyring task panicked")
    }

    async fn delete_keyring(key: &'static str) -> Result<()> {
        if is_isolated() {
            return Ok(());
        }

        tokio::task::spawn_blocking(
            move || match Self::keyring_entry(key)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(log_error(
                    &format!("Error deleting key '{}' from keyring", key),
                    ConnectError::Keyring(e),
                )),
            },
        )
        .await
        .expect("Keyring task panicked")
    }

    /// Entry of `key` for the current profile. Only reached outside isolation: resolving the
    /// profile reads and writes the data dir of the user.
    fn keyring_entry(key: &str) -> Result<keyring::Entry> {
        Self::profile_keyring_entry(&constants::PROFILE_NAME, key)
    }

    /// Entry of `key` for `profile`.
    fn profile_keyring_entry(profile: &str, key: &str) -> Result<keyring::Entry> {
        let profile_key = format!("{profile}:{key}");
        keyring::Entry::new(&constants::APP_NAME, &profile_key).map_err(|e| {
            log_error(
                &format!("Error opening keyring entry '{}'", key),
                ConnectError::Keyring(e),
            )
        })
    }
}
