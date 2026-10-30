use std::{
    process::Command,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const ENABLE_ENV: &str = "INKVAULT_RENDER_TELEMETRY";
const INTERVAL_ENV: &str = "INKVAULT_RENDER_TELEMETRY_INTERVAL_MS";
const DEFAULT_INTERVAL_MS: u64 = 4_000;
const MIN_INTERVAL_MS: u64 = 3_000;
const MAX_INTERVAL_MS: u64 = 5_000;

#[derive(Clone, Copy, Debug)]
pub enum Stage {
    WorkspaceBuild,
    EditorHostBuild,
    EditorPrepareSurface,
    EditorSurfaceBuild,
    EditorRowMaterialize,
    EditorDynamicPrepare,
    EditorPreparedCacheMiss,
    EditorShapeCacheMiss,
    EditorNumberShapeCacheMiss,
    EditorPointerPrepaint,
    EditorStaticPrepaint,
    EditorViewportPaint,
    /// One rendered table row's element tree (iteration 104, item 1). Its own stage because a cell
    /// is a full text element and a table can materialize hundreds of them in a frame; folding that
    /// into `editor.row_materialize` is how the cost stayed invisible while the reader reported it.
    EditorTableBuild,
    SidebarTreeBuild,
    SidebarTreeRowMaterialize,
    SidebarFlatBuild,
    SidebarFlatRowMaterialize,
    RightPaneBuild,
    RightPaneRowMaterialize,
    GlobalSearchBuild,
    GlobalSearchRowMaterialize,
    SpotlightBuild,
    SpotlightRowMaterialize,
    MinimapPaint,
    MinimapAtlasBuild,
}

impl Stage {
    const ALL: [Self; 25] = [
        Self::WorkspaceBuild,
        Self::EditorHostBuild,
        Self::EditorPrepareSurface,
        Self::EditorSurfaceBuild,
        Self::EditorRowMaterialize,
        Self::EditorDynamicPrepare,
        Self::EditorPreparedCacheMiss,
        Self::EditorShapeCacheMiss,
        Self::EditorNumberShapeCacheMiss,
        Self::EditorPointerPrepaint,
        Self::EditorStaticPrepaint,
        Self::EditorViewportPaint,
        Self::EditorTableBuild,
        Self::SidebarTreeBuild,
        Self::SidebarTreeRowMaterialize,
        Self::SidebarFlatBuild,
        Self::SidebarFlatRowMaterialize,
        Self::RightPaneBuild,
        Self::RightPaneRowMaterialize,
        Self::GlobalSearchBuild,
        Self::GlobalSearchRowMaterialize,
        Self::SpotlightBuild,
        Self::SpotlightRowMaterialize,
        Self::MinimapPaint,
        Self::MinimapAtlasBuild,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    const fn label(self) -> &'static str {
        match self {
            Self::WorkspaceBuild => "workspace.build",
            Self::EditorHostBuild => "editor.host_build",
            Self::EditorPrepareSurface => "editor.prepare_surface",
            Self::EditorSurfaceBuild => "editor.surface_build",
            Self::EditorRowMaterialize => "editor.row_materialize",
            Self::EditorDynamicPrepare => "editor.dynamic_prepare",
            Self::EditorPreparedCacheMiss => "editor.prepare_miss",
            Self::EditorShapeCacheMiss => "editor.shape_miss",
            Self::EditorNumberShapeCacheMiss => "editor.number_shape_miss",
            Self::EditorPointerPrepaint => "editor.pointer_prepaint",
            Self::EditorStaticPrepaint => "editor.static_prepaint",
            Self::EditorViewportPaint => "editor.viewport_paint",
            Self::EditorTableBuild => "editor.table_build",
            Self::SidebarTreeBuild => "sidebar.tree_build",
            Self::SidebarTreeRowMaterialize => "sidebar.tree_row",
            Self::SidebarFlatBuild => "sidebar.flat_build",
            Self::SidebarFlatRowMaterialize => "sidebar.flat_row",
            Self::RightPaneBuild => "right_pane.build",
            Self::RightPaneRowMaterialize => "right_pane.row",
            Self::GlobalSearchBuild => "search.global_build",
            Self::GlobalSearchRowMaterialize => "search.global_row",
            Self::SpotlightBuild => "spotlight.build",
            Self::SpotlightRowMaterialize => "spotlight.row",
            Self::MinimapPaint => "minimap.paint",
            Self::MinimapAtlasBuild => "minimap.atlas_build",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Counter {
    WorkspaceFrames,
    EditorSurfaceFrames,
    EditorRowsMaterialized,
    EditorRowsDynamic,
    EditorRowsStatic,
    EditorRowsFastShaped,
    EditorRowsRich,
    /// Table cells materialized in a frame, and the cell pictures (inline formulas) among them.
    EditorTableCells,
    EditorTableCellPictures,
    EditorPreparedLookups,
    EditorPreparedMisses,
    EditorShapeLookups,
    EditorShapeMisses,
    EditorNumberShapeLookups,
    EditorNumberShapeMisses,
    EditorPointerRows,
    EditorViewportRowsPainted,
    EditorViewportPaintOps,
    MinimapFrames,
    MinimapPaintOps,
    MinimapAtlasCacheHits,
    MinimapAtlasRebuilds,
    MinimapAtlasBytes,
    KnownPaintOps,
    EditorSourceBytes,
    EditorProjectionBlocks,
    EditorScrollDistancePx,
    SidebarTreeRowsMaterialized,
    SidebarFlatRowsMaterialized,
    RightPaneRowsMaterialized,
    GlobalSearchRowsMaterialized,
    SpotlightRowsMaterialized,
    GlobalSearchScrollDistancePx,
    SpotlightScrollDistancePx,
}

impl Counter {
    const ALL: [Self; 34] = [
        Self::WorkspaceFrames,
        Self::EditorSurfaceFrames,
        Self::EditorRowsMaterialized,
        Self::EditorRowsDynamic,
        Self::EditorRowsStatic,
        Self::EditorRowsFastShaped,
        Self::EditorRowsRich,
        Self::EditorTableCells,
        Self::EditorTableCellPictures,
        Self::EditorPreparedLookups,
        Self::EditorPreparedMisses,
        Self::EditorShapeLookups,
        Self::EditorShapeMisses,
        Self::EditorNumberShapeLookups,
        Self::EditorNumberShapeMisses,
        Self::EditorPointerRows,
        Self::EditorViewportRowsPainted,
        Self::EditorViewportPaintOps,
        Self::MinimapFrames,
        Self::MinimapPaintOps,
        Self::MinimapAtlasCacheHits,
        Self::MinimapAtlasRebuilds,
        Self::MinimapAtlasBytes,
        Self::KnownPaintOps,
        Self::EditorSourceBytes,
        Self::EditorProjectionBlocks,
        Self::EditorScrollDistancePx,
        Self::SidebarTreeRowsMaterialized,
        Self::SidebarFlatRowsMaterialized,
        Self::RightPaneRowsMaterialized,
        Self::GlobalSearchRowsMaterialized,
        Self::SpotlightRowsMaterialized,
        Self::GlobalSearchScrollDistancePx,
        Self::SpotlightScrollDistancePx,
    ];

    const fn index(self) -> usize {
        self as usize
    }
}

struct StageStats {
    calls: AtomicU64,
    total_ns: AtomicU64,
    max_ns: AtomicU64,
}

impl StageStats {
    fn new() -> Self {
        Self {
            calls: AtomicU64::new(0),
            total_ns: AtomicU64::new(0),
            max_ns: AtomicU64::new(0),
        }
    }

    fn record(&self, elapsed: Duration) {
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.total_ns.fetch_add(nanos, Ordering::Relaxed);
        self.max_ns.fetch_max(nanos, Ordering::Relaxed);
    }

    fn take(&self) -> StageSample {
        StageSample {
            calls: self.calls.swap(0, Ordering::Relaxed),
            total_ns: self.total_ns.swap(0, Ordering::Relaxed),
            max_ns: self.max_ns.swap(0, Ordering::Relaxed),
        }
    }
}

#[derive(Clone, Copy)]
struct StageSample {
    calls: u64,
    total_ns: u64,
    max_ns: u64,
}

struct RenderTelemetry {
    enabled: bool,
    interval: Duration,
    reporter_started: AtomicBool,
    stages: [StageStats; Stage::ALL.len()],
    counters: [AtomicU64; Counter::ALL.len()],
}

impl RenderTelemetry {
    fn from_env() -> Self {
        let enabled = env_enabled(ENABLE_ENV);
        let interval_ms = std::env::var(INTERVAL_ENV)
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map(clamp_interval_ms)
            .unwrap_or(DEFAULT_INTERVAL_MS);
        Self {
            enabled,
            interval: Duration::from_millis(interval_ms),
            reporter_started: AtomicBool::new(false),
            stages: std::array::from_fn(|_| StageStats::new()),
            counters: std::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    fn record_stage(&self, stage: Stage, elapsed: Duration) {
        self.stages[stage.index()].record(elapsed);
    }

    fn add(&self, counter: Counter, value: u64) {
        self.counters[counter.index()].fetch_add(value, Ordering::Relaxed);
    }

    fn set(&self, counter: Counter, value: u64) {
        self.counters[counter.index()].store(value, Ordering::Relaxed);
    }
}

static TELEMETRY: OnceLock<RenderTelemetry> = OnceLock::new();

pub fn init_from_env() {
    let telemetry = TELEMETRY.get_or_init(RenderTelemetry::from_env);
    if !telemetry.enabled || telemetry.reporter_started.swap(true, Ordering::AcqRel) {
        return;
    }

    let interval = telemetry.interval;
    eprintln!(
        "[render-telemetry] enabled: {ENABLE_ENV}=1 interval={}ms pid={} app_profile={} (known_paint_ops counts InkVault-owned paint submissions, not GPUI internal primitives)",
        interval.as_millis(),
        std::process::id(),
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "optimized"
        },
    );
    if let Err(error) = thread::Builder::new()
        .name("inkvault-render-telemetry".to_owned())
        .spawn(move || reporter_loop(interval))
    {
        eprintln!("[render-telemetry] failed to start reporter thread: {error}");
    }
}

/// The render telemetry switch also gates process-local TTS seam/network diagnostics so one
/// target-only debug command captures both visual and audio pipeline timing without normal-build
/// log noise.
#[must_use]
#[inline]
pub fn enabled() -> bool {
    TELEMETRY.get().is_some_and(|telemetry| telemetry.enabled)
}

#[inline]
pub fn add(counter: Counter, value: u64) {
    if value == 0 {
        return;
    }
    if let Some(telemetry) = TELEMETRY.get().filter(|telemetry| telemetry.enabled) {
        telemetry.add(counter, value);
    }
}

#[inline]
pub fn increment(counter: Counter) {
    add(counter, 1);
}

/// Set an interval gauge. Unlike event counters, document/projection size should describe the
/// current workload once rather than being multiplied by the number of frames rendered.
#[inline]
pub fn set(counter: Counter, value: u64) {
    if let Some(telemetry) = TELEMETRY.get().filter(|telemetry| telemetry.enabled) {
        telemetry.set(counter, value);
    }
}

#[must_use]
#[inline]
pub fn scope(stage: Stage) -> Scope {
    let telemetry = TELEMETRY.get().filter(|telemetry| telemetry.enabled);
    Scope {
        telemetry,
        stage,
        started: telemetry.map(|_| Instant::now()),
    }
}

pub struct Scope {
    telemetry: Option<&'static RenderTelemetry>,
    stage: Stage,
    started: Option<Instant>,
}

impl Drop for Scope {
    fn drop(&mut self) {
        let (Some(telemetry), Some(started)) = (self.telemetry, self.started) else {
            return;
        };
        telemetry.record_stage(self.stage, started.elapsed());
    }
}

fn reporter_loop(interval: Duration) {
    loop {
        thread::sleep(interval);
        let Some(telemetry) = TELEMETRY.get().filter(|telemetry| telemetry.enabled) else {
            return;
        };
        emit_report(telemetry, interval);
    }
}

fn emit_report(telemetry: &RenderTelemetry, interval: Duration) {
    let interval_secs = interval.as_secs_f64().max(0.001);
    let counters =
        Counter::ALL.map(|counter| telemetry.counters[counter.index()].swap(0, Ordering::Relaxed));
    let mut stages = Stage::ALL
        .map(|stage| (stage, telemetry.stages[stage.index()].take()))
        .to_vec();
    stages.sort_by_key(|(_, sample)| std::cmp::Reverse(sample.total_ns));

    let process = sample_process_stats();
    let process_label = process.map_or_else(
        || "cpu=n/a rss=n/a".to_owned(),
        |sample| {
            format!(
                "cpu={:.1}% rss={:.1}MiB",
                sample.cpu_percent,
                sample.rss_kib as f64 / 1024.0
            )
        },
    );

    let value = |counter: Counter| counters[counter.index()];
    let workspace_frames = value(Counter::WorkspaceFrames);
    let editor_frames = value(Counter::EditorSurfaceFrames);
    let rows = value(Counter::EditorRowsMaterialized);
    let rows_per_editor_frame = if editor_frames == 0 {
        0.0
    } else {
        rows as f64 / editor_frames as f64
    };
    let prepare_lookups = value(Counter::EditorPreparedLookups);
    let prepare_misses = value(Counter::EditorPreparedMisses);
    let shape_lookups = value(Counter::EditorShapeLookups);
    let shape_misses = value(Counter::EditorShapeMisses);
    let number_lookups = value(Counter::EditorNumberShapeLookups);
    let number_misses = value(Counter::EditorNumberShapeMisses);
    let source_bytes = value(Counter::EditorSourceBytes);
    let projection_blocks = value(Counter::EditorProjectionBlocks);
    let scroll_distance_px = value(Counter::EditorScrollDistancePx);

    eprintln!(
        "[render-telemetry] {:.2}s {process_label} | workspace={workspace_frames} ({:.1}/s) editor={editor_frames} ({:.1}/s) rows={rows} ({rows_per_editor_frame:.1}/editor-frame)",
        interval_secs,
        workspace_frames as f64 / interval_secs,
        editor_frames as f64 / interval_secs,
    );
    eprintln!(
        "  editor rows: static={} dynamic={} fast_shaped={} rich={} pointer={} viewport_painted={} table_cells={} table_pictures={}",
        value(Counter::EditorRowsStatic),
        value(Counter::EditorRowsDynamic),
        value(Counter::EditorRowsFastShaped),
        value(Counter::EditorRowsRich),
        value(Counter::EditorPointerRows),
        value(Counter::EditorViewportRowsPainted),
        value(Counter::EditorTableCells),
        value(Counter::EditorTableCellPictures),
    );
    eprintln!(
        "  caches: prepare miss={prepare_misses}/{prepare_lookups} ({:.1}%) shape miss={shape_misses}/{shape_lookups} ({:.1}%) number miss={number_misses}/{number_lookups} ({:.1}%)",
        miss_percent(prepare_misses, prepare_lookups),
        miss_percent(shape_misses, shape_lookups),
        miss_percent(number_misses, number_lookups),
    );
    eprintln!(
        "  workload: current_source_bytes={source_bytes} current_projection_blocks={projection_blocks} editor_scroll_px={scroll_distance_px}"
    );
    eprintln!(
        "  sidebar/search/pane: tree_rows={} flat_rows={} pane_rows={} global_rows={} spotlight_rows={} global_scroll_px={} spotlight_scroll_px={}",
        value(Counter::SidebarTreeRowsMaterialized),
        value(Counter::SidebarFlatRowsMaterialized),
        value(Counter::RightPaneRowsMaterialized),
        value(Counter::GlobalSearchRowsMaterialized),
        value(Counter::SpotlightRowsMaterialized),
        value(Counter::GlobalSearchScrollDistancePx),
        value(Counter::SpotlightScrollDistancePx),
    );
    eprintln!(
        "  paint: known_ops={} editor_ops={} minimap_ops={} minimap_frames={} atlas_hit={} atlas_rebuild={} atlas_bytes={}",
        value(Counter::KnownPaintOps),
        value(Counter::EditorViewportPaintOps),
        value(Counter::MinimapPaintOps),
        value(Counter::MinimapFrames),
        value(Counter::MinimapAtlasCacheHits),
        value(Counter::MinimapAtlasRebuilds),
        value(Counter::MinimapAtlasBytes),
    );

    let mut printed = 0usize;
    for (stage, sample) in stages {
        if sample.calls == 0 {
            continue;
        }
        let total_ms = sample.total_ns as f64 / 1_000_000.0;
        let avg_ms = total_ms / sample.calls as f64;
        let max_ms = sample.max_ns as f64 / 1_000_000.0;
        eprintln!(
            "  stage {:<26} calls={:<6} total={:>8.2}ms avg={:>6.3}ms max={:>7.3}ms",
            stage.label(),
            sample.calls,
            total_ms,
            avg_ms,
            max_ms,
        );
        printed += 1;
        // Keep enough stage rows to make sidebar/search diagnostics visible even while editor
        // scopes dominate the same interval. Twenty-four stages exist in total, so sixteen still
        // keeps the report compact while avoiding the old top-8 blind spot.
        if printed >= 16 {
            break;
        }
    }
    eprintln!(
        "  note: stage timings are wall-clock scopes and may overlap; compare their totals/maxima with process CPU to locate work outside InkVault-owned scopes."
    );
}

fn miss_percent(misses: u64, lookups: u64) -> f64 {
    if lookups == 0 {
        0.0
    } else {
        misses as f64 * 100.0 / lookups as f64
    }
}

struct ProcessStats {
    cpu_percent: f64,
    rss_kib: u64,
}

fn sample_process_stats() -> Option<ProcessStats> {
    let pid = std::process::id().to_string();
    let output = Command::new("ps")
        .args(["-o", "%cpu=,rss=", "-p", pid.as_str()])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut fields = stdout.split_whitespace();
    let cpu_percent = fields.next()?.parse::<f64>().ok()?;
    let rss_kib = fields.next()?.parse::<u64>().ok()?;
    Some(ProcessStats {
        cpu_percent,
        rss_kib,
    })
}

fn env_enabled(name: &str) -> bool {
    std::env::var(name).is_ok_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

fn clamp_interval_ms(value: u64) -> u64 {
    value.clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS)
}

#[cfg(test)]
mod tests {
    use super::{MAX_INTERVAL_MS, MIN_INTERVAL_MS, clamp_interval_ms, miss_percent};

    #[test]
    fn telemetry_interval_is_kept_inside_debug_reporting_window() {
        assert_eq!(clamp_interval_ms(1), MIN_INTERVAL_MS);
        assert_eq!(clamp_interval_ms(4_000), 4_000);
        assert_eq!(clamp_interval_ms(60_000), MAX_INTERVAL_MS);
    }

    #[test]
    fn miss_percentage_handles_empty_and_populated_counters() {
        assert_eq!(miss_percent(1, 4), 25.0);
        assert_eq!(miss_percent(0, 0), 0.0);
    }
}
