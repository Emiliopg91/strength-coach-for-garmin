//! The local endpoint where the running app serves MCP, one per profile: a Unix socket only the
//! user can open on Linux, a named pipe of the session on Windows. `--mcp` connects to it when the
//! app runs on the profile it's asked for.

use std::io;

#[cfg(target_os = "linux")]
pub(super) use linux::{connect, listen};
#[cfg(windows)]
pub(super) use windows::{connect, listen};

#[cfg(target_os = "linux")]
mod linux {
    use std::{fs::Permissions, os::unix::fs::PermissionsExt, path::PathBuf};

    use tokio::net::{UnixListener, UnixStream};

    use super::io;
    use crate::utils::constants;

    fn path(profile: &str) -> PathBuf {
        constants::runtime_dir().join(format!("{}-{profile}.mcp.sock", *constants::APP_NAME))
    }

    /// The endpoint of the app running on `profile`, `None` if it isn't running on it.
    pub(in crate::mcp) async fn connect(profile: &str) -> Option<UnixStream> {
        UnixStream::connect(path(profile)).await.ok()
    }

    /// Opens the endpoint of the profile of the app, passing `serve` each connection.
    pub(in crate::mcp) async fn listen(serve: impl Fn(UnixStream)) -> io::Result<()> {
        let path = path(&constants::PROFILE_NAME);
        // Left behind by an instance that didn't end cleanly; only one runs at a time
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, Permissions::from_mode(0o600))?;
        loop {
            let (stream, _) = listener.accept().await?;
            serve(stream);
        }
    }
}

#[cfg(windows)]
mod windows {
    use tokio::net::windows::named_pipe::{
        ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
    };

    use super::io;
    use crate::utils::constants;

    fn name(profile: &str) -> String {
        format!(r"\\.\pipe\{}-{profile}-mcp", *constants::APP_NAME)
    }

    /// The endpoint of the app running on `profile`, `None` if it isn't running on it.
    pub(in crate::mcp) async fn connect(profile: &str) -> Option<NamedPipeClient> {
        ClientOptions::new().open(name(profile)).ok()
    }

    /// Opens the endpoint of the profile of the app, passing `serve` each connection.
    pub(in crate::mcp) async fn listen(serve: impl Fn(NamedPipeServer)) -> io::Result<()> {
        let name = name(&constants::PROFILE_NAME);
        // Remote clients are rejected by default; being the first instance keeps another program
        // from taking the name before
        let mut server = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&name)?;
        loop {
            server.connect().await?;
            // A new instance waits for the next client while this one is served
            let connected = std::mem::replace(&mut server, ServerOptions::new().create(&name)?);
            serve(connected);
        }
    }
}
