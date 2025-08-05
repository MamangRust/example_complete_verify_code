use anyhow::{Context, Result};
use dotenv::dotenv;

use example_complete_register::config::{Config, ConnectionManager};
use example_complete_register::handler::AppRouter;
use example_complete_register::state::AppState;
use example_complete_register::utils::tracing;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    tracing();

    let config = Config::init().context("Failed to load configuration")?;

    let db_pool = ConnectionManager::new_pool(&config.database_url, config.run_migrations)
        .await
        .expect("Error initializing database connection pool");

    let port = config.port;

    let state = AppState::new(db_pool, config)
        .await
        .context("Failed to create AppState")?;

    println!("🚀 Server started successfully");

    AppRouter::serve(port, state)
        .await
        .context("Failed to start server")
}
