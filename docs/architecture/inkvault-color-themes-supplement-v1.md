# InkVault — Color Themes & Icon Themes Supplement v1

**Дата:** 2026-09-06  
**Статус:** proposed focused research / implementation supplement  
**Проект:** InkVault  
**Целевая команда:** 1–2 разработчика  
**Нормативный baseline:** `inkvault-implementation-foundation-handbook-v1.md`  
**Связанные research:** `inkvault-plugins-markdown-cleanup-supplement-v2.md`, `inkvault-obsidian-api-compatibility-research-v2.md`  
**Scope:** цветовые темы InkVault, runtime theme model в GPUI, JSON persistence, theme selection, отдельные icon themes, ограниченный future import из Obsidian/Zed  
**Не пересматривает:** editor/search/vault/plugin architecture, GPUI choice, Markdown storage, DOM/CM6/Node compatibility

> Этот supplement решает только visual theme subsystem. Он сознательно не превращает InkVault в CSS/browser runtime и не делает Obsidian theme compatibility частью foundation.

---

# 0. Принятое решение

## 0.1. Итог

InkVault должен реализовать **собственную небольшую theme subsystem внутри `crates/app`**, по архитектурному паттерну Zed:

```text
JSON Theme Family
    ↓ serde/validation
ThemeSpec / ThemeStyleRefinement
    ↓ resolve against built-in light/dark base
ResolvedTheme
    ↓
ThemeRegistry (app global)
    ↓
GlobalTheme / active Arc<ResolvedTheme>
    ↓
GPUI components consume semantic color tokens
```

Основные свойства:

1. theme-файлы — **versioned JSON**, не CSS;
2. persistent format не содержит GPUI implementation types;
3. runtime после parsing/resolution использует GPUI colors (`Hsla`/эквивалент) внутри `app`;
4. UI обращается к **semantic tokens**, а не к hard-coded RGB и не к component-specific CSS names;
5. light/dark/system mode отделён от identity выбранной темы;
6. пользователь может выбрать отдельную light и dark theme;
7. malformed/missing custom theme никогда не мешает запуску app — fallback = built-in theme;
8. icon colors входят в color theme, но **замена самих SVG icons — отдельный IconTheme**, как в Zed;
9. theme packages являются **data-only assets** и не требуют WASM/plugin runtime;
10. Obsidian `theme.css` не выполняется. Если позже нужен импорт — это one-shot/best-effort converter известного semantic variable subset в InkVault JSON.

## 0.2. Что использовать из гипотез

### `serde` / `serde_json` — **ДА, основной путь**

Они уже разрешены foundation handbook и полностью достаточны для v1:

```text
JSON bytes
→ serde_json::from_slice
→ ThemeFamilySpec
→ semantic validation
→ color parse
→ ResolvedTheme
```

Новая serialization/runtime subsystem не нужна.

### `gpui-component::ThemeRegistry` — **НЕ брать как dependency только ради тем**

Идея хорошая: GPUI global registry, JSON themes, defaults, directory reload, semantic colors. Но текущая dependency situation делает его плохим foundation choice для InkVault:

- `gpui-component 0.5.1` действительно совместим с `gpui = 0.2.2`, но тянет большой component stack, включая `smol`, `ropey`, HTML/Markdown machinery и собственную `tree-sitter 0.25.4` line;
- current `gpui-component 0.6.0` (2026-09-03) уже перешёл на `gpui-pre` / `gpui-base` / новый GPUI Kit stack вместо прямого InkVault-pinned `gpui = 0.2.2`;
- InkVault нужен registry + ~десятки DTO/tokens, а не 60+ component framework.

Решение:

> **взять архитектурный pattern `ThemeRegistry`, но реализовать маленький InkVault-owned registry в `app`; не pin старый `gpui-component 0.5.1` и не менять foundation GPUI ради `0.6.0`.**

Если позже InkVault независимо решит широко использовать GPUI Kit/gpui-component для UI components, theme integration можно пересмотреть отдельным dependency/GPUI upgrade decision.

### `gpui-themes` — **НЕ foundation dependency**

Текущий `gpui-themes` существует как часть более широкого `gpui-toolkit` и связан с `gpui-miniapp`, `gpui-ui-kit`, `gpui-design`, showcase/editor tooling. Сам проект позиционирует GPUI-dependent theme/UI crates как source-beta, а не как стабильный registry contract.

Для InkVault это слишком большой альтернативный application/design stack ради маленькой задачи.

Полезно взять идеи:

- theme preview/editor;
- separation theme colors vs design geometry;
- validation/conformance screen.

Но implementation v1 — собственный модуль.

### Zed — **ДА как design reference, НЕ как dependency/code copy**

Используем его проверенные идеи:

- Theme Family JSON;
- `appearance = light | dark`;
- `style` с semantic dotted token names;
- registry хранит resolved immutable themes;
- settings отдельно содержат mode + light/dark theme selection;
- icon themes — отдельный registry/data format;
- local themes — ordinary JSON files;
- theme selector может preview changes до commit.

Не копируем Zed crate/source или schema verbatim. InkVault имеет собственный schema version и меньший token set.

---

# 0.3. Изменения относительно основного handbook

Есть **одно материальное уточнение**, которое при принятии supplement должно попасть в handbook.

> **меняется решение `theme = system/light/dark` → `ThemeSelection { mode: system|light|dark, light: ThemeName, dark: ThemeName }`.**

Почему:

`system/light/dark` описывает **appearance mode**, но не identity темы. Как только существует более одной светлой или тёмной color scheme, эти два понятия нельзя хранить одним enum. Zed использует именно такую separation и она естественно сохраняет текущий UX: built-in Light/Dark остаются defaults, а `mode=system` только выбирает между ними по OS appearance.

Пример:

```json
{
  "theme": {
    "mode": "system",
    "light": "InkVault Light",
    "dark": "InkVault Dark"
  }
}
```

**Не меняется** основное решение:

> custom CSS/theme ecosystem и arbitrary Obsidian CSS execution остаются deferred/non-goal.

Новый native JSON theme system не является DOM/CSS compatibility layer.

---

# 1. Ограничения из уже выбранной архитектуры

Theme subsystem обязана сохранять следующие foundation invariants:

