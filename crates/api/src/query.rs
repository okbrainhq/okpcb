//! Strict GET query-parameter decoding for the spatial and clearance endpoints.

#![allow(clippy::result_large_err, clippy::type_complexity)]

use std::collections::HashMap;

use axum::response::Response;

use okpcb_contracts::wire::{BoundsUm, ClearanceProbe, PointUm, SpatialKind, SpatialQuery};

use crate::error::schema_invalid;

fn parse_i64(s: &str) -> Option<i64> {
    s.parse::<i64>().ok()
}

fn split_csv(s: &str) -> Vec<String> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

/// Decode the `/spatial` query parameters.
pub fn parse_spatial(params: &HashMap<String, String>) -> Result<SpatialQuery, Response> {
    let bbox = params
        .get("bbox")
        .ok_or_else(|| schema_invalid(Some("/bbox".into()), "missing `bbox`"))?;
    let coords: Vec<i64> = split_csv(bbox)
        .iter()
        .map(|x| parse_i64(x).ok_or_else(|| schema_invalid(Some("/bbox".into()), "bad bbox")))
        .collect::<Result<_, _>>()?;
    if coords.len() != 4 {
        return Err(schema_invalid(
            Some("/bbox".into()),
            "bbox must have 4 values",
        ));
    }
    let bbox = BoundsUm {
        min_x_um: coords[0],
        min_y_um: coords[1],
        max_x_um: coords[2],
        max_y_um: coords[3],
    };
    if bbox.min_x_um >= bbox.max_x_um || bbox.min_y_um >= bbox.max_y_um {
        return Err(schema_invalid(
            Some("/bbox".into()),
            "bbox must have positive width and height",
        ));
    }

    let layers = params
        .get("layers")
        .map(|s| split_csv(s))
        .ok_or_else(|| schema_invalid(Some("/layers".into()), "missing `layers`"))?;
    if layers.is_empty() {
        return Err(schema_invalid(
            Some("/layers".into()),
            "layers must not be empty",
        ));
    }

    let kinds: Vec<SpatialKind> = match params.get("kinds") {
        Some(s) => {
            let tokens = split_csv(s);
            let mut kinds = Vec::new();
            for t in tokens {
                kinds.push(
                    SpatialKind::parse(&t)
                        .ok_or_else(|| schema_invalid(Some("/kinds".into()), "bad kind"))?,
                );
            }
            kinds
        }
        None => Vec::new(),
    };

    let include_geometry = params
        .get("include_geometry")
        .map(|s| s == "true")
        .unwrap_or(false);

    Ok(SpatialQuery {
        bbox,
        layers,
        kinds,
        include_geometry,
    })
}

/// Decode the `/clearance` query parameters.
pub fn parse_clearance(
    params: &HashMap<String, String>,
) -> Result<
    (
        ClearanceProbe,
        Vec<String>,
        i64,
        Option<String>,
        Vec<String>,
    ),
    Response,
> {
    let probe = if let Some(p) = params.get("point") {
        let c: Vec<i64> = split_csv(p)
            .iter()
            .map(|x| parse_i64(x).ok_or_else(|| schema_invalid(Some("/point".into()), "bad point")))
            .collect::<Result<_, _>>()?;
        if c.len() != 2 {
            return Err(schema_invalid(
                Some("/point".into()),
                "point must have 2 values",
            ));
        }
        ClearanceProbe::Point {
            at: PointUm {
                x_um: c[0],
                y_um: c[1],
            },
        }
    } else if let Some(p) = params.get("path") {
        let c: Vec<i64> = split_csv(p)
            .iter()
            .map(|x| parse_i64(x).ok_or_else(|| schema_invalid(Some("/path".into()), "bad path")))
            .collect::<Result<_, _>>()?;
        if c.len() < 4 || !c.len().is_multiple_of(2) {
            return Err(schema_invalid(
                Some("/path".into()),
                "path must have at least two points",
            ));
        }
        let points = c
            .chunks(2)
            .map(|pair| PointUm {
                x_um: pair[0],
                y_um: pair[1],
            })
            .collect();
        let width_um = params
            .get("width_um")
            .and_then(|s| parse_i64(s))
            .ok_or_else(|| schema_invalid(Some("/width_um".into()), "path requires `width_um`"))?;
        ClearanceProbe::Path { points, width_um }
    } else {
        return Err(schema_invalid(
            None,
            "exactly one of `point` or `path` is required",
        ));
    };

    let layers = params
        .get("layers")
        .map(|s| split_csv(s))
        .unwrap_or_default();
    let required_clearance_um = params
        .get("required_clearance_um")
        .and_then(|s| parse_i64(s))
        .ok_or_else(|| {
            schema_invalid(
                Some("/required_clearance_um".into()),
                "missing required_clearance_um",
            )
        })?;
    let net_id = params.get("net_id").cloned();
    let ignore_objects = params
        .get("ignore_objects")
        .map(|s| split_csv(s))
        .unwrap_or_default();

    Ok((probe, layers, required_clearance_um, net_id, ignore_objects))
}
