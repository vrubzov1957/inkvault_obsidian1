# InkVault — TTS / Read Aloud WASM Plugin Research v1

**Дата:** 2026-09-06  
**Статус:** research / architecture decision basis  
**Проект:** InkVault  
**Тема:** озвучивание Markdown-заметок с подсветкой текущего предложения и follow-scroll; WASM provider plugins; remote/local TTS backends  
**Команда:** 1–2 разработчика  
**Нормативный baseline:** `inkvault-implementation-foundation-handbook-v1.md`  
**Plugin baseline:** `inkvault-plugins-markdown-cleanup-supplement-v2.md`

> Этот документ не пересматривает foundation InkVault. Он решает только TTS/read-aloud surface через уже принятые ownership, GPUI/editor, DisplayMap и WASM-plugin boundaries.

---

# 0. Executive decision

## 0.1. Принятое решение

InkVault следует реализовать **Read Aloud как host-owned playback/presentation service с WASM `TtsProvider` plugins**.

Разделение:

```text
InkVault host
├─ SpeechProjection: Markdown/source -> speakable sentence segments
├─ SpeechSession: play/pause/next/previous/prefetch/cancel
├─ AudioPlayback: audio device + decoding + queue
├─ ReadAloudOverlay: source-range highlight
├─ FollowController: ensure current sentence visible
├─ ProviderTransport: bounded HTTP + secrets + permissions
└─ PluginRuntimeGateway
        │
        ▼
WASM TtsProvider
├─ provider-specific request serialization
├─ provider-specific response parsing
├─ voice/model/provider settings schema
└─ optional static voice catalog
```

**WASM plugin НЕ должен:**

- рисовать highlight;
- скроллить GPUI editor;
- владеть audio device;
- получать mutable `EditorDocument`;
- хранить source identity/revision как authority;
- открывать raw filesystem;
- запускать Python/CUDA/PyTorch процессы;
- получать unrestricted network/socket access;
- становиться вторым Markdown parser authority.

Главный invariant из plugin research сохраняется:

> **Core/App owns truth and safety. Plugins own optional behavior.**

## 0.2. Главная оптимизация scope

Для требуемого UX **«подсвечивать текущее предложение» не нужен универсальный word-level alignment**.

Host сам разбивает читаемый текст на:

```rust
SpeechSegment {
    id,
    source_range,
    spoken_text,
}
```

и синтезирует/проигрывает сегменты по одному.

Когда реальное воспроизведение `SpeechSegment #N` начинается, host:

1. ставит ephemeral highlight на его `source_range`;
2. при включённом follow-scroll делает range видимым;
3. при окончании переходит к следующему сегменту.

Поэтому:

- ElevenLabs character timestamps — полезное улучшение, но не requirement;
- Edge `SentenceBoundary`/`WordBoundary` — полезное улучшение, но не requirement;
- Google Cloud SSML timepoints — полезное улучшение, но не requirement;
- Gemini TTS сейчас не документирует timestamp/alignment API — это **не блокирует** Read Aloud;
- local Qwen/Higgs/Kokoro servers могут вообще отдавать только audio bytes.

Это самое важное решение v1: **sentence-level synchronization принадлежит host queue, а не конкретному TTS API**.

## 0.3. Изменение исходной гипотезы

**Меняется гипотеза «WASM read-aloud plugin сам управляет озвучкой, UI-follow и сетью» → «WASM реализует TTS-provider adapter; InkVault host управляет source mapping, playback, highlight, follow-scroll и transport policy».**

Почему:

- highlight и scroll зависят от authoritative `DocumentId + Revision + SourceOffset + DisplayMap`;
- audio device — platform/application resource;
- mutable UI/editor state уже принадлежит foreground app;
- network/secrets требуют отдельной capability boundary;
- существующий plugin research специально исключает arbitrary UI, raw core handles и live mutable resources;
- это сохраняет plugin API узким и делает ElevenLabs/Gemini/local providers взаимозаменяемыми.

---

# 1. Что уже задаёт архитектура InkVault

Текущий handbook фиксирует:

- canonical coordinates = UTF-8 `SourceOffset`;
- mutable `Document` foreground-owned;
- background work получает immutable snapshots;
- `DisplayMap` умеет переводить source ranges в visual geometry;
- UI callbacks не блокируют filesystem/SQLite/долгую работу;
- stale-capable background results обязаны иметь revision/generation;
- only app imports GPUI;
- Tokio/general async runtime не добавляется без ADR;
- network feature требует отдельного privacy/threat-model decision;
- no plugin/runtime/script surface без ADR.

Plugin Research v2 дополнительно фиксирует:

- WASM Component Model/WIT — preferred candidate **только после P0 PASS**;
- plugin UI — host-rendered/declarative;
- guest не получает mutable editor/core objects;
- v0.1 architecture предпочитает one-shot value-in/value-out;
- P0 intentionally не даёт network/secrets/background callbacks;
- network/secrets — отдельный поздний contract.

Следовательно, TTS — не «маленькая функция внутри уже готового DocumentTransform». Это **новый bounded plugin profile** после activation plugin platform.

---

# 2. Product contract: что должен видеть пользователь

Минимальный полезный UX:

1. Пользователь открывает Markdown note.
2. Вызывает `Read Aloud`.
3. Если есть selection — default scope = selection.
4. Иначе чтение начинается с sentence, содержащего caret, и идёт до конца документа.
5. Host начинает синтезировать первые предложения.
6. При старте звука текущее предложение подсвечивается поверх Live Preview.
7. Когда читается следующее предложение, highlight перемещается.
8. Если follow включён, viewport сдвигается только когда active sentence выходит из комфортной зоны.
9. Controls:
   - Play/Pause;
   - Previous sentence;
   - Next sentence;
   - Stop;
   - Follow on/off;
   - provider/voice;
   - speed/provider style — если поддерживается.
10. Manual scroll отключает follow до явного `Resume follow`.
11. Смена caret/selection сама по себе не влияет на playback.
12. Content edit invalidates speech snapshot и останавливает/паузит session с предложением перезапустить чтение.

### Почему edit должен инвалидировать session