1. **GPUI — единственный application UI stack.**
2. GPUI types остаются в `app`; `core` и `search-index` не знают о themes.
3. Не добавляется второй UI/design runtime.
4. Не добавляется второй generic async runtime ради theme loading/watch.
5. User theme не может влиять на vault/source/save semantics.
6. Theme parsing error не может препятствовать vault open.
7. Theme change не должен запускать O(document) source work.
8. Font size/editor geometry остаются отдельными settings, чтобы смена color scheme в обычном случае была paint-level change.
9. Маленькая команда: один `theme/` app module, не новый crate.
10. Theme data живут вне vault; `.obsidian` не используется и не модифицируется.

Placement:

```text
crates/app/
  assets/
    themes/
      inkvault-light.json
      inkvault-dark.json
    icons/
      ... built-in svg assets ...
  src/
    theme/
      mod.rs
      model.rs
      color.rs
      registry.rs
      loader.rs
      settings.rs
      icon_theme.rs        # when icon replacement ships
```

В отдельный crate выносить не надо: theme model используется только `app` и непосредственно содержит render-facing resolved values.

---

# 2. Как темы устроены в Obsidian

## 2.1. Distribution format

Official Obsidian sample theme на дату research использует:

```text
manifest.json
+ theme.css
```

`manifest.json` содержит metadata вроде:

```json
{
  "name": "Sample Theme",
  "version": "1.0.0",
  "minAppVersion": "1.0.0",
  "author": "Obsidian",
  "authorUrl": "https://obsidian.md"
}
```

Вся visual implementation находится в `theme.css`.

Следствие:

> Obsidian theme — не palette JSON. Это CSS stylesheet, который может менять не только цвета, но и typography, margins, radii, widths, selector-specific behavior и другие layout details.

Official docs рекомендуют themes использовать CSS custom properties, например:

```css
.theme-dark {
  --background-primary: #18004F;
  --background-secondary: #220070;
}

.theme-light {
  --background-primary: #ECE4FF;
  --background-secondary: #D9C9FF;
}
```

Но это best practice, а не ограничение языка: theme остаётся CSS и может содержать selectors/functions.

## 2.2. Полезная часть Obsidian для нас — semantic variables

Obsidian имеет хороший semantic vocabulary, например:

```text
--background-primary
--background-primary-alt
--background-secondary
--background-secondary-alt
--background-modifier-hover
--background-modifier-border
--background-modifier-border-focus

--interactive-normal
--interactive-hover
--interactive-accent
--interactive-accent-hover

--text-normal
--text-muted
--text-faint
--text-accent
--text-selection
--caret-color
```

Это подтверждает сам principle, который нужен InkVault:

> component не должен спрашивать «какой hex у purple-500»; он должен спрашивать «какой цвет semantic text / surface / border / accent / selection».

## 2.3. Почему нельзя просто грузить `theme.css` в GPUI

Для корректного исполнения произвольной Obsidian темы пришлось бы поддерживать хотя бы:

- CSS parser;
- selector matching;
- cascade/specificity;
- custom-property graph;
- light/dark classes;
- color functions (`var`, `calc`, `color-mix`, OKLCH и т.п.);
- component/layout properties;
- potentially CSS assets/fonts;
- mapping DOM selectors onto a non-DOM GPUI tree.

Это ровно тот browser/CSS compatibility project, от которого существующий InkVault research уже отказался.

Дополнительный current факт: в Obsidian 1.13 часть старых RGB/HSL variables deprecated, а color mixing перешёл в сторону OKLCH/`color-mix()`. Поэтому даже «прочитать все CSS variables регуляркой» не является устойчивым exact importer.

**Decision:** no CSS runtime.

---

# 3. Что полезного взять из Zed

## 3.1. Theme family JSON

Current official Zed theme extension format ссылается на schema `themes/v0.2.0.json` и структурно выглядит так:

```json
{
  "$schema": "https://zed.dev/schema/themes/v0.2.0.json",
  "name": "Ayu",
  "author": "Zed Industries",
  "themes": [
    {
      "name": "Ayu Dark",
      "appearance": "dark",
      "style": {
        "background": "#313337ff",
        "surface.background": "#1f2127ff",
        "border": "#3f4043ff",
        "text": "#bfbdb6ff",
        "text.muted": "#8a8986ff",
        "icon": "#bfbdb6ff",
        "icon.accent": "#5ac1feff",
        "tab_bar.background": "#1f2127ff",
        "editor.background": "#0d1016ff",
        "editor.foreground": "#bfbdb6ff",
        "search.match_background": "#5ac2fe66",
        "syntax": { "...": {} }
      }
    }
  ]
}
```

Strong ideas:

- one family can contain multiple variants;
- `appearance` is explicit;
- keys describe semantic roles;
- serialization is ordinary data, not executable styling;
- alpha is explicit in colors;
- syntax color model is separate inside style.

## 3.2. Selection model

Zed stores light/dark selection separately from mode:

```json
{
  "theme": {
    "mode": "system",
    "light": "One Light",
    "dark": "One Dark"
  }
}
```

Это ровно то, что следует использовать InkVault.

Font family/font size in Zed живут в отдельной appearance/settings area, а не обязаны быть частью theme JSON. Это полезное разграничение для InkVault: color theme не должна неожиданно менять editor metrics.

## 3.3. Runtime registry

Current Zed `ThemeRegistry` conceptually держит две maps:

```text
theme name      → Arc<Theme>
icon theme name → Arc<IconTheme>
```

и всегда вставляет fallback default color/icon themes. Themes, которые получает UI, уже resolved runtime objects.

InkVault стоит повторить этот принцип, но проще:

- app state уже foreground-owned;
- v1 не нужен `Arc<RwLock<...>>` registry;
- loader может читать/parse files off foreground, после чего foreground атомарно заменяет набор user themes;
- render code получает immutable `Arc<ResolvedTheme>`.

То есть повторяем **shape**, но не Zed concurrency complexity.

## 3.4. Icon themes отдельно

Zed отдельно хранит:

```text
icon_themes/*.json
icons/*.svg
```

и settings для icon theme также поддерживают light/dark/system.

Это хороший boundary и для InkVault:

- color theme отвечает за icon tint;
- icon theme отвечает за icon glyph/assets;
- пользователь может комбинировать любую color theme с любым icon theme.

---

# 4. Candidate evaluation

