# ADR-0033: Iteration 42 Read Aloud instruction and VoxCPM continuity

**Status:** Accepted  
**Date:** 2026-09-14  
**Context:** ADR-0018/0019/0020/0021 and ADR-0032 remain authoritative for host-owned speech planning, bounded WASM transport and playback lifetime.

## Context

InkVault already carried a `style: option<string>` in `inkvault:tts-provider@0.1.0` and the bundled
OpenAI adapter already mapped it to `instructions`, but the host UI never exposed the persisted style
field and its default was empty. A long note is planned by InkVault into separate provider calls, so a
server that stabilizes randomness only inside one HTTP request cannot stop prosody/emotion drift
between those host-owned segments.

VoxCPM2's current upstream control mechanism is a natural-language parenthesized prefix prepended to
the text. The linked Vox server also accepts project extensions `language` and `seed`. Those fields
must not leak into requests sent to public OpenAI or arbitrary local OpenAI-compatible engines.

Markdown line endings also carry speech-relevant structure that can disappear at the TTS boundary:
a hard line ending expressed by trailing spaces, or a blank-line paragraph break, may otherwise leave
two fragments without terminal punctuation.

## Decision

- Keep `inkvault:tts-provider@0.1.0` unchanged. `style` remains the provider-facing instruction
  string; no new WASM ABI is introduced.
- App settings schema 11 gives legacy empty Read Aloud style a stable **Narrator** instruction.
  Sidebar presets cycle Narrator, Neutral, Calm, Expressive and Provider default. Unknown persisted
  values remain valid and are labelled Custom rather than rewritten.
- Changing reading style while playback/generation is active stops that generation before persisting
  the new value. Prefetched audio created with one instruction is never mixed into a new style.
- OpenAI-compatible request preparation inserts a period only at explicit speech boundaries that
  lack terminal punctuation: trailing spaces/tabs at line end, or the non-empty line immediately
  before a blank line. Existing sentence/clause punctuation is preserved.
- The public OpenAI provider stays on its documented schema. Local non-Vox loopback engines also stay
  generic. Only `loopback-openai` with model `voxcpm2` receives InkVault's `language` and `seed`
  extensions.
- For VoxCPM2, Russian is inferred only when Cyrillic strongly dominates the bounded segment; no
  Latin-script language is guessed because forcing English would be incorrect for many languages.
- The Vox continuity seed is deterministic over model, voice, style and inferred/explicit language,
  while intentionally excluding segment text. Separate chunks from one stable configuration therefore
  share the same non-zero stochastic anchor; changing voice/model/style/language changes the anchor.
- The server remains responsible for interpreting `instructions` and language hints. InkVault does
  not encode Vox-specific parenthesized control text into `input` itself.

## Consequences

Read Aloud gets a user-visible speaking-mode selector and a narrator default without a breaking plugin
ABI. VoxCPM2 receives the same style and stochastic anchor across host-planned chunks, while public
OpenAI and other loopback TTS engines are not exposed to unknown request fields. Explicit Markdown
hard/paragraph boundaries gain a punctuation cue before synthesis without rewriting ordinary line
wraps or already-punctuated text.

The stable seed reduces stochastic discontinuity but cannot guarantee identical emotion at every
model boundary; reference-audio quality and model behavior remain material. Target-platform audio
listening is still required in addition to compile/unit checks.
