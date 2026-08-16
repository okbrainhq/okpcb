//! `okpcb-server` — the OKPCB v1 project API server binary.

use std::sync::Arc;

use okpcb_api::app;
use okpcb_api::config::Config;
use okpcb_api::state::AppState;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validators::Validators;
use okpcb_persistence::Repository;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "okpcb=info".into()),
        )
        .init();

    let config: Config = Config::from_env()?;

    let catalog = Catalog::load()?;
    let validators = Arc::new(Validators::load(&catalog)?);
    let lease_ttl_ms = (config.lease_ttl_seconds as i64) * 1000;

    let repo = Arc::new(
        Repository::open(&config.db_path, validators.clone())?.with_lease_ttl_ms(lease_ttl_ms),
    );

    let state = AppState::new(repo, validators);
    let router = app(state);

    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    tracing::info!("okpcb-server listening on {}", config.bind);
    axum::serve(listener, router).await?;

    Ok(())
}
