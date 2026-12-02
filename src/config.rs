use std::net::{IpAddr, Ipv6Addr};

#[derive(Debug, Clone)]
pub struct Config {
    pub http_address: IpAddr,
    pub http_port: u16,
    pub http_path: String,
    pub print_metrics_and_exit: bool,
    /// NUT servers ("host[:port]") to poll in the background for switches to battery.
    pub watch_targets: Vec<String>,
    /// JSON file for the monthly energy history (needs WATCH_TARGET).
    pub history_file: Option<String>,
    /// ALLOWED_TARGETS as given: None = not set, Some(["*"]) = any target, otherwise "host[:port]" entries.
    pub allowed_targets: Option<Vec<String>>,
    /// Max simultaneous HTTP connections; further connections are closed immediately.
    pub max_connections: usize,
}

impl Config {
    pub const DEFAULT_LOG_LEVEL: &'static str = "info";
    pub const DEFAULT_NUT_PORT: u16 = 3493;

    const DEFAULT_HTTP_ADDRESS: IpAddr = IpAddr::V6(Ipv6Addr::UNSPECIFIED);
    const DEFAULT_HTTP_PORT: u16 = 9995;
    const DEFAULT_HTTP_PATH: &'static str = "/nut";
    const DEFAULT_PRINT_METRICS_AND_EXIT: bool = false;
    const DEFAULT_MAX_CONNECTIONS: usize = 16;
}

pub fn read_config() -> Config {
    let mut config = Config {
        http_address: Config::DEFAULT_HTTP_ADDRESS,
        http_port: Config::DEFAULT_HTTP_PORT,
        http_path: Config::DEFAULT_HTTP_PATH.to_owned(),
        print_metrics_and_exit: Config::DEFAULT_PRINT_METRICS_AND_EXIT,
        watch_targets: Vec::new(),
        history_file: None,
        allowed_targets: None,
        max_connections: Config::DEFAULT_MAX_CONNECTIONS,
    };

    if let Ok(http_address_str) = std::env::var("HTTP_ADDRESS") {
        if let Ok(http_address) = http_address_str.parse::<IpAddr>() {
            config.http_address = http_address;
        }
    }

    if let Ok(http_port_str) = std::env::var("HTTP_PORT") {
        if let Ok(http_port) = http_port_str.parse::<u16>() {
            config.http_port = http_port;
        }
    }
    if let Ok(http_path) = std::env::var("HTTP_PATH") {
        if http_path.starts_with('/') {
            config.http_path = http_path;
        }
    }
    if let Ok(print_metrics_and_exit_str) = std::env::var("PRINT_METRICS_AND_EXIT") {
        if let Ok(print_metrics_and_exit) = print_metrics_and_exit_str.parse::<bool>() {
            config.print_metrics_and_exit = print_metrics_and_exit;
        }
    }
    if let Ok(watch_target_str) = std::env::var("WATCH_TARGET") {
        config.watch_targets = watch_target_str.split(',').map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect();
    }
    if let Ok(history_file) = std::env::var("HISTORY_FILE") {
        if !history_file.trim().is_empty() {
            config.history_file = Some(history_file.trim().to_owned());
        }
    }
    if let Ok(allowed_targets_str) = std::env::var("ALLOWED_TARGETS") {
        let entries: Vec<String> = allowed_targets_str.split(',').map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect();
        if !entries.is_empty() {
            config.allowed_targets = Some(entries);
        }
    }
    if let Ok(max_connections_str) = std::env::var("MAX_CONNECTIONS") {
        match max_connections_str.trim().parse::<usize>() {
            Ok(max_connections) if max_connections > 0 => config.max_connections = max_connections,
            _ => log::warn!("Ignoring invalid MAX_CONNECTIONS {:?}; using {}", max_connections_str, config.max_connections),
        }
    }

    config
}