| Candidate | Плюсы | Минусы для InkVault | Решение |
|---|---|---|---|
| Own `app::theme` + Serde | минимальный graph, exact semantics, pinned GPUI untouched | надо написать небольшой registry/loader | **ACCEPT** |
| `gpui-component 0.5.1::ThemeRegistry` | готовый registry, JSON, watch dir, GPUI 0.2.2 | тянет целый UI stack, `smol`, Ropey, HTML/Markdown, tree-sitter 0.25.4; старый line | **REJECT as theme-only dependency** |
| current `gpui-component 0.6.0` | современный GPUI Kit, semantic theming | уже другой `gpui-pre/gpui-base` stack; требует foundation-level UI dependency migration | **REJECT now** |
| `gpui-themes` / gpui-toolkit | theme editor, design tooling, previews | связан с miniapp/ui-kit/design ecosystem; GPUI-dependent line source-beta | **REJECT now** |
| Copy/use Zed `theme` crate | mature behavior and schema | не standalone public contract, huge coupling/licensing/upstream churn | **REJECT dependency; use as design reference** |
| Obsidian CSS runtime | enormous existing theme corpus | requires CSS/DOM/cascade/layout semantics | **HARD NO** |

---

# 5. Native InkVault theme file v1

## 5.1. Design principles

InkVault JSON intentionally resembles Zed at the conceptual level, but is a smaller independent format.

Goals:

- hand-editable;
- easy to generate;
- easy to validate;
- stable independently of GPUI type serialization;
- cheap to load;
- partial overrides supported;
- no inheritance graph/cycles;
- deterministic fallback;
- future importer-friendly.

## 5.2. Proposed schema shape

```json
{
  "$schema": "inkvault://schemas/themes/v1",
  "schema_version": 1,
  "name": "Nord",
  "author": "Example Author",
  "themes": [
    {
      "name": "Nord Dark",
      "appearance": "dark",
      "style": {
        "background": "#2E3440FF",
        "surface.background": "#3B4252FF",
        "elevated_surface.background": "#434C5EFF",
        "border": "#4C566AFF",
        "border.focused": "#88C0D0FF",

        "element.hover": "#434C5EFF",
        "element.active": "#4C566AFF",
        "element.selected": "#4C566AFF",

        "text": "#D8DEE9FF",
        "text.muted": "#AAB2C0FF",
        "text.disabled": "#7C8493FF",
        "text.accent": "#88C0D0FF",

        "icon": "#D8DEE9FF",
        "icon.muted": "#AAB2C0FF",
        "icon.accent": "#88C0D0FF",

        "accent": "#88C0D0FF",
        "accent.hover": "#8FBCBBFF",
        "accent.foreground": "#2E3440FF",

        "sidebar.background": "#2E3440FF",
        "tab_bar.background": "#3B4252FF",
        "tab.active_background": "#2E3440FF",
        "panel.background": "#3B4252FF",

        "editor.background": "#2E3440FF",
        "editor.foreground": "#D8DEE9FF",
        "editor.caret": "#88C0D0FF",
        "editor.selection.background": "#88C0D066",
        "editor.active_line.background": "#3B425280",

        "search.match_background": "#EBCB8B66",
        "search.active_match_background": "#D0877066",

        "error": "#BF616AFF",
        "warning": "#EBCB8BFF",
        "success": "#A3BE8CFF",
        "info": "#81A1C1FF",

        "syntax": {
          "markdown.heading": { "color": "#88C0D0FF" },
          "markdown.strong": { "color": "#ECEFF4FF" },
          "markdown.emphasis": { "color": "#EBCB8BFF" },
          "markdown.link": { "color": "#81A1C1FF" },
          "markdown.link_url": { "color": "#A3BE8CFF" },
          "markdown.code": { "color": "#A3BE8CFF" },
          "markdown.blockquote": { "color": "#AAB2C0FF" },
          "markdown.punctuation": { "color": "#7C8493FF" },
          "markdown.tag": { "color": "#B48EADFF" }
        }
      }
    }
  ]
}
```

## 5.3. Why dotted flat keys

Плюсы:

- легко сравнивать theme files diff'ом;
- близко к Zed mental model;
- semantic token можно добавлять без глубокого nested schema;
- в Rust имена явно связываются через `#[serde(rename = "...")]`;
- importer из Zed/Obsidian проще.

Это не означает dynamic string lookup на каждом frame. После deserialize всё превращается в typed structs.

## 5.4. Color representation

Persistent v1 accepts only:

```text
#RRGGBB
#RRGGBBAA
```

Optionally parser MAY accept short hex later, but writer always emits `#RRGGBBAA`.

Не принимать в native schema v1:

- CSS named colors;
- `rgb()`/`hsl()` strings;
- `oklch()`;
- `var()`;
- `calc()`;
- `color-mix()`.

Почему: theme data должна оставаться predictable, independent of a CSS evaluator.

Runtime conversion:

```text
ColorSpec("#88C0D0FF")
→ validated sRGB RGBA
→ gpui::Rgba/Hsla
→ ResolvedTheme
```

JSON format **не сериализует GPUI `Hsla` напрямую**. Иначе persistence contract станет зависеть от upstream GPUI serde representation.

## 5.5. Partial override model

User theme variant = refinement over built-in default of its `appearance`.

```text
appearance = dark
→ start with InkVault Dark complete tokens
→ apply every non-null token from file
→ validate final ResolvedTheme is complete
```

Не вводить в v1:

```text
extends: "Some Other User Theme"
```

Причина — inheritance cycles, missing dependencies и rename semantics не дают достаточно value.

Таким образом custom theme может содержать только 5 changed colors и всё равно безопасно работать после появления нового app token: новый token получает built-in fallback.

---

# 6. Semantic token set v1

Точный список должен freeze'иться вместе с implementation, но рекомендуется начать примерно с 35–50 roles, а не копировать сотни Zed/Obsidian variables.

## 6.1. Foundation surfaces

```text
background
surface.background
elevated_surface.background

border
border.variant
border.focused
border.selected
border.disabled
```

## 6.2. Interactive elements

```text
element.background
element.hover
element.active
element.selected
element.disabled

accent
accent.hover
accent.foreground
```

## 6.3. Text

```text
text
text.muted
text.placeholder
text.disabled
text.accent
```

## 6.4. Icons

```text
icon
icon.muted
icon.disabled
icon.accent
```