Read Aloud plan привязан к:

```text
DocumentId D
Revision R
SpeechSegment source ranges
```

Если source изменён, старые byte ranges больше не являются безопасной визуальной привязкой.

V1 **не должен писать собственный edit-range rebasing engine** ради TTS.

Default:

> Любой content revision change для читаемого документа останавливает current read-aloud session, очищает queued audio и highlight.

Это простой deterministic behavior.

---

# 3. Host vs WASM: точная граница

## 3.1. Что обязательно host-owned

### A. `SpeechProjection`

Преобразует immutable document snapshot в speakable segments с source mapping.

```rust
pub struct SpeechPlan {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub segments: Arc<[SpeechSegment]>,
}

pub struct SpeechSegment {
    pub id: SpeechSegmentId,
    pub source: Range<SourceOffset>,
    pub text: Arc<str>,
    pub kind: SpeechSegmentKind,
}

pub enum SpeechSegmentKind {
    Prose,
    Heading,
    ListItem,
    Quote,
}
```

### B. `SpeechSession`

```rust
pub enum SpeechState {
    Idle,
    Preparing,
    Buffering,
    Playing,
    Paused,
    Finished,
    Error,
}
```

Хранит:

```rust
pub struct SpeechSession {
    pub generation: SpeechGeneration,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub provider_id: TtsProviderId,
    pub voice_id: String,
    pub current_segment: usize,
    pub follow: bool,
    pub state: SpeechState,
}
```

### C. `AudioPlayback`

Host открывает OS audio device, декодирует provider output и управляет playback queue.

### D. `ReadAloudOverlay`

Только app/GPUI знает, как рисовать ephemeral decoration над editor.

### E. `FollowController`

Только host знает viewport/list state и source→visual mapping.

### F. `ProviderTransport`

Host выполняет разрешённый HTTP request, inject'ит secret, соблюдает timeout/body caps и privacy policy.

### G. Settings/secrets UI

API key и endpoint settings — host-rendered settings; secrets — OS credential store.

## 3.2. Что принадлежит WASM provider

Provider plugin знает только TTS protocol:

- endpoint shape;
- model/voice names;
- request JSON/SSML;
- public headers;
- какой secret slot нужен;
- как разобрать response;
- какой audio format получен;
- provider-specific style options;
- статический voice catalog, если его достаточно.

Он **не знает** `DocumentId`, `Revision`, GPUI, scroll position или editor selection.

---

# 4. SpeechProjection: как читать Markdown без второго parser

## 4.1. Нельзя читать raw Markdown строкой

Плохой результат:

```text
# Heading
[OpenAI](https://...)
**important**
![[image.png]]
```

не должен озвучиваться буквально как Markdown punctuation/URL.

## 4.2. Не строить новый Markdown parser

У InkVault уже есть:

- tree-sitter Markdown syntax snapshot;
- wikilink overlay;
- projection semantics;
- source→visual mapping.

Следовательно, SpeechProjection должен использовать тот же semantic knowledge.

Рекомендуемое направление:

```text
MarkdownTree + wikilink overlay + source rope
                 │
                 ▼
          ProjectedTextRuns
             /        \
            v          v
      DisplayMap     SpeechProjection
```

То есть при возможности вынести из `DisplayMap::builder` маленький geometry-neutral слой:

```rust
pub enum ProjectedTextRun {
    Speakable { source: Range<SourceOffset> },
    Hidden { source: Range<SourceOffset> },
    Break,
}
```

DisplayMap добавляет style/geometry.

SpeechProjection собирает из `Speakable` run'ов plain text + source mapping.

Это лучше, чем дублировать правила Markdown в TTS plugin.

## 4.3. Default read semantics v1

Озвучивать:

- headings без `#`;
- paragraph prose;
- blockquote text без `>`;
- list item text без `-`, `*`, numbering punctuation;
- task text без `[ ]`/`[x]`;
- Markdown link label, но не destination URL;
- wikilink alias/target display text;
- inline code **content** без backticks.

По умолчанию не озвучивать:

- YAML frontmatter;
- fenced code blocks;
- raw HTML;
- image path/embed syntax;
- Markdown delimiters;
- generated hidden URL part.

Deferred:

- «read code» mode;
- special pronunciation of tables;
- math/LaTeX speech;
- image alt/OCR narration.

## 4.4. Sentence segmentation

После получения plain projected text применить Unicode sentence boundary rules.

Хороший маленький dependency candidate:

```text
unicode-segmentation 1.13.3
```

Он реализует sentence boundaries по Unicode UAX #29 и совместим с Rust 1.98.

Но UAX #29 — не полноценный linguistic sentence parser: например abbreviations могут делиться неидеально.

V1 heuristics:

- merge very short fragment с соседним, если результат остаётся ≤ 400 chars;
- historical v1 estimate: hard max segment around 400–600 Unicode chars; **Iteration 32 / ADR-0023 current cap: 1200**, with host target 1000 and preferred minimum 800;
- long no-punctuation segment split on word boundary;
- never split inside grapheme/UTF-8 boundary;
- paragraph boundary = natural maximum segment boundary.

Это достаточно для TTS queue.

---

# 5. Follow-highlight и scroll: минимальное изменение editor host

## 5.1. Highlight — decoration, не selection

Нельзя двигать caret или selection каждое предложение.

Добавить app-level state:

```rust
pub struct ReadAloudDecoration {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: Range<SourceOffset>,
}
```

Rendering:

```text
source range
→ existing DisplayMap mapping
→ visual rects
→ translucent read-aloud background
```

Если существующий `selection_rects(source_range)` достаточно корректно игнорирует Hidden runs — использовать его.

Если selection geometry слишком связана с selection semantics, добавить узкий:

```rust
highlight_rects(source_range) -> SmallVec<Rect>
```

но не строить второй coordinate system.

## 5.2. Invalidations

При переходе sentence A → B:

- invalidate old layout unit(s);
- invalidate new layout unit(s);
- не invalidate whole document;
- никакой полной reprojection.

Это сохраняет handbook performance contract.

## 5.3. Follow-scroll

Не скроллить каждый frame.

Policy:

