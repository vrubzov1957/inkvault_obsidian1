#!/usr/bin/env python3
"""Hand the interface's English text to a translator, and take the translation back.

Iteration 94 built the layer; this is the other half of "a translation is a data change". It writes
**one** self-describing file — the message ids, the rules for translating them, the exact shape the
answer must come back in, and a glossary — and it reads that same file back, validates it, and writes
`crates/app/assets/locales/<code>.json`.

    scripts/i18n_task.py --export --language ru --out /tmp/inkvault-i18n-ru
    scripts/i18n_task.py --import /tmp/inkvault-i18n-ru/TRANSLATION-TASK.md --language ru
    scripts/i18n_task.py --import … --language ru --dry-run

## Why one file and not a JSON file plus a README

Because the translator is an agent, and the thing it must not lose is the *rules*. A payload with no
rules gets literal translations; a README the agent reads once and a payload it edits afterwards gets
rules that drift out of sight. Both live in the same file, the rules above the payload, and the
importer extracts the payload by its fence marker — so the agent may add notes anywhere else in the
file without breaking the round trip.

## Why JSONL inside a Markdown fence

A JSON object per line survives every failure mode that matters here: the ids contain em dashes,
typographic quotes and full sentences (so a delimiter format would need escaping), a single broken
line is a line rather than the whole file (so one typo costs one message), and the order is the file's
own (so a diff between two translations is readable).

## The id is the English text

`{"id": "Close", "ru": "Закрыть"}`. The id is not a key to invent; it is the sentence as it appears
in the source. The importer refuses an id the source does not contain, because a catalog entry nothing
calls is a translation that can never be displayed.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

import i18n_catalog as catalog

ROOT = Path(__file__).resolve().parent.parent
LANGUAGE_NAME = {
    "ru": "Russian",
}
FENCE_OPEN = "```jsonl translate-payload"
FENCE_CLOSE = "```"
PLACEHOLDER = re.compile(r"\{([A-Za-z0-9_]+)\}")

# Terms that are not translated. Kept in one place so the exported file and the importer's advice
# cannot disagree about what a translator was told.
KEEP_VERBATIM = [
    "InkVault",
    "Git",
    "Markdown",
    "JSON",
    "TTS",
    "SSML",
    "URL",
    "API",
    "CPU",
    "GPU",
    "RAM",
    "PDF",
    "CSV",
    "SQLite",
    "WASM",
    "WebSocket",
    "OpenAI",
    "Vox",
    "Edge",
    "macOS",
    "Windows",
    "Linux",
    "PT Sans",
    "JetBrains Mono",
    "Inter",
    "InkVault Light",
    "InkVault Classic Dark",
    "Horizon Dark",
    "Cmd",
    "Ctrl",
    "Shift",
    "Alt",
    "Esc",
    "Enter",
    "Tab",
    "Space",
    "Backspace",
    "Delete",
    "Home",
    "End",
    "Page Up",
    "Page Down",
]

# Recurring nouns, so 508 sentences do not acquire 508 spellings of "note". The suggestions are the
# words Obsidian's own Russian interface uses where one exists, so a reader who knows that app is not
# surprised here.
GLOSSARY = [
    ("vault", "хранилище", "the folder InkVault opens; Obsidian's own Russian term"),
    ("note", "заметка", ""),
    ("editor", "редактор", ""),
    ("settings", "настройки", "the window and the noun"),
    ("appearance", "внешний вид", "the settings section, and the theme picker"),
    ("theme", "тема", ""),
    ("interface", "интерфейс", ""),
    ("sidebar", "боковая панель", "the left panel"),
    ("right pane", "правая панель", ""),
    ("tab", "вкладка", ""),
    ("folder", "папка", ""),
    ("file", "файл", ""),
    ("link", "ссылка", "both a Markdown link and a wiki link"),
    ("tag", "тег", ""),
    ("trash", "корзина", ""),
    ("plugin", "плагин", ""),
    ("core plugin", "встроенный плагин", "ships with the app"),
    ("hotkey", "горячая клавиша", ""),
    ("shortcut", "сочетание клавиш", ""),
    ("find", "поиск", "the find bar; the verb is «найти»"),
    ("replace", "замена", ""),
    ("match", "совпадение", "a find match"),
    ("spelling", "орфография", ""),
    ("dictionary", "словарь", ""),
    ("reading mode", "режим чтения", ""),
    ("read aloud", "чтение вслух", "the feature"),
    ("commit", "коммит", "the Git noun; the verb is «закоммитить»"),
    ("repository", "репозиторий", ""),
    ("auto-commit", "автокоммит", ""),
    ("minimap", "миникарта", ""),
    ("breadcrumb", "путь к заметке", "the bar that shows where the note is"),
    ("preview", "предпросмотр", ""),
    ("toolbar", "панель инструментов", ""),
    ("status bar", "строка состояния", ""),
    ("zoom", "масштаб", ""),
    ("width", "ширина", ""),
    ("font", "шрифт", ""),
    ("size", "размер", ""),
    ("line height", "высота строки", ""),
    ("margin", "поле", "the page margin"),
    ("export", "экспорт", ""),
    ("import", "импорт", ""),
    ("install", "установить", "the verb"),
    ("uninstall", "удалить", "the verb; «удалить плагин», not «деинсталлировать»"),
    ("enable", "включить", ""),
    ("disable", "отключить", ""),
    ("reset", "сбросить", ""),
    ("apply", "применить", ""),
    ("cancel", "отмена", "the button; «Отмена»"),
    ("close", "закрыть", ""),
    ("remove", "удалить", ""),
    ("rename", "переименовать", ""),
    ("copy", "копировать", ""),
    ("paste", "вставить", ""),
    ("cut", "вырезать", ""),
    ("undo", "отменить", ""),
    ("redo", "повторить", ""),
]


def source_map() -> dict[str, str]:
    """Every message id, mapped to the module file that draws it.

    The layer's own directory is skipped: `i18n/mod.rs` forwards ids it was given and holds a few in
    its tests, so a scan of it would put test fixtures in front of a translator. Everywhere else, an
    id found in a test is still a real id — the label it asserts on is drawn by the same module.

    The id goes through `catalog.rust_id` for the same reason the catalog's own inventory does
    (iteration 95): the pattern matches the *source text* of a literal, and a message wrapped across
    two lines with a `\\` continuation is one string at runtime. Exporting the source text would hand
    the translator a key with a newline in it, and the answer would come back for a key no call site
    can look up — a translation that is complete, accepted, and never displayed.
    """
    found: dict[str, str] = {}
    for path in sorted(catalog.SOURCE_ROOT.rglob("*.rs")):
        if "i18n" in path.parts:
            continue
        text = catalog.strip_comments(path.read_text(encoding="utf-8"))
        for body in catalog.TR_LITERAL.findall(text):
            found.setdefault(catalog.rust_id(body), path.name)
    return found


def payload_lines(messages: dict[str, str], language: str) -> list[str]:
    lines = []
    for msgid in sorted(messages):
        line = {"id": msgid, "src": messages[msgid], language: ""}
        lines.append(json.dumps(line, ensure_ascii=False))
    return lines


def instructions(language: str, messages: dict[str, str]) -> str:
    name = LANGUAGE_NAME.get(language, language)
    count = len(messages)
    placeholders = sorted(msgid for msgid in messages if PLACEHOLDER.search(msgid))
    slot_list = "\n".join(f"- `{msgid}`" for msgid in placeholders) or "- (none)"
    keep = ", ".join(f"`{term}`" for term in KEEP_VERBATIM)
    glossary = "\n".join(
        f"| {term} | {translation} | {note} |" for term, translation, note in GLOSSARY
    )
    return f"""# Translation task — {name} (`{language}`) for InkVault

