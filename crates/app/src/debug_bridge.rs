//! A development-only control channel for the running window.
//!
//! The reader asked for a layer that lets a developer *see* what the app is doing: type, press keys,
//! resize, read the state the window actually holds, and take a screenshot. This is that layer, and
//! it is deliberately small — one thread, one JSON line per command, one reply per command.
//!
//! ## Why a socket and not a test harness
//!
//! GPUI exposes `Window::dispatch_keystroke` and `Window::dispatch_event`, which is exactly
//! "press this key" and "click here" to the window's own dispatch path: the keymap, the action
//! handlers, the text-input handler, all of it. A socket is the thinnest way to reach those from
//! outside the process without making the app depend on a test framework, and it survives the case
//! that made the last three iterations hard — the defect only happens in a live window with the
//! platform's spell checker answering at its own pace.
//!
//! What the bridge deliberately does **not** do:
//!
//! * It is not compiled into a build a reader runs. `--debug-bridge` is refused in a release build,
//!   and [`install`] is the only entry point.
//! * It does not own pixels. A screenshot is taken by the driver (`tools/ux-probe/capture.py`,
//!   the one screenshot abstraction with a platform backend behind it), because capturing the
//!   window's own framebuffer would need platform FFI and this workspace keeps `unsafe_code` to
//!   the two audited macOS modules. The bridge answers the *window identity* — pid, title,
//!   painted bounds and scale in `state.window` — so the driver knows which window to capture
//!   and where it is.
//! * It does not model the app. Every command is one call into the same code path the reader's input
//!   takes, so a harness run cannot pass on a state the real app cannot reach.
//!
//! ## Protocol
//!
//! One JSON object per line over TCP on `127.0.0.1`. Requests:
//!
//! ```text
//! {"cmd":"state"}
//! {"cmd":"type","text":"потмо "}
//! {"cmd":"key","stroke":"cmd-z"}
//! {"cmd":"resize","width":900,"height":700}
//! {"cmd":"wheel","dx":0,"dy":-120}
//! {"cmd":"wheel","dx":0,"dy":-120,"x":980,"y":420}
//! {"cmd":"click","x":640,"y":400}
//! {"cmd":"open_in_split","path":"notes/second.md"}
//! {"cmd":"activate_pane","pane":1}
//! {"cmd":"close_pane","pane":1}
//! {"cmd":"quit"}
//! ```
//!
//! Every request is answered with one JSON object and nothing else:
//!
//! ```text
//! {"ok":true,"state":{…}}
//! {"ok":false,"error":"unknown key stroke"}
//! ```
//!
//! Commands are executed on the UI thread by the window's own pump (`ui/window/mod.rs`), never on
//! the socket thread: the window's state is not thread-safe, and an input event delivered from
//! another thread would race the frame it is meant to describe.

use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Mutex, OnceLock,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::Duration,
};

/// How long the socket thread waits for the UI thread to answer one command.
///
/// Longer than a frame and shorter than a person's patience: a command that takes longer than this
/// means the window is not pumping (a modal dialog's native loop, or a hung build), and the driver
/// should learn that instead of hanging with it.
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

/// One command, already parsed off the wire.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// The state the window holds right now, as JSON.
    State,
    /// Text typed at the caret, one character per keystroke through the platform input handler.
    Type { text: String },
    /// One keystroke, in GPUI's binding syntax (`cmd-z`, `escape`, `shift-tab`).
    Key { stroke: String },
    /// A window resize, in logical pixels.
    Resize { width: f32, height: f32 },
    /// A paste of `text` into the active editor through `paste_editor_clipboard` (iteration 124).
    /// The previous clipboard item is restored after the paste, so a probe does not disturb the
    /// reader's clipboard.
    Paste { text: String },
    /// A left-button drag from one window position to another, in logical pixels, delivered as
    /// mouse move, press, intermediate moves with the button held, and release. This is how a
    /// probe checks drag selection in the Spotlight input and the editor (iteration 124).
    Drag {
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
    },
    /// A left click at a window position, in logical pixels: press and release, through the same
    /// hit-testing a real pointer gets. This is how a script opens a note, moves the caret by
    /// clicking a line, or presses a button in the chrome.
    Click { x: f32, y: f32 },
    /// A wheel event at the editor's own centre, in logical pixels of scroll distance. Positive
    /// `dy` moves towards the top of the document, matching the platform's wheel convention; the
    /// command goes through `Window::dispatch_event`, so it is the same scroll path a trackpad or
    /// wheel uses rather than a model write. With `x` and `y` both given, the event is dispatched
    /// at that window position instead — which is how a probe scrolls an inactive split pane, the
    /// same way a real pointer over that pane would.
    Wheel {
        dx: f32,
        dy: f32,
        x: Option<f32>,
        y: Option<f32>,
    },
    /// Open a vault-relative path in a new pane of the active tab, through the same
    /// `open_file_in_split` flow the file list's "Open in Split" menu uses (iteration 123
    /// follow-up). A path already shown in the tab, a locked tab, a full split or an unknown path
    /// are refused with the flow's own notice as the error.
    OpenInSplit { path: String },
    /// Focus pane `pane` (0-based index in the active tab's panes, as `state.split.panes`
    /// reports it) through `activate_pane_flow` — the same path a click on the pane takes.
    ActivatePane { pane: usize },
    /// Close pane `pane` (0-based index in the active tab) through `close_split_pane`; a locked
    /// tab and the last remaining pane are refused.
    ClosePane { pane: usize },
    /// Close the application.
    Quit,
}