```text
if active sentence within comfortable viewport band:
    no-op
else:
    scroll active sentence to ~35–45% from top
```

Manual wheel/trackpad/page scroll:

```text
follow = false
```

Control:

```text
Resume Follow
```

Так UX не борется с пользователем.

---

# 6. Audio playback host

## 6.1. Recommended candidate

Для P0/P1 практичный Rust candidate:

```text
rodio 0.22.2
```

Текущая ветка:

- playback через CPAL;
- macOS → CoreAudio;
- Windows → WASAPI;
- Linux → ALSA;
- decoding common formats;
- MSRV ниже project Rust 1.98.

У handbook Linux build уже есть `libasound2-dev`, то есть CPAL не вводит новый Linux foundation package.

Начать с минимальных features, а не default:

```toml
rodio = {
  version = "0.22",
  default-features = false,
  features = ["playback", "mp3", "wav"]
}
```

Exact features/pin — после `cargo tree`/license/packaged smoke.

## 6.2. Canonical audio payload v1

Provider возвращает один из:

```rust
pub enum TtsAudio {
    PcmS16 {
        sample_rate_hz: u32,
        channels: u8,
        bytes: Vec<u8>,
    },
    Wav(Vec<u8>),
    Mp3(Vec<u8>),
}
```

Не поддерживать в v1:

- arbitrary codecs;
- video containers;
- FLAC;
- Opus/Ogg;
- multichannel special routing.

Для narration mono достаточно.

## 6.3. Queue

Host хранит:

```text
current segment
next 2 prepared segments
optionally previous 1–2 audio segments for instant back
```

Provisional caps:

```text
prefetch ahead:          2 segments
max synthesis in-flight: 2
max audio response:      4 MiB / segment
max queued audio bytes:  16 MiB
max segment text:        1200 Unicode chars (ADR-0023; host target 1000, preferred min 800)
HTTP timeout:            20 s default, 60 s hard cap
```

Sentence chunking одновременно:

- снижает initial latency;
- упрощает highlighting;
- ограничивает memory;
- даёт естественную cancellation boundary;
- помогает провайдерам, у которых длинный TTS drift'ит;
- уменьшает цену повторного синтеза при voice/speed change.

## 6.4. Timing target

Rodio обычно буферизует audio output; для sentence highlight не нужен frame-exact karaoke sync.

P1 acceptance:

```text
highlight change vs audible segment boundary:
target |error| <= ~150 ms
```

Если продукт позже требует word-level karaoke, тогда можно перейти к lower-level CPAL clock / provider timing.

---

# 7. WASM `TtsProvider` — почему НЕ давать guest unrestricted HTTP

Current plugin v2 intentionally avoids blocking host imports/network.

Для TTS сеть нужна.

Наивный вариант:

```text
WASM guest
  -> arbitrary wasi:http
  -> provider
  -> waits
  -> returns audio
```

Минусы:

- guest получает broad network authority;
- secrets приходится передавать guest;
- provider call удерживает guest invocation;
- Wasmtime epoch/fuel не interrupt'ит blocking host call сам по себе;
- harder cancellation;
- WebSocket/async lifecycle расширяет runtime;
- сложнее auditing.

## 7.1. Рекомендуемое решение: declarative transport plan

WASM **не выполняет сеть**.

Два коротких guest invocation:

```text
Host
  -> provider.prepare(segment, settings)
WASM
  -> HttpPlan

Host
  -> permission check
  -> secret injection
  -> HTTP on dedicated worker
  -> bounded HttpResponse

Host
  -> provider.finish(context, response)
WASM
  -> TtsAudio

Host
  -> decode/play/highlight
```

Преимущества:

- guest invocation остаётся one-shot;
- никакой mutable editor lifetime;
- secret может вообще не попадать в guest;
- domain allowlist проверяется host;
- cancellation/stale suppression принадлежит host;
- HTTP implementation можно заменить без ABI provider plugins;
- никаких network sockets внутри Wasmtime v1.

---

# 8. WIT sketch `tts-provider@0.1.0`

Это proposal, не public ABI promise.

```wit
package inkvault:tts-provider@0.1.0;

interface tts-provider {
    enum audio-format {
        pcm-s16le,
        wav,
        mp3,
    }

    record provider-info {
        id: string,
        name: string,
        supports-language: bool,
        supports-speed: bool,
        supports-style: bool,
    }

    record synthesis-input {
        text: string,
        language: option<string>,
        voice-id: string,
        speed: option<float32>,
        style: option<string>,
    }

    record header {
        name: string,
        value: string,
    }

    record secret-header {
        name: string,
        secret-slot: string,
    }

    record http-plan {
        origin-id: string,
        method: string,
        path: string,
        headers: list<header>,
        secret-headers: list<secret-header>,
        body: list<u8>,
        max-response-bytes: u32,
        timeout-ms: u32,
    }

    record continuation {
        opaque: list<u8>,
    }

    record prepared-request {
        request: http-plan,
        continuation: continuation,
    }

    record http-response {
        status: u16,
        content-type: option<string>,
        body: list<u8>,
    }

    record pcm-info {
        sample-rate-hz: u32,
        channels: u8,
    }

    record synthesis-output {
        format: audio-format,
        pcm: option<pcm-info>,
        audio: list<u8>,
    }

    variant provider-error {
        invalid-config(string),
        unsupported(string),
        remote(string),
        invalid-response(string),
        output-limit,
        failed(string),
    }

    info: func() -> provider-info;

    prepare: func(
        input: synthesis-input
    ) -> result<prepared-request, provider-error>;

    finish: func(
        continuation: continuation,
        response: http-response
    ) -> result<synthesis-output, provider-error>;
}

world tts-provider-plugin {
    export tts-provider;
}
```

## 8.1. Почему `origin-id`, а не arbitrary URL

Manifest заранее объявляет:

```toml
[[network.origins]]
id = "api"
origin = "https://api.elevenlabs.io"
```

Plugin может вернуть только:

```text
origin-id = "api"
path = "/v1/text-to-speech/..."
```

Host проверяет origin.

Для generic local server:

