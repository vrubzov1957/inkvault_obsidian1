# GPUI Rendering

The editor uses GPUI ListState as its scroll authority. Visible rows are virtualized and expensive shaping is bounded. Caret geometry comes from shaped text rather than glyph approximations.
