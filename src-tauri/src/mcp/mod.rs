//! MCP server of the running app, through which the assistant reads the training data
//! of the profile and, after the user confirms each change in the app, changes it ([`tools`]). It
//! asks for their permission to go out to the web through it too ([`tools::web`]).
//!
//! It is served over HTTP on the loopback interface, on a port picked at start, and every request
//! must carry the token made at start. Both only reach Claude Code through the config file of
//! [`config_file`], which only the user can read. For the other providers the app calls the tools
//! itself, with [`client`].

pub(crate) mod audit;
pub(crate) mod client;
pub(crate) mod confirm;
pub(crate) mod more_changes;
pub(crate) mod output;
pub(crate) mod server;
pub(crate) mod status;
pub(crate) mod tools;

use std::{
    convert::Infallible,
    net::{Ipv4Addr, TcpListener as StdTcpListener},
    path::PathBuf,
    sync::{Arc, LazyLock, OnceLock},
};

use bytes::Bytes;
use http_body_util::{BodyExt, Full, combinators::BoxBody};
use hyper::{Request, Response, StatusCode, body::Incoming, header, service::service_fn};
use hyper_util::rt::TokioIo;
use rmcp::{
    ServerHandler,
    transport::{
        StreamableHttpServerConfig, StreamableHttpService,
        streamable_http_server::session::local::LocalSessionManager,
    },
};
use serde_json::json;
use tauri::AppHandle;
use tauri_plugin_log::log::{debug, warn};
use tokio::net::TcpListener;
use tower_service::Service;

use crate::{mcp::server::CoachServer, utils::constants};

/// Name the server gets in Claude Code, which prefixes its tools.
pub(crate) const SERVER_NAME: &str = "strength-coach";

/// Header with the id of the conversation of the assistant a request comes from.
pub(crate) const CONVERSATION_HEADER: &str = "x-conversation";

/// Environment variable Claude Code fills [`CONVERSATION_HEADER`] with, so the conversations share
/// the config file.
pub(crate) const CONVERSATION_ENV: &str = "ST4G_CONVERSATION";

/// Claude Code config file with the address and token of the server, while the app runs.
pub(crate) static CONFIG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    constants::runtime_dir().join(format!(
        "{}-{}.mcp.json",
        *constants::APP_NAME,
        *constants::PROFILE_NAME
    ))
});

/// Where the server is and what its requests must carry.
pub(crate) struct Endpoint {
    pub(crate) url: String,
    pub(crate) token: String,
}

static ENDPOINT: OnceLock<Endpoint> = OnceLock::new();

/// Where the server is, `None` if it could not start.
pub(crate) fn endpoint() -> Option<&'static Endpoint> {
    ENDPOINT.get()
}

type HttpResponse = Response<BoxBody<Bytes, Infallible>>;

/// The config file for Claude Code, `None` if the server could not start.
pub(crate) fn config_file() -> Option<&'static PathBuf> {
    CONFIG_FILE.exists().then_some(&*CONFIG_FILE)
}

/// Serves MCP for the assistant while the app runs and writes its config file. Call it once the
/// states of `app` are managed.
pub(crate) fn listen(app: AppHandle) {
    // Left by an instance that didn't end cleanly: its server is gone
    remove_config_file();
    let listener = match StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|l| l.set_nonblocking(true).map(|()| l))
    {
        Ok(listener) => listener,
        Err(e) => return warn!("Could not open the MCP server for the assistant: {e}"),
    };
    let token = hex(&rand::random::<[u8; 32]>());
    let url = match listener.local_addr() {
        Ok(address) => format!("http://127.0.0.1:{}/mcp", address.port()),
        Err(e) => return warn!("Could not open the MCP server for the assistant: {e}"),
    };
    if let Err(e) = write_config_file(&url, &token) {
        return warn!("Could not write the MCP config of the assistant: {e}");
    }
    let _ = ENDPOINT.set(Endpoint {
        url,
        token: token.clone(),
    });

    tauri::async_runtime::spawn(serve(listener, token, move || {
        CoachServer::new(app.clone())
    }));
}

/// Serves MCP over HTTP on `listener`, with a handler from `handler` per session, to the requests
/// that carry `token`. Ends if the listener fails.
pub(crate) async fn serve<S: ServerHandler + Send + 'static>(
    listener: StdTcpListener,
    token: String,
    handler: impl Fn() -> S + Send + Sync + 'static,
) {
    let listener = match TcpListener::from_std(listener) {
        Ok(listener) => listener,
        Err(e) => return warn!("Could not serve MCP to the assistant: {e}"),
    };
    let service = StreamableHttpService::new(
        move || Ok(handler()),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let authorization = Arc::new(format!("Bearer {token}"));
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(e) => {
                warn!("Could not accept an MCP connection: {e}");
                continue;
            }
        };
        let (service, authorization) = (service.clone(), authorization.clone());
        tokio::spawn(async move {
            let handler = service_fn(move |request: Request<Incoming>| {
                let (mut service, authorization) = (service.clone(), authorization.clone());
                async move {
                    let authorized = request
                        .headers()
                        .get(header::AUTHORIZATION)
                        .is_some_and(|value| value.as_bytes() == authorization.as_bytes());
                    if !authorized {
                        return Ok::<HttpResponse, Infallible>(unauthorized());
                    }
                    service.call(request).await
                }
            });
            if let Err(e) = hyper::server::conn::http1::Builder::new()
                .serve_connection(TokioIo::new(stream), handler)
                .await
            {
                debug!("MCP connection closed: {e}");
            }
        });
    }
}

/// Removes the config file, once the server is gone.
pub(crate) fn remove_config_file() {
    let _ = std::fs::remove_file(&*CONFIG_FILE);
}

/// Writes the Claude Code config of the server at `url`, readable by the user alone.
fn write_config_file(url: &str, token: &str) -> std::io::Result<()> {
    let config = json!({
        "mcpServers": {
            SERVER_NAME: {
                "type": "http",
                "url": url,
                "headers": {
                    "Authorization": format!("Bearer {token}"),
                    CONVERSATION_HEADER: format!("${{{CONVERSATION_ENV}}}"),
                },
            }
        }
    });
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&*CONFIG_FILE)?;
    std::io::Write::write_all(&mut file, config.to_string().as_bytes())
}

fn unauthorized() -> HttpResponse {
    let mut response = Response::new(Full::new(Bytes::new()).boxed());
    *response.status_mut() = StatusCode::UNAUTHORIZED;
    response
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
