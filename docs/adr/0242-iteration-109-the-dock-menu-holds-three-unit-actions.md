# ADR-0242: The Dock menu holds three recent vaults as three unit actions

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 8

## Context

GPUI 0.2.2 exposes `App::set_dock_menu(Vec<MenuItem>)`, and the macOS backend builds a real
`NSMenu` from it. InkVault had no Dock menu, so the only way back to a recent vault was to raise the
main window and use the landing page or the vault switcher.

A recent-vault row needs to carry *which* vault. GPUI has two kinds of action:

- a unit action from `actions!`, which is a type and therefore a dispatch target;
- a payload action, whose `Action::build` parses JSON and whose type must implement `Deserialize`
  and `JsonSchema` so the keymap can validate it.

Nothing about a Dock click is serialized. A payload would add a schema dependency and a parser for
three menu rows.

## Decision

The Dock menu lists up to three recent vaults, then a separator, then **Vault Manager…**, built from
`AppSettings::recent_vaults` at launch and whenever a vault is remembered.

- Three unit actions — `OpenRecentVault1`, `OpenRecentVault2`, `OpenRecentVault3` — each dispatch to
  one shared handler with its index.
- The handler switches the current window through `request_vault_switch`, the same path the vault
  switcher uses: it handles the busy-lock question, the encrypted-vault password prompt, unsaved
  notes, and the warm-tree cache. It does not open a second window over the same vault.
- Labels are the vault's last path component. The menu is narrow; the full path is in the title.
- The menu is rebuilt from the same list the landing page shows, so a newly opened vault appears
  without a relaunch.

## Consequences

- Three recent vaults are reachable from the Dock in two clicks.
- The action types are static, so no JSON schema and no payload parser enter the app.
- If a future iteration wants six slots, it adds three more unit actions; the alternative (a payload
  action) becomes worth its cost only when the count is data-driven.

## Alternatives considered

- **A payload action `OpenRecentVault { index }`.** The designed GPUI way for a list, but it requires
  `Deserialize` + `JsonSchema` + a `build` parser for a value that is never read from a keymap.
- **One "Open Most Recent Vault" action.** Does not list the vaults and cannot open the second one.
- **A submenu built at click time.** `set_dock_menu` takes a value, not a callback; a dynamic submenu
  is not expressible through this API.
