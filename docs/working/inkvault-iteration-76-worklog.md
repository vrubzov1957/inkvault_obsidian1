# InkVault — iteration 76 worklog

Two items, both about the plugin network edge: the Edge Read Aloud provider is broken because
Microsoft's read-aloud endpoint now requires a **v2 `Sec-MS-GEC` token**, and every plugin that
reaches the network must be able to go through a **SOCKS proxy** the reader types into the TTS
settings.

Repo state at start: clean tree, HEAD = `2c83819` (iteration 75, ADR-0095/0096).

Reference material: `~/yt_subs` (a Python project that hit the same breakage) and its
`docs/iteration_reports/yt_subs_api18-iteration-4-report.md`. That project's conclusion was reached
by measurement, so it is treated here as a *lead*, not as an authority: every claim below is
re-checked against the installed `edge-tts 7.3.1` source and against the live endpoint.

---

## 1. Task list, each with a checkable done-criterion

| # | Task | Done-criterion |
|---|---|---|
| 1 | Our Edge provider must speak the protocol the live server accepts | `plugins/read-aloud` computes `Sec-MS-GEC=<16 hex>-<64 hex>` and `Sec-MS-GEC-Version=2-143.0.3650.75`; a known-answer test pins the token for a fixed unix second against a vector produced by `edge_tts.drm`; the old `1-`/bare-SHA-256 form appears nowhere |
| 2 | A proxy can be configured for every plugin network request | `ReadAloudSettings` carries the address; the host resolves it to `Direct` / `Invalid(reason)` / `Ready`; the HTTP transport passes it to `curl` and the WebSocket transport tunnels through it; an empty **or malformed** address never fails a request — the request goes direct |
| 3 | The address is editable in the InkVault UI, with an honest status line | Settings → Read Aloud has a proxy row that can be typed into (caret, selection, paste, IME), and a hint under it: **grey** when the address is usable, **yellow** when it is malformed, and an explicit "working directly, no proxy" sentence when the field is empty |

---

## 2. Reconnaissance

### 2.1 What the live endpoint actually requires — measured

`edge_tts 7.3.1` is installed in the reference project's venv, so the protocol could be checked
against the real server rather than against memory. Three WebSocket sessions were opened against
`wss://speech.platform.bing.com/.../edge/v1` with the same SSML and the same headers, varying only
the token:

| # | Token | Version | Text | Result |
|---|---|---|---|---|
| A | `sha256(ticks + TRUSTED_CLIENT_TOKEN)` — **what our plugin sends today** | `1-143.0.3650.75` | short | **HTTP 403** at the WebSocket handshake, 0 bytes |
| B | `drm.generate_sec_ms_gec_v2()` | `2-143.0.3650.75` | short | **OK**, 20 448 bytes |
| C | same v2 token | `2-143.0.3650.75` | 2 600 chars / **4 768 UTF-8 bytes** | **OK**, 1 479 312 bytes |

Three consequences, all of them load-bearing:

1. **The breakage is the token, not the network.** A is our exact current construction and it is
   rejected with 403. This is the "сервера обновили" the reader reported.
2. **The 4 096-byte rule the reference report lists is not a server-side per-session limit.** C sent
   4 768 bytes of SSML in **one** session and got 1.4 MB of audio back. So the plugin must *not*
   grow a text splitter: the host's `PROVIDER_MAX_SEGMENT_CHARS = 1200` cap is the only chunking
   authority, and adding a second one would be a parallel mechanism for a problem that does not
   exist. (Recorded here because the reference document states the opposite, and a document is not
   evidence.)
3. **The proxy is not part of this bug.** The reference report says the same, and the measurement
   agrees: B and C ran **direct**.

### 2.2 The proxy through 2080/2081 resets WebSockets — an environment fact, recorded

`sing-box` is listening on `127.0.0.1:2080`, `*:2081` and `127.0.0.1:2085` on this machine. Plain
HTTPS through it works:

```
curl --proxy socks5h://127.0.0.1:2080 <voices/list>   -> 200
curl --proxy socks5h://127.0.0.1:2081 <voices/list>   -> 200
```

but the **WebSocket handshake** through either port is reset by the peer, with the reference
library itself, not only with the hand-rolled probe:

```
edge_tts.Communicate(..., proxy='socks5h://127.0.0.1:2080')  -> ClientOSError: [Errno 54] Connection reset by peer
edge_tts.Communicate(..., proxy='socks5h://127.0.0.1:2081')  -> ClientOSError: [Errno 54] Connection reset by peer
edge_tts.Communicate(...)                                    -> OK 20448 bytes
```

So the token measurements above were taken **direct**, which is the stricter test anyway (the
reference report's own experiment D found direct and proxied behaviour identical once the token was
right). The proxy path is therefore implemented from the protocol and unit-tested, and its live
end-to-end run is listed under "not verified" in the report with the exact command to repeat it.

### 2.3 The plugin's Edge provider (`plugins/read-aloud/src/lib.rs`, 1 431 lines)

