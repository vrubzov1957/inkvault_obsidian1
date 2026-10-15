# ADR-0097 — Iteration 76: the Edge token is generation 2, and a proxy that cannot be used means a direct connection

**Status:** accepted

**Extends ADR-0019 / ADR-0020** (the Read Aloud WASM provider boundary and the bounded TTS provider
transport). Nothing about the boundary changes: a guest still declares a plan and never touches a
socket, the host still owns every byte that leaves the machine, and the origin policy still decides
*who* may be contacted. What changes is **what the host sends** (a different `Sec-MS-GEC` token) and
**how the socket is opened** (through a proxy the reader configures). No rule is replaced; no
`Supersedes` is owed.

The TTS supplement (`docs/architecture/inkvault-tts-read-aloud-plugin-supplement-v1.md`) predicted
both halves of this in §14.2 — "protocol может измениться; auth/DRM/token details могут измениться"
— and lists "Edge Read Aloud protocol/token generation" among its fast-moving facts. That document
therefore needed no correction; the facts it warned about are recorded here instead.

---

## Context

**The breakage.** Edge Read Aloud synthesis stopped working for the reader: the connection was cut
off. Every InkVault build up to iteration 75 sent the *v1* `Sec-MS-GEC` token — the bare SHA-256 of
`(ticks + TrustedClientToken)` — under `Sec-MS-GEC-Version=1-143.0.3650.75`. Measured against the
live endpoint, that construction is now answered with **HTTP 403 at the WebSocket handshake**, while
the `edge-tts` 7.3.1 token — `<16 hex>-<64 hex>`, version `2-143.0.3650.75` — is accepted and
synthesises audio. The reference project (`~/yt_subs`) reached the same conclusion; its
report is a lead, and the 403 was re-measured here rather than taken on trust.

**The second half of the reference report did not survive measurement.** It states that each SSML
session serves at most 4 096 bytes of UTF-8. A single session carrying 4 768 bytes of SSML returned
1 479 312 bytes of audio. So the plugin must *not* grow a second text splitter: the host's
`PROVIDER_MAX_SEGMENT_CHARS = 1200` is the only chunking authority, and a second one would be a
parallel mechanism for a problem that does not exist. A document is not evidence.

**The gap the reader asked to close.** A reader behind a filtered network or a corporate proxy has
no way to reach a TTS endpoint. `crates/app/src/plugins/tts_host.rs` was the *only* place plugin
network traffic exists — `curl` for HTTP, `tungstenite` for WebSocket — and both were proxy-hostile:
HTTP passed `--noproxy *` explicitly, and `tungstenite::connect_with_config` opens its own TCP
socket with no seam for a tunnel.

## Decision

**D1 — the token is generation 2, transcribed, and pinned by vectors.** `edge_gec` builds
`<cs64>-<sha256>` with `Sec-MS-GEC-Version=2-…`. The digest is a **deliberately non-standard**
SHA-256: a bespoke initial state derived from the salt's first seven bytes (entered at round 14 with
round constant 14 replaced, over a block whose first fourteen words are constants), then the
ordinary compression function with the padding's bit-length forged to `8 * (len + 57)`. This is a
transcription of `edge_tts/drm.py`, not an implementation to tidy: every constant is part of the
answer, and a single wrong one still yields 64 plausible-looking hex characters. The port is
therefore pinned by **known-answer vectors produced by that library** for six fixed seconds
(`edge_token_matches_the_reference_implementation`), plus a bucket test that makes the five-minute
floor observable and a URL test that forbids a regression to `=1-`.

The one thing this cannot do is the reference library's **clock-skew correction**: that is a
reaction to a 403 whose `Date` header arrives *after* a request, and a guest here is a pure
`prepare`/`finish` pair with no network access. Recorded as a limitation, not worked around with a
second, local notion of "now".

**D2 — one proxy setting, on the backend, resolved once.** `ReadAloudSettings::network_proxy` holds
the address as the reader typed it, and `plugins::proxy::resolve_proxy` turns it into
`Unset` / `Invalid { reason }` / `Ready(Proxy)` when the backend is built. The resolved value rides
on `PluginTtsBackend`, so the host has one network edge and no call site can forget it.

**D3 — an unusable address is not an error.** An empty field and a malformed one both mean a direct
connection; the difference is only what the settings row says. A reader who mistypes a port must not
lose a read-aloud session to it, and a synthesis failure is a terrible way to learn about a typo. The
value is stored verbatim — normalization bounds its length and does not repair it — because repairing
it would edit the reader's text under them and clearing it would make a typo look like a deliberate
"no proxy".

**D4 — the address is a record, the field is an editor, and the arrow points one way.** The settings
row is the shell's existing single-line field (`FilterTarget::ReadAloudProxy`, the fourth target of
`ui::filter_field`) — the caret, the UTF-16 selection, the drag, the clipboard and the IME are the
ones the sidebar filter already uses, because a second editor built for one settings row would be a
parallel mechanism for something that already works. Every edit copies the field's text into the
setting through one helper, `sync_read_aloud_proxy`, so there is one direction of truth. What that
target does *not* have is a list: `matches` and `match_range` are never asked of it.

**D5 — the two transports agree on the same three schemes.** Only `socks5`, `socks5h` and `http` are
accepted, because those are the three tunnels `connect_through` implements and the three `curl` is
handed. `curl` also understands `socks4` and an `https` proxy, but a setting that works for the HTTP
providers and silently does not for the Edge WebSocket provider would be worse than one refused up
front, in the hint, in the reader's own words. A bare `host:port` is read as `socks5h://host:port`:
the setting exists to reach a SOCKS proxy, and remote DNS is the form that works when the destination
is the reason a proxy was needed at all.

**D6 — the WebSocket transport tunnels the socket, not the protocol.** `tungstenite`'s
`connect_with_config` opens its own `TcpStream`, but its `client_tls_with_config` accepts any
`Read + Write` stream and wraps it in TLS itself with the same default configuration the direct path
builds (rustls over the native root store — checked against 0.30's own `wrap_stream`). So the tunnel
is opened by the host and the socket handed over: the HTTP upgrade, the TLS settings and the
no-redirect policy stay tungstenite's, and **no new dependency is added**.

**D7 — a proxy never widens the origin policy.** `checked_origin` still runs first and the tunnel's
target is the manifest origin's own host and port. A proxy changes *how* the socket is opened, never
*who* may be contacted. A hand-edited settings file cannot inject anything either: an address
containing whitespace or a control character is `Invalid`, and an `Invalid` address is never passed
to `curl` as an argument.

## Consequences

- Edge Read Aloud works again, and the token is pinned by vectors that fail if any constant drifts.
- Every plugin network request — HTTP and WebSocket, all five providers — can go through one proxy
  the reader types into the Read Aloud settings, and the row states which of the three states it is
  in: nothing configured (grey), something unusable (yellow, with the reason), or an address in
  force (grey, naming the address).
- A wrong address costs a direct connection and a yellow line, never a failed request.
- The plugin's clippy was red before this iteration (four pre-existing errors: one
  `unnecessary_lazy_evaluations` and three `chunks_exact_to_as_chunks` in `sha256`). They are fixed
  here, so the crate is green for the first time — reported as pre-existing, not as this iteration's
  regressions.
- The proxy's live end-to-end run through `socks5h://127.0.0.1:2080` is **not verified**: both local
  proxy ports reset the WebSocket handshake at the time of measurement, with the reference library
  as well as with the hand-rolled probe, while plain HTTPS through the same ports returns 200. The
  tunnel is therefore covered by wire-level tests against a scripted proxy and by the manual steps in
  the iteration report.