**What this file is.** Every string the InkVault interface can display, as it appears in the source,
with an empty field for its {name} translation. Fill the field. That is the whole job.

**What comes back.** This same file, with every `"{language}": ""` filled in. Nothing else changes:
not the ids, not the order, not the fence, not the rules above it. A script reads the block, checks
it, and writes the catalog the app loads at runtime.

**How much.** {count} messages. {len(placeholders)} of them contain a placeholder.

---

## 1. What to translate

- Translate the **value** of `"{language}"`. Never the `"id"`.
- `"src"` names the module that draws the message. It is context, not content — do not change it.
- Translate **only** what is inside the fenced block near the end of this file. The prose you are
  reading is documentation; leave it alone.

## 2. Voice and register

- Interface Russian, not literary Russian. Short. A button says what it does: `Закрыть`,
  `Применить`, `Сбросить`.
- Imperative for actions, noun for things. `New note` → `Новая заметка`; `Delete note` →
  `Удалить заметку`.
- No `Вы`/`вы` in messages: the interface addresses nobody. Where English says `you`, restructure or
  drop it. `Your changes are saved` → `Изменения сохранены`.
- Sentence case, as in English: first word capitalised, the rest lower case except proper nouns and
  the words listed in §5. No Title Case in Russian.
- Keep the terminal period **if and only if** the English has one. A button, a row title, a tab and a
  menu item never end with a period; a sentence does.