/// A command plus the channel its answer goes back on.
pub struct Request {
    pub command: Command,
    reply: Sender<Value>,
}

/// The installed bridge, if `--debug-bridge` was passed.
struct Bridge {
    requests: Mutex<Receiver<Request>>,
}

static BRIDGE: OnceLock<Bridge> = OnceLock::new();

/// Start listening, and return the port that was actually bound.
///
/// Port `0` asks the OS for a free one, which is what the driver uses when it does not care: the
/// answer is printed to the log and returned, so a parallel test run cannot collide with a developer's
/// own session.
pub fn install(port: u16) -> Result<u16, String> {
    if !cfg!(debug_assertions) {
        return Err(
            "--debug-bridge is a development tool and is not compiled into a release build. Use \
             `just debug-dev --debug-bridge <port>`."
                .to_owned(),
        );
    }
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .map_err(|error| format!("could not bind the debug bridge on port {port}: {error}"))?;
    let local_port = listener
        .local_addr()
        .map_err(|error| format!("the debug bridge bound but has no address: {error}"))?
        .port();
    let (sender, receiver) = mpsc::channel::<Request>();
    thread::Builder::new()
        .name("inkvault-debug-bridge".to_owned())
        .spawn(move || accept_loop(listener, sender))
        .map_err(|error| format!("could not start the debug bridge thread: {error}"))?;
    let _ = BRIDGE.set(Bridge {
        requests: Mutex::new(receiver),
    });
    tracing::info!(target: "inkvault::debug", port = local_port, "debug bridge listening");
    Ok(local_port)
}

/// Whether a bridge is installed, so the window's pump can skip the work in an ordinary run.
#[must_use]
pub fn installed() -> bool {
    BRIDGE.get().is_some()
}

/// The next command, if the driver sent one.
pub fn take_command() -> Option<Request> {
    let bridge = BRIDGE.get()?;
    let requests = bridge
        .requests
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    requests.try_recv().ok()
}

/// Answer one command. The driver is blocked on this, so a reply is owed for every request —
/// including the ones the window refuses.
pub fn reply(request: Request, answer: Value) {
    let _ = request.reply.send(answer);
}

fn accept_loop(listener: TcpListener, sender: Sender<Request>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let sender = sender.clone();
        let _ = thread::Builder::new()
            .name("inkvault-debug-connection".to_owned())
            .spawn(move || serve_connection(stream, sender));
    }
}

fn serve_connection(stream: TcpStream, sender: Sender<Request>) {
    let Ok(read_half) = stream.try_clone() else {
        return;
    };
    let mut writer = stream;
    let mut lines = BufReader::new(read_half);
    let mut line = String::new();
    loop {
        line.clear();
        match lines.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if line.trim().is_empty() {
            continue;
        }
        let answer = match parse_command(&line) {
            Ok(command) => {
                let (reply_sender, reply_receiver) = mpsc::channel();
                if sender
                    .send(Request {
                        command,
                        reply: reply_sender,
                    })
                    .is_err()
                {
                    json!({"ok": false, "error": "the window is gone"})
                } else {
                    match reply_receiver.recv_timeout(REPLY_TIMEOUT) {
                        Ok(value) => value,
                        Err(RecvTimeoutError::Timeout) => {
                            json!({"ok": false, "error": "the window did not answer in time"})
                        }
                        Err(RecvTimeoutError::Disconnected) => {
                            json!({"ok": false, "error": "the window dropped the request"})
                        }
                    }
                }
            }
            Err(error) => json!({"ok": false, "error": error}),
        };
        let mut encoded = answer.to_string();
        encoded.push('\n');
        if writer.write_all(encoded.as_bytes()).is_err() {
            return;
        }
        let _ = writer.flush();
    }
}

