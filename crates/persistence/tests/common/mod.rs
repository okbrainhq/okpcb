//! Shared test support for the persistence crate.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validators::Validators;
use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_persistence::clock::ManualClock;
use okpcb_persistence::{ProjectIdGenerator, Repository};

/// A deterministic project-ID generator (`proj_000000`, `proj_000001`, ...).
pub struct FixedIds {
    counter: AtomicU64,
}

impl FixedIds {
    pub fn new() -> Self {
        Self {
            counter: AtomicU64::new(0),
        }
    }
}

impl ProjectIdGenerator for FixedIds {
    fn generate(&self) -> String {
        let n = self.counter.fetch_add(1, Ordering::SeqCst);
        format!("proj_{n:06}")
    }
}

pub fn validators() -> Arc<Validators> {
    let catalog = Catalog::load().expect("catalog");
    Arc::new(Validators::load(&catalog).expect("validators"))
}

/// An in-memory repository with a pinned ID generator and fake clock.
pub fn repo() -> Repository {
    Repository::open_in_memory(validators())
        .expect("open")
        .with_clock(ManualClock::new(0))
        .with_id_generator(FixedIds::new())
}

pub fn rename(name: &str) -> Operation {
    Operation::SetProjectName {
        name: name.to_string(),
    }
}

pub fn envelope(
    op_id: &str,
    revision: u64,
    strict: bool,
    ops: Vec<Operation>,
) -> OperationEnvelope {
    OperationEnvelope {
        op_id: op_id.to_string(),
        author: "agent:test".to_string(),
        expected_revision: revision,
        strict_drc: strict,
        operations: ops,
    }
}
