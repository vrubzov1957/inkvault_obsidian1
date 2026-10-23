//! The process's activation endpoint: how a refused second window asks the holder to come forward
//! (iteration 95, item 1).
//!
//! ## Why a socket and not a platform call
//!
//! "Switch to that window" is the one part of the single-vault rule the OS does not answer for us.
//! macOS activates an *application*, not a window of a second instance, and the two platform APIs
//! that could name a pid (`NSRunningApplication`, `SetForegroundWindow`) would each need a module
//! that opts back in to unsafe code — the audit pins the workspace's exceptions to three named
//! platform modules, and a fourth would weaken a rule that has held for sixty iterations.
//!
//! A loopback socket is the same mechanism on every platform the app ships for, needs no dependency
//! (`std::net`), and cannot be reached from another machine: the listener binds `127.0.0.1` and
//! demands a token the holder generated for this run.
//!
//! ## What is deliberately *not* here
//!
//! The endpoint never decides whether a vault may be opened. That is the file lock's job
//! ([`inkvault_core::vault::VaultInstanceLock`]), and the endpoint is only ever *asked* to raise a
//! window that already exists. A forged request can therefore annoy the reader with a window that
//! comes forward; it cannot open, close, write or unlock anything.

use gpui::App;
use inkvault_core::vault::VaultOwner;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash as _, Hasher as _},
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

/// How long a client may take to say one line, and how long the holder may take to answer.
///
/// A request is a few dozen bytes from the same machine. The timeout is what keeps a stalled or
/// hostile connection from parking the accept loop: without it, one silent socket would make every
/// later "switch" hang instead of failing.
const REQUEST_TIMEOUT: Duration = Duration::from_millis(400);

/// The endpoint this process listens on, for the lifetime of the process.
pub struct ActivationEndpoint {
    pub port: u16,
    pub token: String,
}

impl ActivationEndpoint {
    /// The record a vault's lock publishes for the next refused process.
    #[must_use]
    pub fn owner(&self) -> VaultOwner {
        VaultOwner {
            pid: std::process::id(),
            activation_port: self.port,
            activation_token: self.token.clone(),
        }
    }
}

/// The endpoint, once [`install`] has run.
///
/// Process-wide rather than passed down: every bootstrap path that acquires a vault lock would
/// otherwise need a new parameter, and the six of them would drift. `None` before launch and on a
/// host where the loopback bind failed — in both cases the app simply offers no switch button, which
/// is the honest state rather than a button that cannot work.
pub fn endpoint() -> Option<&'static ActivationEndpoint> {
    ENDPOINT_SLOT.get()
}

static ENDPOINT_SLOT: OnceLock<ActivationEndpoint> = OnceLock::new();

/// Start the endpoint and the task that raises a window when it is asked to.
///
/// Called once, from `launch`, before the first window exists. A second call is a no-op: the port and
/// the token must not change under a vault lock that already published them.
pub fn install(cx: &mut App) {
    if ENDPOINT_SLOT.get().is_some() {
        return;
    }
    let Some((endpoint, requests)) = bind() else {
        return;
    };
    // The listener thread only speaks the protocol; every decision about windows happens on the
    // foreground thread, which is the only thread allowed to touch them.
    cx.spawn(async move |cx| {
        while let Ok(vault) = requests.recv().await {
            // `Err` means the app is gone, so there is no window left to raise and no point in
            // waiting for the next request.
            if cx.update(|cx| activate_vault_window(cx, &vault)).is_err() {
                return;
            }
        }
    })
    .detach();
    // Set once, for the lifetime of the process: `endpoint()` hands out a `'static` reference to it,
    // and the record a vault lock publishes has to keep naming the same port.
    let _ = ENDPOINT_SLOT.set(endpoint);
}

fn bind() -> Option<(ActivationEndpoint, async_channel::Receiver<String>)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let token = token_for(port);
    let (sender, receiver) = async_channel::unbounded::<String>();
    let expected = token.clone();
    std::thread::Builder::new()
        .name("inkvault-activation".into())
        .spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else {
                    continue;
                };
                if let Some(vault) = read_request(stream, &expected)
                    && sender.send_blocking(vault).is_err()
                {
                    // The app is shutting down; nobody is left to raise a window.
                    return;
                }
            }
        })
        .ok()?;
    Some((ActivationEndpoint { port, token }, receiver))
}