Именно эти tokens позволяют color theme менять цвет иконок без замены assets.

## 6.5. App chrome

```text
title_bar.background
sidebar.background
tab_bar.background
tab.active_background
tab.inactive_background
panel.background
popover.background
status_bar.background
```

Реализовывать только реально существующие InkVault surfaces. Не добавлять токен только потому, что он существует в Zed.

## 6.6. Editor

```text
editor.background
editor.foreground
editor.caret
editor.selection.background
editor.active_line.background
editor.markdown_punctuation
```

Markdown semantic colors лучше держать в `syntax` map, а не раздувать UI struct.

## 6.7. Search/status

```text
search.match_background
search.active_match_background

error
error.background
warning
warning.background
success
success.background
info
info.background
```

## 6.8. Syntax map

First useful keys:

```text
markdown.heading
markdown.strong
markdown.emphasis
markdown.strikethrough
markdown.link
markdown.link_url
markdown.code
markdown.code_block
markdown.blockquote
markdown.list_marker
markdown.task_marker
markdown.punctuation
markdown.frontmatter_key
markdown.frontmatter_value
markdown.tag
```

Unknown syntax key policy v1:

- unknown key in supported `schema_version = 1` → warning + ignore, **не app crash**;
- structurally malformed value → theme variant rejected;
- a future `schema_version > 1` → explicit unsupported-schema diagnostic.

Это чуть мягче, чем `deny_unknown_fields`, и лучше для forward compatibility пользовательских theme files.

---

# 7. Rust model and API

## 7.1. Persistent DTOs

Illustrative shape:

```rust
#[derive(Debug, Deserialize)]
pub struct ThemeFamilySpec {
    #[serde(rename = "$schema", default)]
    pub schema: Option<String>,
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub author: Option<String>,
    pub themes: Vec<ThemeSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ThemeSpec {
    pub name: String,
    pub appearance: ThemeAppearance,
    pub style: ThemeStyleRefinement,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeAppearance {
    Light,
    Dark,
}

#[derive(Debug, Default, Deserialize)]
pub struct ThemeStyleRefinement {
    #[serde(default)]
    pub syntax: std::collections::BTreeMap<String, SyntaxStyleSpec>,

    #[serde(rename = "background")]
    pub background: Option<ColorSpec>,

    #[serde(rename = "surface.background")]
    pub surface_background: Option<ColorSpec>,

    #[serde(rename = "text")]
    pub text: Option<ColorSpec>,

    #[serde(rename = "icon")]
    pub icon: Option<ColorSpec>,

    #[serde(rename = "editor.background")]
    pub editor_background: Option<ColorSpec>,

    // ... remaining supported tokens ...
}
```

Implementation may reduce boilerplate with a macro if the token list proves tedious, but do not add a proc-macro crate in v1 only for this.

## 7.2. Runtime resolved object

```rust
#[derive(Clone)]
pub struct ResolvedTheme {
    pub name: gpui::SharedString,
    pub appearance: ThemeAppearance,
    pub colors: ThemeColors,
    pub syntax: SyntaxTheme,
}

#[derive(Clone, Copy)]
pub struct ThemeColors {
    pub background: gpui::Hsla,
    pub surface_background: gpui::Hsla,
    pub border: gpui::Hsla,
    pub border_focused: gpui::Hsla,
    pub text: gpui::Hsla,
    pub text_muted: gpui::Hsla,
    pub icon: gpui::Hsla,
    pub icon_muted: gpui::Hsla,
    pub accent: gpui::Hsla,
    pub editor_background: gpui::Hsla,
    pub editor_foreground: gpui::Hsla,
    pub editor_caret: gpui::Hsla,
    // ...
}
```

Important separation:

```text
ThemeFamilySpec / ColorSpec = persistence contract
ResolvedTheme / ThemeColors = GPUI app runtime
```

## 7.3. Registry

```rust
pub struct ThemeRegistry {
    themes: std::collections::HashMap<gpui::SharedString, std::sync::Arc<ResolvedTheme>>,
    user_theme_names: Vec<gpui::SharedString>,
    default_light: gpui::SharedString,
    default_dark: gpui::SharedString,
}
```

Minimum API:

```rust
impl ThemeRegistry {
    pub fn get(&self, name: &str) -> Option<Arc<ResolvedTheme>>;
    pub fn list(&self) -> Vec<ThemeMeta>;
    pub fn resolve_selection(
        &self,
        selection: &ThemeSelection,
        system: ThemeAppearance,
    ) -> Arc<ResolvedTheme>;

    pub fn replace_user_themes(
        &mut self,
        themes: Vec<ResolvedTheme>,
    ) -> ThemeLoadReport;
}
```

Registry should be an `app` global if that gives simple access from GPUI elements.

No mutex/RwLock is required initially: updates are applied through GPUI app context. Background loader returns values, not shared mutable registry access.

## 7.4. Active theme

```rust
pub struct GlobalTheme {
    pub active: Arc<ResolvedTheme>,
}

impl gpui::Global for GlobalTheme {}
```

Optional ergonomic extension:

```rust
pub trait ActiveTheme {
    fn theme(&self) -> &ResolvedTheme;
}

impl ActiveTheme for gpui::App {
    fn theme(&self) -> &ResolvedTheme {
        &self.global::<GlobalTheme>().active
    }
}
```

Usage:

```rust
let theme = cx.theme();

div()
    .bg(theme.colors.sidebar_background)
    .border_color(theme.colors.border)
    .text_color(theme.colors.text);
```

Policy:

> normal first-party UI code should not contain literal app colors. Literal colors are allowed only in built-in theme definitions, images/assets, tests, or genuinely content-derived visuals.

---

# 8. Theme selection and live preview workflow

## 8.1. Settings model

```rust
#[derive(Serialize, Deserialize)]
pub struct ThemeSelection {
    pub mode: ThemeModePreference,
    pub light: String,
    pub dark: String,
}

pub enum ThemeModePreference {
    System,
    Light,
    Dark,
}
```

Default:

```json
{
  "theme": {
    "mode": "system",
    "light": "InkVault Light",
    "dark": "InkVault Dark"
  }
}
```

## 8.2. Resolution