`edge_prepare` (line 445) builds a `WebSocketPlan`: a `Path:speech.config` message and a
`Path:ssml` message, `completion_marker = "Path:turn.end"`. `edge_gec` (line 768) is the v1 token:

```rust
let ticks = ((secs + 11_644_473_600) / 300 * 300) * 10_000_000;
sha256(format!("{ticks}{EDGE_TOKEN}").as_bytes()) -> 64 hex chars
```

and the URL is built with `Sec-MS-GEC-Version=1-{EDGE_VERSION}`. Everything else — the calendar
conversion, the muid, the binary frame parsing in `edge_finish` — matches 7.3.1 and is left alone.

The one thing the plugin **cannot** do is the reference library's clock-skew correction: that is a
reaction to a 403 whose `Date` header arrives *after* a request, and a WASM guest here is a pure
`prepare`/`finish` pair with no network access of its own. Recorded as a limitation, not worked
around with a fake local clock read.

### 2.4 Where plugin network traffic lives (the whole surface)

`curl` and `tungstenite` appear in exactly one file: `crates/app/src/plugins/tts_host.rs`.
`transform.rs` (markdown-cleanup) and `automation/` declare no network origin. So "every plugin that
uses the network" is exactly the TTS host edge, and one implementation covers all of them.

- HTTP: `execute_http` (line 487) shells out to `curl` with `--noproxy *` — proxy use is *forbidden*
  today, not merely unsupported.
- WebSocket: `execute_websocket_inner` (line 735) calls `tungstenite::client::connect_with_config`,
  which resolves and connects the TCP socket itself. There is no seam for a proxy in that call.

`tungstenite 0.30` (pinned in `crates/app/Cargo.toml` with `handshake` + `rustls-tls-native-roots`)
does expose the seam: `tungstenite::client_tls_with_config(request, stream, config, None)` is public
and takes `S: Read + Write`, wrapping whatever stream it is given in TLS with its own default rustls
configuration. Passing a **proxy-tunneled `TcpStream`** there is the same code path
`connect_with_config` takes after its own `TcpStream::connect`, so no new dependency is needed.

### 2.5 Where a settings row can be typed into

The shell has exactly one single-line text field: `crates/app/src/ui/filter_field.rs`
(`FilterField` + `FilterTarget`), painted by the generic
`WorkspaceWindow::render_filter_field(target, row_height, cx)`, dispatched by
`active_filter_target()` / `replace_filter_text` / `handle_filter_key`, with caret blink, selection
painting, drag-select, clipboard and IME already wired. There is no other input widget in the app.

`FilterTarget::ALL` has three entries and the window's per-target arrays are `[_; 3]`
(`filter_bounds`, `filter_mouse_selection_anchor_utf16`).

The alternative — a second, purpose-built editor for one settings row — was rejected: it would be a
parallel mechanism for something that already exists and works, and the module's own doc says the
field "knows nothing about what it filters".

---

## 3. Plan

| # | Step | State |
|---|---|---|
| 1 | Plugin: `edge_gec` returns the v2 token; the bespoke digest + CS64 ported from `edge_tts/drm.py` | **done** |
| 2 | Plugin: known-answer tests from reference vectors | **done** (6 vectors, bucket test, URL test) |
| 3 | Host: `crates/app/src/plugins/proxy.rs` — parse, resolve, tunnel (SOCKS5 / SOCKS5h / HTTP CONNECT) | **done** |
| 4 | Host: `PluginTtsBackend.proxy`, `curl --proxy`, tunneled `client_tls_with_config` | **done** |
| 5 | Settings: `ReadAloudSettings::network_proxy` + normalisation | **done** |
| 6 | UI: `FilterTarget::ReadAloudProxy`, the row and its status hint | **done** |
| 7 | Docs: ADR-0097, CHANGELOG, report | **done** |
| 8 | Gates: fmt / check / clippy / test / wasm build / source-audit vs stashed baseline | **done** |

### 3.1 What the port actually is (the shape that mattered)

The reference digest is **not** SHA-256, and that was established by measurement before any Rust was
written. Modelling it in Python and bisecting against `edge_tts.drm` showed it is exactly:

1. a **bespoke initial state** over the salt's first seven bytes — one compression entered at round
   **14** with round constant 14 replaced by `0xC9DC06A7`, over a block whose first fourteen words
   are constants and whose last two are the seed bytes, added to the standard SHA-256 IV;
2. then the **ordinary** compression function over the rest, with the padding's bit-length forged to
   `8 * (len + 57)`.

That let `edge_compress` and `edge_expand_schedule` be *shared* with the existing standard `sha256`
rather than duplicated, and the round-constant table to have one definition in the file.

The first Rust draft still failed its own known-answer test: `edge_token_digest` **replaced** the
state with the compression's output instead of adding it (the feed-forward step). That is exactly
the class of mistake the vectors exist for — the output was 64 well-formed hex characters.

### 3.2 Two traps hit, both recorded

- **The bucket test's own arithmetic was wrong, not the code.** `edge_gec_at(1_760_000_300)` and
  `+399` differ because `1_760_000_100` is a bucket *start* only if it is a multiple of 300 — it is
  not (`300 × 5 866 667 = 1 760 000 100` is, but the boundary I picked was `+200` off it). The
  boundaries are now asserted (`bucket % 300 == 0`) before they are used.
