# ADR-0154: Iteration 91 — the Git history popup's filter compares what its rows paint

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0088 (the shared single-line control), ADR-0101 (a filter is a view of a list)

## Context

The reader asked for a search field in the floating Git history popup — the popup that lists the
active note's revisions, not the sidebar — and asked a question with it: "the row shows a date in the
form `2026-10-21 18:42`; check whether that is a Git name or something else, so the filter is
organised properly".

It is not a name and not a sha. It is the commit's **date**: `GitHistoryEntry::committed_at` is Git's
`%cI` (`2026-10-21T18:42:11+03:00`), and `git_history_date_label` paints the first sixteen bytes of
it. A filter over "the date" therefore has to answer two questions that a filter over "the name"
does not: which of the date's forms is searchable, and whether the commit's *message* is searchable
too.

## Decision

**A row's filter compares exactly the text the row paints, and the row now paints the subject.**

- The needle is the folded query (`FilterField::folded`), compared against
  `git_history_date_label(committed_at)` — the **painted** form, not the raw `%cI` — and against
  `subject`, case-insensitively, as one OR. `git_history_rows` is the one projection, and the list's
  count, its height, its scrollbar, the header's date range and the arrow keys all read it.
- The row **paints the subject**. It did not before, and a filter that can only be satisfied by text
  the row does not show is a filter that narrows the list for a reason the reader cannot see. The
  subject truncates on one line, because the row's height is the list's row height.
- The popup's own `FilterTarget::GitHistory` field is the **same control** as the sidebar's — the
  caret, the UTF-16 selection, the drag, the IME and the clear cross are `ui::filter_field`'s — and
  its focus is resolved against whether the popup is on screen (`git_history_filter_holds_keyboard`),
  because the popup is the only surface in the shell that can close *under* a focused field.

## Consequences

- A query the reader can read off a row is a query that works: `2026-10` narrows to a month, `caret`
  narrows to a commit, `18:42:11` narrows to nothing (the seconds are not on the row), and `note.md`
  narrows to nothing (the popup is already about one note).
- The arrow keys keep working while the field has the keyboard: `↑`/`↓` step the *filtered* list, so
  the footer's hint stays true and the reader can narrow and then walk the result without leaving the
  field.
- A popup whose filter matches nothing says so — "No revisions match the filter" — which is a
  different fact from "no commits for this note yet", and the two are now different sentences.
- Pinned by `the_history_filter_matches_the_painted_date_and_the_subject` and
  `the_history_projection_is_ordered_indices_into_the_unfiltered_list`.