/// The wire form, kept separate from [`Command`] so the public command type cannot be constructed
/// with a field the protocol does not have.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum WireCommand {
    State,
    Type {
        text: String,
    },
    Key {
        stroke: String,
    },
    Resize {
        width: f32,
        height: f32,
    },
    Click {
        x: f32,
        y: f32,
    },
    Paste {
        text: String,
    },
    Drag {
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
    },
    Wheel {
        dx: f32,
        dy: f32,
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
    },
    OpenInSplit {
        path: String,
    },
    ActivatePane {
        pane: usize,
    },
    ClosePane {
        pane: usize,
    },
    Quit,
}

fn parse_command(line: &str) -> Result<Command, String> {
    let value: serde_json::Value =
        serde_json::from_str(line).map_err(|error| format!("bad request: {error}"))?;
    // Internally tagged enums do not apply `deny_unknown_fields` to their unit variants, so the
    // extra field has to be rejected here. Keeping the wire vocabulary closed is what lets a typo
    // (`resize` misspelled, an old field left in a script) fail loudly instead of being ignored.
    let object = value
        .as_object()
        .ok_or_else(|| "bad request: expected a JSON object".to_owned())?;
    let command = object
        .get("cmd")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "bad request: missing cmd".to_owned())?;
    let fields: &[&str] = match command {
        "state" | "quit" => &["cmd"],
        "type" => &["cmd", "text"],
        "key" => &["cmd", "stroke"],
        "resize" => &["cmd", "width", "height"],
        "click" => &["cmd", "x", "y"],
        "paste" => &["cmd", "text"],
        "drag" => &["cmd", "from_x", "from_y", "to_x", "to_y"],
        "wheel" => &["cmd", "dx", "dy", "x", "y"],
        "open_in_split" => &["cmd", "path"],
        "activate_pane" | "close_pane" => &["cmd", "pane"],
        _ => return Err(format!("bad request: unknown command {command:?}")),
    };
    if let Some(extra) = object
        .keys()
        .find(|field| !fields.contains(&field.as_str()))
    {
        return Err(format!(
            "bad request: unknown field {extra:?} for {command}"
        ));
    }
    let wire: WireCommand =
        serde_json::from_value(value).map_err(|error| format!("bad request: {error}"))?;
    Ok(match wire {
        WireCommand::State => Command::State,
        WireCommand::Type { text } => Command::Type { text },
        WireCommand::Key { stroke } => Command::Key { stroke },
        WireCommand::Resize { width, height } => {
            if !(width.is_finite() && height.is_finite()) || width <= 0.0 || height <= 0.0 {
                return Err("resize needs a positive width and height".to_owned());
            }
            Command::Resize { width, height }
        }
        WireCommand::Click { x, y } => {
            if !(x.is_finite() && y.is_finite()) || x < 0.0 || y < 0.0 {
                return Err("click needs a position inside the window".to_owned());
            }
            Command::Click { x, y }
        }
        WireCommand::Paste { text } => {
            if text.is_empty() {
                return Err("paste needs non-empty text".to_owned());
            }
            Command::Paste { text }
        }
        WireCommand::Drag {
            from_x,
            from_y,
            to_x,
            to_y,
        } => {
            if !(from_x.is_finite() && from_y.is_finite() && to_x.is_finite() && to_y.is_finite())
                || from_x < 0.0
                || from_y < 0.0
                || to_x < 0.0
                || to_y < 0.0
            {
                return Err("drag needs positions inside the window".to_owned());
            }
            Command::Drag {
                from_x,
                from_y,
                to_x,
                to_y,
            }
        }
        WireCommand::Wheel { dx, dy, x, y } => {
            if !(dx.is_finite() && dy.is_finite()) {
                return Err("wheel needs a finite dx and dy".to_owned());
            }
            match (x, y) {
                (None, None) => Command::Wheel {
                    dx,
                    dy,
                    x: None,
                    y: None,
                },
                (Some(x), Some(y)) => {
                    if !(x.is_finite() && y.is_finite()) || x < 0.0 || y < 0.0 {
                        return Err("wheel needs a position inside the window".to_owned());
                    }
                    Command::Wheel {
                        dx,
                        dy,
                        x: Some(x),
                        y: Some(y),
                    }
                }
                _ => return Err("wheel needs both x and y or neither".to_owned()),
            }
        }
        WireCommand::OpenInSplit { path } => {
            if path.trim().is_empty() {
                return Err("open_in_split needs a vault-relative path".to_owned());
            }
            Command::OpenInSplit { path }
        }
        WireCommand::ActivatePane { pane } => Command::ActivatePane { pane },
        WireCommand::ClosePane { pane } => Command::ClosePane { pane },
        WireCommand::Quit => Command::Quit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_documented_request_parses() {
        assert_eq!(parse_command(r#"{"cmd":"state"}"#), Ok(Command::State));
        assert_eq!(
            parse_command(r#"{"cmd":"type","text":"потмо "}"#),
            Ok(Command::Type {
                text: "потмо ".to_owned()
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"key","stroke":"cmd-z"}"#),
            Ok(Command::Key {
                stroke: "cmd-z".to_owned()
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"resize","width":900,"height":700}"#),
            Ok(Command::Resize {
                width: 900.0,
                height: 700.0
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"wheel","dx":0,"dy":-120}"#),
            Ok(Command::Wheel {
                dx: 0.0,
                dy: -120.0,
                x: None,
                y: None,
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"wheel","dx":0,"dy":-120,"x":980,"y":420}"#),
            Ok(Command::Wheel {
                dx: 0.0,
                dy: -120.0,
                x: Some(980.0),
                y: Some(420.0),
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"open_in_split","path":"notes/second.md"}"#),
            Ok(Command::OpenInSplit {
                path: "notes/second.md".to_owned()
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"activate_pane","pane":1}"#),
            Ok(Command::ActivatePane { pane: 1 })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"close_pane","pane":0}"#),
            Ok(Command::ClosePane { pane: 0 })
        );
        assert_eq!(parse_command(r#"{"cmd":"quit"}"#), Ok(Command::Quit));
    }

    #[test]
    fn paste_and_drag_parse_and_refuse_bad_positions() {
        assert_eq!(
            parse_command(r#"{"cmd":"paste","text":"one\ntwo"}"#),
            Ok(Command::Paste {
                text: "one\ntwo".to_owned()
            })
        );
        assert_eq!(
            parse_command(r#"{"cmd":"drag","from_x":10,"from_y":20,"to_x":140,"to_y":20}"#),
            Ok(Command::Drag {
                from_x: 10.0,
                from_y: 20.0,
                to_x: 140.0,
                to_y: 20.0,
            })
        );
        assert!(parse_command(r#"{"cmd":"paste"}"#).is_err());
        assert!(parse_command(r#"{"cmd":"paste","text":""}"#).is_err());
        assert!(
            parse_command(r#"{"cmd":"drag","from_x":-1,"from_y":0,"to_x":1,"to_y":1}"#).is_err()
        );
        assert!(parse_command(r#"{"cmd":"drag","from_x":0,"from_y":0,"to_x":1}"#).is_err());
        assert!(
            parse_command(r#"{"cmd":"drag","from_x":0,"from_y":0,"to_x":1,"to_y":1,"extra":2}"#)
                .is_err()
        );
    }

    #[test]
    fn a_request_the_protocol_does_not_have_is_an_error_not_a_default() {
        assert!(parse_command(r#"{"cmd":"click","x":1}"#).is_err());
        assert!(parse_command(r#"{"cmd":"state","extra":1}"#).is_err());
        assert!(parse_command(r#"{"cmd":"resize","width":0,"height":700}"#).is_err());
        assert!(parse_command(r#"{"cmd":"wheel","dx":0}"#).is_err());
        assert!(parse_command(r#"{"cmd":"wheel","dx":0,"dy":-120,"x":980}"#).is_err());
        assert!(parse_command(r#"{"cmd":"wheel","dx":0,"dy":-120,"x":-4,"y":10}"#).is_err());
        assert!(parse_command(r#"{"cmd":"open_in_split"}"#).is_err());
        assert!(parse_command(r#"{"cmd":"open_in_split","path":"  "}"#).is_err());
        assert!(parse_command(r#"{"cmd":"open_in_split","path":"a.md","extra":1}"#).is_err());
        assert!(parse_command(r#"{"cmd":"activate_pane"}"#).is_err());
        assert!(parse_command(r#"{"cmd":"activate_pane","pane":-1}"#).is_err());
        assert!(parse_command(r#"{"cmd":"close_pane","pane":1.5}"#).is_err());
        assert!(parse_command("not json").is_err());
    }

    #[test]
    fn a_negative_or_nan_resize_is_refused_before_it_reaches_the_window() {
        assert!(parse_command(r#"{"cmd":"resize","width":-1,"height":700}"#).is_err());
        assert!(parse_command(r#"{"cmd":"resize","width":"wide","height":700}"#).is_err());
    }
}
