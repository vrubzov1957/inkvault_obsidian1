use gpui::{PathPromptOptions, SharedString};
use std::path::{Path, PathBuf};

/// A path spelled the way an **external program** expects it, or `None` when it is already spelled
/// that way.
///
/// `Path::canonicalize` on Windows returns a root-local-device ("verbatim") path,
/// `\\?\C:\Users\…`, and Git for Windows cannot use one as its working directory or as the
/// location of its configuration files. Passing the vault root straight to `git -C` therefore does
/// not fail loudly -- Git falls back to the process's own working directory for repository
/// discovery, which for a window launched from Explorer or a Start-menu shortcut is the user's home
/// folder. That is exactly the reader's report: every vault looked like it was inside a repository
/// at `C:\Users\User`.
///
/// The conversion is deliberately conservative: only the two prefixes with an unambiguous plain
/// spelling are rewritten (`\\?\C:\…` to `C:\…`, and `\\?\UNC\server\share\…` to
/// `\\server\share\…`). Anything else -- a device path, a verbatim path that is not a drive or a
/// UNC share -- is returned unchanged, because a wrong guess here would silently point a command at
/// a different file.
///
/// Off Windows this is the identity and answers `None`.
#[cfg(target_os = "windows")]
#[must_use]
pub fn external_tool_path(path: &Path) -> Option<PathBuf> {
    use std::path::{Component, Prefix};

    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return None;
    };
    let mut converted = match prefix.kind() {
        Prefix::VerbatimDisk(disk) => PathBuf::from(format!("{}:\\", char::from(disk))),
        Prefix::VerbatimUNC(server, share) => {
            let mut root = PathBuf::from("\\\\");
            root.push(server);
            root.push(share);
            root
        }
        _ => return None,
    };
    for component in components {
        converted.push(component.as_os_str());
    }
    Some(converted)
}

#[cfg(not(target_os = "windows"))]
#[must_use]
pub fn external_tool_path(_path: &Path) -> Option<PathBuf> {
    None
}

/// The path with [`external_tool_path`]'s conversion already applied, for comparing two paths that
/// came from different places (a canonicalized root and Git's own output, say).
#[must_use]
pub fn comparable_path(path: &Path) -> PathBuf {
    external_tool_path(path).unwrap_or_else(|| path.to_path_buf())
}

#[must_use]
pub fn vault_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Open Vault")),
    }
}

/// The folder the reader picks as the *parent* of a new protected vault.
///
/// Different from [`vault_prompt_options`] only in what the dialog says: the reader is not opening
/// an existing vault here, they are choosing where a new `Name.inkvault` container will be created
/// (handbook §11.2, step 1). The container itself is never picked — it does not exist yet.
#[must_use]
pub fn encrypted_vault_parent_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Choose a folder")),
    }
}

#[must_use]
pub fn move_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Move to folder")),
    }
}

#[must_use]
pub fn plugin_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: true,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Install InkVault Plugin")),
    }
}

#[must_use]
pub fn theme_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(SharedString::from("Install InkVault Theme")),
    }
}