```text
ThemeSelection
 + current system appearance
 + ThemeRegistry
       ↓
selected name
       ↓
registry.get(name)
       ↓ success
GlobalTheme = Arc<ResolvedTheme>

missing/invalid
       ↓
built-in default for current appearance
 + diagnostic
```

## 8.3. Selector UX

Recommended Zed-like UX:

1. `Theme: Select…` command opens palette/list;
2. moving selection temporarily previews theme;
3. preview updates `GlobalTheme` only in memory;
4. `Enter` persists the selection;
5. `Escape` restores theme active before opening selector;
6. changing OS appearance under `mode=system` swaps to configured light/dark theme;
7. theme change refreshes windows.

Persistence is written **only on commit**, not on every arrow key.

## 8.4. Theme reload

P1 small-team behavior:

```text
startup/background load
+ explicit “Reload Themes” command
```

Do **not** add a directory watcher solely for theme hot reload in first implementation.

Why:

- themes are tiny and edited rarely;
- explicit reload is sufficient for authors;
- avoids another watcher lifecycle/error surface;
- Zed-level hot reload can be added after actual author demand.

If hot reload is later added, reuse existing dependency policy and do not introduce a new async runtime.

---

# 9. Where theme files live

## 9.1. Built-in

```text
crates/app/assets/themes/
  inkvault-light.json
  inkvault-dark.json
```

Bundled themes are validated in tests/build and act as immutable fallback.

## 9.2. Local user themes

Use the existing application config location derived from `PlatformServices` / `ProjectDirs`, e.g. logical:

```text
<InkVault config dir>/themes/*.json
```

The exact OS path remains `PlatformPaths.config_dir` concern.

Do not store themes in:

- vault root;
- `.obsidian`;
- hidden InkVault metadata inside the vault.

Why: theme is application appearance configuration, not user note data.

## 9.3. Future downloaded/community themes

Community theme install does **not** need WASM/plugin activation.

It can be a data-only package:

```text
theme-package/
  manifest.json
  themes/*.json
  icon_themes/*.json      # optional later
  icons/*.svg             # optional later
```

Host validates and copies assets into app-managed data directory.

No executable permission model required for a color-only package.

---

# 10. Icon themes

## 10.1. Separate from color themes

Adopt Zed's separation.

Color theme controls:

```text
icon
icon.muted
icon.disabled
icon.accent
```

Icon theme controls **which glyph/SVG** is used.

This allows combinations such as:

```text
Nord Dark colors + InkVault Default icons
Nord Dark colors + Minimal Line icons
Light colors + Material file icons
```

## 10.2. Scope v1

Do not allow replacing every command/action glyph initially.

First useful icon-theme surface:

```text
file tree:
  folder
  folder.open
  file.markdown
  file.image
  file.unsupported

navigation:
  chevron.collapsed
  chevron.expanded
```

Potential next additions only from concrete need:

- named folder icons;
- file suffix mappings;
- tab file icons.

Action icons such as Save/Search/Close/Warning should initially stay app-owned semantic glyphs; theme changes their tint through color tokens.

## 10.3. JSON shape

```json
{
  "$schema": "inkvault://schemas/icon-themes/v1",
  "schema_version": 1,
  "name": "Minimal Files",
  "author": "Example",
  "themes": [
    {
      "name": "Minimal Files",
      "appearance": "dark",
      "icons": {
        "folder": "icons/folder.svg",
        "folder.open": "icons/folder-open.svg",
        "file.markdown": "icons/markdown.svg",
        "file.image": "icons/image.svg",
        "chevron.collapsed": "icons/chevron-right.svg",
        "chevron.expanded": "icons/chevron-down.svg"
      }
    }
  ]
}
```

## 10.4. Asset security

User icon packages MUST:

- reference relative paths only;
- stay inside package root after lexical/canonical checks;
- use local SVG assets only;
- have file/count/decoded-size caps;
- reject external URLs/resources/scripts;
- fallback to built-in icon on missing/invalid asset.

Exact SVG sanitization depends on the GPUI asset/render path used at implementation time and should be tested with hostile fixtures before community distribution.

## 10.5. Icon selection settings

Use same pattern:

```json
{
  "icon_theme": {
    "mode": "system",
    "light": "InkVault Default",
    "dark": "InkVault Default"
  }
}
```

If v1 ships only one icon theme, settings/UI may be deferred while keeping the data boundary ready.

---

# 11. Obsidian theme import — what is realistically possible

## 11.1. Direct compatibility: NO

Do not claim:

> “InkVault supports Obsidian themes.”

An Obsidian theme can depend on arbitrary CSS selectors, dimensions, DOM structure and newer CSS functions. InkVault has none of those semantics.

## 11.2. Useful future feature: semantic palette importer

A bounded importer could accept an unpacked Obsidian theme:

```text
manifest.json
+ theme.css
```

and produce:

```text
inkvault-imported-theme.json
+ CompatibilityReport
```

It should **not** keep CSS loaded at runtime.

## 11.3. Mapping candidate

Example mapping:

| Obsidian variable | InkVault token |
|---|---|
| `--background-primary` | `editor.background` / main `background` depending surface policy |
| `--background-primary-alt` | `elevated_surface.background` |
| `--background-secondary` | `sidebar.background` / `surface.background` |
| `--background-modifier-hover` | `element.hover` |
| `--background-modifier-border` | `border` |
| `--background-modifier-border-focus` | `border.focused` |
| `--interactive-accent` / `--color-accent` | `accent` |
| `--interactive-accent-hover` | `accent.hover` |
| `--text-normal` | `text`, `editor.foreground` |
| `--text-muted` | `text.muted` |
| `--text-faint` | `text.disabled` or `text.placeholder` |
| `--text-accent` | `text.accent` |
| `--text-selection` | `editor.selection.background` |
| `--caret-color` | `editor.caret` |
| `--text-error` | `error` |
| `--text-warning` | `warning` |
| `--text-success` | `success` |

This mapping is approximate by design because InkVault UI topology differs from Obsidian DOM.

## 11.4. Import classes

Importer report:

```text
I0 = recognized literal semantic variables only, high-confidence palette import
I1 = recognized var() aliases that resolve inside imported declaration set
I2 = unsupported CSS color expressions/selectors ignored; partial result
I3 = theme depends materially on layout/DOM/custom assets; palette import not useful
```

First importer should support only I0 and perhaps simple I1.

