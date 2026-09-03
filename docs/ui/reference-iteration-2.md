# Iteration 2 visual reference notes

## Inputs

- Before: `docs/ui/current-iteration-2-before.png`
- Target reference: `docs/ui/ink-ref.png`

Both supplied images are retained verbatim so future iterations can compare against the same evidence.

## Observed gaps in the supplied before image

The before image had a noticeably narrower left tree region than the reference, less coherent top-tab chrome, weak close affordances, no visible text caret, active-line Markdown source reveal that visually flattened semantic headings, and fenced-code rows that did not behave as one continuous styled block while editing.

The underlying color tokens were already close to the reference; the larger mismatch was geometry/surface usage rather than a need for a broad palette rewrite.

## Iteration 2 source targets

- activity rail remains 48 logical px; tree width is 440 logical px to bring the left/content divider closer to the supplied reference proportions;
- inactive tab surface uses the same reference top-strip token as the main tab bar;
- UI/editor/search/rename inherit a single `Menlo` monospaced font family for deterministic interim metrics;
- tabs expose a compact explicit close control;
- editor selection and blinking caret are visible without changing source bytes;
- active heading/inline source reveal preserves semantic typography/color;
- fenced code remains a continuous background, gains rounded top/bottom treatment, revealable fences and a top-right copy affordance;
- global-search activation selects/highlights a current-source occurrence and defers scroll until the editor list is synchronized;
- inline tree rename (`F2`) renders a focused field with blinking caret.

## Next screenshot acceptance

A native screenshot is still required because this sandbox cannot launch the GPUI app. Compare at approximately the same window size and inspect:

1. left divider position and tree density;
2. icon/control centering in rail, sidebar toolbar and top strip;
3. inactive/active tab surfaces and close-button spacing;
4. heading geometry while the line is actively edited;
5. code-block corner continuity before/during focus;
6. caret visibility in editor, search, Quick Open and rename field;
7. search-hit highlight and viewport landing position.

Any further color changes should be made from pixel sampling of the new native screenshot/reference pair, not by introducing ad-hoc per-view colors.
