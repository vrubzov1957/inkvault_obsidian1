use crate::{
    models::AppModel,
    theme,
    ui::{LandingWindow, SettingsWindow, WorkspaceWindow},
};
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, TitlebarOptions, Window, WindowBounds, WindowOptions,
    point, px, size,
};
use inkvault_core::{
    VaultRelativePath, VaultRoot,
    external_workspace::{
        ExternalWorkspaceSession, ensure_external_workspace_root, external_workspace_root,
        is_external_workspace_root, open_external_workspace, prepare_external_workspace,
    },
    session::{
        AppSettings, MainWindowState, TreeSortMode, load_main_window_state, load_settings,
        load_vault_session, save_main_window_state,
    },
    vault::{
        VaultDecorations, VaultInstanceLock, VaultMetadata, VaultPresentationSettings,
        ensure_metadata, load_vault_decorations, save_metadata, scan_vault,
    },
};
use inkvault_search_index::{IndexWriter, SearchWorker};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

const WARM_TREE_CACHE_LIMIT: usize = 4;

type WarmTreeCache = VecDeque<(PathBuf, inkvault_core::vault::VaultTreeSnapshot)>;

static WARM_TREE_CACHE: OnceLock<Mutex<WarmTreeCache>> = OnceLock::new();

fn warm_tree_cache() -> &'static Mutex<WarmTreeCache> {
    WARM_TREE_CACHE.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Whether this process was started with `--diagnostics`.
///
/// Process-level rather than captured by the reopen closure. The closure is registered once, before
/// any window exists, but the window it recreates is created later and has to give the same answer
/// the first window did. [`launch`] is the only writer.
static DIAGNOSTICS_ENABLED: OnceLock<bool> = OnceLock::new();

fn diagnostics_enabled() -> bool {
    DIAGNOSTICS_ENABLED.get().copied().unwrap_or(false)
}

/// Keep a bounded process-local tree snapshot so switching back to a vault can paint immediately.
/// The reopened workspace always schedules a background full reconcile before trusting the cache
/// for ongoing filesystem observation; this is latency hiding, never durable filesystem truth.
pub(crate) fn remember_warm_tree(root: &VaultRoot, tree: &inkvault_core::vault::VaultTreeSnapshot) {
    let Ok(mut cache) = warm_tree_cache().lock() else {
        return;
    };
    cache.retain(|(path, _)| path != &root.native);
    cache.push_front((root.native.clone(), tree.clone()));
    cache.truncate(WARM_TREE_CACHE_LIMIT);
}

fn take_warm_tree(path: &Path) -> Option<inkvault_core::vault::VaultTreeSnapshot> {
    let Ok(mut cache) = warm_tree_cache().lock() else {
        return None;
    };
    let index = cache.iter().position(|(known, _)| known == path)?;
    cache.remove(index).map(|(_, tree)| tree)
}

pub struct LaunchOptions {
    pub paths: Vec<PathBuf>,
    pub diagnostics: bool,
    pub clear_derived_cache: bool,
}

fn window_options(
    bounds: Bounds<gpui::Pixels>,
    min_size: gpui::Size<gpui::Pixels>,
) -> WindowOptions {
    window_options_with_state(WindowBounds::Windowed(bounds), min_size)
}

fn window_options_with_state(
    window_bounds: WindowBounds,
    min_size: gpui::Size<gpui::Pixels>,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(min_size),
        titlebar: Some(TitlebarOptions {
            title: Some("InkVault".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(16.0), px(16.0))),
        }),
        app_id: Some("io.inkvault.app".into()),
        ..Default::default()
    }
}

