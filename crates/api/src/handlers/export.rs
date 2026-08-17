//! Manufacturing export handlers: BOM/CPL/gerber.zip.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::Response;

use crate::error::{from_persistence, internal, not_found, semantic_invalid_with_diagnostics};
use crate::fab_service::build_and_check;
use crate::state::AppState;

fn stem(project_id: &str, revision: u64) -> String {
    format!("{project_id}-r{revision}")
}

fn binary_response(status: StatusCode, bytes: Vec<u8>, media: &str, filename: &str) -> Response {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, media)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .header(header::CONTENT_LENGTH, bytes.len())
        .body(Body::from(bytes))
        .expect("static binary response")
}

async fn export(state: AppState, id: String, kind: ExportKind) -> Response {
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    let result =
        tokio::task::spawn_blocking(
            move || match repo.get_snapshot_and_catalog(&id_for_closure) {
                Ok(Some((snapshot, catalog))) => {
                    let stem = stem(&snapshot.id, snapshot.revision);
                    match build_and_check(&snapshot, &catalog) {
                        Ok(artifacts) => Ok((stem, artifacts)),
                        Err(diagnostics) => Err(ExportError::Unmanufacturable(diagnostics)),
                    }
                }
                Ok(None) => Err(ExportError::NotFound),
                Err(e) => Err(ExportError::Persistence(e)),
            },
        )
        .await;

    match result {
        Ok(Ok((stem, artifacts))) => match kind {
            ExportKind::Bom => binary_response(
                StatusCode::OK,
                artifacts.bom,
                "text/csv; charset=utf-8",
                &format!("{stem}-bom.csv"),
            ),
            ExportKind::Cpl => binary_response(
                StatusCode::OK,
                artifacts.cpl,
                "text/csv; charset=utf-8",
                &format!("{stem}-cpl.csv"),
            ),
            ExportKind::Gerber => binary_response(
                StatusCode::OK,
                artifacts.gerber_zip,
                "application/zip",
                &format!("{stem}-gerber.zip"),
            ),
        },
        Ok(Err(ExportError::Unmanufacturable(diags))) => {
            semantic_invalid_with_diagnostics(None, "project is not manufacturable", &diags)
        }
        Ok(Err(ExportError::NotFound)) => not_found(&id),
        Ok(Err(ExportError::Persistence(e))) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

enum ExportKind {
    Bom,
    Cpl,
    Gerber,
}

enum ExportError {
    Unmanufacturable(Vec<okpcb_contracts::wire::Diagnostic>),
    NotFound,
    Persistence(okpcb_persistence::PersistenceError),
}

pub async fn get_bom(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    export(state, id, ExportKind::Bom).await
}

pub async fn get_cpl(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    export(state, id, ExportKind::Cpl).await
}

pub async fn get_gerber(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    export(state, id, ExportKind::Gerber).await
}
