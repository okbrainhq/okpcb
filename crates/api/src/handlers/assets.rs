//! Immutable asset handlers: part-type and footprint POST/GET.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;

use okpcb_contracts::asset_digest::verify_asset_digest;
use okpcb_contracts::wire::{AssetRef, Footprint, PartType};
use okpcb_core::assets::validate::{validate_footprint, validate_part_type};
use okpcb_persistence::PersistenceError;

use crate::error::{asset_not_found, from_persistence, internal, semantic_invalid};
use crate::extract::extract_value;
use crate::response::json;
use crate::state::AppState;

pub async fn post_footprint(State(state): State<AppState>, body: Bytes) -> Response {
    let value = match extract_value(&body, &state.validators.footprint) {
        Ok(v) => v,
        Err(response) => return response,
    };
    if let Err(e) = verify_asset_digest(&value) {
        return semantic_invalid(Some("/digest".to_string()), e.to_string());
    }
    let fp: Footprint = match serde_json::from_value(value.clone()) {
        Ok(fp) => fp,
        Err(e) => return internal(format!("deserialize footprint: {e}")),
    };
    if let Err(e) = validate_footprint(&fp) {
        return semantic_invalid(Some(e.path), e.message);
    }

    let repo = state.repo.clone();
    let id = fp.id.clone();
    let version = fp.version;
    let stored = value.clone();
    match tokio::task::spawn_blocking(move || {
        repo.put_asset("footprint", &id, version as u32, &value)
    })
    .await
    {
        Ok(Ok(())) => json(StatusCode::CREATED, stored),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn get_footprint(
    State(state): State<AppState>,
    Path((id, version)): Path<(String, String)>,
) -> Response {
    let version = match version.parse::<u32>() {
        Ok(v) => v,
        Err(_) => return asset_not_found(),
    };
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || {
        repo.get_asset_value("footprint", &id_for_closure, version)
    })
    .await
    {
        Ok(Ok(Some(value))) => json(StatusCode::OK, value),
        Ok(Ok(None)) => asset_not_found(),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn post_part_type(State(state): State<AppState>, body: Bytes) -> Response {
    let value = match extract_value(&body, &state.validators.part_type) {
        Ok(v) => v,
        Err(response) => return response,
    };
    if let Err(e) = verify_asset_digest(&value) {
        return semantic_invalid(Some("/digest".to_string()), e.to_string());
    }
    let pt: PartType = match serde_json::from_value(value.clone()) {
        Ok(pt) => pt,
        Err(e) => return internal(format!("deserialize part type: {e}")),
    };

    let repo = state.repo.clone();
    let stored = value.clone();
    match tokio::task::spawn_blocking(move || {
        let refs: Vec<AssetRef> = pt
            .package_variants
            .iter()
            .map(|v| v.footprint.clone())
            .collect();
        let catalog = repo.load_footprint_catalog(&refs)?;
        validate_part_type(&pt, &catalog).map_err(|e| PersistenceError::SemanticInvalid {
            path: e.path,
            message: e.message,
        })?;
        repo.put_part_type(&pt)
    })
    .await
    {
        Ok(Ok(())) => json(StatusCode::CREATED, stored),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}

pub async fn get_part_type(
    State(state): State<AppState>,
    Path((id, version)): Path<(String, String)>,
) -> Response {
    let version = match version.parse::<u32>() {
        Ok(v) => v,
        Err(_) => return asset_not_found(),
    };
    let repo = state.repo.clone();
    let id_for_closure = id.clone();
    match tokio::task::spawn_blocking(move || {
        repo.get_asset_value("part_type", &id_for_closure, version)
    })
    .await
    {
        Ok(Ok(Some(value))) => json(StatusCode::OK, value),
        Ok(Ok(None)) => asset_not_found(),
        Ok(Err(e)) => from_persistence(e),
        Err(e) => internal(format!("task join: {e}")),
    }
}
