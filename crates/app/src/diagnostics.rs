use directories::ProjectDirs;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

pub struct DiagnosticsGuard {
    _guard: Option<tracing_appender::non_blocking::WorkerGuard>,
}

pub fn init(enabled: bool) -> DiagnosticsGuard {
    // The render telemetry switch is intentionally a one-command diagnostic mode. Mirror tracing
    // to stderr in that mode as well so search/spellcheck health lines are visible beside the
    // existing `[render-telemetry]` blocks instead of being hidden only in the rolling log file.
    let console_diagnostics = enabled || env_enabled("INKVAULT_RENDER_TELEMETRY");
    let level = if console_diagnostics {
        "inkvault=debug,info"
    } else {
        "inkvault=info,warn"
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
    // oxcrypt-core currently emits path/name-bearing spans. This directive is added after reading
    // RUST_LOG and is more specific than global verbosity, so `RUST_LOG=trace` cannot re-enable it.
    let filter = filter.add_directive(
        "oxcrypt_core=off"
            .parse()
            .expect("static tracing directive"),
    );
    if let Some(dirs) = ProjectDirs::from("io", "inkvault", "InkVault") {
        let log_dir = dirs.data_local_dir().join("logs");
        let _ = std::fs::create_dir_all(&log_dir);
        let appender = tracing_appender::rolling::daily(log_dir, "inkvault.log");
        let (writer, guard) = tracing_appender::non_blocking(appender);
        if console_diagnostics {
            tracing_subscriber::registry()
                .with(filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_writer(writer)
                        .with_target(false),
                )
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_writer(std::io::stderr)
                        .with_target(true),
                )
                .init();
        } else {
            tracing_subscriber::registry()
                .with(filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_writer(writer)
                        .with_target(false),
                )
                .init();
        }
        DiagnosticsGuard {
            _guard: Some(guard),
        }
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().with_target(console_diagnostics))
            .init();
        DiagnosticsGuard { _guard: None }
    }
}

fn env_enabled(name: &str) -> bool {
    std::env::var(name).is_ok_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}
