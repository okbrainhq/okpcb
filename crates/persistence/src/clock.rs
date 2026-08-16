//! Injected clock abstraction.
//!
//! Clock values never enter snapshots, reducers, or canonical operation
//! results; they exist only for storage timestamps and lease expiry. Production
//! uses UTC Unix milliseconds; tests use a manually advanced fake clock.

/// A source of the current UTC instant in Unix milliseconds.
pub trait Clock: Send + Sync {
    fn now_unix_ms(&self) -> i64;
}

/// Production clock backed by the system clock (UTC).
#[derive(Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }
}

/// A manually advanced clock for deterministic tests. Clones share the same
/// underlying instant, so a test can advance the clock after injecting a clone.
#[derive(Debug, Default, Clone)]
pub struct ManualClock {
    ms: std::sync::Arc<std::sync::atomic::AtomicI64>,
}

impl ManualClock {
    pub fn new(start_ms: i64) -> Self {
        Self {
            ms: std::sync::Arc::new(std::sync::atomic::AtomicI64::new(start_ms)),
        }
    }

    pub fn advance_ms(&self, delta: i64) {
        self.ms
            .fetch_add(delta, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn set_ms(&self, value: i64) {
        self.ms.store(value, std::sync::atomic::Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_unix_ms(&self) -> i64 {
        self.ms.load(std::sync::atomic::Ordering::SeqCst)
    }
}