fn main_window_options(
    fallback_bounds: Bounds<gpui::Pixels>,
    min_size: gpui::Size<gpui::Pixels>,
) -> WindowOptions {
    let restored = load_main_window_state().map(|state| {
        let bounds = Bounds::new(
            point(px(state.x), px(state.y)),
            size(px(state.width), px(state.height)),
        );
        if state.fullscreen {
            WindowBounds::Fullscreen(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        }
    });
    window_options_with_state(
        restored.unwrap_or(WindowBounds::Windowed(fallback_bounds)),
        min_size,
    )
}

fn persist_main_window_state(window: &Window) {
    let (fullscreen, restore) = match window.window_bounds() {
        WindowBounds::Windowed(bounds) | WindowBounds::Maximized(bounds) => (false, bounds),
        WindowBounds::Fullscreen(bounds) => (true, bounds),
    };
    let state = MainWindowState {
        fullscreen,
        x: f32::from(restore.origin.x),
        y: f32::from(restore.origin.y),
        width: f32::from(restore.size.width),
        height: f32::from(restore.size.height),
    };
    if let Err(error) = save_main_window_state(state) {
        tracing::warn!(%error, "failed to persist main window state");
    }
}

pub struct WorkspaceInit {
    pub root: VaultRoot,
    pub tree: inkvault_core::vault::VaultTreeSnapshot,
    pub lock: VaultInstanceLock,
    pub session: inkvault_core::session::VaultSession,
    pub decorations: VaultDecorations,
    pub metadata: VaultMetadata,
    pub index_writer: IndexWriter,
    pub search_worker: SearchWorker,
    pub external_session: Option<ExternalWorkspaceSession>,
    pub initial_relative_path: Option<VaultRelativePath>,
    /// A process-local tree snapshot was used for first-frame latency; reconcile it immediately.
    pub warm_tree_reconcile: bool,
}

pub fn launch(cx: &mut App, options: LaunchOptions) {
    let settings = load_settings();
    theme::initialize(cx, &settings);
    let _ = DIAGNOSTICS_ENABLED.set(options.diagnostics);

    if !options.paths.is_empty() {
        if options.paths.iter().all(|path| path.is_file()) {
            prepare_external_and_open(
                options.paths,
                settings,
                options.diagnostics,
                options.clear_derived_cache,
                cx,
            );
            return;
        }
        if options.paths.len() == 1 && options.paths[0].is_dir() {
            prepare_and_open(
                options.paths[0].clone(),
                settings,
                options.diagnostics,
                options.clear_derived_cache,
                cx,
            );
            return;
        }
        open_landing_with_error(
            settings,
            options.diagnostics,
            "Open either one vault directory or one or more existing text files".into(),
            cx,
        );
        return;
    }

    open_main_window_with(
        settings,
        options.diagnostics,
        options.clear_derived_cache,
        cx,
    );
}

/// The app's main window: the last vault if there is one, the landing window otherwise.
///
/// The single answer to "what does InkVault show when it has no window", shared by the cold start and
/// the reopen path so the two cannot drift. `clear_cache` is the cold start's
/// `--clear-derived-cache`; a reopen has no command line, so it always passes `false`.
fn open_main_window_with(
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    cx: &mut App,
) {
    match settings.last_vault.clone() {
        Some(path) => prepare_and_open(path, settings, diagnostics, clear_cache, cx),
        None => open_landing(settings, diagnostics, cx),
    }
}

/// Reopen the main window after the platform reports the app was activated with no windows open.
///
/// macOS is the platform that actually calls this. Closing the last window leaves the process in the
/// Dock, and a Dock click sends `applicationShouldHandleReopen:hasVisibleWindows:` with
/// `hasVisibleWindows = false`; GPUI forwards only that case, so this handler is never asked to run
/// while a window exists. Without a registered handler the click was swallowed and the app looked
/// hung -- the window could not be brought back at all. GPUI's Linux and Windows backends store the
/// callback without ever invoking it, so there this is dead code rather than a bug: the platform
/// never asks.
///
/// The window is created through the same path a cold start uses, which is the point -- a reopened
/// vault gets the same instance lock, scan and session as a freshly launched one. That matters most
/// for the lock: closing the window drops the `WorkspaceWindow` and with it the `VaultInstanceLock`,
/// so what this re-acquires is genuinely free rather than a lock this process already holds.
pub fn reopen_main_window(cx: &mut App) {
    // The platform promises "no windows", but that is the platform's promise rather than ours, and a
    // second copy of the main window is the one failure this handler can cause. Ruling it out here is
    // cheaper than trusting a backend that never calls this at all.
    if !cx.windows().is_empty() {
        return;
    }
    // Settings are re-read rather than reused: the process may have sat windowless while the last
    // vault changed on disk, and `last_vault` is exactly what decides which window comes back.
    open_main_window_with(load_settings(), diagnostics_enabled(), false, cx);
}

pub fn open_landing(settings: AppSettings, diagnostics: bool, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
    let _ = cx.open_window(
        main_window_options(bounds, size(px(900.0), px(580.0))),
        move |window, cx| {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
            cx.new(|_| LandingWindow::new(settings, diagnostics, window))
        },
    );
}

pub fn open_vault_manager(
    settings: AppSettings,
    diagnostics: bool,
    target_workspace: AnyWindowHandle,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
    let _ = cx.open_window(
        window_options(bounds, size(px(900.0), px(580.0))),
        move |window, cx| {
            cx.new(|_| {
                LandingWindow::for_vault_manager(settings, diagnostics, target_workspace, window)
            })
        },
    );
}

pub fn open_settings_window(
    settings: AppSettings,
    tree_sort: TreeSortMode,
    available_fonts: Vec<String>,
    target_workspace: AnyWindowHandle,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(1040.0), px(700.0)), cx);
    let mut options = window_options(bounds, size(px(820.0), px(560.0)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some("InkVault Settings".into());
    }
    let zoom = settings.ui_zoom;
    let _ = cx.open_window(options, move |window, cx| {
        window.set_rem_size(px(16.0 * zoom));
        let settings_view = cx.new(|settings_cx| {
            SettingsWindow::new(
                settings,
                tree_sort,
                available_fonts,
                target_workspace,
                window,
                settings_cx,
            )
        });
        let weak_settings = settings_view.downgrade();
        window.on_window_should_close(cx, move |_window, cx| {
            weak_settings
                .update(cx, |settings, cx| {
                    settings.cancel_theme_preview(cx);
                    true
                })
                .unwrap_or(true)
        });
        settings_view
    });
}

