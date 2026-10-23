# ADR-0182: Iteration 95 — a refused window asks the holder over a loopback socket

- Status: Accepted
- Date: 2026-10-24

## Context

[ADR-0181](0181-iteration-95-the-vault-lock-is-taken-before-the-vault-is-touched.md) gives a refused
instance the holder's pid. The reader's request was specific: a "switch to that window" button, and
the landing screen closes itself if it was the window that tried to open the vault.

Nothing in gpui or in `std` raises *another process's* window. The two platform APIs that can name a
pid are `NSRunningApplication` (macOS) and `SetForegroundWindow` (Windows), and both are `unsafe`:
they would each need a module that opts back in to unsafe code. The workspace's lint is `deny`, and
the audit pins the exceptions to three named platform modules — the pasteboard reader, the media
session and the in-process spell checker. A fourth is a real cost, paid on two platforms, for one
button.

## Decision

**The holder publishes a loopback endpoint, and a refused instance sends it one line.**

- `crate::activation` binds `127.0.0.1:0` once per process, before the first window exists, and keeps
  the port. The listener is a named thread; every decision about windows is forwarded over an
  `async_channel` to a task on the foreground thread, because that is the only thread allowed to
  touch them.
- The token is generated per run from pid, port and a monotonic clock read, and is published in
  `owner.json`. A request carrying any other token is answered `{"ok":false}` and ignored.
- A request names a **vault**, not a window. The receiving side walks `cx.windows()`, downcasts to
  `WorkspaceWindow`, compares `vault_root_native()` and raises the match with `activate_window()` plus
  `cx.activate(true)`. A window *is* a vault, so the request never has to know what the holder's
  window list looks like.
- Every socket in the path sets a 400 ms read and write timeout. A stalled or hostile connection
  cannot park the accept loop, and no test in this area can hang.
- `request_activation` returns `true` only on an acknowledged answer. The caller uses that to decide
  whether to close the landing window: an unacknowledged request must leave it on screen, because
  closing it would leave the reader with no window at all.

**The endpoint never decides whether a vault may be opened.** That is the file lock's job. A forged
request can annoy the reader with a window that comes forward; it cannot open, close, write or unlock
anything, and it cannot be reached from another machine.

Rejected alternatives:

- **`NSRunningApplication` / `SetForegroundWindow`.** A fourth unsafe module, two platform
  implementations, and the same behaviour — for one button. The audit rule that has held for sixty
  iterations is worth more than the dependency-free-ness of a socket is worth less than it.
- **A `UNIX` domain socket.** Would need a second code path on Windows, where the equivalent is a
  named pipe; `127.0.0.1` is the one address family every target has.
- **Asking the OS to open a second instance's vault via a URL scheme.** Registers a document type,
  reorders the launch path, and still cannot distinguish "switch" from "open".
- **Not answering the request at all** (just raise the app). macOS activates an *application*, so a
  process with two windows would raise the wrong one; naming the vault is what makes it right.

## Consequences

- "Switch to that window" works on every platform the app ships for, with no new dependency
  (`std::net` plus the `async_channel` the workspace already had).
- A holder that was built before this endpoint existed publishes no port, and `can_activate()` says
  so: the UI offers "close it there and open this vault again" instead of a dead button. The three
  refusal sentences — no endpoint, no answer, older build — are separate messages because they ask
  the reader to do different things.
- The token is not cryptography and is not described as such. It stops an unrelated local process
  from raising a window; it does not authenticate the app to itself, and it is regenerated every
  launch so a stale record cannot be replayed.
- `a_request_is_answered_only_for_the_holders_token` and `a_record_without_an_endpoint_is_not_asked`
  pin the protocol over a real socket, with timeouts, in both directions.
