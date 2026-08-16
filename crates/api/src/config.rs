//! Server configuration from the environment.

use std::net::SocketAddr;
use std::path::PathBuf;

/// Default loopback bind address (OpenAPI server URL uses port 8080).
pub const DEFAULT_BIND: &str = "127.0.0.1:8080";

/// Default lease TTL in seconds (bounded 1..=3600).
pub const DEFAULT_LEASE_TTL_SECONDS: u64 = 60;

#[derive(Debug, Clone)]
pub struct Config {
    pub db_path: PathBuf,
    pub bind: SocketAddr,
    pub lease_ttl_seconds: u64,
}

impl Config {
    /// Load configuration from the environment.
    ///
    /// - `OKPCB_DB` — SQLite path (default `okpcb.sqlite`).
    /// - `OKPCB_BIND` — bind address (default `127.0.0.1:8080`).
    /// - `OKPCB_LEASE_TTL_SECONDS` — lease TTL (default 60, bounded 1..=3600).
    pub fn from_env() -> Result<Self, String> {
        let db_path =
            PathBuf::from(std::env::var("OKPCB_DB").unwrap_or_else(|_| "okpcb.sqlite".to_string()));

        let bind = std::env::var("OKPCB_BIND").unwrap_or_else(|_| DEFAULT_BIND.to_string());
        let bind: SocketAddr = bind
            .parse()
            .map_err(|e| format!("invalid OKPCB_BIND `{bind}`: {e}"))?;

        let lease_ttl_seconds = match std::env::var("OKPCB_LEASE_TTL_SECONDS") {
            Ok(v) => v
                .parse::<u64>()
                .map_err(|e| format!("invalid OKPCB_LEASE_TTL_SECONDS `{v}`: {e}"))?,
            Err(_) => DEFAULT_LEASE_TTL_SECONDS,
        };
        if !(1..=3600).contains(&lease_ttl_seconds) {
            return Err(format!(
                "OKPCB_LEASE_TTL_SECONDS must be in 1..=3600, got {lease_ttl_seconds}"
            ));
        }

        Ok(Self {
            db_path,
            bind,
            lease_ttl_seconds,
        })
    }
}