pub fn prepare_external_and_open(
    paths: Vec<PathBuf>,
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    cx: &mut App,
) {
    let task = cx.background_executor().spawn(async move {
        let root_path = ensure_external_workspace_root().map_err(|error| error.to_string())?;
        let root = VaultRoot::open(&root_path).map_err(|error| error.to_string())?;
        let metadata = ensure_metadata(&root.native, env!("CARGO_PKG_VERSION"))
            .map_err(|error| error.to_string())?;
        let lock = VaultInstanceLock::acquire(&root).map_err(|error| error.to_string())?;

        // The managed session/cache is mutable user state. Acquire the vault lock before import so
        // a concurrent process fails closed instead of updating the shared cache and only then
        // discovering the lock conflict. Scan/index happen after import below.
        let prepared = prepare_external_workspace(&paths).map_err(|error| error.to_string())?;
        debug_assert_eq!(prepared.root, root.native);
        let mut init = prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)?;
        sync_external_document_languages(&mut init, &prepared.session)?;
        init.external_session = Some(prepared.session);
        init.initial_relative_path = prepared.active_relative_path;
        Ok::<WorkspaceInit, String>(init)
    });
    cx.spawn(async move |cx| match task.await {
        Ok(init) => {
            let _ = cx.update(|cx| open_workspace(init, settings, diagnostics, true, cx));
        }
        Err(message) => {
            tracing::error!(error = %message, "external-file bootstrap failed");
            let _ = cx.update(|cx| open_landing_with_error(settings, diagnostics, message, cx));
        }
    })
    .detach();
}

