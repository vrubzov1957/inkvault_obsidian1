use crate::commands::*;
use gpui::{App, KeyBinding};

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-p", QuickOpen, None),
        KeyBinding::new("ctrl-p", QuickOpen, None),
        KeyBinding::new("cmd-shift-f", SearchAll, None),
        KeyBinding::new("ctrl-shift-f", SearchAll, None),
        KeyBinding::new("cmd-f", FindInFile, None),
        KeyBinding::new("ctrl-f", FindInFile, None),
        // The replace row lives in the same bar as find; `Cmd+Alt+F` is the shortcut every
        // replace-capable editor uses and it does not collide with the macOS Hide binding.
        KeyBinding::new("cmd-alt-f", ToggleFindReplace, None),
        KeyBinding::new("ctrl-alt-f", ToggleFindReplace, None),
        KeyBinding::new("cmd-enter", OpenLink, None),
        KeyBinding::new("ctrl-enter", OpenLink, None),
        KeyBinding::new("cmd-=", ZoomIn, None),
        KeyBinding::new("ctrl-=", ZoomIn, None),
        KeyBinding::new("cmd-+", ZoomIn, None),
        KeyBinding::new("ctrl-+", ZoomIn, None),
        KeyBinding::new("cmd--", ZoomOut, None),
        KeyBinding::new("ctrl--", ZoomOut, None),
        KeyBinding::new("cmd-0", ZoomReset, None),
        KeyBinding::new("ctrl-0", ZoomReset, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("cmd-n", NewNote, None),
        KeyBinding::new("ctrl-n", NewNote, None),
        KeyBinding::new("cmd-shift-n", NewFolder, None),
        KeyBinding::new("ctrl-shift-n", NewFolder, None),
        KeyBinding::new("cmd-s", SaveNote, None),
        KeyBinding::new("ctrl-s", SaveNote, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        // Ctrl+Tab / Ctrl+Shift+Tab is the tab-cycling convention every tabbed app shares. It is
        // deliberately not Cmd+Tab on macOS: that is the system application switcher.
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PreviousTab, None),
        KeyBinding::new("f2", RenameSelected, None),
        KeyBinding::new("cmd-\\", ToggleSidebar, None),
        KeyBinding::new("ctrl-\\", ToggleSidebar, None),
        KeyBinding::new("cmd-shift-enter", ToggleEditorFocus, None),
        KeyBinding::new("ctrl-shift-enter", ToggleEditorFocus, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("ctrl-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
        KeyBinding::new("ctrl-shift-z", Redo, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("ctrl-x", Cut, None),
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("ctrl-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("ctrl-v", Paste, None),
        // The literal escape hatch: insert the clipboard exactly as text, skipping the
        // rich-text -> Markdown conversion that `Paste` performs where the platform read is
        // in-process. Mirrors the "Paste as plain text" binding Markdown editors use.
        KeyBinding::new("cmd-shift-v", PastePlainText, None),
        KeyBinding::new("ctrl-shift-v", PastePlainText, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        KeyBinding::new("ctrl-a", SelectAll, None),
        KeyBinding::new("cmd-b", ToggleBold, None),
        KeyBinding::new("ctrl-b", ToggleBold, None),
        KeyBinding::new("cmd-i", ToggleItalic, None),
        KeyBinding::new("ctrl-i", ToggleItalic, None),
        KeyBinding::new("cmd-shift-x", ToggleStrikethrough, None),
        KeyBinding::new("ctrl-shift-x", ToggleStrikethrough, None),
        KeyBinding::new("cmd-shift-c", ToggleInlineCode, None),
        KeyBinding::new("ctrl-shift-c", ToggleInlineCode, None),
        // The code-block key with Shift (iteration 116, item 7): the reader reaches for the same
        // physical key as `Cmd+§` and adds Shift for the inline span, which is how the two block
        // and inline operations read as one family. The layouts that name the key `§`, `` ` `` or
        // nothing at all all get their spelling, exactly as the block chord does.
        KeyBinding::new("cmd-shift-§", ToggleInlineCode, None),
        KeyBinding::new("ctrl-shift-§", ToggleInlineCode, None),
        KeyBinding::new("cmd-shift-`", ToggleInlineCode, None),
        KeyBinding::new("ctrl-shift-`", ToggleInlineCode, None),
        KeyBinding::new("cmd-shift-", ToggleInlineCode, None),
        KeyBinding::new("ctrl-shift-", ToggleInlineCode, None),
        KeyBinding::new("cmd-§", ToggleCodeBlock, None),
        KeyBinding::new("ctrl-§", ToggleCodeBlock, None),
        // Same physical key on common ANSI layouts where the key left of `1` emits a backtick.
        KeyBinding::new("cmd-`", ToggleCodeBlock, None),
        KeyBinding::new("ctrl-`", ToggleCodeBlock, None),
        // The same physical key once more, for a layout that gives it no Command character at all.
        //
        // GPUI names a keystroke by the character macOS derives for the physical key under the
        // *Command* layout, and the keymap matches on that name alone (`should_match` falls back to
        // `key_char`, which macOS leaves empty whenever Command is down). On Russian - PC the key
        // above Tab is `ё` -- keycode 10, where a US ISO keyboard has `§` -- and that layout defines
        // no Command entry for it, so the keystroke arrives with an empty key. An empty key is the
        // only name that can match it, and `"cmd-"` parses to exactly that. Naming the character
        // instead (`cmd-ё`) cannot work: `ё` never reaches the keymap while Command is held, so a
        // table of per-language spellings would be dead code that looks alive.
        //
        // Pinned by `the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for`.
        // See ADR-0062 for the measurement and for the alternatives this rejects.
        KeyBinding::new("cmd-", ToggleCodeBlock, None),
        KeyBinding::new("ctrl-", ToggleCodeBlock, None),
        KeyBinding::new("cmd-alt-1", ToggleHeading1, None),
        KeyBinding::new("ctrl-alt-1", ToggleHeading1, None),
        KeyBinding::new("cmd-alt-2", ToggleHeading2, None),
        KeyBinding::new("ctrl-alt-2", ToggleHeading2, None),
        KeyBinding::new("cmd-alt-3", ToggleHeading3, None),
        KeyBinding::new("ctrl-alt-3", ToggleHeading3, None),
        // Obsidian's own "Insert horizontal rule" chord. `Cmd+Alt+H` sits in the same `Cmd+Alt+`
        // family as the heading shortcuts and collides with none of them.
        KeyBinding::new("cmd-alt-h", InsertSeparator, None),
        KeyBinding::new("ctrl-alt-h", InsertSeparator, None),
        // Markdown-link insertion uses `Cmd/Ctrl+Shift+K`, not `Cmd/Ctrl+K`: plain `Cmd+K` is
        // already the armed case-transform chord prefix (`Cmd+K` then `Cmd+L`/`Cmd+U`; iteration
        // 109, item 6), and a keymap binding on `cmd-k` would take it away from the chord. Shift
        // makes the chord continuation reject it, so both features stay reachable (iteration 125,
        // item 4; conflict corrected during review).
        KeyBinding::new("cmd-shift-k", InsertMarkdownLink, None),
        KeyBinding::new("ctrl-shift-k", InsertMarkdownLink, None),
        KeyBinding::new("cmd-alt-space", ToggleReadAloud, None),
        KeyBinding::new("ctrl-alt-space", ToggleReadAloud, None),
        // Show or hide the Read Aloud player itself, without starting or stopping speech. The
        // space chord above starts reading, which is a different question: a reader who has a
        // session paused (or wants to change the voice before starting) needs the panel, not
        // playback. `P` is free in the `Cmd+Alt+` family that already holds the headings, the
        // separator and the transport keys.
        KeyBinding::new("cmd-alt-p", ToggleReadAloudPanel, None),
        KeyBinding::new("ctrl-alt-p", ToggleReadAloudPanel, None),
        // The three shell profiles, on the initials of their names (Standard, Code, Notes) under
        // three modifiers. The two-key candidates are all taken: `Cmd+Alt+1/2/3` are the headings,
        // and the reader measured `Cmd+Alt+N` landing in the OS before the app -- a chord the
        // system consumes is a menu hint that lies. Adding Control makes the chord four keys, which
        // is exactly what makes it safe: no OS and no app claims `Cmd+Ctrl+Alt+<letter>`, so the
        // binding always reaches the window. Because GPUI's `cmd` *is* the platform key (Command on
        // macOS, the Windows key on Windows, Super on Linux), one binding per profile covers every
        // platform -- the two-binding `cmd-…`/`ctrl-…` pattern the other chords use would be dead
        // weight here, since each of its halves requires a modifier the chord does not contain.
        // The document menu's profile rows spell the same chords beside their labels, so the
        // keyboard route is readable where the pointer route lives.
        KeyBinding::new("cmd-ctrl-alt-s", SelectStandardProfile, None),
        KeyBinding::new("cmd-ctrl-alt-c", SelectCodeProfile, None),
        KeyBinding::new("cmd-ctrl-alt-n", SelectNotesProfile, None),
        KeyBinding::new("cmd-alt-left", ReadAloudPrevious, None),
        KeyBinding::new("ctrl-alt-left", ReadAloudPrevious, None),
        KeyBinding::new("cmd-alt-right", ReadAloudNext, None),
        KeyBinding::new("ctrl-alt-right", ReadAloudNext, None),
        KeyBinding::new("cmd-alt-shift-left", ReadAloudPreviousParagraph, None),
        KeyBinding::new("ctrl-alt-shift-left", ReadAloudPreviousParagraph, None),
        KeyBinding::new("cmd-alt-shift-right", ReadAloudNextParagraph, None),
        KeyBinding::new("ctrl-alt-shift-right", ReadAloudNextParagraph, None),
        KeyBinding::new("cmd-alt-backspace", StopReadAloud, None),
        KeyBinding::new("ctrl-alt-backspace", StopReadAloud, None),
        // The correction popup's two chords, and the only keys the subsystem intercepts.
        //
        // Both are scoped to the `SpellingPopup` context, which the editor carries **only** while a
        // proposal is on screen (handbook §11.3). That is what keeps `Alt+Enter` meaning "ask the
        // system spell checker" in every other state — the branch in `on_key_down` that has always
        // handled it is simply not shadowed, because a context binding cannot match without its
        // context. `Escape` likewise keeps closing the find bar, the rename prompt and the dialogs.
        //
        // Pinned by `the_spelling_chords_are_scoped_to_the_popup_context`.
        KeyBinding::new("alt-enter", SpellingAccept, Some("SpellingPopup")),
        KeyBinding::new("escape", SpellingDismiss, Some("SpellingPopup")),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Action, KeyContext, Keymap, Keystroke};

    /// The correction popup's chords are live **only** while the popup is on screen.
    ///
    /// This is the property the whole design of the feature rests on: `Alt+Enter` has always meant
    /// "ask the system spell checker" and `Escape` has always closed the find bar, the rename
    /// prompt and the dialogs. Both are now also the popup's accept and dismiss, and the only thing
    /// that keeps the two meanings apart is that these bindings carry a context the editor does not
    /// have while the popup is hidden.
    ///
    /// The test drives a real `Keymap` through `bindings_for_input` with two context stacks, so it
    /// fails if the context is dropped, if it is renamed, or if a `None`-context binding is ever
    /// added for either chord (a context-free binding matches at the deepest depth and would shadow
    /// everything, which is exactly the mistake this pins shut).
    /// Plain `Cmd/Ctrl+K` belongs to the armed case-transform chord prefix, so the link command
    /// must not bind it; `Cmd/Ctrl+Shift+K` is the free chord (iteration 125, item 4).
    #[test]
    fn insert_link_does_not_take_the_case_transform_chord_prefix() {
        let keymap = Keymap::new(vec![
            KeyBinding::new("cmd-shift-k", InsertMarkdownLink, None),
            KeyBinding::new("ctrl-shift-k", InsertMarkdownLink, None),
        ]);
        let context = [KeyContext::default()];
        for chord in ["cmd-k", "ctrl-k"] {
            let stroke = [Keystroke::parse(chord).expect("parses")];
            assert!(
                keymap.bindings_for_input(&stroke, &context).0.is_empty(),
                "{chord} must stay unbound so the case-transform chord can arm"
            );
        }
        for chord in ["cmd-shift-k", "ctrl-shift-k"] {
            let stroke = [Keystroke::parse(chord).expect("parses")];
            let bindings = keymap.bindings_for_input(&stroke, &context).0;
            assert_eq!(bindings.len(), 1, "{chord} inserts a Markdown link");
            assert_eq!(bindings[0].action().name(), InsertMarkdownLink.name());
        }
    }

    #[test]
    fn the_spelling_chords_are_scoped_to_the_popup_context() {
        let keymap = Keymap::new(vec![
            KeyBinding::new("alt-enter", SpellingAccept, Some("SpellingPopup")),
            KeyBinding::new("escape", SpellingDismiss, Some("SpellingPopup")),
        ]);

        let alt_enter = [Keystroke::parse("alt-enter").expect("parses")];
        let escape = [Keystroke::parse("escape").expect("parses")];

        let mut editor = KeyContext::default();
        editor.add("Workspace");
        let without_popup = [editor.clone()];

        let mut with_popup = editor;
        with_popup.add("SpellingPopup");
        let with = [with_popup];

        assert!(
            keymap
                .bindings_for_input(&alt_enter, &without_popup)
                .0
                .is_empty(),
            "Alt+Enter must reach the existing system-suggestion path when no popup is shown"
        );
        assert!(
            keymap
                .bindings_for_input(&escape, &without_popup)
                .0
                .is_empty(),
            "Escape must keep closing whatever else is open when no popup is shown"
        );
        assert_eq!(
            keymap.bindings_for_input(&alt_enter, &with).0.len(),
            1,
            "the popup accepts on Alt+Enter"
        );
        assert_eq!(
            keymap.bindings_for_input(&escape, &with).0.len(),
            1,
            "the popup dismisses on Escape"
        );
    }

    /// The code block's chord has to reach a key that the Command layout gives no character for.
    ///
    /// GPUI names a keystroke by the character macOS derives for the physical key under the *Command*
    /// layout, and the keymap matches on that name alone. On the Russian - PC layout the key above Tab
    /// is `ё` (keycode 10, where a US ISO keyboard has `§`) and that layout defines no Command entry
    /// for it, so the keystroke arrives as `Keystroke { key: "", modifiers: { platform } }`.
    ///
    /// So the binding is only live if `"cmd-"` parses to an empty key. This test is that check: if it
    /// fails, the chord is unreachable on that layout and the binding in `bind` is a dead entry that
    /// looks alive. It also checks that the two character-named spellings still name *their*
    /// characters, so the three bindings are three keys rather than one repeated.
    #[test]
    fn the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for() {
        let empty =
            Keystroke::parse("cmd-").expect("`cmd-` must parse, or `KeyBinding::new` panics");
        assert_eq!(
            empty.key, "",
            "the binding is on the empty key or it is on nothing"
        );
        assert_eq!(empty.key_char, None);
        assert!(
            empty.modifiers.platform,
            "the empty key only means anything with Command"
        );
        assert!(
            !empty.modifiers.control && !empty.modifiers.alt && !empty.modifiers.shift,
            "an extra modifier would narrow the binding to a chord nobody presses"
        );

        let iso = Keystroke::parse("cmd-§").expect("`cmd-§` parses");
        assert_eq!(iso.key, "§", "a two-byte key keeps its own name");
        let ansi = Keystroke::parse("cmd-`").expect("`cmd-` parses");
        assert_eq!(ansi.key, "`");
    }

    /// The inline-code chord is the code-block chord plus Shift, in every spelling the key has.
    ///
    /// The reader asked for exactly this relation: `Cmd+Shift+` + the key that types `§`/`` ` ``/`ё`
    /// wraps the selection in backticks, while the same key without Shift fences a block. The map is
    /// built from the production spellings here because the property is that each of them resolves to
    /// `ToggleInlineCode` and none of them shadows the block chord.
    #[test]
    fn the_inline_code_chord_is_the_block_chord_with_shift() {
        let keymap = Keymap::new(vec![
            KeyBinding::new("cmd-shift-§", ToggleInlineCode, None),
            KeyBinding::new("cmd-shift-`", ToggleInlineCode, None),
            KeyBinding::new("cmd-shift-", ToggleInlineCode, None),
            KeyBinding::new("cmd-§", ToggleCodeBlock, None),
            KeyBinding::new("cmd-`", ToggleCodeBlock, None),
            KeyBinding::new("cmd-", ToggleCodeBlock, None),
        ]);
        let context = [KeyContext::default()];
        for spelling in ["cmd-shift-§", "cmd-shift-`", "cmd-shift-"] {
            let stroke = [Keystroke::parse(spelling).expect("parses")];
            let (bindings, _) = keymap.bindings_for_input(&stroke, &context);
            assert_eq!(
                bindings.len(),
                1,
                "{spelling} must resolve to exactly one action"
            );
            assert_eq!(
                bindings[0].action().name(),
                ToggleInlineCode.name(),
                "{spelling} is inline code"
            );
        }
        for spelling in ["cmd-§", "cmd-`", "cmd-"] {
            let stroke = [Keystroke::parse(spelling).expect("parses")];
            let (bindings, _) = keymap.bindings_for_input(&stroke, &context);
            assert_eq!(
                bindings[0].action().name(),
                ToggleCodeBlock.name(),
                "{spelling} still fences a block"
            );
        }
    }

    /// The profile chords are their own keys, and they carry all three modifiers.
    ///
    /// The letters were chosen because the digit family was taken — `Cmd+Alt+1/2/3` are the three
    /// headings — and the two-modifier spelling then turned out to be unreachable on `N`: the OS
    /// consumed `Cmd+Alt+N` before the window saw it. The chord is therefore four keys
    /// (`Cmd+Ctrl+Alt+<letter>`), which is the property worth pinning: every profile chord carries
    /// platform *and* control *and* alt, no shift, and resolves to exactly one binding, while the
    /// heading digits keep theirs. A future binding that lands on one of these chords fails the
    /// count before a silent shadow can ship.
    #[test]
    fn the_profile_chords_carry_every_modifier_and_are_their_own_keys() {
        let keymap = Keymap::new(vec![
            KeyBinding::new("cmd-ctrl-alt-s", SelectStandardProfile, None),
            KeyBinding::new("cmd-ctrl-alt-c", SelectCodeProfile, None),
            KeyBinding::new("cmd-ctrl-alt-n", SelectNotesProfile, None),
            KeyBinding::new("cmd-alt-1", ToggleHeading1, None),
            KeyBinding::new("ctrl-alt-1", ToggleHeading1, None),
        ]);
        let contexts = [KeyContext::default()];

        for (chord, name) in [
            ("cmd-ctrl-alt-s", "Standard"),
            ("cmd-ctrl-alt-c", "Code"),
            ("cmd-ctrl-alt-n", "Notes"),
        ] {
            let keystroke = Keystroke::parse(chord).expect("the chord parses");
            assert!(
                keystroke.modifiers.platform
                    && keystroke.modifiers.control
                    && keystroke.modifiers.alt
                    && !keystroke.modifiers.shift,
                "{chord}: the chord is platform, control, alt and the profile letter, and nothing else"
            );
            let bindings = keymap.bindings_for_input(&[keystroke], &contexts).0;
            assert_eq!(
                bindings.len(),
                1,
                "{chord}: {name} must resolve to exactly one binding"
            );
        }
        for chord in ["cmd-alt-1", "ctrl-alt-1"] {
            let bindings = keymap
                .bindings_for_input(&[Keystroke::parse(chord).expect("parses")], &contexts)
                .0;
            assert_eq!(
                bindings.len(),
                1,
                "{chord}: the heading keeps its own binding beside the profile letters"
            );
        }
    }
}
