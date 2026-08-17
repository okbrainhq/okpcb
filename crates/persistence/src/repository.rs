//! The synchronous project repository: create, read, commit, validate, history,
//! leases, and the internal immutable-asset foundation.
//!
//! One `rusqlite::Connection` lives behind a process-wide mutex. Every method is
//! synchronous; the HTTP layer calls them through `spawn_blocking`. Write paths
//! use `BEGIN IMMEDIATE` transactions so that idempotency, revision, lease,
//! reducer, schema, and persistence decisions commit atomically or not at all.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde_json::Value;

use okpcb_contracts::validators::Validators;
use okpcb_contracts::wire::{
    HistoryResponse, LeaseState, OperationEnvelope, OperationResult, ProjectSnapshot,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::checks::compute_checks;
use okpcb_core::empty_project;
use okpcb_core::reduce_error::ReduceError;
use okpcb_core::reducer::reduce_batch;

use crate::analysis::{checks_delta, drc_error_ids};
use crate::assert_valid;
use crate::assets::load_catalog;
use crate::clock::{Clock, SystemClock};
use crate::error::PersistenceError;
use crate::migrations;
use crate::project_assets::sync_project_asset_refs;
use crate::restore::restore;
use crate::sqlite::SqliteStore;
use crate::{canonical_bytes, hex, sha256};

/// A source of generated `proj_*` IDs. Injected so tests can pin IDs.
pub trait ProjectIdGenerator: Send + Sync {
    fn generate(&self) -> String;
}

/// Production generator: `proj_` + a lowercase ULID.
#[derive(Debug, Default)]
pub struct UlidProjectIdGenerator;

impl ProjectIdGenerator for UlidProjectIdGenerator {
    fn generate(&self) -> String {
        format!("proj_{}", ulid::Ulid::new())
    }
}

/// Outcome of a commit: a fresh commit or an idempotent replay.
#[derive(Debug, Clone, PartialEq)]
pub enum CommitOutcome {
    Committed(OperationResult),
    Replayed(OperationResult),
}

/// The project repository.
pub struct Repository {
    store: Arc<Mutex<SqliteStore>>,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn ProjectIdGenerator>,
    validators: Arc<Validators>,
    snapshot_interval: u64,
    lease_ttl_ms: i64,
    /// Test-only fault injection: fail the commit on the Nth write statement.
    commit_fault: Option<Arc<AtomicUsize>>,
}

fn map_reduce_error(e: ReduceError) -> PersistenceError {
    match e {
        ReduceError::RevisionConflict { expected, current } => {
            PersistenceError::RevisionConflict { expected, current }
        }
        ReduceError::RevisionOverflow { current } => PersistenceError::SemanticInvalid {
            path: "/expected_revision".to_string(),
            message: format!("revision would overflow the v1 maximum at {current}"),
        },
        ReduceError::UnsupportedOperation { index, op_type } => PersistenceError::SemanticInvalid {
            path: format!("/operations/{index}/type"),
            message: format!("operation `{op_type}` is not enabled in Phase 4"),
        },
        ReduceError::Semantic {
            index,
            path,
            message,
        } => PersistenceError::SemanticInvalid {
            path: format!("/operations/{index}{path}"),
            message,
        },
    }
}

impl Repository {
    /// Open (or create) the database at `path`, applying pragmas and migrations.
    pub fn open(path: &Path, validators: Arc<Validators>) -> Result<Self, PersistenceError> {
        let mut store = SqliteStore::open(path)?;
        migrations::migrate(store.conn_mut())?;
        Ok(Self::from_store(store, validators))
    }

    /// Open an in-memory database (tests).
    pub fn open_in_memory(validators: Arc<Validators>) -> Result<Self, PersistenceError> {
        let mut store = SqliteStore::open_in_memory()?;
        migrations::migrate(store.conn_mut())?;
        Ok(Self::from_store(store, validators))
    }

    /// Build a repository over an already-migrated store.
    pub fn from_store(store: SqliteStore, validators: Arc<Validators>) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
            clock: Arc::new(SystemClock),
            ids: Arc::new(UlidProjectIdGenerator),
            validators,
            snapshot_interval: 100,
            lease_ttl_ms: 60_000,
            commit_fault: None,
        }
    }

    pub fn with_clock<C: Clock + 'static>(mut self, clock: C) -> Self {
        self.clock = Arc::new(clock);
        self
    }

    pub fn with_id_generator<G: ProjectIdGenerator + 'static>(mut self, ids: G) -> Self {
        self.ids = Arc::new(ids);
        self
    }

    pub fn with_snapshot_interval(mut self, interval: u64) -> Self {
        self.snapshot_interval = interval.max(1);
        self
    }

    pub fn with_lease_ttl_ms(mut self, ttl_ms: i64) -> Self {
        self.lease_ttl_ms = ttl_ms.max(1);
        self
    }

    /// Test-only: fail `commit` on the Nth (1-based) write statement, proving
    /// that all earlier writes roll back atomically.
    #[doc(hidden)]
    pub fn fail_commit_on_write(mut self, write_index_1based: usize) -> Self {
        self.commit_fault = Some(Arc::new(AtomicUsize::new(write_index_1based)));
        self
    }

    fn fault_check(&self) -> Result<(), PersistenceError> {
        if let Some(counter) = &self.commit_fault
            && counter.fetch_sub(1, Ordering::SeqCst) == 1
        {
            return Err(PersistenceError::Internal(
                "injected commit fault".to_string(),
            ));
        }
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, SqliteStore> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Create an empty project, atomically writing the project row and the
    /// revision-0 snapshot.
    pub fn create_project(&self, name: &str) -> Result<ProjectSnapshot, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();

        for _ in 0..5 {
            let id = self.ids.generate();
            let tx = conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(PersistenceError::internal)?;

            let exists = tx
                .query_row(
                    "SELECT 1 FROM projects WHERE project_id = ?1",
                    params![id],
                    |_| Ok(()),
                )
                .optional()
                .map_err(PersistenceError::internal)?
                .is_some();
            if exists {
                drop(tx); // rollback and retry with a fresh ID
                continue;
            }

            let snapshot = empty_project::new(&id, name);
            let value = serde_json::to_value(&snapshot).map_err(PersistenceError::internal)?;
            assert_valid(&self.validators.project_snapshot, &value)?;
            let bytes = canonical_bytes(&value)?;
            let hash = sha256(&bytes);
            let now = self.clock.now_unix_ms();

            tx.execute(
                "INSERT INTO projects
                 (project_id, schema_version, current_revision, created_at_ms, updated_at_ms)
                 VALUES (?1, 2, 0, ?2, ?2)",
                params![id, now],
            )
            .map_err(PersistenceError::internal)?;
            tx.execute(
                "INSERT INTO snapshots
                 (project_id, revision, snapshot_json, snapshot_sha256, created_at_ms)
                 VALUES (?1, 0, ?2, ?3, ?4)",
                params![id, bytes, hash.as_slice(), now],
            )
            .map_err(PersistenceError::internal)?;
            tx.commit().map_err(PersistenceError::internal)?;

            return Ok(snapshot);
        }

        Err(PersistenceError::Internal(
            "could not generate a unique project id".to_string(),
        ))
    }

    /// Materialize the head snapshot, or `None` if the project is unknown.
    pub fn get_project(
        &self,
        project_id: &str,
    ) -> Result<Option<ProjectSnapshot>, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .unchecked_transaction()
            .map_err(PersistenceError::internal)?;

        let head: Option<i64> = tx
            .query_row(
                "SELECT current_revision FROM projects WHERE project_id = ?1",
                params![project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        match head {
            None => Ok(None),
            Some(head) => Ok(Some(restore(
                &tx,
                project_id,
                head as u64,
                &self.validators,
            )?)),
        }
    }

    /// Commit one operation envelope atomically. Handles idempotency, revision,
    /// lease, reducer, schema, and strict-DRC gates in the frozen order.
    pub fn commit(
        &self,
        project_id: &str,
        envelope: &OperationEnvelope,
    ) -> Result<CommitOutcome, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(PersistenceError::internal)?;

        // 1. Read project head.
        let head: Option<i64> = tx
            .query_row(
                "SELECT current_revision FROM projects WHERE project_id = ?1",
                params![project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;
        let head = match head {
            Some(head) => head as u64,
            None => {
                return Err(PersistenceError::NotFound {
                    project_id: project_id.to_string(),
                });
            }
        };

        // 2. Canonicalize and hash the envelope.
        let envelope_value = serde_json::to_value(envelope).map_err(PersistenceError::internal)?;
        let envelope_json = canonical_bytes(&envelope_value)?;
        let envelope_hash = sha256(&envelope_json);

        // 3. Idempotency lookup (before revision and lease checks).
        let existing_hash: Option<Vec<u8>> = tx
            .query_row(
                "SELECT request_sha256 FROM idempotency_keys WHERE project_id = ?1 AND op_id = ?2",
                params![project_id, envelope.op_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        if let Some(prev) = existing_hash {
            if prev.as_slice() == envelope_hash.as_slice() {
                let result_json: Vec<u8> = tx
                    .query_row(
                        "SELECT result_json FROM ops_log WHERE project_id = ?1 AND op_id = ?2",
                        params![project_id, envelope.op_id],
                        |row| row.get(0),
                    )
                    .map_err(PersistenceError::internal)?;
                let value: Value =
                    serde_json::from_slice(&result_json).map_err(PersistenceError::internal)?;
                let mut result: OperationResult =
                    serde_json::from_value(value).map_err(PersistenceError::internal)?;
                result.persisted = true;
                result.replayed = true;
                return Ok(CommitOutcome::Replayed(result));
            }
            return Err(PersistenceError::OpIdConflict {
                op_id: envelope.op_id.clone(),
            });
        }

        // 4. expected_revision precondition.
        if envelope.expected_revision != head {
            return Err(PersistenceError::RevisionConflict {
                expected: envelope.expected_revision,
                current: head,
            });
        }

        // 5. Active-lease check.
        let now = self.clock.now_unix_ms();
        let active_lease: Option<(String, i64)> = tx
            .query_row(
                "SELECT author, expires_at_ms FROM leases WHERE project_id = ?1",
                params![project_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;
        if let Some((holder, expires_at_ms)) = active_lease
            && now < expires_at_ms
            && holder != envelope.author
        {
            return Err(PersistenceError::LeaseConflict { holder });
        }

        // 6. Restore the head snapshot.
        let base = restore(&tx, project_id, head, &self.validators)?;

        // 7. Build the exact asset catalog and evaluate pre-state checks.
        let catalog = load_catalog(&tx, &base, envelope)?;
        let pre_checks = compute_checks(&base, &catalog);

        // 8. Reduce.
        let reduced = reduce_batch(&base, envelope, &catalog).map_err(map_reduce_error)?;

        // 9. Validate candidate snapshot and result.
        let candidate_value =
            serde_json::to_value(&reduced.snapshot).map_err(PersistenceError::internal)?;
        assert_valid(&self.validators.project_snapshot, &candidate_value)?;

        // 10. Post-state checks and full diagnostic delta (by diagnostic id).
        let post_checks = compute_checks(&reduced.snapshot, &catalog);
        let delta = checks_delta(&pre_checks, &post_checks);

        let result = OperationResult {
            project_id: project_id.to_string(),
            op_id: envelope.op_id.clone(),
            previous_revision: reduced.previous_revision,
            revision: reduced.revision,
            persisted: true,
            replayed: false,
            results: reduced.item_results.clone(),
            diagnostic_delta: delta,
        };
        let result_value = serde_json::to_value(&result).map_err(PersistenceError::internal)?;
        assert_valid(&self.validators.operation_result, &result_value)?;

        // 11. Strict-DRC gate: reject newly introduced DRC error diagnostics.
        if envelope.strict_drc {
            let pre_drc: std::collections::BTreeSet<String> =
                drc_error_ids(&base, &catalog).into_iter().collect();
            let new_drc: Vec<okpcb_contracts::wire::Diagnostic> = post_checks
                .drc
                .errors
                .iter()
                .filter(|d| !pre_drc.contains(&d.id))
                .cloned()
                .collect();
            if !new_drc.is_empty() {
                return Err(PersistenceError::StrictDrcRejected {
                    count: new_drc.len(),
                    diagnostics: new_drc,
                });
            }
        }

        // 12. Synchronize the project asset-reference head index.
        self.fault_check()?;
        sync_project_asset_refs(&tx, project_id, &reduced.snapshot, &catalog)?;

        // 13. Canonical bytes and hashes.
        let result_json = canonical_bytes(&result_value)?;
        let result_hash = sha256(&result_json);
        let snapshot_json = canonical_bytes(&candidate_value)?;
        let snapshot_hash = sha256(&snapshot_json);
        let committed_at = now;

        // 14. Append the operation log row.
        self.fault_check()?;
        tx.execute(
            "INSERT INTO ops_log
             (project_id, revision, op_id, author, expected_revision, strict_drc,
              envelope_json, envelope_sha256, result_json, result_sha256,
              snapshot_sha256_after, committed_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                project_id,
                reduced.revision as i64,
                envelope.op_id,
                envelope.author,
                envelope.expected_revision as i64,
                envelope.strict_drc as i64,
                envelope_json,
                envelope_hash.as_slice(),
                result_json,
                result_hash.as_slice(),
                snapshot_hash.as_slice(),
                committed_at,
            ],
        )
        .map_err(PersistenceError::internal)?;

        // 15. Reserve the idempotency key.
        self.fault_check()?;
        tx.execute(
            "INSERT INTO idempotency_keys (project_id, op_id, request_sha256, created_at_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                project_id,
                envelope.op_id,
                envelope_hash.as_slice(),
                committed_at
            ],
        )
        .map_err(PersistenceError::internal)?;

        // 16. Periodic snapshot.
        if reduced.revision % self.snapshot_interval == 0 {
            self.fault_check()?;
            tx.execute(
                "INSERT INTO snapshots
                 (project_id, revision, snapshot_json, snapshot_sha256, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    project_id,
                    reduced.revision as i64,
                    snapshot_json,
                    snapshot_hash.as_slice(),
                    committed_at,
                ],
            )
            .map_err(PersistenceError::internal)?;
        }

        // 17. Compare-and-set head revision.
        self.fault_check()?;
        let updated = tx
            .execute(
                "UPDATE projects SET current_revision = ?1, updated_at_ms = ?2
                 WHERE project_id = ?3 AND current_revision = ?4",
                params![
                    reduced.revision as i64,
                    committed_at,
                    project_id,
                    head as i64
                ],
            )
            .map_err(PersistenceError::internal)?;
        if updated != 1 {
            return Err(PersistenceError::Internal(
                "compare-and-set head update failed".to_string(),
            ));
        }

        tx.commit().map_err(PersistenceError::internal)?;
        Ok(CommitOutcome::Committed(result))
    }

    /// Dry-run an envelope: revision, lease, reducer, and schema checks, but no
    /// idempotency lookup and no writes. Returns a `persisted: false` result.
    pub fn validate(
        &self,
        project_id: &str,
        envelope: &OperationEnvelope,
    ) -> Result<OperationResult, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .unchecked_transaction()
            .map_err(PersistenceError::internal)?;

        let head: Option<i64> = tx
            .query_row(
                "SELECT current_revision FROM projects WHERE project_id = ?1",
                params![project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;
        let head = match head {
            Some(head) => head as u64,
            None => {
                return Err(PersistenceError::NotFound {
                    project_id: project_id.to_string(),
                });
            }
        };

        if envelope.expected_revision != head {
            return Err(PersistenceError::RevisionConflict {
                expected: envelope.expected_revision,
                current: head,
            });
        }

        let now = self.clock.now_unix_ms();
        let active_lease: Option<(String, i64)> = tx
            .query_row(
                "SELECT author, expires_at_ms FROM leases WHERE project_id = ?1",
                params![project_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;
        if let Some((holder, expires_at_ms)) = active_lease
            && now < expires_at_ms
            && holder != envelope.author
        {
            return Err(PersistenceError::LeaseConflict { holder });
        }

        let base = restore(&tx, project_id, head, &self.validators)?;
        let catalog = load_catalog(&tx, &base, envelope)?;
        let pre_checks = compute_checks(&base, &catalog);
        let reduced = reduce_batch(&base, envelope, &catalog).map_err(map_reduce_error)?;
        let post_checks = compute_checks(&reduced.snapshot, &catalog);
        let delta = checks_delta(&pre_checks, &post_checks);

        if envelope.strict_drc {
            let pre_drc: std::collections::BTreeSet<String> =
                drc_error_ids(&base, &catalog).into_iter().collect();
            let new_drc: Vec<okpcb_contracts::wire::Diagnostic> = post_checks
                .drc
                .errors
                .iter()
                .filter(|d| !pre_drc.contains(&d.id))
                .cloned()
                .collect();
            if !new_drc.is_empty() {
                return Err(PersistenceError::StrictDrcRejected {
                    count: new_drc.len(),
                    diagnostics: new_drc,
                });
            }
        }

        let candidate_value =
            serde_json::to_value(&reduced.snapshot).map_err(PersistenceError::internal)?;
        assert_valid(&self.validators.project_snapshot, &candidate_value)?;

        let result = OperationResult {
            project_id: project_id.to_string(),
            op_id: envelope.op_id.clone(),
            previous_revision: reduced.previous_revision,
            revision: reduced.revision,
            persisted: false,
            replayed: false,
            results: reduced.item_results.clone(),
            diagnostic_delta: delta,
        };
        let result_value = serde_json::to_value(&result).map_err(PersistenceError::internal)?;
        assert_valid(&self.validators.operation_result, &result_value)?;

        Ok(result)
    }

    /// Full operation history in ascending revision order.
    pub fn history(&self, project_id: &str) -> Result<HistoryResponse, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .unchecked_transaction()
            .map_err(PersistenceError::internal)?;

        let exists = tx
            .query_row(
                "SELECT 1 FROM projects WHERE project_id = ?1",
                params![project_id],
                |_| Ok(()),
            )
            .optional()
            .map_err(PersistenceError::internal)?
            .is_some();
        if !exists {
            return Err(PersistenceError::NotFound {
                project_id: project_id.to_string(),
            });
        }

        let mut stmt = tx
            .prepare(
                "SELECT envelope_json FROM ops_log WHERE project_id = ?1 ORDER BY revision ASC",
            )
            .map_err(PersistenceError::internal)?;
        let rows = stmt
            .query_map(params![project_id], |row| row.get::<_, Vec<u8>>(0))
            .map_err(PersistenceError::internal)?;

        let mut envelopes = Vec::new();
        for row in rows {
            let json = row.map_err(PersistenceError::internal)?;
            let value: Value = serde_json::from_slice(&json).map_err(PersistenceError::internal)?;
            let envelope: OperationEnvelope =
                serde_json::from_value(value).map_err(PersistenceError::internal)?;
            envelopes.push(envelope);
        }

        Ok(HistoryResponse {
            project_id: project_id.to_string(),
            envelopes,
        })
    }

    /// Acquire or renew a lease for `author`.
    pub fn lease_acquire(
        &self,
        project_id: &str,
        author: &str,
    ) -> Result<LeaseState, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(PersistenceError::internal)?;

        let exists = tx
            .query_row(
                "SELECT 1 FROM projects WHERE project_id = ?1",
                params![project_id],
                |_| Ok(()),
            )
            .optional()
            .map_err(PersistenceError::internal)?
            .is_some();
        if !exists {
            return Err(PersistenceError::NotFound {
                project_id: project_id.to_string(),
            });
        }

        let now = self.clock.now_unix_ms();
        let existing: Option<(String, i64, i64)> = tx
            .query_row(
                "SELECT author, acquired_at_ms, expires_at_ms FROM leases WHERE project_id = ?1",
                params![project_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        match existing {
            None => {
                let expires = now + self.lease_ttl_ms;
                tx.execute(
                    "INSERT INTO leases
                     (project_id, author, acquired_at_ms, renewed_at_ms, expires_at_ms)
                     VALUES (?1, ?2, ?3, ?3, ?4)",
                    params![project_id, author, now, expires],
                )
                .map_err(PersistenceError::internal)?;
                tx.commit().map_err(PersistenceError::internal)?;
                Ok(LeaseState {
                    author: author.to_string(),
                    acquired_at: now as u64,
                    expires_at: Some(expires as u64),
                })
            }
            Some((holder, acquired_at, expires_at)) if now < expires_at => {
                if holder != author {
                    return Err(PersistenceError::LeaseConflict { holder });
                }
                let expires = now + self.lease_ttl_ms;
                tx.execute(
                    "UPDATE leases SET renewed_at_ms = ?1, expires_at_ms = ?2 WHERE project_id = ?3",
                    params![now, expires, project_id],
                )
                .map_err(PersistenceError::internal)?;
                tx.commit().map_err(PersistenceError::internal)?;
                Ok(LeaseState {
                    author: author.to_string(),
                    acquired_at: acquired_at as u64,
                    expires_at: Some(expires as u64),
                })
            }
            Some((_expired_holder, _acquired_at, _expires_at)) => {
                // Expired lease: take over.
                let expires = now + self.lease_ttl_ms;
                tx.execute(
                    "UPDATE leases
                     SET author = ?1, acquired_at_ms = ?2, renewed_at_ms = ?2, expires_at_ms = ?3
                     WHERE project_id = ?4",
                    params![author, now, expires, project_id],
                )
                .map_err(PersistenceError::internal)?;
                tx.commit().map_err(PersistenceError::internal)?;
                Ok(LeaseState {
                    author: author.to_string(),
                    acquired_at: now as u64,
                    expires_at: Some(expires as u64),
                })
            }
        }
    }

    /// Read the active lease state, or `None` when inactive/expired.
    pub fn lease_get(&self, project_id: &str) -> Result<Option<LeaseState>, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        let existing: Option<(String, i64, i64)> = conn
            .query_row(
                "SELECT author, acquired_at_ms, expires_at_ms FROM leases WHERE project_id = ?1",
                params![project_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        let now = self.clock.now_unix_ms();
        match existing {
            Some((author, acquired_at, expires_at)) if now < expires_at => Ok(Some(LeaseState {
                author,
                acquired_at: acquired_at as u64,
                expires_at: Some(expires_at as u64),
            })),
            _ => Ok(None),
        }
    }

    /// Release a lease. `Ok(())` when released or no lease was held; a
    /// `LeaseConflict` when an active lease is held by a different author.
    pub fn lease_release(&self, project_id: &str, author: &str) -> Result<(), PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(PersistenceError::internal)?;

        let existing: Option<(String, i64)> = tx
            .query_row(
                "SELECT author, expires_at_ms FROM leases WHERE project_id = ?1",
                params![project_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        let now = self.clock.now_unix_ms();
        match existing {
            Some((holder, expires_at)) if now < expires_at && holder != author => {
                return Err(PersistenceError::LeaseConflict { holder });
            }
            Some(_) => {
                tx.execute(
                    "DELETE FROM leases WHERE project_id = ?1",
                    params![project_id],
                )
                .map_err(PersistenceError::internal)?;
                tx.commit().map_err(PersistenceError::internal)?;
            }
            None => {
                // Idempotent release of an absent lease.
                drop(tx);
            }
        }
        Ok(())
    }

    /// Internal immutable-asset insert (no HTTP endpoint in Phase 2; the Phase 3
    /// API calls this after schema + digest + semantic validation).
    pub fn put_asset(
        &self,
        kind: &str,
        id: &str,
        version: u32,
        asset: &Value,
    ) -> Result<(), PersistenceError> {
        if kind != "part_type" && kind != "footprint" {
            return Err(PersistenceError::AssetConflict {
                message: format!("invalid asset_kind `{kind}`"),
            });
        }

        // Identity is the SHA-256 of canonical JSON with the digest omitted.
        let mut without_digest = asset.clone();
        if let Value::Object(map) = &mut without_digest {
            map.remove("digest");
        }
        let digest_bytes = canonical_bytes(&without_digest)?;
        let declared = format!("sha256:{}", hex(&sha256(&digest_bytes)));

        // The stored body is the complete canonical asset (including `digest`);
        // its raw SHA-256 provides database-corruption detection.
        let complete_bytes = canonical_bytes(asset)?;
        let complete_hash = sha256(&complete_bytes);

        let guard = self.lock();
        let conn = guard.conn();
        let existing: Option<Vec<u8>> = conn
            .query_row(
                "SELECT canonical_sha256 FROM assets
                 WHERE asset_kind = ?1 AND asset_id = ?2 AND asset_version = ?3",
                params![kind, id, version as i64],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        match existing {
            Some(prev) if prev.as_slice() == complete_hash.as_slice() => Ok(()),
            Some(_) => Err(PersistenceError::AssetConflict {
                message: "asset (kind, id, version) reused with different content".to_string(),
            }),
            None => {
                let now = self.clock.now_unix_ms();
                conn.execute(
                    "INSERT INTO assets
                     (asset_kind, asset_id, asset_version, declared_digest, asset_json,
                      canonical_sha256, created_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        kind,
                        id,
                        version as i64,
                        declared,
                        complete_bytes,
                        complete_hash.as_slice(),
                        now
                    ],
                )
                .map_err(PersistenceError::internal)?;
                Ok(())
            }
        }
    }

    /// Internal immutable-asset read (no HTTP endpoint in Phase 2).
    pub fn get_asset(
        &self,
        kind: &str,
        id: &str,
        version: u32,
    ) -> Result<Option<Vec<u8>>, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        conn.query_row(
            "SELECT asset_json FROM assets
             WHERE asset_kind = ?1 AND asset_id = ?2 AND asset_version = ?3",
            params![kind, id, version as i64],
            |row| row.get(0),
        )
        .optional()
        .map_err(PersistenceError::internal)
    }

    /// Read an exact asset (complete canonical JSON, `digest` included) after
    /// verifying stored-hash integrity.
    pub fn get_asset_value(
        &self,
        kind: &str,
        id: &str,
        version: u32,
    ) -> Result<Option<Value>, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        let row: Option<(Vec<u8>, Vec<u8>)> = conn
            .query_row(
                "SELECT asset_json, canonical_sha256 FROM assets
                 WHERE asset_kind = ?1 AND asset_id = ?2 AND asset_version = ?3",
                params![kind, id, version as i64],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        let Some((asset_json, canonical_sha256)) = row else {
            return Ok(None);
        };
        if sha256(&asset_json).as_slice() != canonical_sha256.as_slice() {
            return Err(PersistenceError::Internal(
                "asset canonical hash mismatch (corruption)".to_string(),
            ));
        }
        let value: Value =
            serde_json::from_slice(&asset_json).map_err(PersistenceError::internal)?;
        Ok(Some(value))
    }

    /// Load the current head snapshot plus its exact asset catalog.
    pub fn get_snapshot_and_catalog(
        &self,
        project_id: &str,
    ) -> Result<Option<(ProjectSnapshot, AssetCatalog)>, PersistenceError> {
        let mut guard = self.lock();
        let conn = guard.conn_mut();
        let tx = conn
            .unchecked_transaction()
            .map_err(PersistenceError::internal)?;

        let head: Option<i64> = tx
            .query_row(
                "SELECT current_revision FROM projects WHERE project_id = ?1",
                params![project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::internal)?;

        let Some(head) = head else {
            return Ok(None);
        };

        let snapshot = restore(&tx, project_id, head as u64, &self.validators)?;
        let catalog = crate::assets::load_snapshot_catalog(&tx, &snapshot)?;
        Ok(Some((snapshot, catalog)))
    }

    /// Load the exact footprints referenced by a part type into a catalog, for
    /// semantic validation. Missing/digest-mismatched footprints are simply
    /// absent; [`validate_part_type`] reports them.
    pub fn load_footprint_catalog(
        &self,
        refs: &[okpcb_contracts::wire::AssetRef],
    ) -> Result<AssetCatalog, PersistenceError> {
        let mut catalog = AssetCatalog::new();
        for r in refs {
            if let Some(value) = self.get_asset_value("footprint", &r.id, r.version as u32)?
                && value.get("digest").and_then(Value::as_str) == Some(r.digest.as_str())
            {
                catalog.insert(AssetKind::Footprint, &r.id, r.version, value);
            }
        }
        Ok(catalog)
    }

    /// Store a part-type asset plus its immutable `package_footprint` dependency
    /// rows. Identical retries are idempotent; conflicting content is rejected.
    pub fn put_part_type(
        &self,
        part_type: &okpcb_contracts::wire::PartType,
    ) -> Result<(), PersistenceError> {
        let value = serde_json::to_value(part_type).map_err(PersistenceError::internal)?;
        self.put_asset("part_type", &part_type.id, part_type.version as u32, &value)?;

        let guard = self.lock();
        let conn = guard.conn();
        for variant in &part_type.package_variants {
            conn.execute(
                "INSERT OR IGNORE INTO asset_dependencies
                 (asset_kind, asset_id, asset_version, asset_digest, relation_kind,
                  relation_id, target_kind, target_id, target_version, target_digest)
                 VALUES ('part_type', ?1, ?2, ?3, 'package_footprint', ?4,
                         'footprint', ?5, ?6, ?7)",
                params![
                    part_type.id,
                    part_type.version as i64,
                    part_type.digest,
                    variant.id,
                    variant.footprint.id,
                    variant.footprint.version as i64,
                    variant.footprint.digest,
                ],
            )
            .map_err(PersistenceError::internal)?;
        }
        Ok(())
    }

    /// Test-only: read the project asset-reference index rows.
    #[doc(hidden)]
    pub fn project_asset_ref_rows(
        &self,
        project_id: &str,
    ) -> Result<Vec<(String, String, String)>, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        let mut stmt = conn
            .prepare(
                "SELECT part_id, role, asset_id FROM project_asset_refs
                 WHERE project_id = ?1 ORDER BY part_id, role",
            )
            .map_err(PersistenceError::internal)?;
        let rows = stmt
            .query_map(params![project_id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(PersistenceError::internal)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(PersistenceError::internal)
    }

    /// Test-only: remove non-genesis snapshots so replay must start at revision 0.
    #[doc(hidden)]
    pub fn remove_non_genesis_snapshots(&self, project_id: &str) -> Result<(), PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        conn.execute(
            "DELETE FROM snapshots WHERE project_id = ?1 AND revision > 0",
            params![project_id],
        )
        .map_err(PersistenceError::internal)?;
        Ok(())
    }

    /// Test-only: count stored snapshots for a project.
    #[doc(hidden)]
    pub fn snapshot_count(&self, project_id: &str) -> Result<usize, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        conn.query_row(
            "SELECT COUNT(*) FROM snapshots WHERE project_id = ?1",
            params![project_id],
            |row| row.get::<_, i64>(0).map(|v| v as usize),
        )
        .map_err(PersistenceError::internal)
    }

    /// Test-only: report the current head revision.
    #[doc(hidden)]
    pub fn head_revision(&self, project_id: &str) -> Result<Option<u64>, PersistenceError> {
        let guard = self.lock();
        let conn = guard.conn();
        conn.query_row(
            "SELECT current_revision FROM projects WHERE project_id = ?1",
            params![project_id],
            |row| row.get::<_, i64>(0).map(|v| v as u64),
        )
        .optional()
        .map_err(PersistenceError::internal)
    }
}
