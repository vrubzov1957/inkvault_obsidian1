//! Shell profiles: the per-vault composition mode of the workspace shell.
//!
//! A profile is a **non-destructive overlay** over the ordinary preferences. It decides what the
//! shell *composes* — which surfaces exist, which are pinned — and it never rewrites a free user
//! value: `Standard` reads the ordinary preferences, `Code` and `Notes` pin a handful of rows and
//! let the rest through. The effective composition is recomputed from its inputs and is never
//! stored.
//!
//! The module is deliberately free of GPUI: the whole policy is a pure function
//! ([`resolve`](crate::shell::resolve)), so the matrix can be tested as a table.

pub mod profile;
pub mod resolver;

#[cfg(test)]
mod tests;

pub use profile::{
    CODE_ID, KeyPolicy, NOTES_ID, PersistedShellProfile, PrefValue, STANDARD_ID, ShellError,
    ShellKey, ShellProfile, ShellSoftOverrides, SidebarSurface, key_is_locked, key_is_soft,
    key_policy,
};
pub use resolver::{
    AllowedSidebarSurfaces, EffectiveShell, FileSurfacePolicy, ShellInput, resolve,
};