- **`Borrowck` on the feed-forward loop.** `h.iter_mut().zip(edge_compress(h, …))` cannot borrow
  `h` mutably and by value at once; the working registers are computed first.

### 3.2b The first full test run deadlocked, and the cause was one of these tests

`cargo test --workspace` ran for 15 minutes at almost no CPU and produced nothing — the signature of
a *hung test*, not a slow build. It was: `the_connect_response_reader_stops_at_the_blank_line` had
its fake server read the `CONNECT` request **before** answering, while the reader under test only
ever *reads* and sends nothing. Both ends then waited on the other, forever, and because the harness
runs tests in threads the whole binary hung with them.

Two lessons, both now enforced in the code:

- the reader under test must not need a request to exist before it returns — the server writes the
  response immediately;
- **every** socket in these tests now carries a 5 s read timeout (`FakeProxy::start` sets one on the
  accepted socket; the reader test sets one on the client), so a script that waits for bytes nobody
  sends fails the test instead of hanging the suite. A test that can hang is worse than a test that
  fails: the failure names the file and line, the hang names nothing.

### 3.3 The plugin's clippy was already red

Baseline by `git stash push -- plugins/read-aloud/src/lib.rs` and re-running: **4 pre-existing
errors** (`unnecessary_lazy_evaluations` in `edge_prepare`; three `chunks_exact_to_as_chunks` in
`sha256`). They are not this iteration's, they are fixed anyway, and the crate is green for the first
time. `cargo deny` is absent → **not-run**.

### Decisions taken, and the risks they carry

- **No plugin-side text splitting.** Measured above: a 4 768-byte SSML session is accepted. The
  host's 1 200-char cap stays the only chunking authority.
- **One proxy setting for all TTS traffic**, not one per origin. The reader asked for "a proxy"; the
  host already has a single network edge, and per-origin proxies would be four more fields with no
  use case.
- **A malformed address is not an error.** It falls back to a direct connection, as specified. The
  only place the mistake surfaces is the yellow hint in the settings row — a failed synthesis is
  never the way a typo is reported.
- **Schemes are limited to what *both* transports implement**: `socks5://`, `socks5h://`, `http://`.
  `curl` also understands `socks4`/`https` proxies, but the WebSocket tunnel would not, and a setting
  that works for one provider and silently not for another is worse than one that is rejected up
  front (with the yellow hint).
- **The proxy never bypasses the origin policy.** It changes *how* the socket is opened, never *who*
  may be contacted: `checked_origin` still runs first, and the tunnel target is the manifest origin's
  own host and port.
- **What must not break:** the `mock` provider (offline), the three HTTP providers (Gemini, OpenAI,
  loopback) which must keep working with no proxy configured, and the read-aloud chunk/playback
  scheduler, which this iteration does not touch.

---

## 4. Verification log

| Command | Result |
|---|---|
| `edge_tts.Communicate(...)` live, v2 token, direct | OK 20 448 bytes |
| hand-rolled WSS with the **v1** token our plugin sends | **403** (root cause) |
| hand-rolled WSS with v2 token, 4 768-byte SSML, one session | OK 1 479 312 bytes |
| `edge_tts.Communicate(..., proxy=socks5h://127.0.0.1:2080)` | reset by peer (environment) |
| `curl --proxy socks5h://127.0.0.1:2080 <https>` | 200 |

### 4.1 Gates

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | PASS |
| Types | `cargo check --workspace --all-targets` | 0 errors |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| Tests | `cargo test --workspace` | **912 passed / 0 failed** (899 at baseline; +13) |
| Plugin fmt | `just fmt-check` | PASS |
| Plugin lints | `plugin-cargo.sh clippy --locked --all-targets -- -D warnings` | PASS (was red: 4 pre-existing, §3.3) |
| Plugin tests | `plugin-cargo.sh test --locked` | **21 passed / 0 failed** (18 at baseline; +3) |
| Plugin build | `just build` | PASS — preflight, `wasm32-wasip2 --release --locked`, `dist/` refreshed |
| Audit (with changes) | `bash scripts/source-audit.sh` | PASS=705 FAIL=1, exit 127 |
| Audit (changes stashed) | `git stash push -u` → run → `git stash pop` | PASS=705 FAIL=1, exit 127 — **identical** |
| `cargo deny` | absent | **not-run** |

The single audit FAIL is the long-standing read-only-lock guard and the exit 127 is the known
Iteration-50 Python body reaching the shell; both are byte-identical before and after, so no guard
needed re-pinning this iteration.

### 4.2 The one thing that is not verified

A live WebSocket run **through** the proxy. `127.0.0.1:2080` and `:2081` both reset the WSS
handshake at measurement time — with the reference library as well as with the hand-rolled probe —
while plain HTTPS through the same ports answers 200. The token work was therefore measured direct
(which is the stricter test), and the tunnel is covered by wire-level tests against a scripted proxy.
The repeatable manual step is in the iteration report §6.