Do not write an ad-hoc regex CSS parser if importer becomes a product feature. Choose a mature CSS parser in a separate small spike and parse declarations safely. Exact CSS evaluation (`color-mix`, OKLCH, selector cascade) remains explicitly out of scope.

## 11.5. Style Settings / Minimal Theme Settings

Existing compatibility research classified these as poor direct plugin targets because they exist around Obsidian CSS/theme machinery.

This supplement **does not change that decision**.

A future InkVault theme editor can expose its own token controls; it does not require emulating Style Settings plugin APIs.

---

# 12. Zed theme import — much cheaper optional interoperability

Because InkVault JSON is intentionally Zed-shaped, a later one-shot importer is straightforward:

```text
Zed Theme Family JSON v0.2
→ parse JSON as external DTO
→ retain recognized style keys
→ map syntax keys supported by InkVault
→ drop terminal/player/pane-only fields with diagnostics
→ write InkVault theme v1
```

This is safer and much cheaper than Obsidian CSS import.

Do not make Zed's schema URI/version InkVault's native persistence contract. Zed schema can evolve independently; import should be versioned adapter behavior.

Licensing of individual third-party theme packages remains the responsibility of the importer/user/distribution process; technical readability of JSON is not a redistribution license.

---

# 13. Concrete implementation workflow

## Phase T0 — semantic token refactor

Before external themes, make built-in UI consume one typed `ThemeColors` source.

Deliverables:

1. create `app::theme` module;
2. define complete built-in Light/Dark `ThemeColors`;
3. replace important hard-coded chrome/editor colors with semantic tokens;
4. add `GlobalTheme` access helper;
5. no user JSON yet.

Gate:

- existing system/light/dark behavior visually survives;
- changing `GlobalTheme` refreshes all visible app chrome/editor surfaces;
- no core/search dependency changes.

## Phase T1 — JSON schema + loader

1. add persistent `ThemeFamilySpec` / `ColorSpec`;
2. use `serde` + `serde_json`;
3. parse built-in JSON in tests;
4. add `<config>/themes/*.json` loader;
5. resolve each variant against built-in base;
6. produce `ThemeLoadReport` diagnostics;
7. invalid file isolated, app continues.

Gate:

- malformed JSON cannot crash startup;
- missing tokens inherit;
- bad color rejected with filename/theme/token diagnostic;
- duplicate theme name deterministic (recommended: user duplicate rejected rather than last-write-wins).

## Phase T2 — selector + system appearance

1. change setting model to `ThemeSelection`;
2. migrate old `system/light/dark` value;
3. add live preview selector;
4. Enter commits / Escape restores;
5. system appearance changes select corresponding configured variant;
6. missing selected theme falls back.

Gate:

- no persistent settings churn during preview;
- no visible half-applied theme state;
- system switch is immediate and does not reparse notes.

## Phase T3 — theme author tooling

Minimal tooling, not a full design app:

- `Reload Themes` command;
- diagnostics panel/log with file/line/token where possible;
- internal Theme Showcase screen rendering buttons/inputs/tabs/sidebar/editor/search/status states;
- optional `inkvault theme validate path.json` CLI only if project already has suitable command/test harness.

A full visual theme editor is deferred.

## Phase T4 — icon themes (optional after colors are stable)

1. separate `IconThemeRegistry`;
2. file-tree semantic icon IDs;
3. local SVG validation;
4. selector and fallback;
5. asset caps/security fixtures.

Do not combine T4 into T0/T1 if it delays ordinary color themes.

## Phase T5 — external importers (optional)

Order by cost:

1. Zed JSON importer;
2. Obsidian semantic CSS-variable importer spike;
3. only then decide whether either deserves product UI.

Neither importer is required for native theme v1.

---

# 14. Loading, threading and performance

## 14.1. No blocking filesystem on interactive callback

Follow handbook:

```text
background/dedicated app task
  read theme files
  parse JSON
  validate raw data
       ↓
foreground App update
  resolve/register/swap Arc<ResolvedTheme>
  refresh windows
```

Theme files are tiny, but the architecture should still avoid directory IO directly inside a render/action callback.

## 14.2. Theme switch cost

Target behavior:

- O(number of currently rendered elements) repaint;
- no vault scan;
- no Markdown parse;
- no FTS/index operation;
- no editor source recomputation;
- no full-document layout invalidation when only colors changed.

This is one reason **font family/font size/spacing/radius are not theme-v1 properties**.

## 14.3. Syntax/theme cache

If editor stores shaped/layout runs with embedded color values, theme change must invalidate only visual/style cache as needed, not source/projection identity.

Preferred separation:

```text
DisplayMap/source projection
    independent of theme

Layout/style key
    includes ThemeGeneration only where color/materialized style is cached
```

Do not rebuild tree-sitter Markdown tree because a theme changed.

## 14.4. Generation

Simple optional counter:

```rust
pub struct ThemeGeneration(pub u64);
```

Increment on active resolved theme change. Render/layout caches that actually bake theme style can include it in their key.

Do not create an app-wide generic generation/event bus.

---

# 15. Validation and tests

## 15.1. Parser/registry tests

Must cover:

- built-in Light/Dark always parse;
- invalid JSON;
- unsupported schema version;
- invalid hex;
- alpha values;
- missing fields inherit;
- duplicate theme name;
- empty family/themes list;
- theme with wrong appearance;
- selected missing theme fallback;
- user theme removal while selected;
- no panic on arbitrary UTF-8 strings in metadata/token values.

## 15.2. Golden token coverage

Maintain one test that every runtime `ThemeColors` field has:

- built-in Light value;
- built-in Dark value;
- serialization mapping name documented.

This prevents UI code adding an unthemeable color role silently.

## 15.3. Theme showcase

One internal/manual visual surface should show:

```text
background/surface/elevated
text states
icons states
buttons/hover/active/disabled
inputs/focus
menus/popovers
sidebar/tree
inactive/active tabs
editor Markdown styles
selection/caret
search match current/non-current
error/warning/success/info
```

This gives a small team a single place to inspect theme regressions.

## 15.4. Accessibility lint

Do not reject arbitrary themes solely on contrast, but emit warnings for key pairs below recommended contrast:

```text
text on background
text.muted on background
accent.foreground on accent
editor.foreground on editor.background
```

Implement sRGB relative-luminance/contrast calculation locally; no large dependency needed.

