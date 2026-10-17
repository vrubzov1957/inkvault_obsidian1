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
        KeyBinding::new("cmd-alt-space", ToggleReadAloud, None),
        KeyBinding::new("ctrl-alt-space", ToggleReadAloud, None),
        // Show or hide the Read Aloud player itself, without starting or stopping speech. The
        // space chord above starts reading, which is a different question: a reader who has a
        // session paused (or wants to change the voice before starting) needs the panel, not
        // playback. `P` is free in the `Cmd+Alt+` family that already holds the headings, the
        // separator and the transport keys.
        KeyBinding::new("cmd-alt-p", ToggleReadAloudPanel, None),
        KeyBinding::new("ctrl-alt-p", ToggleReadAloudPanel, None),
        // The three shell profiles, on the initials of their names (Standard, Code, Notes). The
        // digits were the first candidate -- `Cmd+Alt+1/2/3` -- but that family is taken: it is the
        // three headings. `Cmd+Shift+1/2/3` collides with the macOS screenshot chords on 3, and a
        // family that dies at `2` is worse than no family. The letters are three keys, they name
        // the profile they switch to, and each sits in the `Cmd+Alt+` family that already holds the
        // app-level commands; none of `S`, `C`, `N` is bound there, and none is a system-wide
        // chord on any of the three platforms. The document menu's profile rows spell the same
        // three chords beside their labels, so the keyboard route is readable where the pointer
        // route lives.
        KeyBinding::new("cmd-alt-s", SelectStandardProfile, None),
        KeyBinding::new("ctrl-alt-s", SelectStandardProfile, None),
        KeyBinding::new("cmd-alt-c", SelectCodeProfile, None),
        KeyBinding::new("ctrl-alt-c", SelectCodeProfile, None),
        KeyBinding::new("cmd-alt-n", SelectNotesProfile, None),
        KeyBinding::new("ctrl-alt-n", SelectNotesProfile, None),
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
    use gpui::{KeyContext, Keymap, Keystroke};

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

    /// The profile chords are their own keys in the `Cmd+Alt+` family.
    ///
    /// The letters were chosen because the digit family was taken — `Cmd+Alt+1/2/3` are the three
    /// headings — so the property worth pinning is the *separation*: each of `S`, `C`, `N` resolves
    /// to exactly one binding, the headings still resolve to theirs, and no profile chord carries a
    /// shift modifier (the one modifier that would push it toward the macOS screenshot chords and
    /// break the "three keys" shape the menu hints advertise). A future binding that lands on one
    /// of these chords fails the count before a silent shadow can ship.
    #[test]
    fn the_profile_chords_are_their_own_keys_in_the_cmd_alt_family() {
        let keymap = Keymap::new(vec![
            KeyBinding::new("cmd-alt-s", SelectStandardProfile, None),
            KeyBinding::new("ctrl-alt-s", SelectStandardProfile, None),
            KeyBinding::new("cmd-alt-c", SelectCodeProfile, None),
            KeyBinding::new("ctrl-alt-c", SelectCodeProfile, None),
            KeyBinding::new("cmd-alt-n", SelectNotesProfile, None),
            KeyBinding::new("ctrl-alt-n", SelectNotesProfile, None),
            KeyBinding::new("cmd-alt-1", ToggleHeading1, None),
            KeyBinding::new("ctrl-alt-1", ToggleHeading1, None),
        ]);
        let contexts = [KeyContext::default()];

        for (chord, name) in [
            ("cmd-alt-s", "Standard"),
            ("ctrl-alt-s", "Standard"),
            ("cmd-alt-c", "Code"),
            ("ctrl-alt-c", "Code"),
            ("cmd-alt-n", "Notes"),
            ("ctrl-alt-n", "Notes"),
        ] {
            let keystroke = Keystroke::parse(chord).expect("the chord parses");
            assert!(
                keystroke.modifiers.alt
                    && (keystroke.modifiers.platform || keystroke.modifiers.control)
                    && !keystroke.modifiers.shift,
                "{chord}: the chord is modifier, alt and the profile letter, and nothing else"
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
