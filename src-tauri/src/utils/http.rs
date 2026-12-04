use std::{sync::LazyLock, time::Duration};

/// Longest wait to establish a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
/// Longest wait for a response to start, and then for each read of its body: a long download is
/// fine as long as it keeps moving.
const READ_TIMEOUT: Duration = Duration::from_secs(3);

/// HTTP client shared by the whole app, so requests to the same host reuse its pooled connections
/// and TLS sessions. It has no cookie store, so requests carry no session cookies.
static CLIENT: LazyLock<reqwest::Client> =
    LazyLock::new(|| builder().build().expect("HTTP client"));

pub fn client() -> &'static reqwest::Client {
    &CLIENT
}

/// Builder with the timeouts every client of the app uses: reqwest sets none by default, so a
/// stalled connection would never end.
pub fn builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
}
