use crate::{
    commands::{OpenRecentVault1, OpenRecentVault2, OpenRecentVault3},
    models::AppModel,
    theme,
    ui::{LandingWindow, SettingsWindow, WorkspaceWindow},
};
use gpui::TaskExt as _;
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Pixels, PlatformDisplay, Point, Size,
    TitlebarOptions, Window, WindowBounds, WindowOptions, point, px, size,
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
        ensure_metadata, load_vault_decorations, save_metadata,
    },
};
use inkvault_search_index::{EncryptedSearchDatabase, IndexWriter, SearchWorker};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};
use zeroize::Zeroizing;

const WARM_TREE_CACHE_LIMIT: usize = 4;

/// Opening sizes for the windows the app creates.
///
/// Deliberately compact. A first window that fills most of the screen reads as a maximized window the
/// user then has to un-maximize, and the height matters most: at 860 px the status bar and the mode
/// rail sit at the very bottom edge of a 1080p screen, and on a 768-tall laptop there is nothing left
/// to see of the window's own chrome. `fit_to_display` still clamps these on any display smaller than
/// they are, and a remembered size from a previous session wins over them -- resize the window once and
/// that is what it opens at from then on.
const WORKSPACE_WINDOW_WIDTH: f32 = 1180.0;
const WORKSPACE_WINDOW_HEIGHT: f32 = 700.0;
const AUXILIARY_WINDOW_WIDTH: f32 = 1040.0;
const AUXILIARY_WINDOW_HEIGHT: f32 = 640.0;
const SETTINGS_WINDOW_WIDTH: f32 = 980.0;
const SETTINGS_WINDOW_HEIGHT: f32 = 620.0;

/// The largest fraction of the display a window may take, per direction.
///
/// This exists because of what GPUI can answer. On Windows its `Display::bounds()` is the full monitor
/// rectangle (`rcMonitor`), not the work area Windows reserves for the taskbar, so clamping a window
/// to "the display" still leaves the bottom edge -- with the status bar, the mode rail and the resize
/// handle on it -- underneath the taskbar on every normal desktop. Asking Windows for `rcWork` needs
/// FFI, and this workspace pins unsafe code to two macOS modules, so the taskbar's room is reserved
/// by budget instead.
///
/// A 1280x720 screen with a 48 px taskbar therefore gets at most 1126x562, which sits inside the
/// 1280x672 that is really usable. On a large display the same rule leaves a window that is still
/// comfortably big but no longer takes two thirds of the desk.
const MAX_WINDOW_WIDTH_FRACTION: f32 = 0.88;
const MAX_WINDOW_HEIGHT_FRACTION: f32 = 0.78;

/// Whether a remembered fullscreen state is restored when the main window opens.
///
/// **Off, and deliberately a constant rather than a removal** (iteration 97, item 6). The state is
/// still written by [`persist_main_window_state`] and still read by [`main_window_options`]; only the
/// *decision to act on it* is gated here, so turning the behaviour back on is this one line.
///
/// Why it is off: a second window opened while the main window is in native fullscreen joins that
/// fullscreen space and comes up fullscreen-sized itself — the reader's "второй экран открывается, а у
/// нас фуллскрин сразу". A window that is always opened windowed cannot put a second window into that
/// space, which is the whole of the fix. The restore bounds are unaffected: a window that was
/// fullscreen still remembers the rectangle it would restore to, because
/// `WindowBounds::Fullscreen(bounds)` carries it.
const RESTORE_FULLSCREEN: bool = false;

/// Whether a remembered fullscreen state becomes a fullscreen window.
///
/// Split from the `if` above so the gate is testable without an `App`: clippy refuses an `assert!`
/// over a constant (`assertions_on_constants`), so a test that wrote `assert!(!RESTORE_FULLSCREEN)`
/// could not exist, and an assertion the build cannot run is a comment. The function is the one
/// place the decision is made, and the test asserts the *decision*, not the constant.
fn remembered_bounds_are_fullscreen(state_fullscreen: bool) -> bool {
    state_fullscreen && RESTORE_FULLSCREEN
}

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

/// The display a window should be fitted to: the one its bounds reach into, else the primary.
///
/// The remembered geometry is the reason this is not simply `primary_display()`: a window last used
/// on a second monitor must come back on the monitor it is actually on, and a monitor that has been
/// unplugged in the meantime must not be trusted either.
fn display_for_window(cx: &App, origin: Point<Pixels>) -> Option<std::rc::Rc<dyn PlatformDisplay>> {
    let probe = Bounds::new(origin, size(px(1.0), px(1.0)));
    cx.displays()
        .into_iter()
        .find(|display| display.bounds().intersects(&probe))
        .or_else(|| cx.primary_display())
}

