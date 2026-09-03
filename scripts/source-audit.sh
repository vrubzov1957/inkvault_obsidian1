#!/usr/bin/env bash
set -euo pipefail

pass=0
fail=0

check() {
  local label="$1"
  shift
  if "$@"; then
    printf 'PASS: %s\n' "$label"
    pass=$((pass + 1))
  else
    printf 'FAIL: %s\n' "$label"
    fail=$((fail + 1))
  fi
}

not_grep() {
  local pattern="$1"
  shift
  ! grep -RInE "$pattern" "$@" >/dev/null 2>&1
}

grep_q() {
  local pattern="$1"
  shift
  grep -RInE "$pattern" "$@" >/dev/null 2>&1
}

check "workspace manifest exists" test -f Cargo.toml
check "toolchain pinned" grep_q 'channel = "1\.98\.0"' rust-toolchain.toml
check "no generated target directory" test ! -d target
check "no nested git directory" bash -c '! find . -mindepth 2 -type d -name .git -print -quit | grep -q .'
check "no source TODO/FIXME/unimplemented markers" not_grep 'TODO|FIXME|todo!\(|unimplemented!\(' crates
check "vault operations re-exported" grep_q 'pub use operations::\{[^}]*create_folder[^}]*create_note' crates/core/src/vault/mod.rs
check "full_reconcile re-exported" grep_q 'pub use reconcile::full_reconcile' crates/core/src/vault/mod.rs
check "theme constants do not call non-const gpui::rgba" not_grep '^pub const .*gpui::rgba\(' crates/app/src/ui/shell.rs
check "theme has const rgba constructor" grep_q '^const fn rgba\(' crates/app/src/ui/shell.rs
check "Stateful return used for interactive tree" grep_q 'fn render_tree.*Stateful<gpui::Div>' crates/app/src/ui/window.rs
check "Stateful return used for rail button" grep_q 'fn rail_button.*Stateful<gpui::Div>' crates/app/src/ui/window.rs
check "Stateful return used for action button" grep_q '^fn action_button.*Stateful<gpui::Div>' crates/app/src/ui/window.rs
check "quick-open scroll container is stateful" grep_q 'id\("quick-open-results"\).*overflow_y_scroll' crates/app/src/ui/window.rs
check "unused AppContext import removed from workspace window" not_grep 'AppContext' crates/app/src/ui/window.rs
check "boot-fix2 evidence bundled" test -f docs/build/evidence/boot-fix2-macos-2026-09-03.md

printf '\nSUMMARY: PASS=%d FAIL=%d\n' "$pass" "$fail"
(( fail == 0 ))