- Prefer the shorter phrasing. The settings column is narrow and a string that overflows is a visual
  defect, not a translation choice. Aim for no more than ~10% longer than the English.

## 3. Placeholders — the one rule that breaks the app

A placeholder is a `{{name}}` in braces. It is replaced at runtime by a value.

- Copy it **verbatim**: same name, same braces, same spelling, same case.
- Never translate the name inside the braces. `{{name}}` stays `{{name}}`, not `{{имя}}`.
- Never add a placeholder the id does not have, and never drop one it does. A dropped placeholder
  renders the value nowhere; an invented one renders the literal text `{{name}}` on screen.
- You may move it. Russian word order is not English word order: put `{{name}}` where the Russian
  sentence needs it.

The {len(placeholders)} messages with placeholders:

{slot_list}

**Numbers need special care.** The app has no plural machinery: there is one string per message, and
it is used for every count. Russian needs three forms (`1 заметка`, `2 заметки`, `5 заметок`), so a
sentence of the shape `{{n}} notes` cannot be translated correctly for all numbers. Use the **label**
form instead, which never agrees with the number:

| English | Wrong | Right |
|---|---|---|
| `Saved {{n}} notes` | `Сохранено {{n}} заметок` (wrong for 1 and 2) | `Сохранено заметок: {{n}}` |
| `{{n}} files` | `{{n}} файла` | `Файлов: {{n}}` |

If a count has no placeholder in the id, it is not a count — leave it alone.

## 4. Punctuation and characters

- `…` is one character (U+2026), not three periods. Keep it as `…`; Russian uses the same mark.
- `—` is an em dash (U+2014), used as the English sentence dash. Russian uses the same mark with
  spaces around it, as in the English.
- `“ ”` are typographic quotes. In Russian use `« »` (guillemets), with no spaces inside.
- `'` in an English contraction has no Russian equivalent — translate the meaning, not the
  apostrophe.
- Do not introduce `ё` inconsistently: use `ё` where the word has it (`включён`, `ещё`). It reads
  better and it is what the rest of the app will use.
- Never use a non-breaking space unless the English has one. Alignment is the layout's job.

## 5. Never translate

{keep}

Also: file extensions (`.md`, `.json`), paths (`~/Documents`), element ids, plugin ids, theme names,
font names, and anything inside backticks in an id — it is a literal the reader will type.

## 6. Glossary

One word per concept, used everywhere. Where a cell in the third column says why, that reason wins
over a synonym you prefer.

| English | {name} | Note |
|---|---|---|
{glossary}

## 7. The format — exact

The block at the end of this file is **JSON Lines**: one JSON object per line, {count} lines.

- One line per message. Do not wrap a line.
- Keep the keys `id`, `src`, `{language}`. Add nothing, remove nothing.
- Fill `"{language}"` with the translation. `""` means "not translated yet" and the app falls back
  to the English id — an empty value is safe, a wrong one is visible.
- Escape as JSON requires: a double quote inside the translation becomes `\\"`, a backslash becomes
  `\\\\`. Do not escape the em dash, the guillemets or any Cyrillic — the file is UTF-8.
- No trailing comma, no comment, no blank line inside the block.
- Keep the order. It is the source order, and it is what makes a diff between two translations
  readable.

The importer refuses, with the line number: a line that is not JSON, an `id` the source does not
contain, a duplicate `id`, a placeholder set that does not match the id, and a non-string value. It
accepts an empty value and reports it as untranslated.

## 8. If something cannot be translated

Do not change the id, do not split it, do not leave a note inside the block. Translate it as well as
you can, and add a `## Notes` section at the very bottom of this file, outside the block:

```
## Notes
- `Previewing {{name}} — not applied yet` — the English is a fragment; I rendered it as …
```

---

## Payload

<!-- The block below is the only part of this file that changes. -->