/// Keep a window inside the display it opens on.
///
/// Two cases produce a window with unreachable edges without this. The default sizes are
/// hard-coded (1380x860 for the workspace), which outgrows a 1366x768 laptop or a 1280x800 netbook;
/// centered, the window hangs off every side. And the *remembered* geometry is only as large as the
/// screen it was last used on -- move the same profile from a desktop to a laptop and the window
/// reappears larger than the display. In both cases the parts that hang off the edge are the ones a
/// user needs: the resize handle, the tab strip's close buttons, the sidebar divider.
///
/// The size is clamped to the display and then the origin is clamped so the clamped window is fully
/// visible. Returns the bounds unchanged when there is no display to measure against, which is the
/// only case where the platform has not reported geometry yet.
fn fit_to_display(bounds: Bounds<Pixels>, cx: &App) -> Bounds<Pixels> {
    let Some(display) = display_for_window(cx, bounds.origin) else {
        return bounds;
    };
    let available = display.bounds();
    let available_width = f32::from(available.size.width);
    let available_height = f32::from(available.size.height);
    if available_width <= 0.0 || available_height <= 0.0 {
        return bounds;
    }

    // The size budget is the fraction above; the origin is then clamped into the *whole* display, so a
    // window restored at an odd position still ends up somewhere it can be reached and dragged.
    // Pixels are signed -- a monitor left of the primary has a negative origin -- so the clamp is on
    // absolute coordinates rather than on a width offset from zero.
    let max_width = available_width * MAX_WINDOW_WIDTH_FRACTION;
    let max_height = available_height * MAX_WINDOW_HEIGHT_FRACTION;
    let width = f32::from(bounds.size.width).clamp(0.0, max_width);
    let height = f32::from(bounds.size.height).clamp(0.0, max_height);
    let left = f32::from(available.origin.x);
    let top = f32::from(available.origin.y);
    let x = f32::from(bounds.origin.x).clamp(left, left + available_width - width);
    let y = f32::from(bounds.origin.y).clamp(top, top + available_height - height);
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

/// The same clamp for a minimum size, which matters independently: a minimum larger than the screen
/// would leave the window unshrinkable -- the user could not get back the size they just lost.
fn fit_min_size_to_display(min_size: Size<Pixels>, cx: &App) -> Size<Pixels> {
    let Some(display) = cx.primary_display() else {
        return min_size;
    };
    let available = display.bounds().size;
    // The same budget as the opening size: a minimum taller than the room available would leave a
    // window the user can never shrink back down to.
    let max_width = f32::from(available.width) * MAX_WINDOW_WIDTH_FRACTION;
    let max_height = f32::from(available.height) * MAX_WINDOW_HEIGHT_FRACTION;
    size(
        min_size.width.min(px(max_width)),
        min_size.height.min(px(max_height)),
    )
}

fn window_options(bounds: Bounds<Pixels>, min_size: Size<Pixels>, cx: &App) -> WindowOptions {
    window_options_with_state(WindowBounds::Windowed(bounds), min_size, cx)
}

fn window_options_with_state(
    window_bounds: WindowBounds,
    min_size: Size<Pixels>,
    cx: &App,
) -> WindowOptions {
    let window_min_size = fit_min_size_to_display(min_size, cx);
    let window_bounds = match window_bounds {
        // Fullscreen is the display, by definition, so it takes the whole rectangle the display
        // reports -- both origin and size, because a remembered origin belongs to whatever screen the
        // window was last on and would otherwise open fullscreen on the wrong one.
        WindowBounds::Fullscreen(bounds) => WindowBounds::Fullscreen(
            display_for_window(cx, bounds.origin)
                .map(|display| display.bounds())
                .unwrap_or(bounds),
        ),
        // Clamped. A maximized window is left alone on purpose: the window manager has already sized
        // it to the work area, which is exactly the display minus the taskbar, and clamping it here
        // would turn "maximized" into "large" -- a window that is neither and looks like a mistake.
        WindowBounds::Windowed(bounds) => WindowBounds::Windowed(fit_to_display(bounds, cx)),
        other => other,
    };
    WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(window_min_size),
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
    fallback_bounds: Bounds<Pixels>,
    min_size: Size<Pixels>,
    cx: &App,
) -> WindowOptions {
    let restored = load_main_window_state().map(|state| {
        let bounds = Bounds::new(
            point(px(state.x), px(state.y)),
            size(px(state.width), px(state.height)),
        );
        if remembered_bounds_are_fullscreen(state.fullscreen) {
            WindowBounds::Fullscreen(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        }
    });
    window_options_with_state(
        restored.unwrap_or(WindowBounds::Windowed(fallback_bounds)),
        min_size,
        cx,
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
    pub storage: Arc<dyn inkvault_core::vault::storage::VaultStorage>,
    pub private_state: Option<Arc<Mutex<EncryptedSearchDatabase>>>,
    pub encrypted_cache_key: Option<Zeroizing<[u8; 32]>>,
    pub tree: inkvault_core::vault::VaultTreeSnapshot,
    pub lock: VaultInstanceLock,
    pub session: inkvault_core::session::VaultSession,
    pub decorations: VaultDecorations,
    pub metadata: VaultMetadata,
    pub index_writer: IndexWriter,
    /// The same file `index_writer` and `search_worker` were built over. Carried because the
    /// spelling worker re-opens its read-only frequency connection after every rebuild, and it must
    /// re-open the index the writer actually wrote rather than a path recomputed from the lock.
    pub index_path: PathBuf,
    pub search_worker: SearchWorker,
    pub external_session: Option<ExternalWorkspaceSession>,
    pub initial_relative_path: Option<VaultRelativePath>,
    /// A process-local tree snapshot was used for first-frame latency; reconcile it immediately.
    pub warm_tree_reconcile: bool,
}

/// The Dock menu: the three most recent vaults, then the manager.
///
/// macOS has a Dock menu for every application; InkVault had none, so the only way back to a vault
/// was to raise the main window first. The three slots are unit actions because a GPUI payload
/// action carries a JSON schema and a `build` parser for the keymap, and nothing here is ever
/// serialized. Labels are the vault's last path component: the menu is narrow, and the full path is
/// one hover away in the window title.
pub fn install_dock_menu(settings: &AppSettings, cx: &App) {
    let mut items = Vec::new();
    if let Some(label) = dock_vault_label(settings.recent_vaults.first()) {
        items.push(gpui::MenuItem::action(label, OpenRecentVault1));
    }
    if let Some(label) = dock_vault_label(settings.recent_vaults.get(1)) {
        items.push(gpui::MenuItem::action(label, OpenRecentVault2));
    }
    if let Some(label) = dock_vault_label(settings.recent_vaults.get(2)) {
        items.push(gpui::MenuItem::action(label, OpenRecentVault3));
    }
    if !items.is_empty() {
        items.push(gpui::MenuItem::separator());
    }
    items.push(gpui::MenuItem::action(
        crate::i18n::tr("Vault Manager…"),
        crate::commands::OpenVaultManager,
    ));
    cx.set_dock_menu(items);
}

fn dock_vault_label(path: Option<&PathBuf>) -> Option<String> {
    let path = path?;
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .or_else(|| Some(path.display().to_string()))
}

#[cfg(test)]
mod dock_menu_tests {
    use super::*;

    #[test]
    fn dock_labels_are_the_last_component_and_missing_slots_stay_empty() {
        assert_eq!(
            dock_vault_label(Some(&PathBuf::from("/Users/me/Vaults/Notes"))),
            Some("Notes".to_owned())
        );
        assert_eq!(dock_vault_label(None), None);
    }
}

pub fn launch(cx: &mut App, options: LaunchOptions) {
    let settings = load_settings();
    theme::initialize(cx, &settings);
    // The translation table is process-wide and answers from a static, exactly like the theme
    // registry beside it: it is installed before the first frame, and the language it is given is the
    // *persisted request*, which the layer resolves to a language this build can actually draw.
    crate::i18n::set_language(settings.language);
    crate::platform::app_menu::install(cx);
    install_dock_menu(&settings, cx);
    // Before any window: a vault lock publishes the port this endpoint listens on, and a record that
    // named a port nobody bound would offer the reader a switch that cannot work (iteration 95).
    crate::activation::install(cx);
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
    let settings = load_settings();
    // The language travels with the settings for the same reason the vault does: a window that
    // outlived a settings edit must come back in the language the file now asks for.
    crate::i18n::set_language(settings.language);
    crate::platform::app_menu::install(cx);
    install_dock_menu(&settings, cx);
    open_main_window_with(settings, diagnostics_enabled(), false, cx);
}

pub fn open_landing(settings: AppSettings, diagnostics: bool, cx: &mut App) {
    let bounds = Bounds::centered(
        None,
        size(px(AUXILIARY_WINDOW_WIDTH), px(AUXILIARY_WINDOW_HEIGHT)),
        cx,
    );
    cx.open_window(
        main_window_options(bounds, size(px(900.0), px(580.0)), cx),
        move |window, cx| {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
            cx.new(|_| LandingWindow::new(settings, diagnostics, window))
        },
    )
    .detach_and_log_err(cx);
}

pub fn open_vault_manager(
    settings: AppSettings,
    diagnostics: bool,
    target_workspace: AnyWindowHandle,
    cx: &mut App,
) {
    let bounds = Bounds::centered(
        None,
        size(px(AUXILIARY_WINDOW_WIDTH), px(AUXILIARY_WINDOW_HEIGHT)),
        cx,
    );
    cx.open_window(
        window_options(bounds, size(px(900.0), px(580.0)), cx),
        move |window, cx| {
            cx.new(|_| {
                LandingWindow::for_vault_manager(settings, diagnostics, target_workspace, window)
            })
        },
    )
    .detach_and_log_err(cx);
}

/// Window options for the About panel (iteration 104, item 2).
///
/// A separate small window rather than a section of Settings, because that is what the macOS
/// application menu's About means and what a bug report wants to photograph. It shares
/// [`window_options`] with every other secondary window, so the traffic lights, the app id and the
/// display fitting rules are the same ones Settings gets.
pub(crate) fn about_window_options(bounds: Bounds<Pixels>, cx: &App) -> WindowOptions {
    window_options(bounds, size(px(360.0), px(320.0)), cx)
}

pub fn open_settings_window(
    settings: AppSettings,
    tree_sort: TreeSortMode,
    available_fonts: Vec<String>,
    target_workspace: AnyWindowHandle,
    cx: &mut App,
) {
    let bounds = Bounds::centered(
        None,
        size(px(SETTINGS_WINDOW_WIDTH), px(SETTINGS_WINDOW_HEIGHT)),
        cx,
    );
    let mut options = window_options(bounds, size(px(820.0), px(560.0)), cx);
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some("InkVault Settings".into());
    }
    let zoom = settings.ui_zoom;
    cx.open_window(options, move |window, cx| {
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
    })
    .detach_and_log_err(cx);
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
        // The lock comes before the metadata (iteration 95, item 1). `ensure_metadata` *writes* the
        // vault's `vault.json` — schema bump, version stamp, presentation normalisation — and doing
        // that before asking whether another process already has the vault open is how a second
        // instance rewrites the first one's database on its way to being refused.
        let lock = VaultInstanceLock::acquire(&root).map_err(|error| error.to_string())?;
        let metadata = ensure_metadata(&root.native, env!("CARGO_PKG_VERSION"))
            .map_err(|error| error.to_string())?;

        // The managed session/cache is mutable user state. Acquire the vault lock before import so
        // a concurrent process fails closed instead of updating the shared cache and only then
        // discovering the lock conflict. Scan/index happen after import below.
        let prepared = prepare_external_workspace(&paths).map_err(|error| error.to_string())?;
        // `prepare_external_workspace` answers the path the platform directory gave it, while
        // `VaultRoot::open` canonicalizes: on Windows that is the difference between `C:\…` and the
        // verbatim `\\?\C:\…`, so comparing them raw makes every debug build panic when a file is
        // opened from outside a vault. Compare the same form, as the managed-workspace branch above
        // already does.
        let prepared_root = prepared
            .root
            .canonicalize()
            .unwrap_or_else(|_| prepared.root.clone());
        debug_assert_eq!(prepared_root, root.native);
        let mut init = prepare_workspace_from_locked_root(root, lock, metadata, clear_cache)?;
        sync_external_document_languages(&mut init, &prepared.session)?;
        init.external_session = Some(prepared.session);
        init.initial_relative_path = prepared.active_relative_path;
        Ok::<WorkspaceInit, String>(init)
    });
    cx.spawn(async move |cx| match task.await {
        Ok(init) => {
            cx.update(|cx| open_workspace(init, settings, diagnostics, true, cx));
        }
        Err(message) => {
            tracing::error!(error = %message, "external-file bootstrap failed");
            cx.update(|cx| open_landing_with_error(settings, diagnostics, message, cx));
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
    // Kept for the failure arm: a refusal caused by another process holding this vault has to name
    // the vault, so the landing window can offer the switch instead of only the error.
    let refused_vault = path.clone();
    let task = cx
        .background_executor()
        .spawn(async move { prepare_workspace(path, clear_cache) });
    cx.spawn(async move |cx| match task.await {
        Ok(init) => {
            cx.update(|cx| {
                open_workspace(init, settings, diagnostics, owns_main_window_state, cx);
            });
        }
        Err(message) => {
            tracing::error!(error = %message, "vault bootstrap failed");
            cx.update(|cx| {
                open_landing_with_error_role(
                    settings,
                    diagnostics,
                    message,
                    Some(refused_vault),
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

/// Prepare a Cryptomator Format 8 workspace. The passphrase is consumed in a zeroizing buffer;
/// the authenticated provider is opened only after the canonical-path lock has been acquired.
/// Plain folders continue through the exact existing bootstrap path.
pub fn prepare_workspace_with_passphrase(
    path: PathBuf,
    clear_cache: bool,
    passphrase: Zeroizing<String>,
) -> Result<WorkspaceInit, String> {
    let root = VaultRoot::open(&path).map_err(|error| error.to_string())?;
    match inkvault_core::vault::storage::detect_vault_format(&root.native) {
        Ok(inkvault_core::vault::storage::DetectedVaultFormat::PlainFolder) => {
            drop(passphrase);
            prepare_workspace_internal(path, clear_cache)
        }
        Ok(inkvault_core::vault::storage::DetectedVaultFormat::CryptomatorV8Candidate) => {
            prepare_encrypted_workspace(root, clear_cache, passphrase)
        }
        Err(inkvault_core::vault::storage::StorageError::CorruptContainer) => {
            Err("The selected .inkvault container is incomplete or damaged. InkVault did not modify it.".into())
        }
        Err(_) => Err("The selected vault directory could not be safely inspected.".into()),
    }
}

fn prepare_encrypted_workspace(
    requested_root: VaultRoot,
    clear_cache: bool,
    passphrase: Zeroizing<String>,
) -> Result<WorkspaceInit, String> {
    use inkvault_core::vault::storage::{OxcryptFormat8Factory, open_encrypted_vault};

    let opened = open_encrypted_vault(&OxcryptFormat8Factory, &requested_root.native, passphrase)
        .map_err(encrypted_open_error)?;
    finish_encrypted_workspace(opened, clear_cache)
}

/// Create a new encrypted Format 8 vault and return the fully prepared workspace.
///
/// The core helper creates the vault in a private sibling staging directory, self-checks the
/// ciphertext, renames it to `parent/name`, reopens it, and keeps the container lock held. We build
/// the workspace from that same unlocked session rather than spending a second scrypt derivation.
pub(crate) fn create_encrypted_workspace(
    parent: PathBuf,
    name: String,
    passphrase: Zeroizing<String>,
    confirmation: Zeroizing<String>,
) -> Result<WorkspaceInit, String> {
    use inkvault_core::vault::storage::{OxcryptFormat8Factory, create_encrypted_vault};

    let name = encrypted_vault_name(&name)?;
    let destination = parent.join(name);
    let opened = create_encrypted_vault(
        &OxcryptFormat8Factory,
        &destination,
        passphrase,
        confirmation,
    )
    .map_err(encrypted_create_error)?;
    finish_encrypted_workspace(opened, false)
}

/// The final directory name for a new encrypted vault.
///
/// The `.inkvault` suffix is part of the contract: detection must never fall through to plain-folder
/// mode, and users should recognize the container in Finder/Explorer. Only the leaf name is accepted;
/// the parent comes from the folder picker and is never reinterpreted from typed text.
fn encrypted_vault_name(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains(['/', '\\', '\0'])
    {
        return Err(crate::i18n::tr("Enter a vault name without path separators.").to_owned());
    }
    let name = if trimmed.to_ascii_lowercase().ends_with(".inkvault") {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.inkvault")
    };
    inkvault_core::vault::storage::validate_export_component(&name).map_err(|_| {
        crate::i18n::tr("That vault name cannot be used on every supported platform.").to_owned()
    })?;
    Ok(name)
}

fn encrypted_open_error(error: inkvault_core::vault::storage::StorageError) -> String {
    use crate::i18n::{tr, tr_args};
    use inkvault_core::vault::storage::StorageError;
    match error {
        // A wrong password and a damaged container are deliberately one sentence: the engine cannot
        // tell the reader which it is, and guessing would be a lie about their own vault.
        StorageError::AuthenticationFailed => tr(
            "Could not unlock this vault. The password may be incorrect or the vault may be damaged.",
        )
        .to_owned(),
        StorageError::LockBusy => tr("This vault is already open in another InkVault window.").to_owned(),
        StorageError::UnsupportedKdfParameters => {
            tr("This vault uses unsupported password-derivation parameters.").to_owned()
        }
        StorageError::UnsupportedFormat => {
            tr("This Cryptomator vault format or cipher suite is not supported.").to_owned()
        }
        other => tr_args(
            "Could not safely open encrypted vault: {detail}",
            &[("detail", &other.to_string())],
        ),
    }
}

fn encrypted_create_error(error: inkvault_core::vault::storage::StorageError) -> String {
    use crate::i18n::{tr, tr_args};
    use inkvault_core::vault::storage::StorageError;
    match error {
        StorageError::PassphraseTooShort => {
            tr("Use at least 20 characters for a new vault password.").to_owned()
        }
        StorageError::PassphraseMismatch => {
            tr("The password and confirmation do not match.").to_owned()
        }
        StorageError::Collision => {
            tr("That folder already exists. Choose another name.").to_owned()
        }
        StorageError::InvalidPath => {
            tr("That vault name cannot be used on every supported platform.").to_owned()
        }
        StorageError::RecoveryRequired => tr(
            "The vault was created but its temporary files could not be cleaned up. Check the selected folder and remove any InkVault-Create-Staging directory before trying again.",
        )
        .to_owned(),
        StorageError::LockBusy => {
            tr("The new vault is already open in another InkVault window.").to_owned()
        }
        other => tr_args(
            "Could not create the encrypted vault: {detail}",
            &[("detail", &other.to_string())],
        ),
    }
}

fn finish_encrypted_workspace(
    mut opened: inkvault_core::vault::storage::OpenedCryptomatorVault<
        inkvault_core::vault::storage::OxcryptFormat8Engine,
    >,
    clear_cache: bool,
) -> Result<WorkspaceInit, String> {
    use inkvault_core::vault::storage::derive_cache_key_for_engine;

    let root = VaultRoot::open(&opened.root)
        .map_err(|_| "The encrypted vault root is invalid.".to_owned())?;
    if let Some(endpoint) = crate::activation::endpoint()
        && let Err(error) = opened.lock.publish_owner(&endpoint.owner())
    {
        tracing::warn!(%error, "could not publish this process as the encrypted vault owner");
    }
    let jti = opened.storage.engine().vault_jti().to_owned();
    let cache_key = derive_cache_key_for_engine(opened.storage.engine(), &opened.root)
        .map_err(|_| "The encrypted search cache could not be initialized.".to_owned())?;
    let cache_dir = inkvault_core::vault::encrypted_cache_dir_for_vault(&opened.root, &jti)
        .map_err(|_| "The encrypted cache location could not be resolved.".to_owned())?;
    std::fs::create_dir_all(&cache_dir)
        .map_err(|_| "The encrypted cache location could not be created.".to_owned())?;
    if clear_cache {
        for name in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let file = cache_dir.join(name);
            if file.exists() {
                std::fs::remove_file(&file)
                    .map_err(|_| "The derived encrypted cache could not be cleared.".to_owned())?;
            }
        }
    }
    let index_path = cache_dir.join("index.sqlite");
    let private_db = EncryptedSearchDatabase::open(&index_path, &cache_key).map_err(|_| {
        "SQLCipher is unavailable or the encrypted cache could not be opened.".to_owned()
    })?;

    let metadata = match private_db
        .get_private_state("vault", "metadata")
        .map_err(|_| "Encrypted vault metadata could not be read.".to_owned())?
    {
        Some(bytes) => serde_json::from_slice::<VaultMetadata>(&bytes).map_err(|_| {
            "Encrypted vault metadata is corrupt; the source vault was left unchanged.".to_owned()
        })?,
        None => {
            let vault_id = blake3::hash(format!("{}:{}", jti, opened.root.display()).as_bytes())
                .to_hex()
                .to_string();
            let metadata = VaultMetadata::empty_for_encrypted(vault_id, env!("CARGO_PKG_VERSION"));
            let bytes = serde_json::to_vec(&metadata)
                .map_err(|_| "Encrypted vault metadata could not be serialized.".to_owned())?;
            private_db
                .put_private_state("vault", "metadata", &bytes)
                .map_err(|_| "Encrypted vault metadata could not be saved.".to_owned())?;
            metadata
        }
    };
    let session = match private_db
        .get_private_state("session", "vault")
        .map_err(|_| "Encrypted session state could not be read.".to_owned())?
    {
        Some(bytes) => serde_json::from_slice::<inkvault_core::session::VaultSession>(&bytes)
            .map_err(|_| "Encrypted session state is corrupt.".to_owned())?,
        None => inkvault_core::session::VaultSession::default(),
    };
    let decorations = match private_db
        .get_private_state("vault", "decorations")
        .map_err(|_| "Encrypted decorations could not be read.".to_owned())?
    {
        Some(bytes) => serde_json::from_slice::<VaultDecorations>(&bytes)
            .map_err(|_| "Encrypted decorations are corrupt.".to_owned())?,
        None => VaultDecorations::default(),
    };

    let storage: Arc<dyn inkvault_core::vault::storage::VaultStorage> = Arc::new(opened.storage);
    let tree = storage
        .scan(None)
        .map_err(|_| "The encrypted vault tree could not be read.".to_owned())?;
    let index_writer =
        IndexWriter::spawn_encrypted(index_path.clone(), 4096, Zeroizing::new(*cache_key))
            .map_err(|_| "The encrypted index writer could not be started.".to_owned())?;
    let search_worker =
        SearchWorker::spawn_encrypted(index_path.clone(), 32, Zeroizing::new(*cache_key))
            .map_err(|_| "The encrypted search worker could not be started.".to_owned())?;
    Ok(WorkspaceInit {
        root,
        storage,
        private_state: Some(Arc::new(Mutex::new(private_db))),
        encrypted_cache_key: Some(cache_key),
        tree,
        lock: opened.lock,
        session,
        decorations,
        metadata,
        index_writer,
        index_path,
        search_worker,
        external_session: None,
        initial_relative_path: None,
        warm_tree_reconcile: false,
    })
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
    match inkvault_core::vault::storage::detect_vault_format(&root.native) {
        Ok(inkvault_core::vault::storage::DetectedVaultFormat::PlainFolder) => {}
        Ok(inkvault_core::vault::storage::DetectedVaultFormat::CryptomatorV8Candidate) => {
            // Never let the legacy plain-folder bootstrap write vault.json or decorations into a
            // Cryptomator container. The encrypted adapter is introduced behind the storage
            // boundary; until the pinned engine is available, fail closed without touching data.
            //
            // One line, in the reader's language (iteration 102, item 2). The old sentence named
            // the provider, the format number, the build and the metadata files in one red block at
            // the bottom of the landing — three lines of implementation detail for one fact the
            // reader needs: this folder is a protected vault, so it is opened with its password.
            return Err(
                crate::i18n::tr("This is a protected vault — open it with its password.")
                    .to_owned(),
            );
        }
        Err(inkvault_core::vault::storage::StorageError::CorruptContainer) => {
            return Err("The selected .inkvault container is incomplete or damaged. InkVault did not modify it.".into());
        }
        Err(_) => return Err("The selected vault directory could not be safely inspected.".into()),
    }
    let managed_external = is_external_workspace_root(&root.native);
    // The lock precedes every write this path makes (iteration 95, item 1): `ensure_metadata` writes
    // `vault.json`, and a process that is about to be refused must not have written it first.
    let lock = VaultInstanceLock::acquire(&root).map_err(|e| e.to_string())?;
    let metadata =
        ensure_metadata(&root.native, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;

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
    mut lock: VaultInstanceLock,
    metadata: VaultMetadata,
    clear_cache: bool,
) -> Result<WorkspaceInit, String> {
    // Publish who holds this vault, for the process that is about to be refused (iteration 95,
    // item 1). Best-effort: the lock is the authority, and a failed publish costs the refused window
    // the *name* of this one, not the protection.
    if let Some(endpoint) = crate::activation::endpoint()
        && let Err(error) = lock.publish_owner(&endpoint.owner())
    {
        tracing::warn!(%error, "could not publish this process as the vault's owner");
    }
    if clear_cache {
        for name in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let file = lock.cache_dir.join(name);
            if file.exists() {
                std::fs::remove_file(&file).map_err(|e| e.to_string())?;
            }
        }
    }
    let storage: Arc<dyn inkvault_core::vault::storage::VaultStorage> = Arc::new(
        inkvault_core::vault::storage::PlainFolderStorage::open(root.clone()),
    );
    let (tree, warm_tree_reconcile) = if clear_cache {
        (
            storage.scan(None).map_err(|error| error.to_string())?,
            false,
        )
    } else if let Some(tree) = take_warm_tree(&root.native) {
        (tree, true)
    } else {
        (
            storage.scan(None).map_err(|error| error.to_string())?,
            false,
        )
    };
    let session = load_vault_session(&lock.cache_dir);
    let decorations = load_vault_decorations(&root.native);
    let index_path = lock.cache_dir.join("index.sqlite");
    let index_writer = IndexWriter::spawn(index_path.clone(), 4096).map_err(|e| e.to_string())?;
    let search_worker = SearchWorker::spawn(index_path.clone(), 32).map_err(|e| e.to_string())?;
    Ok(WorkspaceInit {
        root,
        storage,
        private_state: None,
        encrypted_cache_key: None,
        tree,
        lock,
        session,
        decorations,
        metadata,
        index_writer,
        index_path,
        search_worker,
        external_session: None,
        initial_relative_path: None,
        warm_tree_reconcile,
    })
}

/// Open a vault in a **second** workspace window, leaving the current one where it is.
///
/// The Dock menu and the vault manager ask for this (iteration 112, item 8): the corner selector
/// replaces the window it is pressed in, because that is what "switch" means there, while a request
/// that arrives from outside the workspace adds a window instead of moving the reader out of the
/// one they are working in. Each vault has its own lock, so two windows over two vaults are safe;
/// two windows over the *same* vault are refused by the lock and by `busy_vault_at`.
pub(crate) fn open_workspace_window(
    init: WorkspaceInit,
    settings: AppSettings,
    diagnostics: bool,
    cx: &mut App,
) {
    open_workspace(init, settings, diagnostics, false, cx);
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

    let bounds = Bounds::centered(
        None,
        size(px(WORKSPACE_WINDOW_WIDTH), px(WORKSPACE_WINDOW_HEIGHT)),
        cx,
    );
    let window_options = if owns_main_window_state {
        main_window_options(bounds, size(px(900.0), px(620.0)), cx)
    } else {
        window_options_with_state(
            WindowBounds::Windowed(bounds),
            size(px(900.0), px(620.0)),
            cx,
        )
    };
    cx.open_window(window_options, move |window, cx| {
        if owns_main_window_state {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
        }
        cx.new(|cx| WorkspaceWindow::new(init, AppModel::new(settings, diagnostics), window, cx))
    })
    .detach_and_log_err(cx);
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
        let persisted = if let Some(private_state) = &init.private_state {
            serde_json::to_vec(&init.metadata)
                .map_err(|_| "metadata serialization failed".to_owned())
                .and_then(|bytes| {
                    private_state
                        .lock()
                        .map_err(|_| "private state lock poisoned".to_owned())?
                        .put_private_state("vault", "metadata", &bytes)
                        .map_err(|_| "encrypted metadata write failed".to_owned())
                })
        } else {
            save_metadata(&init.root.native, &init.metadata).map_err(|error| error.to_string())
        };
        if let Err(error) = persisted {
            tracing::warn!(%error, "failed to initialize vault presentation metadata");
        }
    }
    if let Some(presentation) = init.metadata.presentation.as_ref() {
        presentation.apply_to_app_settings(settings);
    }
}

fn open_landing_with_error(settings: AppSettings, diagnostics: bool, error: String, cx: &mut App) {
    open_landing_with_error_role(settings, diagnostics, error, None, true, cx);
}

/// Open the landing window carrying an error, and — when the failure was a vault another process
/// holds — the path that lets it say so and offer to switch (iteration 95, item 1).
fn open_landing_with_error_role(
    settings: AppSettings,
    diagnostics: bool,
    error: String,
    refused_vault: Option<PathBuf>,
    owns_main_window_state: bool,
    cx: &mut App,
) {
    let bounds = Bounds::centered(
        None,
        size(px(AUXILIARY_WINDOW_WIDTH), px(AUXILIARY_WINDOW_HEIGHT)),
        cx,
    );
    let window_options = if owns_main_window_state {
        main_window_options(bounds, size(px(900.0), px(580.0)), cx)
    } else {
        window_options_with_state(
            WindowBounds::Windowed(bounds),
            size(px(900.0), px(580.0)),
            cx,
        )
    };
    cx.open_window(window_options, move |window, cx| {
        if owns_main_window_state {
            window.on_window_should_close(cx, |window, _cx| {
                persist_main_window_state(window);
                true
            });
        }
        cx.new(|_| {
            LandingWindow::with_error(settings, diagnostics, error, window)
                .with_busy_vault(refused_vault)
        })
    })
    .detach_and_log_err(cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A remembered fullscreen state is **not** restored (iteration 97, item 6).
    ///
    /// The mechanism is kept rather than deleted: the state is still written by
    /// `persist_main_window_state` and still read by `main_window_options`, and the only thing that
    /// changed is the decision to act on it. The test asserts the decision function, not the
    /// constant — clippy refuses an `assert!` over a constant, and an assertion the build cannot
    /// run is a comment.
    #[test]
    fn a_remembered_fullscreen_state_is_not_restored() {
        assert!(
            !remembered_bounds_are_fullscreen(true),
            "a window opened while the main window is in native fullscreen joins that fullscreen space"
        );
    }
}