Built-in themes MUST meet the project's chosen accessibility contrast target.

---

# 16. Risks and fallback

## RISK-1 — token explosion

If every component requests bespoke colors, schema becomes another CSS API.

Mitigation:

- add semantic token only when at least two surfaces or a strong persistent concept need it;
- component-specific details derive from generic roles where reasonable;
- periodic review for duplicates.

Fallback: keep internal aliases without expanding external schema until meaning is stable.

## RISK-2 — theme schema becomes layout/design system

Obsidian themes can alter fonts, dimensions, radius, shadows and component geometry. Supporting that would make theme changes affect layout and complicate the editor.

Mitigation v1:

> native theme schema controls colors + supported Markdown syntax colors only.

Font size/family, density, spacing, geometry remain app settings/design constants.

## RISK-3 — user themes break after new UI tokens

Mitigation:

- custom theme = partial refinement;
- new token receives built-in appearance fallback;
- no requirement that every user theme update on every app release.

## RISK-4 — selected custom theme is deleted/corrupt

Fallback:

- preserve configured theme name in settings;
- activate built-in same-appearance fallback;
- non-modal diagnostic;
- if file returns after reload, it can be selected/used again.

Never fail app startup.

## RISK-5 — contrast makes UI unusable

Mitigation:

- preview before commit;
- Escape rollback;
- contrast diagnostics;
- built-in emergency reset command, e.g. `Appearance: Reset Theme`.

Reset must work even when current theme makes UI difficult to read (keyboard command/palette route).

## RISK-6 — dependency temptation (`gpui-component`)

A ready-made registry may look cheaper than 200–500 lines of app code, but current/upstream stack churn can pull InkVault off its pinned GPUI foundation.

Fallback/decision rule:

> adopt a third-party theme library only if InkVault already independently adopts its broader UI stack, or if a future library exposes a small standalone theme crate with exact GPUI compatibility and clean dependency graph.

## RISK-7 — Obsidian importer expectations

Users may interpret a palette import as theme compatibility.

Mitigation:

- label feature `Import colors from Obsidian theme`, not `Install Obsidian theme`;
- produce imported/ignored variable report;
- never execute CSS.

## RISK-8 — malicious SVG icon packages

Mitigation:

- icon replacement separate from initial color themes;
- local-only assets;
- path containment;
- sanitize/restrict SVG feature subset according to renderer evidence;
- size/count limits;
- fallback icon.

---

# 17. Fallback decisions

If custom JSON themes become disproportionately expensive:

### Fallback A — built-in palettes only

Keep the same internal semantic `ThemeColors` + `ThemeSelection` architecture, but disable loading arbitrary user files. Nothing else must be redesigned.

### Fallback B — no icon theme ecosystem

Keep icon color tokens; fixed InkVault SVG assets remain. Color themes still fully work.

### Fallback C — no external importer

Native InkVault JSON remains self-sufficient. Obsidian/Zed importers are convenience features, not architecture dependencies.

These fallbacks are intentionally cheap because core decision = semantic theme tokens, not community theme marketplace.

---

# 18. Handbook delta if accepted

После принятия этого supplement handbook должен получить узкий delta.

## §1 Stack / UI

Добавить:

```text
Theme runtime: app-owned semantic ThemeRegistry / GlobalTheme on GPUI.
Persistence: versioned JSON via serde/serde_json.
No CSS runtime.
```

Не добавлять новую foundation crate dependency.

## §2 Session/settings

Заменить conceptual setting:

```text
theme = system/light/dark
```

на:

```text
ThemeSelection {
  mode: system | light | dark,
  light: ThemeName,
  dark: ThemeName,
}
```

Built-in defaults preserve current product behavior.

Custom user theme loading can remain post-MVP/deferred if roadmap requires; internal semantic ThemeColors should still be used from the beginning.

## §5 Repository

Добавить логический app module:

```text
crates/app/src/theme/
  model.rs
  color.rs
  registry.rs
  loader.rs
  settings.rs
```

and:

```text
crates/app/assets/themes/
```

No `theme-core` crate.

## §5 Dependency direction

Explicit:

- only `app` owns GPUI theme/runtime types;
- `core` and `search-index` never import theme DTO/GPUI colors;
- Markdown syntax semantics may expose neutral style categories, but actual colors are app projection.

## UI implementation rules

Add MUST/SHOULD:

- first-party app chrome SHOULD use semantic theme tokens instead of hard-coded colors;
- theme switching MUST NOT change source/editor identity;
- color-only switch MUST NOT require Markdown reparse or vault/index work;
- invalid external theme MUST fall back safely;
- built-in Light/Dark are always present.

## Platform/settings

Theme files use `PlatformPaths.config_dir/themes` or equivalent app config location; never `.obsidian` or vault metadata.

## Deferred/non-goals

Clarify:

- `custom CSS/theme ecosystem` still means **no arbitrary CSS execution**;
- a data-only InkVault JSON theme ecosystem is allowed by this supplement;
- Obsidian theme CSS compatibility remains non-goal;
- optional semantic palette importer is not runtime compatibility.

## Diagnostics/tests

Add:

- theme parse/load diagnostics;
- fallback test;
- built-in token completeness test;
- theme showcase/manual visual check before changing external token contract.

---

# 19. Recommended final API surface v1

Keep the public/internal contract small:

```text
ThemeFamilySpec
ThemeSpec
ThemeStyleRefinement
ColorSpec
ThemeAppearance

ResolvedTheme
ThemeColors
SyntaxTheme

ThemeRegistry
  get(name)
  list()
  replace_user_themes(...)
  resolve_selection(...)

ThemeSelection
  mode
  light
  dark

GlobalTheme
ActiveTheme::theme()
```

Optional later:

```text
IconThemeFamilySpec
IconThemeRegistry
IconThemeSelection

ThemeImportReport
ObsidianPaletteImporter
ZedThemeImporter
```

Do not expose a plugin/WASM theme API in first version. A community theme is data. Plugins that render host-owned UI should automatically inherit current semantic host theme.

If plugin platform later needs colored semantic content, give finite semantic roles (e.g. `default/accent/success/warning/error/muted`) rather than raw access to GPUI theme structs.

---

# 20. Decision matrix

