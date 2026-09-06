use crate::{
    models::AppModel,
    theme,
    ui::{LandingWindow, SettingsWindow, WorkspaceWindow},
};
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point,
    px, size,
};
use inkvault_core::{
    VaultRoot,
    session::{AppSettings, TreeSortMode, load_settings, load_vault_session},
    vault::{
        VaultDecorations, VaultInstanceLock, ensure_metadata, load_vault_decorations, scan_vault,
    },
};
use inkvault_search_index::{IndexWriter, SearchWorker};
use std::path::PathBuf;

pub struct LaunchOptions {
    pub vault_path: Option<PathBuf>,
    pub diagnostics: bool,
    pub clear_derived_cache: bool,
}

fn window_options(
    bounds: Bounds<gpui::Pixels>,
    min_size: gpui::Size<gpui::Pixels>,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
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

pub struct WorkspaceInit {
    pub root: VaultRoot,
    pub tree: inkvault_core::vault::VaultTreeSnapshot,
    pub lock: VaultInstanceLock,
    pub session: inkvault_core::session::VaultSession,
    pub decorations: VaultDecorations,
    pub index_writer: IndexWriter,
    pub search_worker: SearchWorker,
}

pub fn launch(cx: &mut App, options: LaunchOptions) {
    let settings = load_settings();
    theme::initialize(cx, &settings);
    let path = options
        .vault_path
        .clone()
        .or_else(|| settings.last_vault.clone());
    if let Some(path) = path {
        prepare_and_open(
            path,
            settings,
            options.diagnostics,
            options.clear_derived_cache,
            cx,
        );
    } else {
        open_landing(settings, options.diagnostics, cx);
    }
}

pub fn open_landing(settings: AppSettings, diagnostics: bool, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
    let _ = cx.open_window(
        window_options(bounds, size(px(900.0), px(580.0))),
        move |window, cx| cx.new(|_| LandingWindow::new(settings, diagnostics, window)),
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

pub fn prepare_and_open(
    path: PathBuf,
    settings: AppSettings,
    diagnostics: bool,
    clear_cache: bool,
    cx: &mut App,
) {
    let task = cx
        .background_executor()
        .spawn(async move { prepare_workspace(path, clear_cache) });
    cx.spawn(async move |cx| match task.await {
        Ok(init) => {
            let _ = cx.update(|cx| open_workspace(init, settings, diagnostics, cx));
        }
        Err(message) => {
            tracing::error!(error = %message, "vault bootstrap failed");
            let _ = cx.update(|cx| open_landing_with_error(settings, diagnostics, message, cx));
        }
    })
    .detach();
}

pub(crate) fn prepare_workspace(path: PathBuf, clear_cache: bool) -> Result<WorkspaceInit, String> {
    let root = VaultRoot::open(&path).map_err(|e| e.to_string())?;
    let _metadata =
        ensure_metadata(&root.native, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    let lock = VaultInstanceLock::acquire(&root).map_err(|e| e.to_string())?;
    if clear_cache {
        for name in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            let file = lock.cache_dir.join(name);
            if file.exists() {
                std::fs::remove_file(&file).map_err(|e| e.to_string())?;
            }
        }
    }
    let tree = scan_vault(&root, 1).map_err(|e| e.to_string())?;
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
        index_writer,
        search_worker,
    })
}

fn open_workspace(init: WorkspaceInit, settings: AppSettings, diagnostics: bool, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1380.0), px(860.0)), cx);
    let _ = cx.open_window(
        window_options(bounds, size(px(900.0), px(620.0))),
        move |window, cx| {
            cx.new(|cx| {
                WorkspaceWindow::new(init, AppModel::new(settings, diagnostics), window, cx)
            })
        },
    );
    cx.activate(true);
}

fn open_landing_with_error(settings: AppSettings, diagnostics: bool, error: String, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
    let _ = cx.open_window(
        window_options(bounds, size(px(900.0), px(580.0))),
        move |window, cx| {
            cx.new(|_| LandingWindow::with_error(settings, diagnostics, error, window))
        },
    );
}