```toml
[[settings]]
id = "base_url"
type = "endpoint"
scope = "loopback-or-user-approved-origin"
```

User explicit approval связывает endpoint с provider config.

Plugin не может тихо отправить note text на третий домен.

## 8.2. Secret slots

Manifest:

```toml
[[secrets]]
id = "api_key"
label = "ElevenLabs API key"
```

WASM получает только identifier:

```text
secret-slot = "api_key"
```

Host inject'ит:

```text
xi-api-key: <keychain value>
```

Guest не обязан видеть API key.

Это особенно удобно для:

- ElevenLabs `xi-api-key`;
- Gemini `x-goog-api-key`;
- OpenAI-compatible `Authorization: Bearer ...`.

---

# 9. Provider comparison — current state 2026-09-06

## 9.1. ElevenLabs

### Current useful APIs

ElevenLabs предоставляет:

- regular TTS;
- `/with-timestamps` response;
- WebSocket streaming;
- character alignment;
- realtime alignment options.

`with-timestamps` возвращает:

```text
characters[]
character_start_times_seconds[]
character_end_times_seconds[]
```

WebSocket может возвращать audio chunks + alignment.

### Для InkVault

**Очень хороший remote provider.**

Но P1 можно не использовать timestamps вообще:

```text
one InkVault SpeechSegment
→ one ElevenLabs HTTP synthesis
→ host plays segment
→ host highlights its source range
```

Если позже нужен word-follow, ElevenLabs — один из лучших candidates для `TtsProvider v0.2 alignment`.

### Transport

REST полностью покрывается `prepare → host HTTP → finish`.

WebSocket можно не поддерживать в P1.

---

# 10. Google: Gemini TTS vs Google Cloud TTS

Это два разных provider surfaces.

## 10.1. Gemini TTS

Current Gemini speech-generation docs:

- single-speaker;
- multi-speaker;
- natural-language control style/accent/pace/tone;
- current model family включает Gemini 3.1 Flash TTS Preview и 2.5 TTS variants;
- Gemini 3.1 Flash TTS Preview поддерживает streaming;
- Gemini 2.5 TTS docs указывают отсутствие streaming;
- TTS остаётся Preview.

На текущей официальной Gemini TTS guide **не документированы**:

- timestamps;
- timepoints;
- alignment events.

Это не проблема для sentence-level InkVault design.

### Для InkVault

```text
SpeechSegment
→ Gemini TTS REST
→ PCM audio
→ highlight segment while playing
```

Gemini особенно полезен, если пользователь хочет style instruction:

```text
"Warm neutral audiobook narrator, slightly slow"
```

### Не делать

Не строить forced alignment только потому, что Gemini не отдаёт timestamp metadata.

## 10.2. Google Cloud Text-to-Speech

Cloud TTS имеет SSML `<mark>` + returned timepoints.

Это пригодно для precise marker sync:

```xml
<speak>
  First sentence.
  <mark name="s2"/>
  Second sentence.
</speak>
```

API может вернуть offset для `s2`.

Cloud TTS также имеет bidirectional streaming Preview.

Если позднее нужен word/sentence timestamp-provider с Google stack, **Cloud TTS имеет более прямой alignment API, чем Gemini TTS**.

Но:

- auth/config сложнее;
- для P1 InkVault этот функционал не нужен.

---

# 11. OpenAI-compatible `/v1/audio/speech` как de-facto interoperability layer

Нет одного формального «универсального TTS API».

Но в local/open-source ecosystem очень полезным de-facto shape стал:

```http
POST /v1/audio/speech
Content-Type: application/json

{
  "model": "...",
  "input": "...",
  "voice": "...",
  "response_format": "wav|mp3|pcm",
  "speed": 1.0
}
```

Provider-specific servers часто расширяют его:

```text
language
emotion
style
instruct
clone voice id
stream
```

## 11.1. Что это даёт InkVault

Сделать один generic WASM provider:

```text
OpenAI-Compatible Speech Provider
```

Settings:

```text
Base URL
API key (optional)
Model
Voice
Response format
Extra style/instruct (optional)
```

Он покрывает очень много hosted/local backends без отдельной InkVault integration.

Важно:

> Это interoperability convention, а не API standard с гарантированной identical semantics.

InkVault canonical contract всё равно = `TtsProvider WIT`.

---

# 12. Qwen3-TTS local

## 12.1. Current facts

Official Qwen3-TTS:

- Apache-2.0;
- multilingual;
- 0.6B и более крупные variants;
- voice cloning;
- Python/PyTorch-oriented official package;
- official 0.6B Base Hugging Face repo около **2.52 GB total**, model weights ~1.83 GB.

Это уже слишком тяжело, чтобы быть «маленькой библиотекой внутри WASM plugin».

Official inference code также имеет caveats вокруг streaming mode; не следует строить InkVault architecture вокруг конкретного Python streaming implementation.

## 12.2. Correct integration

```text
Qwen local process/server
        │ localhost HTTP
        ▼
OpenAI-Compatible TTS WASM provider
        │
        ▼
InkVault Host
```

Model runtime outside InkVault can be:

- Python package;
- container;
- community OpenAI-compatible server;
- independent native/C inference project;
- future dedicated InkVault local speech helper, если появится product need.

## 12.3. Что не входит в P1

InkVault не должен:

- устанавливать CUDA;
- устанавливать PyTorch;
- создавать conda/uv env;
- скачивать 2–5 GB моделей;
- выбирать GPU backend;
- мониторить VRAM;
- быть model server supervisor.

Это отдельный future product.

---

# 13. Higgs Audio

## 13.1. Current state

Boson AI сейчас продвигает Higgs Audio v3.

Official repository сообщает:

- hosted API: `POST https://api.boson.ai/v1/audio/speech`;
- OpenAI-compatible;
- streaming;
- preset voices / voice cloning;
- self-host recommendation через SGLang-Omni;
- v3 TTS open weights ~4B class.

### License caveat

Official Higgs v3 repository сообщает, что weights идут под **Research and Non-Commercial License**; production/hosted/revenue use требует отдельной commercial license.

Поэтому InkVault не должен bundle'ить Higgs v3 weights как обычную permissive dependency.