/// Read one request and answer it. `Some(vault)` only for a request carrying this run's token.
fn read_request(mut stream: TcpStream, expected_token: &str) -> Option<String> {
    stream.set_read_timeout(Some(REQUEST_TIMEOUT)).ok()?;
    stream.set_write_timeout(Some(REQUEST_TIMEOUT)).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let request: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    let token = request.get("token").and_then(|value| value.as_str())?;
    if token != expected_token {
        let _ = stream.write_all(b"{\"ok\":false}\n");
        return None;
    }
    let vault = request
        .get("vault")
        .and_then(|value| value.as_str())?
        .to_owned();
    let _ = stream.write_all(b"{\"ok\":true}\n");
    Some(vault)
}

/// Ask the process named by `owner` to bring `vault`'s window forward.
///
/// Blocking and short: it is called from a background task, never from a paint. `true` means the
/// holder acknowledged the request, which is what lets the landing window close itself — an
/// unacknowledged request must leave it on screen, because the reader would otherwise be left with
/// no window at all.
#[must_use]
pub fn request_activation(owner: &VaultOwner, vault: &Path) -> bool {
    if !owner.can_activate() {
        return false;
    }
    let Ok(stream) = TcpStream::connect_timeout(
        &SocketAddr::from(([127, 0, 0, 1], owner.activation_port)),
        REQUEST_TIMEOUT,
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(REQUEST_TIMEOUT));
    let _ = stream.set_write_timeout(Some(REQUEST_TIMEOUT));
    let body = serde_json::json!({
        "token": owner.activation_token,
        "vault": vault.to_string_lossy(),
    });
    let Ok(mut writer) = stream.try_clone() else {
        return false;
    };
    if writer
        .write_all(format!("{body}\n").as_bytes())
        .and_then(|()| writer.flush())
        .is_err()
    {
        return false;
    }
    let mut answer = String::new();
    let mut reader = BufReader::new(stream);
    reader.read_line(&mut answer).is_ok() && answer.contains("\"ok\":true")
}

/// A per-run token. Not cryptography: it keeps an unrelated local process from raising a window, and
/// it is regenerated on every launch so a stale record cannot be replayed.
fn token_for(port: u16) -> String {
    // `DefaultHasher` rather than a cryptographic digest: this crate has no hashing dependency of its
    // own, and the token is a same-machine handshake rather than a secret. The inputs are the three
    // things that make this run distinct.
    let mut hasher = DefaultHasher::new();
    std::process::id().hash(&mut hasher);
    port.hash(&mut hasher);
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default()
        .hash(&mut hasher);
    format!("{:016x}{:016x}", hasher.finish(), std::process::id())
}

/// Raise the window that shows `vault`, or the app itself when no window shows it.
///
/// Matching on the vault's canonical root rather than on the window title is what makes this work
/// when several windows are open: the request names a vault, and a window *is* a vault.
fn activate_vault_window(cx: &mut App, vault: &str) {
    let target = PathBuf::from(vault);
    for handle in cx.windows() {
        let Some(workspace) = handle.downcast::<crate::ui::WorkspaceWindow>() else {
            continue;
        };
        let shows_vault = workspace
            .read(cx)
            .is_ok_and(|entity| entity.vault_root_native() == target.as_path());
        if shows_vault {
            let _ = workspace.update(cx, |_, window, _| window.activate_window());
            cx.activate(true);
            return;
        }
    }
    // The holder is alive but no longer shows that vault (the reader switched away in it). Coming
    // forward is still the useful answer: the database is in that process either way.
    cx.activate(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The protocol end to end, over a real socket: a token that matches is acknowledged and yields
    /// the vault; a token that does not is refused. The timeout in `read_request` is what keeps this
    /// test from hanging if the implementation ever stops answering.
    #[test]
    fn a_request_is_answered_only_for_the_holders_token() {
        let (endpoint, requests) = bind().expect("endpoint binds on loopback");
        let vault = std::env::temp_dir().join("inkvault-activation-test");
        assert!(request_activation(&endpoint.owner(), &vault));
        let delivered = requests
            .recv_blocking()
            .expect("the vault path reaches the app");
        assert_eq!(delivered, vault.to_string_lossy());

        let forged = VaultOwner {
            pid: std::process::id(),
            activation_port: endpoint.port,
            activation_token: "not-the-token".into(),
        };
        assert!(!request_activation(&forged, &vault));
        assert!(
            requests.try_recv().is_err(),
            "a forged request must not reach the app"
        );
    }

    /// A record with no port is an older holder or a failed publish. It must answer `false` without
    /// touching the network, so the caller can hide the button instead of waiting for a timeout.
    #[test]
    fn a_record_without_an_endpoint_is_not_asked() {
        let owner = VaultOwner {
            pid: 1,
            activation_port: 0,
            activation_token: String::new(),
        };
        assert!(!owner.can_activate());
        assert!(!request_activation(&owner, Path::new("/nonexistent")));
    }
}
