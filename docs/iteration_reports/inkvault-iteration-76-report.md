# InkVault — Iteration 76 report

**Status:** **SUCCESS.** Both brief items are implemented, gated and documented. Edge Read Aloud
works again — the live endpoint was measured before and after — and every plugin network request can
now go through a proxy the reader types into Settings → Read Aloud. One item is honestly **not
verified**: a live WebSocket run *through* the local proxy, for an environment reason given in §6.

**Task:** (1) our `plugins/read-aloud` WASM plugin carries a clone of the Edge TTS protocol copied
from `edge-tts` 7.2.8, and the reader reports that Edge now **cuts the connection** — bring the
plugin up to the network behaviour of `edge-tts>=7.3.1`, using the reference project
(`~/yt_subs`, `docs/iteration_reports/yt_subs_api18-iteration-4-report.md`) as a lead;
(2) implement, for **every** plugin that uses the network, the ability to set a **SOCKS proxy**,
including entering it in the InkVault interface (in the TTS plugin's settings). Clarification from
the reader during the iteration: a proxy address that is **absent or malformed is ignored and the
request goes direct**, and the settings row shows which state it is in — **yellow** when the address
is bad, ordinary grey when it is good.

**Baseline:** clean tree, HEAD = `2c83819` (iteration 75). Baseline gates: `cargo check` 0 errors,
clippy clean, `fmt --check` clean, `cargo test --workspace` **899 passed / 0 failed**, source audit
`PASS=705 FAIL=1` exit 127 (the long-standing read-only-lock guard, aborting at the Iteration-50
Python body).

**Design record:** **ADR-0097** (the Edge token is generation 2; a proxy that cannot be used means a
direct connection). It **extends** ADR-0019/ADR-0020 and replaces no rule, so no `Supersedes` is
owed. The TTS supplement had already flagged this risk (§14.2: "auth/DRM/token details могут
измениться", and item 4 of its fast-moving facts), so no architectural document needed a correction.

---

## 1. Item 1 — the Edge provider speaks the protocol the service now accepts

### 1.1 What was wrong, measured rather than assumed

Every build up to iteration 75 sent the **v1** `Sec-MS-GEC` token: the bare SHA-256 of
`(ticks + TrustedClientToken)` under `Sec-MS-GEC-Version=1-143.0.3650.75`. Three WebSocket sessions
were opened against the live endpoint with identical SSML and headers, varying only the token:

| Token | Version | Text | Result |
|---|---|---|---|
| v1 — **what the plugin sent** | `1-143.0.3650.75` | short | **HTTP 403** at the handshake, 0 bytes |
| `drm.generate_sec_ms_gec_v2()` | `2-143.0.3650.75` | short | **OK**, 20 448 bytes |
| same v2 token | `2-143.0.3650.75` | 2 600 chars / **4 768 UTF-8 bytes** | **OK**, 1 479 312 bytes |

Two conclusions, both load-bearing:

- **The breakage is the token.** Row 1 is the plugin's exact construction and it is refused. This is
  the "сервера обновили" the reader reported.
- **The 4 096-byte rule in the reference report is not a server-side per-session limit.** Row 3 sent
  4 768 bytes of SSML in one session and got 1.4 MB of audio. So the plugin deliberately did **not**
  grow a text splitter: the host's `PROVIDER_MAX_SEGMENT_CHARS = 1200` stays the only chunking
  authority, and a second one would be a parallel mechanism for a problem that does not exist. The
  reference document states the opposite; a document is not evidence.

### 1.2 What was implemented

`plugins/read-aloud/src/lib.rs`:

- `edge_gec()` → the generation-2 token `<16 hex>-<64 hex>`, and the URL now asks for
  `Sec-MS-GEC-Version={EDGE_GEC_GENERATION}-{EDGE_VERSION}` with `EDGE_GEC_GENERATION = "2"`.
- The digest behind it is a **deliberately non-standard** SHA-256, ported from `edge_tts/drm.py`:
  `edge_seed_state` (a bespoke initial state over the salt's first seven bytes — one compression
  entered at round **14** with round constant 14 replaced, over a block whose first fourteen words
  are constants) and `edge_token_digest` (the ordinary compression with the padding's bit-length
  forged to `8 * (len + 57)`). `cs64_digest` is the 16-hex half, transcribed constant for constant.
- The port **shares** `edge_compress` and `edge_expand_schedule` with the pre-existing standard
  `sha256` instead of duplicating them, and the round-constant table now has one definition in the
  file.

### 1.3 The port is pinned by the reference implementation's own answers

`edge_token_matches_the_reference_implementation` compares six fixed seconds against vectors produced
by `edge_tts` 7.3.1's `drm.generate_sec_ms_gec_v2` — including a same-bucket pair. This is the only
honest way to know a transcription of a bespoke hash is right: a single wrong constant still yields
64 well-formed hex characters. The first draft **failed** this test — `edge_token_digest` replaced
the state with the compression's output instead of adding it (the feed-forward step). That is exactly
the mistake the vectors exist for.

Two more tests: `edge_token_is_constant_inside_a_five_minute_bucket` (three assertions, so the
five-minute floor is observable rather than merely "a different wrong token") and
`edge_request_declares_the_v2_token_version` (the URL carries `=2-…`, forbids `=1-`, and the token in
the path is well-formed).

### 1.4 The one thing that cannot be done, and why

`edge-tts` corrects **clock skew** by re-deriving the token from the `Date` header of a 403. A guest
here is a pure `prepare`/`finish` pair with no network access of its own, so it has nothing to read a
header from. Recorded as a limitation rather than worked around with a second, local notion of "now".

## 2. Item 2 — a proxy for every plugin network request

### 2.1 The surface

`curl` and `tungstenite` appear in exactly one file — `crates/app/src/plugins/tts_host.rs`.
`transform.rs` (markdown-cleanup) and `automation/` declare no network origin. So "every plugin that
uses the network" is exactly the TTS host edge, and one implementation covers all five providers.
Both transports were proxy-hostile: HTTP passed `--noproxy *` explicitly, and
`tungstenite::connect_with_config` opens its own TCP socket with no seam for a tunnel.

### 2.2 `crates/app/src/plugins/proxy.rs` (new)

- `resolve_proxy(raw) -> ProxyState` with three answers: `Unset` (empty), `Invalid { reason }`
  (malformed), `Ready(Proxy)`. `configured()` is the single question the transports ask, so
  "no proxy" and "a bad proxy" are the same answer downstream — a direct connection — and the
  difference lives only in what the reader is told.
- `ProxyState::hint()` produces the settings row's line and its warning flag, so the wording is a
  property of the resolution and is testable without a window.
- `connect_through(proxy, host, port, timeout)` opens the socket: direct, SOCKS5 (`socks5`), SOCKS5
  with remote DNS (`socks5h`), or HTTP `CONNECT`. A handshake failure is an error with the proxy's
  own reason ("the ruleset forbids it"), never a silent direct retry.
- Accepted forms: `socks5://host:port`, `socks5h://host:port`, `http://host:port`, and a bare
  `host:port` (read as `socks5h://host:port`). `curl` also understands `socks4` and an `https` proxy,
  but the WebSocket tunnel would not, and a setting that works for the HTTP providers and silently
  does not for Edge would be worse than one refused up front.

### 2.3 The two transports

- **HTTP**: `curl --proxy <url>` replaces `--noproxy *` when a proxy is configured. The two are
  contradictory and curl honours the exclusion, so they are never both passed. With no proxy,
  `--noproxy *` stays: it is what keeps an ambient `http_proxy` from taking over a request the host
  is accountable for.
- **WebSocket**: `tungstenite::connect_with_config` opens its own socket, but
  `tungstenite::client_tls_with_config` accepts any `Read + Write` stream and wraps it in TLS itself
  with the **same** default configuration the direct path builds (rustls over the native root store —
  checked against 0.30's own `wrap_stream`). So `connect_websocket` opens the socket through
  `connect_through` and hands it over: the HTTP upgrade, the TLS settings and the no-redirect policy
  stay tungstenite's, and **no new dependency was added**.
- The proxy rides on `PluginTtsBackend`, so the host has one network edge and no call site can forget
  it. `checked_origin` still runs first: a proxy changes *how* the socket is opened, never *who* may
  be contacted.

### 2.4 The setting and the row

- `ReadAloudSettings::network_proxy: String` — additive, `#[serde(default)]`, schema unchanged. It is
  stored exactly as typed and only bounded (512 bytes, at a character boundary); normalization does
  **not** repair it, because repairing would edit the reader's text under them and clearing it would
  make a typo look like a deliberate "no proxy".
- The row is the shell's **existing** single-line field: `FilterTarget::ReadAloudProxy`, the fourth
  target of `ui::filter_field`, painted by the same `render_filter_field`. The caret, the UTF-16
  selection, the drag, the clipboard and the IME are the ones the sidebar filter already uses — a
  second editor built for one settings row would be a parallel mechanism for something that works.
  What that target does not have is a list: `matches` and `match_range` are never asked of it.
- Under it, the hint: **grey** when the address is usable (naming it, and stating that a dead proxy
  fails the request rather than falling back), **yellow** when it is malformed (with the reason and
  the fact that requests still go direct), and a plain grey sentence when the field is empty.
- One writer: `sync_read_aloud_proxy` copies the field into the setting on every edit (in memory), and
  the file write is deferred to the moment the field is *done* — Escape, the panel closing, or another
  field taking the keyboard. `persist_app_settings` also rewrites the vault's presentation metadata,
  and one settings write plus one vault write per character is not what a text field costs anywhere
  else in this shell. The in-memory value is live, so the hint and the next synthesis see it at once.

## 3. Files changed and added

| File | Change |
|---|---|
| `plugins/read-aloud/src/lib.rs` | v2 `Sec-MS-GEC` (`edge_gec`/`edge_gec_at`, `edge_token_digest`, `edge_seed_state`, `cs64_digest`, `edge_compress`, `edge_expand_schedule`); `EDGE_GEC_GENERATION`; 3 new tests; `sha256` shares the compression and the round-constant table; 4 pre-existing clippy errors fixed |
| `crates/app/src/plugins/proxy.rs` | **new** — parse/resolve/tunnel, `ProxyState::hint`, 12 tests |
| `crates/app/src/plugins/mod.rs` | declares `proxy`, re-exports `resolve_proxy` |
| `crates/app/src/plugins/tts_host.rs` | `PluginTtsBackend.proxy`; `curl --proxy` vs `--noproxy *`; `connect_websocket` + `TTS_WEBSOCKET_CONNECT_TIMEOUT` |
| `crates/app/src/plugins/read_aloud.rs` | test backend gains `proxy: None` |
| `crates/core/src/session.rs` | `ReadAloudSettings::network_proxy` + default + bounded normalization + 1 test |
| `crates/app/src/ui/filter_field.rs` | `FilterTarget::ReadAloudProxy` (ids, placeholder, tooltip, slot 3); module doc |
| `crates/app/src/ui/window/mod.rs` | the fourth field, its arrays (3→4), `filter_field(_mut)` arms, `sync_read_aloud_proxy` / `commit_read_aloud_proxy` / `release_read_aloud_proxy_field`, the commit hooks in `replace_filter_text` / `delete_filter_text` / `clear_filter` / `handle_filter_key` / `focus_filter` |
| `crates/app/src/ui/window/read_aloud.rs` | `render_read_aloud_proxy_setting`; the proxy read in `plugin_tts_backend`; the field released by the three panel closers |
| `docs/adr/0097-…md` | **new** ADR; `docs/adr/README.md` gains its line |
| `docs/working/inkvault-iteration-76-worklog.md` | **new** worklog |
| `CHANGELOG.md` | iteration 76 entry |

## 4. Verification

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | **PASS** |
| Types | `cargo check --workspace --all-targets` | **0 errors** |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** |
| Tests | `cargo test --workspace` | **912 passed / 0 failed** (899 before; +13: 12 proxy, 1 settings) |
| Plugin format | `just fmt-check` (plugins/read-aloud) | **PASS** |
| Plugin lints | `plugin-cargo.sh clippy … -D warnings` | **PASS** — was **red** at baseline (4 errors, §5) |
| Plugin tests | `plugin-cargo.sh test --locked` | **21 passed / 0 failed** (18 before; +3 Edge token tests) |
| Plugin build | `just build` (plugins/read-aloud) | **PASS** — preflight + `wasm32-wasip2 --release --locked` + `dist/` |
| Audit | `bash scripts/source-audit.sh` | **PASS=705 FAIL=1**, exit 127 — **byte-identical** to the stashed baseline (same numbers, same single FAIL, same abort line) |
| `cargo deny` | absent from the environment | **not-run** |

**Live measurements** (the ones that decide item 1):

| Probe | Result |
|---|---|
| `edge_tts.Communicate(...)` v2 token, direct | OK 20 448 bytes |
| hand-rolled WSS with the **v1** token the plugin sent | **403** |
| hand-rolled WSS with the v2 token, 4 768-byte SSML, one session | OK 1 479 312 bytes |
| `curl --proxy socks5h://127.0.0.1:2080 <https>` | 200 |
| `edge_tts.Communicate(..., proxy='socks5h://127.0.0.1:2080')` | reset by peer (see §6) |

**Old errors, listed separately.** The plugin crate's clippy was **already red** before this
iteration: `unnecessary_lazy_evaluations` in `edge_prepare` and three `chunks_exact_to_as_chunks` in
`sha256`. Established by `git stash push -- plugins/read-aloud/src/lib.rs` and re-running clippy (4
errors). They are fixed here, so the crate is green for the first time — they are **not** this
iteration's regressions.

**A defect in this iteration's own tests, found and fixed.** The first full test run hung for 15
minutes at ~0 % CPU. The cause was `the_connect_response_reader_stops_at_the_blank_line`: its fake
server waited for a `CONNECT` request before answering, while the reader under test only reads and
sends nothing — both ends waited on each other and the harness hung with them. Fixed, and every
socket in these tests now carries a 5 s read timeout so a script that waits for bytes nobody sends
fails the test instead of hanging the suite.

## 5. Commands

```
# gates (workspace)
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/source-audit.sh          # baseline: stash -u, run, pop, compare

# gates (plugin, standalone crate)
cd plugins/read-aloud && just fmt-check && just test && just build

# live check of the token (reference project's venv)
cd ~/Dev/yt_subs_api18 && ./.venv/bin/python -c "…edge_tts.Communicate(...).stream()…"
```

## 6. Not done, and limitations

- **A live WebSocket run through a proxy is not verified.** Both local proxy ports
  (`127.0.0.1:2080`, `:2081`) **reset the WebSocket handshake** at the time of measurement — with the
  reference library itself as well as with the hand-rolled probe — while plain HTTPS through the same
  ports returns 200. So the token measurements were taken direct (the stricter test anyway), and the
  proxy tunnel is covered by wire-level tests against a scripted proxy (greeting, `CONNECT` request
  byte for byte, refusal reasons, HTTP status handling) plus the fact that the HTTP path hands the
  address to `curl`'s own `--proxy`. To repeat it once a proxy carries WSS:
  `InkVault → Settings → Read Aloud → PROXY = socks5h://127.0.0.1:2080`, then start Read Aloud on a
  long note with the Edge provider.
- **Clock-skew correction is not implemented** (see §1.4) — the guest has no network access, and a
  wrong local clock is the one 403 the token alone cannot repair.
- **`cargo deny` was not run** — it is not installed in this environment.
- **The proxy row's live behaviour is verified by unit tests, not by hand.** The hint's three states
  and the resolution table are tested without a window; the row's painting, caret and paste ride the
  sidebar filter's existing, already-shipped machinery. Manual steps: open Settings → Read Aloud, type
  `socks5://127.0.0.1` (hint turns **yellow**, says requests go direct), then
  `socks5h://127.0.0.1:2080` (hint turns **grey**, names the address), then clear it (hint returns to
  the "no proxy address" sentence).
- `plugins/read-aloud/dist/` and `target/` are regenerated by `just build`; both are gitignored, so
  the repository carries no build output.

## 7. What matters for the next iteration

- **The token is a moving target.** It is pinned by vectors, so a *code* regression fails loudly, but
  a *service* change will not: a 403 at the handshake now means "re-derive the token from a fresh
  `edge-tts` release", and the checklist for doing it is in the reference report §7. The plugin
  cannot do the clock-skew half of that itself.
- **The proxy is per-setting, not per-origin.** One address covers all five providers. If a reader
  ever needs different routes for different providers, the seam is `PluginTtsBackend::proxy` — it is
  already per-backend, so only the source of the value would change.
- **`FilterTarget` is now four targets and three of them are filters.** The invariant tests
  (`every_target_has_a_distinct_prefix_placeholder_and_tooltip`) already cover the fourth; if a
  second non-filter row appears, the enum and that test are where the naming question should be
  settled rather than by growing a second editor.