## 13.2. Для InkVault

Hosted:

```text
OpenAI-Compatible provider
→ api.boson.ai
```

Local:

```text
user-run SGLang-Omni / compatible server
→ localhost
→ generic provider
```

То есть Higgs не требует отдельного host API.

---

# 14. Edge TTS

## 14.1. Почему привлекательный

Current `edge-tts` Python project:

- использует Microsoft Edge online Read Aloud service;
- не требует Windows/Edge;
- не требует API key;
- streaming MP3;
- current implementation поддерживает `WordBoundary` и `SentenceBoundary`;
- может генерировать SRT/subtitle timing.

Для read-follow UX это технически очень подходящий backend.

## 14.2. Но это не обычный supported cloud API

`edge-tts` работает через Edge Read Aloud WebSocket protocol.

Это означает:

- protocol может измениться;
- auth/DRM/token details могут измениться;
- это не такой contract, как Azure Speech API;
- требует WebSocket, а v1 recommended `TtsProvider` transport intentionally HTTP-only.

## 14.3. Decision

> Edge TTS — хороший **community/sample provider после P1**, но не причина добавлять generic raw WebSocket в foundation.

Phase:

```text
P1:
REST providers only

P1.5:
если Edge действительно нужен:
  add narrow websocket transport contract
  or separate Edge-specific host adapter after review
```

Rust ports уже существуют, что показывает переносимость protocol, но InkVault не должен зависеть от малоиспользуемого port без собственного protocol/conformance test.

Не запускать Python `edge-tts` через unrestricted process capability ради одной функции — это хуже, чем маленький future WebSocket transport.

---

# 15. Другие local candidates

## 15.1. Kokoro 82M

Kokoro v1:

- ~82M parameters;
- Apache-2.0;
- Hugging Face repo порядка 363 MB;
- multi-language/voice ecosystem;
- существенно легче Qwen/Higgs.

Если InkVault когда-нибудь захочет **bundled/offline local TTS**, Kokoro выглядит более realistic P2/P3 candidate, чем Qwen 0.6B или Higgs 4B.

Но direct local inference всё равно добавляет:

- model distribution;
- phonemizer/tokenizer;
- inference runtime;
- architecture-specific optimization;
- update/security/license manifest.

Поэтому v1 всё равно лучше:

```text
external/local endpoint
```

## 15.2. sherpa-onnx / Piper-class models

`sherpa-onnx` поддерживает несколько offline TTS families, включая Piper-class models.

Это хороший future native runtime candidate, если «offline TTS out of the box» станет продуктовой requirement.

Не добавлять сейчас только ради fallback.

---

# 16. Why provider timestamps are optional, not canonical

## 16.1. Provider landscape

| Provider | Streaming | Native timing/alignment | P1 fit |
|---|---:|---:|---|
| ElevenLabs | Yes | character alignment | Excellent |
| Gemini 3.1 TTS Preview | Yes | not documented | Excellent via sentence chunks |
| Gemini 2.5 TTS | No | not documented | Good via sentence chunks |
| Google Cloud TTS | Yes/Preview paths | SSML mark timepoints | Excellent |
| OpenAI-compatible generic | varies | not standardized | Excellent |
| Edge Read Aloud | Yes | Word/SentenceBoundary | P1.5 |
| Qwen local server | varies | varies | Good via sentence chunks |
| Higgs hosted/local | Yes | not universal | Good via sentence chunks |
| Kokoro local | implementation-dependent | usually none | Good via sentence chunks |

## 16.2. Consequence

Не включать word alignment в stable TTS WIT v0.1.

V0.1:

```text
one segment -> one audio payload
```

V0.2, только если нужен karaoke/word-follow:

```rust
pub struct TimingMark {
    pub marker_id: String,
    pub start_ms: u32,
    pub end_ms: Option<u32>,
}
```

Host сможет выдавать provider'у marker IDs и просить plugin вернуть timing.

Не стандартизировать сейчас character normalization/alignment.

---

# 17. Privacy, permissions and secrets

Remote TTS отправляет содержимое note внешнему провайдеру.

Это не должно происходить «потому что plugin включён».

## 17.1. First-use disclosure

При первом использовании provider:

```text
ElevenLabs Read Aloud wants to send the text being read to:
api.elevenlabs.io

Only the current reading segments will be sent.
API key is stored in the system credential store.

[Allow for this provider] [Cancel]
```

Grant:

- provider-specific;
- origin-specific;
- stored in app settings/support;
- revocable.

## 17.2. Secret storage

API keys:

- macOS Keychain;
- Windows Credential Manager or equivalent;
- Linux Secret Service/keyring where available.

Never:

- vault Markdown;
- `.obsidian`;
- plugin manifest;
- durable logs;
- plain settings JSON.

## 17.3. Logs

Never log:

- `SpeechSegment.text`;
- provider request body;
- API key;
- audio bytes.

Log:

```text
provider_id
segment_char_count
response_bytes
latency_ms
status_class
generation
error category
```

## 17.4. No persistent audio cache in P1

Generated speech is derived from private notes.

P1:

```text
memory-only queue/cache
```

If later persistent cache is added:

- app cache only;
- explicit size cap;
- Clear button;
- documented privacy;
- deletable without affecting notes.

---

# 18. Network transport implementation without Tokio

Handbook currently forbids a second generic async runtime without ADR.

Read-aloud v1 does not need a full async network platform.

## 18.1. Recommended P1

Dedicated bounded `TtsNetworkWorker`:

```text
max concurrent requests = 2
request timeout
response size cap
generation/stale suppression
```

A simple blocking HTTPS client can run there.

Cancellation semantics:

- Stop/Pause clears playback immediately;
- current `SpeechGeneration` increments;
- late response from old generation is dropped;
- physical TCP cancellation is best-effort / timeout-bounded.

This is acceptable because:

- TTS is user-invoked;
- only 1–2 requests can be in flight;
- no UI thread waits;
- stale output cannot publish.

Do not claim «instant network cancellation».

## 18.2. When to reconsider Tokio

Only if measured requirements appear:

- many simultaneous provider streams;
- WebSocket provider becomes first-class;
- true bidirectional low-latency TTS is required;
- physical cancellation matters materially;
- same scoped runtime is already justified by MCP/Assistant networking.

Then one ADR may allow Tokio **inside a dedicated runtime boundary**, without migrating editor/vault/search/app architecture.

---

# 19. Read-aloud state machine

```text
Idle
  │ Start
  ▼
Preparing
  │ speech plan ready
  ▼
Buffering
  │ first segment audio ready
  ▼
Playing ───── Pause ────► Paused
  │  ▲                       │
  │  └──────── Resume ───────┘
  │
  ├─ Next/Previous → Buffering/Playing
  ├─ provider error → Error
  ├─ document revision changed → Stale/Stop
  ├─ Stop → Idle
  └─ last segment ended → Finished → Idle
```

Every async result carries:

```rust
SpeechGeneration
DocumentId
Revision
SpeechSegmentId
```

Late generation cannot re-highlight or re-enqueue audio.

---

# 20. Concrete workflow

## Start

```text
Read Aloud command
→ resolve active DocumentId
→ capture Revision + immutable rope/syntax snapshot
→ resolve start range from selection/caret
→ build SpeechPlan off foreground
→ publish Preparing
→ request segment 0 + 1
```

## Synthesize

```text
host segment
→ WASM provider.prepare
→ validate HttpPlan against manifest + permission
→ inject keychain secret
→ network worker
→ validate status/content-type/body cap
→ WASM provider.finish
→ validate audio payload
→ decode/enqueue
```

## Play

```text
audio segment actually starts
→ foreground event
→ set ReadAloudDecoration(source_range)
→ if follow: ensure range visible
```

## Segment end

```text
segment N end
→ activate N+1
→ prefetch N+2
```

## Stop

```text
increment SpeechGeneration
→ drop queued audio
→ clear highlight
→ release provider session state
```

## Edit

```text
Document revision R -> R+1
→ current SpeechSession revision mismatch
→ stop
→ clear highlight
→ show non-modal "Text changed — restart Read Aloud"
```

---

# 21. UI surface

Не давать plugin arbitrary GPUI.

Host renders compact controls, например status-bar/floating pill:

```text
◀  ▶/Ⅱ  ▶  Follow ●    Voice: Kore    Gemini
```

Provider settings use declarative host settings.

V1 controls:

- Play/Pause;
- Previous sentence;
- Next sentence;
- Stop;
- Follow;
- voice;
- provider;
- speed if capability advertises.

Deferred:

- waveform;
- karaoke words;
- custom provider UI;
- visual voice browser;
- chapter timeline;
- generated podcast mode.

---

# 22. Provider capability model

`provider-info` должен позволять UI не показывать несуществующие settings.

Минимум:

```rust
pub struct TtsCapabilities {
    pub language: bool,
    pub speed: bool,
    pub style_instruction: bool,
    pub static_voices: bool,
}
```

Не пытаться создать универсальный union всех options ElevenLabs/Gemini/Higgs.

Provider-specific advanced config — declarative settings plugin.

Example:

```toml
[[settings]]
id = "stability"
type = "float"
min = 0.0
max = 1.0
provider = "elevenlabs"
```

Host не обязан понимать semantic meaning.

---

# 23. First provider set

Для маленькой команды не писать 8 adapters одновременно.

## P0 fixtures

### 1. Mock provider

Без сети:

```text
text -> generated test tone / known WAV fixture
```

Проверяет:

- SpeechProjection;
- queue;
- highlight;
- follow;
- pause/skip;
- stale revision;
- WASM boundary.

### 2. Generic OpenAI-compatible provider

Проверяет real HTTP, secrets, local/remote endpoints.

Даёт самый широкий interoperability payoff.

## P1 recommended

### 3. ElevenLabs

Лучший reference для production remote TTS + future timing.

### 4. Gemini TTS

Проверяет совсем другой API shape + raw PCM + style prompt.

## P1.5 / community

### 5. Edge TTS

Только после bounded WebSocket transport decision.

### Local

Qwen/Higgs/Kokoro подключаются через generic local endpoint, а не отдельную host implementation.

---

# 24. Risks and fallbacks

## Risk: gaps between sentences

Sentence-by-sentence synthesis может дать audible gap.

Mitigation:

- prefetch 2 ahead;
- keep output device open;
- queue decoded sources continuously;
- trim only provider-introduced container silence if measured and safe;
- if provider requires more context, group 2–3 sentences into one synthesis request but retain internal sentence timing only where provider provides markers.

Fallback:

- use paragraph audio and highlight paragraph, but only if a provider cannot deliver acceptable sentence chunks.

## Risk: prosody degrades from tiny requests

Some neural TTS sounds better with more context.

Mitigation:

- segment target can be 1–3 sentences;
- host still tracks sentence IDs;
- providers with timestamps can return sentence marker timings;
- v1 default one sentence, benchmark quality.

Do not prematurely build forced alignment.

## Risk: remote provider latency causes underrun

Mitigation:

- two-segment prefetch;
- Buffering state;
- bounded retry;
- provider error visible;
- no automatic privacy-changing fallback to another provider.

## Risk: long sentence > provider limit

Host hard-splits at safe word boundary.

## Risk: provider normalizes text

Sentence-level mapping unaffected: source range still represents the whole synthesis segment.

Only becomes relevant for future word-level alignment.

## Risk: user edits while speech plays

Stop on revision mismatch.

## Risk: plugin returns malformed/huge audio

Host validates:

- response bytes cap;
- codec;
- sample rate;
- channel count;
- decoded duration sanity.

## Risk: network provider exfiltration

- declarative origin allowlist;
- explicit grant;
- no arbitrary URLs;
- secret injection by host;
- content not logged.

## Risk: Edge unofficial protocol breaks

Plugin failure only. Core Read Aloud remains intact.

## Risk: local model setup becomes support burden

InkVault supports `localhost` endpoint only. It does not own model deployment in v1.

---

# 25. P0/P1 acceptance criteria

## Architecture

- no GPUI/core/editor type in TTS WIT;
- no raw filesystem;
- no raw audio device in guest;
- no unrestricted network in guest;
- no mutable Document access;
- read aloud works with mock provider before any cloud provider.

