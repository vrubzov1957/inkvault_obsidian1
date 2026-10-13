//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use read_aloud_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// Whether the Read Aloud highlight belongs to the document revision currently on screen.
///
/// `plan` is the `(document, revision)` the active speech plan was built from; `accepted_stale` is
/// the live revision the user accepted when answering "Keep Old Text" to the edit-continuity
/// prompt. Both are legal reasons to paint the highlight — the plan one because the plan and the
/// document agree, the accepted one because the user explicitly chose to keep listening to the
/// immutable plan. Anything else (another note, a revision that was never accepted, or no plan at
/// all) means the ranges on screen and the ranges the worker is speaking no longer describe the
/// same text, so the highlight is withheld until the prompt is answered.
pub(super) fn read_aloud_highlight_for_revision(
    plan: Option<(DocumentId, Revision)>,
    accepted_stale: Option<(DocumentId, Revision)>,
    document_id: DocumentId,
    revision: Revision,
) -> bool {
    let Some((plan_document_id, plan_revision)) = plan else {
        return false;
    };
    plan_document_id == document_id
        && (plan_revision == revision || accepted_stale == Some((document_id, revision)))
}

/// The source byte a spoken fraction of the chunk names.
///
/// `spoken_source` is the planner's own projection — one source byte per character of the segment
/// text — so this counts exactly the characters the synthesizer is given. Interpolating over the
/// segment's source span instead counted the Markdown the planner strips, which is never spoken and
/// therefore pulled the estimate ahead of the voice; and because the fraction is a fraction of
/// *audio*, an over-counted character is a character the band reaches early.
///
/// An empty projection has nothing to point at. The fraction clamps, so an overshoot names the last
/// spoken character rather than one past it — one past the end is what let the band land outside
/// the row that is being read.
#[must_use]
pub(super) fn read_aloud_offset_in_chunk(
    spoken_source: &[SourceOffset],
    fraction: f64,
) -> Option<usize> {
    let last = spoken_source.len().checked_sub(1)?;
    let index = (last as f64 * fraction.clamp(0.0, 1.0)).round() as usize;
    Some(spoken_source[index.min(last)].0)
}

/// The position inside the chunk being spoken, from the frozen part and the still-running part.
///
/// `running` is `None` exactly while the session is paused, which is what makes a pause *freeze* the
/// position: the accumulated part is returned untouched instead of growing with wall time. Keeping
/// this pure is what lets the freeze be tested without a live window.
#[must_use]
pub(super) fn read_aloud_position(accumulated: Duration, running: Option<Duration>) -> Duration {
    accumulated + running.unwrap_or(Duration::ZERO)
}
