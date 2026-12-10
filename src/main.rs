mod common;
mod config;
mod healthcheck;
mod history;
mod http_server;
mod meta;
mod metrics;
mod nut_client;
mod openmetrics_builder;
mod watcher;

use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    // `--healthcheck` (Docker HEALTHCHECK): probe the running exporter and exit, without starting anything
    if std::env::args().skip(1).any(|arg| arg == "--healthcheck") {
        std::process::exit(healthcheck::run(&config::read_config()));
    }

    // Setup logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(config::Config::DEFAULT_LOG_LEVEL)).init();

    // Setup config
    let config = config::read_config();
    if config.print_metrics_and_exit {
        metrics::print_metrics();
        return;
    }

    // Monthly energy history (optional; fed by the background watcher)
    if let Some(history_file) = &config.history_file {
        if config.watch_targets.is_empty() {
            log::warn!("HISTORY_FILE is set but WATCH_TARGET isn't; the monthly energy history needs WATCH_TARGET.");
        }
        history::init(history_file);
    }

    // Start background watchers (optional) and server
    let (shutdown_tx, mut shutdown_rx) = broadcast::channel(1);
    for target_raw in &config.watch_targets {
        match http_server::normalize_target(target_raw) {
            Ok(target) => {
                tokio::spawn(watcher::run_watcher(target, shutdown_tx.subscribe()));
            },
            Err(err) => log::error!("Ignoring WATCH_TARGET entry: {}", err),
        }
    }
    let server_task = tokio::spawn(http_server::run_server(config, shutdown_tx.subscribe()));

    // Listen for shutdown signals
    let mut sigint_stream = signal(SignalKind::interrupt()).unwrap();
    let mut sigterm_stream = signal(SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = shutdown_rx.recv() => {
            log::debug!("Received internal shutdown signal.");
        },
        _ = sigint_stream.recv() => {
            log::debug!("Received interrupt signal.");
            shutdown_tx.send(true).unwrap();
        },
        _ = sigterm_stream.recv() => {
            log::debug!("Received termination signal.");
            shutdown_tx.send(true).unwrap();
        },
    }

    // Wait for server, then write the latest energy history before exiting
    server_task.await.unwrap();
    history::save(true);
}