## Projection

Golden fixtures:

- heading;
- bold/italic;
- Markdown link;
- wikilink;
- task list;
- nested list;
- quote;
- inline code;
- fenced code;
- YAML;
- Cyrillic;
- CJK;
- emoji/ZWJ;
- malformed Markdown.

For every segment:

- source range UTF-8-valid;
- spoken text deterministic;
- range belongs to expected revision.

## UI/performance

- old/new highlight invalidates bounded units only;
- no full-document shaping caused by sentence change;
- manual scroll disables follow;
- follow does not fight user input;
- foreground transition work stays under existing frame budget.

## Audio

- pause/resume;
- stop;
- next/previous;
- no orphan playback after stop;
- provider error leaves editor usable;
- device failure produces typed error;
- queue stays within cap.

## Staleness

- content edit clears highlight and invalidates queued work;
- late provider result from old `SpeechGeneration` cannot enqueue;
- close document terminates or detaches according to explicit policy.

## Security/privacy

- no TTS text in durable logs;
- secret never appears in plugin response/diagnostics;
- origin violation is denied;
- response cap enforced;
- remote provider first-use disclosure works.

---

# 26. Suggested implementation sequence

## T0 — host-only mock

1. `SpeechGeneration`, `SpeechPlan`, `SpeechSegment`.
2. Markdown→speech projection.
3. Unicode sentence segmentation.
4. mock audio source.
5. host highlight.
6. follow-scroll.
7. playback state machine.

No Wasmtime, no network.

This proves the hardest product integration first.

## T1 — audio dependency

1. add Rodio with minimal features;
2. PCM/WAV/MP3 playback;
3. packaged macOS smoke;
4. Windows/Linux build smoke;
5. output-device error handling.

## T2 — `TtsProvider` WASM profile

After plugin platform P0 PASS:

1. WIT prepare/finish;
2. mock WASM provider;
3. output limits;
4. trap recovery;
5. bounded plugin queue.

## T3 — declarative HTTP transport

1. origin manifest;
2. API secret slots;
3. keychain;
4. bounded worker;
5. mock HTTP server;
6. generation suppression.

## T4 — OpenAI-compatible provider

Use:

- localhost test server;
- one hosted compatible endpoint.

## T5 — ElevenLabs

Test:

- normal TTS;
- voice config;
- MP3 or PCM;
- future timestamp fixture, but no word UI.

## T6 — Gemini

Test:

- PCM response;
- Gemini 3.1/2.5 behavior;
- style instruction;
- sentence chunk quality.

## T7 — Edge only if worth it

Separate decision:

- WebSocket transport;
- SentenceBoundary;
- protocol churn test.

---

# 27. Repository placement

Не создавать сразу новый `tts-core` crate.

Suggested modules:

```text
crates/core/src/
  markdown/
    projection.rs
  speech/
    mod.rs
    projection.rs
    segment.rs

crates/app/src/
  read_aloud/
    mod.rs
    model.rs
    playback.rs
    follow.rs
    transport.rs
  ui/
    read_aloud_controls.rs

crates/plugin-runtime/
  # only after plugin P0 PASS
  tts_provider.rs

wit/
  tts-provider/
    0.1.0/
```

`rodio` belongs in `app`, because audio device is application/platform behavior.

`unicode-segmentation` can belong in `core::speech`.

HTTP transport initially belongs app-side behind DTOs; no need for another crate.

---

# 28. Handbook delta if feature is accepted

Research сам handbook не меняет.

После P0/ADR update:

## Stack/dependencies

Add:

- `unicode-segmentation` as utility;
- `rodio` minimal playback features after cargo/license smoke.

## Core contract

Add:

- `SpeechPlan`/`SpeechSegment`;
- speech projection is derived from immutable document/syntax snapshot;
- canonical source ranges remain UTF-8 offsets.

## UI/editor

Add:

- transient source-range decoration;
- ensure-range-visible/follow policy;
- read-aloud decoration never changes caret/selection/source.

## Runtime

Add:

- `SpeechGeneration`;
- bounded synthesis queue;
- stale result suppression;
- audio work off GPUI foreground.

## Plugins

After plugin activation:

- experimental `TtsProvider` profile;
- host-owned transport;
- no raw network/audio/editor handles.

## Security/privacy

Add:

- remote TTS is explicit network feature;
- note text may be sent only after provider/domain user consent;
- secrets use OS credential storage;
- TTS text/audio not logged.

## Diagnostics

Add:

```text
tts.plan_ms
tts.provider_ms
tts.decode_ms
tts.queue_depth
tts.underruns
tts.segment_chars
tts.response_bytes
```

Never note content.

---

# 29. Decision matrix

| Question | Decision v1 |
|---|---|
| Read Aloud whole feature entirely in WASM | **No** |
| WASM for provider adapters | **Yes, after plugin P0 PASS** |
| Host owns source mapping | **Yes** |
| Host owns highlight/follow | **Yes** |
| Host owns audio device/playback | **Yes** |
| Plugin gets mutable editor | **No** |
| Plugin gets arbitrary GPUI | **No** |
| Plugin gets raw filesystem | **No** |
| Plugin gets unrestricted network | **No** |
| Canonical sync granularity | **Sentence** |
| Provider timestamps required | **No** |
| Word-level karaoke v1 | **No** |
| Sentence segmentation | **Host, Unicode UAX #29 + small heuristics** |
| Audio queue | **Host, 2 segments prefetch** |
| Persistent audio cache | **No in P1** |
| ElevenLabs | **First-class remote candidate** |
| Gemini TTS | **First-class remote candidate** |
| Google Cloud TTS | **Good timestamp-capable adapter; not needed first** |
| OpenAI-compatible speech | **Primary generic interoperability adapter** |
| Qwen3-TTS | **External/local server, not embedded WASM** |
| Higgs v3 | **Hosted/local server; license caution for weights** |
| Edge TTS | **P1.5/community; WebSocket + unofficial protocol** |
| Kokoro | **Good future lightweight offline candidate** |
| Host Python/CUDA environment manager | **No** |
| Tokio solely for P1 TTS | **No** |
| WebSocket solely for Edge in P1 | **No** |