pub fn prepare_and_open(
    path: PathBuf,
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    cx: &mut App,
) {
    prepare_and_open_with_window_role(path, settings, diagnostics, clear_cache, true, cx);
}

/// Open a second vault window without transferring primary-window fullscreen/restore ownership.
pub fn prepare_and_open_auxiliary(
    path: PathBuf,
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    cx: &mut App,
) {
    prepare_and_open_with_window_role(path, settings, diagnostics, clear_cache, false, cx);
}

fn prepare_and_open_with_window_role(
    path: PathBuf,
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    owns_main_window_state: bool,
    cx: &mut App,
) {
    let task = cx
        .background_executor()
        .spawn(async move { prepare_workspace(path, clear_cache) });
    cx.spawn(async move |cx| match task.await {
        Ok(init) => {
            let _ = cx.update(|cx| {
                open_workspace(init, settings, diagnostics, owns_main_window_state, cx);
            });
        }
        Err(message) => {
            tracing::error!(error = %message, "vault bootstrap failed");
            let _ = cx.update(|cx| {
                open_landing_with_error_role(
                    settings,
                    diagnostics,
                    message,
                    owns_main_window_state,
                    cx,
                );
            });
        }
    })
    .detach();
}

pub(crate) fn prepare_workspace(path: PathBuf, clear_cache: bool) -> Result<WorkspaceInit, String> {
    prepare_workspace_internal(path, clear_cache)
}

fn prepare_workspace_internal(path: PathBuf, clear_cache: bool) -> Result<WorkspaceInit, String> {
    let path = if !path.is_dir()
        && external_workspace_root()
            .ok()
            .as_ref()
            .is_some_and(|managed| managed == &path)
    {
        ensure_external_workspace_root().map_err(|error| error.to_string())?
    } else {
        path
    };
    let root = VaultRoot::open(&path).map_err(|e| e.to_string())?;
    let managed_external = is_external_workspace_root(&root.native);
    let metadata =
        ensure_metadata(&root.native, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    let lock = VaultInstanceLock::acquire(&root).map_err(|e| e.to_string())?;

    if managed_external {
        // Opening the system workspace from the Vault chooser is a first-class operation, but it
        // remains a managed mode rather than a normal recent/last vault. Take the lock before
        // session repair so a second process cannot mutate mirror metadata concurrently.
        let prepared = open_external_workspace().map_err(|error| error.to_string())?;
        let prepared_root = prepared
            .root
            .canonicalize()
            .unwrap_or_else(|_| prepared.root.clone());
        if prepared_root != root.native {
            return Err(
                "Managed external workspace path does not match InkVault system data".into(),
            );
        }
        let mut init = prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)?;
        sync_external_document_languages(&mut init, &prepared.session)?;
        init.external_session = Some(prepared.session);
        init.initial_relative_path = prepared.active_relative_path;
        return Ok(init);
    }

    prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)
}