"""


def export(language: str, out: Path) -> int:
    messages = source_map()
    if not messages:
        print("no message ids found; run this from the repository root", file=sys.stderr)
        return 1
    out.mkdir(parents=True, exist_ok=True)
    path = out / "TRANSLATION-TASK.md"
    body = instructions(language, messages)
    body += FENCE_OPEN + "\n"
    body += "\n".join(payload_lines(messages, language)) + "\n"
    body += FENCE_CLOSE + "\n"
    path.write_text(body, encoding="utf-8")
    placeholders = sum(1 for msgid in messages if PLACEHOLDER.search(msgid))
    print(f"wrote {path}")
    print(f"  {len(messages)} messages, {placeholders} with placeholders")
    print(f"  import with: scripts/i18n_task.py --import {path} --language {language}")
    return 0


def extract_payload(path: Path) -> tuple[list[str], list[str]]:
    """The payload lines, whether the file is the exported Markdown or a bare JSONL file.

    The exported task keeps its rules and its payload in one file, and the importer finds the block by
    its fence marker so the translator may annotate the rest of the document freely. A translator that
    answers with a bare ``.jsonl`` — one object per line, no prose — is answering correctly too, so a
    file with no fence is read whole: the format is the contract, not the wrapper.
    """
    lines = path.read_text(encoding="utf-8").splitlines()
    if not any(line.startswith("```jsonl") for line in lines):
        return [line for line in lines if line.strip()], []
    start = next(i for i, line in enumerate(lines) if line.startswith("```jsonl"))
    payload = []
    for line in lines[start + 1 :]:
        if line.startswith(FENCE_CLOSE):
            return payload, []
        if line.strip():
            payload.append(line)
    return [], [f"{path}: the payload block is never closed with ```"]


def import_translation(path: Path, language: str, dry_run: bool) -> int:
    payload, problems = extract_payload(path)
    if problems:
        for problem in problems:
            print(f"FAIL {problem}", file=sys.stderr)
        return 1

    expected = source_map()
    catalog_body: dict[str, str] = {}
    failures: list[str] = []
    for number, line in enumerate(payload, start=1):
        try:
            entry = json.loads(line)
        except json.JSONDecodeError as error:
            failures.append(f"line {number}: not JSON ({error.msg})")
            continue
        if not isinstance(entry, dict):
            failures.append(f"line {number}: not a JSON object")
            continue
        msgid = entry.get("id")
        if not isinstance(msgid, str):
            failures.append(f"line {number}: no string `id`")
            continue
        if msgid not in expected:
            failures.append(f"line {number}: {msgid!r} is not a message id in the source")
            continue
        if msgid in catalog_body:
            failures.append(f"line {number}: {msgid!r} appears twice")
            continue
        value = entry.get(language)
        if not isinstance(value, str):
            failures.append(f"line {number}: {msgid!r} has no string {language!r}")
            continue
        if not value.strip():
            continue
        want = set(PLACEHOLDER.findall(msgid))
        have = set(PLACEHOLDER.findall(value))
        if want != have:
            failures.append(
                f"line {number}: {msgid!r} has slots {sorted(want)} but the translation has {sorted(have)}"
            )
            continue
        catalog_body[msgid] = value

    missing = sorted(set(expected) - set(catalog_body))
    translated = len(catalog_body)
    share = (100.0 * translated / len(expected)) if expected else 0.0

    if failures:
        for failure in failures:
            print(f"FAIL {failure}", file=sys.stderr)
        print(f"{len(failures)} failure(s); nothing written", file=sys.stderr)
        return 1

    print(f"{translated}/{len(expected)} translated ({share:.0f}%), {len(missing)} left empty")
    if missing:
        print("  untranslated (the app falls back to English for these):")
        for msgid in missing[:10]:
            print(f"    {msgid}")
        if len(missing) > 10:
            print(f"    … and {len(missing) - 10} more")

    if dry_run:
        print("dry run: nothing written")
        return 0

    target = catalog.CATALOG_ROOT / f"{language}.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    body = json.dumps(dict(sorted(catalog_body.items())), ensure_ascii=False, indent=2)
    target.write_text(body + "\n", encoding="utf-8")
    print(f"wrote {target.relative_to(ROOT)}")
    print("now run: python3 scripts/i18n_catalog.py --check")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--export", action="store_true")
    parser.add_argument("--import", dest="import_path", metavar="FILE")
    parser.add_argument("--language", default="ru")
    parser.add_argument("--out", metavar="DIR", default=None)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    if args.export:
        out = Path(args.out) if args.out else Path(f"/tmp/inkvault-i18n-{args.language}")
        return export(args.language, out)
    if args.import_path:
        return import_translation(Path(args.import_path), args.language, args.dry_run)
    parser.print_help()
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
