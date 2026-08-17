//! Checks envelope handler.
//!
//! Runs the cheap source-readiness checks first; if the board is exportable,
//! it builds the complete manufacturing set and merges independent parse-back
//! diagnostics into the frozen `fab` section.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_core::checks::compute_checks;

use crate::error::{from_persistence, internal, not_found};
use crate::fab_service::build_and_check;
use crate::response::json_typed;
use crate::state::AppState;

pub async fn get_checks(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || repo.get_snapshot_and_catalog(&id_for_closure)).await
    {
        Ok(Ok(Some((snapshot, catalog)))) => {
            let mut envelope = compute_checks(&snapshot, &catalog);

            // Only attempt the full export + parse-back when source checks are
            // exportable (no source fab errors).
            if envelope.fab.status != "fail" {
                match build_and_check(&snapshot, &catalog) {
                    Ok(_) => {}
                    Err(diagnostics) => {
                        for d in diagnostics {
                            if !envelope.fab.errors.iter().any(|e| e.code == d.code) {
                                envelope.fab.errors.push(d);
                            }
                        }
                        envelope.fab.status = "fail".to_string();
                    }
                }
            }

            json_typed(StatusCode::OK, &envelope)
        }
        Ok(Ok(None)) => not_found(&id),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