fn sync_external_document_languages(
    init: &mut WorkspaceInit,
    session: &ExternalWorkspaceSession,
) -> Result<(), String> {
    let mut metadata_changed = false;
    for entry in &session.entries {
        metadata_changed |= init
            .metadata
            .set_document_language(entry.cache_relative_path.clone(), entry.language.clone());
    }
    if metadata_changed {
        save_metadata(&init.root.native, &init.metadata).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn prepare_workspace_from_locked_root(
    root: VaultRoot,
    lock: VaultInstanceLock,
    metadata: VaultMetadata,
    clear_cache: bool,
) -> Result<WorkspaceInit, String> {
    if clear_cache {
        for name in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let file = lock.cache_dir.join(name);
            if file.exists() {
                std::fs::remove_file(&file).map_err(|e| e.to_string())?;
            }
        }
    }
    let (tree, warm_tree_reconcile) = if clear_cache {
        (scan_vault(&root, 1).map_err(|e| e.to_string())?, false)
    } else if let Some(tree) = take_warm_tree(&root.native) {
        (tree, true)
    } else {
        (scan_vault(&root, 1).map_err(|e| e.to_string())?, false)
    };
    let session = load_vault_session(&lock.cache_dir);
    let decorations = load_vault_decorations(&root.native);
    let index_path = lock.cache_dir.join("index.sqlite");
    let index_writer = IndexWriter::spawn(index_path.clone(), 4096).map_err(|e| e.to_string())?;
    let search_worker = SearchWorker::spawn(index_path, 32).map_err(|e| e.to_string())?;
    Ok(WorkspaceInit {
        root,
        tree,
        lock,
        session,
        decorations,
        metadata,
        index_writer,
        search_worker,
        external_session: None,
        initial_relative_path: None,
        warm_tree_reconcile,
    })
}

fn open_workspace(
    mut init: WorkspaceInit,
    mut settings: AppSettings,
    diagnostics: bool,
    owns_main_window_state: bool,
    cx: &mut App,
) {
    resolve_workspace_presentation(&mut init, &mut settings);
    theme::commit_selection(cx, settings.theme.clone());

    let bounds = Bounds::centered(None, size(px(1380.0), px(860.0)), cx);
    let window_options = if owns_main_window_state {
        main_window_options(bounds, size(px(900.0), px(620.0)))
    } else {
        window_options_with_state(WindowBounds::Windowed(bounds), size(px(900.0), px(620.0)))
    };
    let _ = cx.open_window(window_options, move |window, cx| {
        if owns_main_window_state {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
        }
        cx.new(|cx| WorkspaceWindow::new(init, AppModel::new(settings, diagnostics), window, cx))
    });
    cx.activate(true);
}

/// Resolve the presentation snapshot that belongs to one vault before its root is installed.
///
/// This is intentionally shared by cold-open bootstrap and in-window vault switching. Keeping the
/// resolution outside `WorkspaceWindow::new` means theme, fonts, sidebar visibility and focus-mode
/// restoration are all decided before GPUI can paint the first frame for the destination vault.
pub(crate) fn resolve_workspace_presentation(init: &mut WorkspaceInit, settings: &mut AppSettings) {
    let managed_external = init.external_session.is_some();
    if init.metadata.presentation.is_none() {
        // Presentation is vault-owned. A vault without serialized presentation starts from the
        // product defaults instead of inheriting the previously opened vault through app-global
        // fallback settings. Managed external/system workspaces differ only in the default shell:
        // their sidebar starts hidden, while a normal vault starts visible.
        let presentation = VaultPresentationSettings {
            sidebar_visible: !managed_external,
            ..VaultPresentationSettings::default()
        };
        init.metadata.presentation = Some(presentation);
        if let Err(error) = save_metadata(&init.root.native, &init.metadata) {
            tracing::warn!(%error, "failed to initialize vault presentation metadata");
        }
    }
    if let Some(presentation) = init.metadata.presentation.as_ref() {
        presentation.apply_to_app_settings(settings);
    }
}

fn open_landing_with_error(settings: AppSettings, diagnostics: bool, error: String, cx: &mut App) {
    open_landing_with_error_role(settings, diagnostics, error, true, cx);
}

fn open_landing_with_error_role(
    settings: AppSettings,
    diagnostics: bool,
    error: String,
    owns_main_window_state: bool,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
    let window_options = if owns_main_window_state {
        main_window_options(bounds, size(px(900.0), px(580.0)))
    } else {
        window_options_with_state(WindowBounds::Windowed(bounds), size(px(900.0), px(580.0)))
    };
    let _ = cx.open_window(window_options, move |window, cx| {
        if owns_main_window_state {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
        }
        cx.new(|_| LandingWindow::with_error(settings, diagnostics, error, window))
    });
}