| Question | Decision v1 | Confidence |
|---|---|---|
| Native theme format | **versioned JSON** | High |
| Serialization | **serde + serde_json** | High |
| Runtime model | **typed ResolvedTheme + semantic ThemeColors** | High |
| Registry placement | **`crates/app/src/theme`, GPUI global** | High |
| New theme crate | **No** | High |
| `gpui-component::ThemeRegistry` dependency | **No now; pattern only** | High |
| `gpui-component 0.5.1` pin | **No** | High |
| upgrade to gpui-component 0.6 stack for themes | **No** | High |
| `gpui-themes` dependency | **No now** | Medium/High |
| Zed architecture reference | **Yes** | High |
| Copy Zed schema/source as InkVault contract | **No** | High |
| Theme selection | **mode + separate light/dark names** | High |
| Partial themes | **Yes, refine built-in appearance base** | High |
| Cross-user-theme inheritance | **No v1** | High |
| Native color syntax | **hex sRGB RGB/RGBA only** | High |
| Font/spacing/radius in color theme v1 | **No** | High |
| Markdown syntax colors | **Yes, small semantic map** | High |
| Icon tint in color theme | **Yes** | High |
| Icon glyph replacement | **Separate IconTheme** | High |
| Full UI icon replacement v1 | **No** | Medium/High |
| Local theme location | **app config, outside vault** | High |
| Live selector preview | **Yes** | High |
| File-system hot reload required | **No; explicit reload first** | High |
| Obsidian `theme.css` execution | **No** | High |
| Obsidian palette importer | **Optional later, partial only** | High |
| Zed JSON importer | **Optional later, cheaper** | High |
| Theme packages require WASM runtime | **No** | High |

---

# 21. Practical recommendation for the first implementation PRs

For a 1–2 person team, avoid building “theme marketplace” first.

### PR 1 — internal semantic theming

- `ThemeColors` typed struct;
- built-in Light/Dark;
- `GlobalTheme`;
- migrate shell/sidebar/tabs/editor/search/conflict UI from raw colors;
- tests for token completeness.

### PR 2 — selection model

- `ThemeSelection { mode, light, dark }`;
- system appearance switch;
- Theme Selector preview/commit/rollback;
- migration from old simple mode.

### PR 3 — JSON custom themes

- Serde DTO;
- `ColorSpec` parser;
- registry/user loader;
- `<config>/themes`;
- diagnostics + Reload Themes;
- 2–3 sample custom fixtures.

Only after these are stable:

### PR 4 — icon theme spike

File-tree SVG replacements only.

### PR 5 — importer spike

Prefer Zed JSON first. Obsidian semantic CSS-variable import only if users actually ask for it.

---

# 22. Primary sources rechecked 2026-09-06

## InkVault project authority

- `inkvault-implementation-foundation-handbook-v1.md`
- `inkvault-plugins-markdown-cleanup-supplement-v2.md`
- `inkvault-obsidian-api-compatibility-research-v2.md`

## Obsidian

- Official sample theme repository / release format:  
  https://github.com/obsidianmd/obsidian-sample-theme
- Official styling docs / CSS variables:  
  https://docs.obsidian.md/Reference/CSS%20variables/About%20styling
- Official color variable reference:  
  https://docs.obsidian.md/Reference/CSS%20variables/Foundations/Colors
- Theme checklist/guidance:  
  https://docs.obsidian.md/oo/theme

Verified conclusions:

- community theme implementation is `theme.css` plus manifest metadata;
- semantic CSS variables are encouraged;
- CSS can affect far more than colors;
- Obsidian 1.13 docs note transition to OKLCH/color-mix for color mixing and deprecate several old RGB/HSL variables.

## Zed

- Theme extensions and schema:  
  https://zed.dev/docs/extensions/themes
- Theme selection/local themes:  
  https://zed.dev/docs/themes
- Appearance settings:  
  https://zed.dev/docs/appearance
- Icon themes:  
  https://zed.dev/docs/extensions/icon-themes
- Current `ThemeRegistry` source for architecture reference:  
  https://github.com/zed-industries/zed/blob/main/crates/theme/src/registry.rs
- Current theme colors source:  
  https://github.com/zed-industries/zed/blob/main/crates/theme/src/styles/colors.rs
- Built-in Ayu theme JSON example:  
  https://github.com/zed-industries/zed/blob/main/assets/themes/ayu/ayu.json

Verified conclusions:

- Zed stores color themes as Theme Family JSON with light/dark variants and semantic style tokens;
- settings separate appearance mode from selected light/dark theme;
- theme and icon theme are separate concepts;
- runtime registry holds resolved color themes and icon themes with defaults/fallbacks.

## GPUI ecosystem candidates

- `gpui-component 0.5.1`:  
  https://docs.rs/crate/gpui-component/0.5.1
- current `gpui-component` crate line:  
  https://docs.rs/crate/gpui-component/latest
- older compatible `ThemeRegistry` API docs:  
  https://docs.rs/gpui-component/latest/gpui_component/theme/struct.ThemeRegistry.html
- GPUI Toolkit tutorial:  
  https://github.com/pierreaubert/gpui-toolkit/blob/main/TUTORIAL.md
- GPUI Toolkit release policy:  
  https://github.com/pierreaubert/gpui-toolkit/blob/main/RELEASE.md

Verified conclusions:

- `gpui-component 0.5.1` targeted GPUI 0.2.2 but has a broad dependency graph inappropriate to add only for themes;
- `gpui-component 0.6.0` is a newer GPUI Kit architecture based on `gpui-pre/gpui-base`, so adopting it is not a local theme-library choice for current InkVault;
- `gpui-themes` belongs to a broader toolkit/design stack and its GPUI-dependent lane is source-beta.

---

# 23. Final directive

Build the theme system **like Zed in architecture, not by embedding Zed or Obsidian styling runtimes**:

```text
semantic tokens
→ versioned JSON refinement
→ Serde
→ app-owned registry
→ resolved GPUI colors
→ global active theme
→ live selector + safe fallback
```

Then, separately:

```text
color theme     = colors/syntax/tints
icon theme      = local SVG glyph mapping
Obsidian import = optional one-shot semantic palette conversion
```

This gives InkVault a theme ecosystem that is small enough for 1–2 maintainers, consistent with the pinned GPUI architecture, safe to load as ordinary data, and capable of growing toward a Zed-like user experience without importing a browser/CSS engine or a second UI framework.
