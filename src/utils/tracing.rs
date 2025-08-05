use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, fmt};

pub fn tracing() {
    let fmt_layer = fmt::layer()
        .with_timer(fmt::time::uptime())
        .with_line_number(true)
        .with_level(true)
        .with_target(true)
        .with_ansi(true)
        .compact();

    let filter_layer = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info,my_crate=debug"))
        .unwrap();

    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(filter_layer)
        .init();

    tracing::info!("Tracing initialized");
}