---

# 30. Final recommendation

Для InkVault с командой 1–2 человека оптимальный TTS foundation — очень маленький:

```text
Host:
  SpeechProjection
  + sentence segmentation
  + AudioPlayback
  + ReadAloudDecoration
  + FollowController
  + bounded HTTP transport
  + keychain secrets

WASM:
  TtsProvider request/response adapter

Providers:
  OpenAI-compatible first
  ElevenLabs second
  Gemini third
  Edge later
  local Qwen/Higgs/Kokoro via localhost
```

Самое важное — **не проектировать host вокруг ElevenLabs timestamps, Gemini streaming или Qwen runtime**.

Host contract должен выражать продукт:

> «Вот plain text одного speech segment. Верни playable audio».

А InkVault уже знает:

> «Какой source range этому segment соответствует, когда он реально играет и как подсветить/прокрутить editor».

Так provider ecosystem остаётся заменяемым, а сложность editor/audio/data safety не утекает в plugins.

---

# Appendix A — Example manifests

## ElevenLabs

```toml
id = "inkvault.tts.elevenlabs"
name = "ElevenLabs TTS"
api = "inkvault:tts-provider@0.1.0"

[[network.origins]]
id = "api"
origin = "https://api.elevenlabs.io"

[[secrets]]
id = "api_key"
label = "ElevenLabs API Key"

[[settings]]
id = "voice_id"
type = "string"
label = "Voice ID"
```

## Gemini

```toml
id = "inkvault.tts.gemini"
name = "Gemini TTS"
api = "inkvault:tts-provider@0.1.0"

[[network.origins]]
id = "api"
origin = "https://generativelanguage.googleapis.com"

[[secrets]]
id = "api_key"
label = "Gemini API Key"

[[settings]]
id = "model"
type = "enum"
values = [
  "gemini-3.1-flash-tts-preview",
  "gemini-2.5-flash-preview-tts",
  "gemini-2.5-pro-preview-tts"
]

[[settings]]
id = "voice"
type = "string"
```

## Local OpenAI-compatible

```toml
id = "inkvault.tts.openai-compatible"
name = "OpenAI-Compatible TTS"
api = "inkvault:tts-provider@0.1.0"

[[settings]]
id = "base_url"
type = "endpoint"
policy = "loopback-or-explicit-origin"

[[settings]]
id = "model"
type = "string"

[[settings]]
id = "voice"
type = "string"

[[secrets]]
id = "api_key"
label = "API Key"
optional = true
```

---

# Appendix B — Primary sources checked 2026-09-06

## Project authority

- `inkvault-implementation-foundation-handbook-v1.md`
- `inkvault-plugins-markdown-cleanup-supplement-v2.md`

## ElevenLabs

- TTS with timestamps  
  https://elevenlabs.io/docs/api-reference/text-to-speech/convert-with-timestamps
- TTS WebSocket  
  https://elevenlabs.io/docs/api-reference/text-to-speech/v-1-text-to-speech-voice-id-stream-input
- Realtime TTS guide  
  https://elevenlabs.io/docs/eleven-api/guides/how-to/websockets/realtime-tts

## Google Gemini / Cloud TTS

- Gemini speech generation  
  https://ai.google.dev/gemini-api/docs/speech-generation
- Gemini 2.5 Flash TTS model  
  https://ai.google.dev/gemini-api/docs/models/gemini-2.5-flash-preview-tts
- Google Cloud SSML / timepoints  
  https://docs.cloud.google.com/text-to-speech/docs/ssml
- Google Cloud bidirectional streaming  
  https://docs.cloud.google.com/text-to-speech/docs/create-audio-text-streaming

## Edge TTS

- rany2/edge-tts  
  https://github.com/rany2/edge-tts
- current communication/boundary implementation  
  https://github.com/rany2/edge-tts/blob/master/src/edge_tts/communicate.py
- subtitle/boundary mapping  
  https://github.com/rany2/edge-tts/blob/master/src/edge_tts/submaker.py

## Qwen3-TTS

- Official Qwen3-TTS  
  https://github.com/QwenLM/Qwen3-TTS
- Official 0.6B Base model  
  https://huggingface.co/Qwen/Qwen3-TTS-12Hz-0.6B-Base
- Official Python package metadata  
  https://github.com/QwenLM/Qwen3-TTS/blob/main/pyproject.toml

Examples of local OpenAI-compatible community serving, useful as interoperability evidence but **not project authority**:

- https://github.com/malaiwah/qwen3-tts-server
- https://github.com/gabriele-mastrapasqua/qwen3-tts

## Higgs Audio

- Official current Higgs Audio repository  
  https://github.com/boson-ai/higgs-audio
- v2/v2.5 archived guide  
  https://github.com/boson-ai/higgs-audio/blob/main/README_V2.md

## Local/lightweight TTS

- Kokoro 82M model  
  https://huggingface.co/hexgrad/Kokoro-82M
- sherpa-onnx TTS docs  
  https://github.com/k2-fsa/sherpa/tree/master/docs/source/onnx/tts

## Rust implementation candidates

- Rodio 0.22.2  
  https://docs.rs/rodio/0.22.2/rodio/
- CPAL 0.18.2  
  https://docs.rs/cpal/0.18.2/cpal/
- unicode-segmentation 1.13.3  
  https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/

---

# Appendix C — Facts that should be rechecked at implementation time

Fast-moving facts:

1. Exact Gemini TTS model names and Preview/stable status.
2. Whether Gemini has added timestamp/alignment output.
3. ElevenLabs endpoint/model/output format changes.
4. Edge Read Aloud protocol/token generation.
5. Qwen official streaming/server path.
6. Higgs current model/license/API.
7. Rodio/CPAL exact versions and Cargo graph.
8. Wasmtime/WIT plugin runtime chosen by actual P0.
9. Whether existing plugin network/secrets contract has already been defined by another feature.

Do not freeze these 2026-09-06 facts into permanent handbook wording; only the **semantic host/provider boundary** should be durable.
