//! Design-rule checking (Phase 5): copper clearance, edge clearance, width,
//! annular ring, drill, via, mask, and silk rules.

pub mod rules;

use okpcb_contracts::wire::{
    CheckSection, Diagnostic, DiagnosticLocation, Measurement, ProjectSnapshot,
};

use crate::analysis::model::{BoardModel, ConductiveObject, CopperKind, LayerCopper};
use crate::checks::diagnostic::{build_diagnostic_at, um};
use crate::checks::drc::rules::EffectiveRules;
use crate::geometry::engine::{Rings, segment_segment_dist_sq};
use crate::geometry::shape2d::{Shape, d2, shapes_distance_um, shapes_touch};
use crate::units::{Bounds, Point};

fn loc(p: Point, layer: Option<&str>) -> DiagnosticLocation {
    DiagnosticLocation {
        x_um: p.x_um / 2,
        y_um: p.y_um / 2,
        layer: layer.map(str::to_string),
    }
}

fn point_inside_board(p: Point, outline: &[Vec<Point>], cutouts: &[Vec<Point>]) -> bool {
    let Some(outer) = outline.first() else {
        return false;
    };
    if !crate::geometry::engine::point_in_ring(p, outer) {
        return false;
    }
    for cutout in cutouts {
        if crate::geometry::engine::point_in_ring_exclusive(p, cutout) {
            return false;
        }
    }
    true
}

/// Approximate "shape critical points" for inside/outside tests.
fn shape_critical_points(shape: &Shape) -> Vec<Point> {
    match &shape.body {
        crate::geometry::shape2d::Body::Point(c) => vec![*c],
        crate::geometry::shape2d::Body::Segment(s) => vec![s.a, s.b],
        crate::geometry::shape2d::Body::Polygon(rings) => rings.iter().flatten().copied().collect(),
    }
}

fn shape_edge_distance_um(shape: &Shape, edges: &[(Point, Point)]) -> i64 {
    let mut best = i64::MAX;
    for p in shape_critical_points(shape) {
        for (a, b) in edges {
            let f = crate::geometry::engine::point_segment_dist_sq(p, *a, *b);
            best = best.min(f.floor_sqrt() / 2);
        }
    }
    for (pa, pb) in shape_edges(shape) {
        for (a, b) in edges {
            let f = segment_segment_dist_sq(pa, pb, *a, *b);
            best = best.min(f.floor_sqrt() / 2);
        }
    }
    best
}

/// The edges of a shape (for distance computation).
fn shape_edges(shape: &Shape) -> Vec<(Point, Point)> {
    match &shape.body {
        crate::geometry::shape2d::Body::Point(_) => Vec::new(),
        crate::geometry::shape2d::Body::Segment(s) => vec![(s.a, s.b)],
        crate::geometry::shape2d::Body::Polygon(rings) => {
            let mut out = Vec::new();
            for ring in rings {
                let n = ring.len();
                for i in 0..n {
                    out.push((ring[i], ring[(i + 1) % n]));
                }
            }
            out
        }
    }
}

/// Compute the effective board edges (doubled points).
fn board_edges(model: &BoardModel) -> Vec<(Point, Point)> {
    let mut edges = Vec::new();
    for ring in model.outline_rings.iter().chain(model.cutout_rings.iter()) {
        let n = ring.len();
        for i in 0..n {
            edges.push((ring[i], ring[(i + 1) % n]));
        }
    }
    edges
}

/// The minimum region width: the minimum distance between non-adjacent edges of
/// the same ring, and between edges of different rings.
fn region_min_width_um(rings: &Rings) -> i64 {
    let mut best = i64::MAX;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            for j in (i + 1)..n {
                // Skip adjacent edges (shared vertex).
                if j == i + 1 || (i == 0 && j == n - 1) {
                    continue;
                }
                let f =
                    segment_segment_dist_sq(ring[i], ring[(i + 1) % n], ring[j], ring[(j + 1) % n]);
                best = best.min(f.floor_sqrt() / 2);
            }
        }
    }
    for a in 0..rings.len() {
        for b in (a + 1)..rings.len() {
            for i in 0..rings[a].len() {
                for j in 0..rings[b].len() {
                    let f = segment_segment_dist_sq(
                        rings[a][i],
                        rings[a][(i + 1) % rings[a].len()],
                        rings[b][j],
                        rings[b][(j + 1) % rings[b].len()],
                    );
                    best = best.min(f.floor_sqrt() / 2);
                }
            }
        }
    }
    best
}

fn bounds_intersect(a: &Bounds, b: &Bounds) -> bool {
    a.min_x <= b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y && b.min_y <= a.max_y
}

fn obj_layers(obj: &ConductiveObject) -> &[LayerCopper] {
    &obj.layers
}

/// Evaluate the complete DRC section.
pub fn evaluate_drc(snapshot: &ProjectSnapshot, model: &BoardModel) -> CheckSection {
    let mut errors: Vec<Diagnostic> = Vec::new();

    let Some(rule_set) = &snapshot.board.rules else {
        return CheckSection {
            status: "pass".to_string(),
            errors,
            warnings: Vec::new(),
        };
    };
    let rules = EffectiveRules::from(
        rule_set,
        &snapshot.circuit.nets,
        &snapshot.circuit.net_classes,
    );
    let edges = board_edges(model);

    track_width(model, &rules, &mut errors);
    region_width(model, &rules, &mut errors);
    copper_clearance(model, &rules, &mut errors);
    copper_edge(model, &rules, &edges, &mut errors);
    via_rules(model, &rules, &mut errors);
    drill_rules(model, &rules, &mut errors);
    hole_rules(model, &rules, &edges, &mut errors);
    mask_rules(model, &rules, &mut errors);
    silk_rules(model, &rules, &mut errors);

    errors.sort_by(|a, b| a.id.cmp(&b.id));
    let status = if errors.is_empty() { "pass" } else { "fail" };
    CheckSection {
        status: status.to_string(),
        errors,
        warnings: Vec::new(),
    }
}

fn track_width(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    for trace in &model.traces {
        let required = rules.required_track_width(Some(&trace.net_id));
        if trace.width_um < required {
            errors.push(build_diagnostic_at(
                "DRC_TRACK_WIDTH",
                std::slice::from_ref(&trace.id),
                &[um("actual_um", trace.width_um), um("required_um", required)],
                Some(loc(
                    trace
                        .primitives
                        .first()
                        .and_then(|s| shape_critical_points(s).into_iter().next())
                        .unwrap_or(Point::new(0, 0)),
                    Some(&trace.layer),
                )),
                format!(
                    "trace `{}` width {} below required {}",
                    trace.id, trace.width_um, required
                ),
            ));
        }
    }
}

fn region_width(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    for region in &model.regions {
        let width = region_min_width_um(&region.rings);
        if width < rules.min_region_width_um {
            errors.push(build_diagnostic_at(
                "DRC_REGION_WIDTH",
                std::slice::from_ref(&region.id),
                &[
                    um("actual_um", width),
                    um("required_um", rules.min_region_width_um),
                ],
                Some(loc(
                    region
                        .rings
                        .first()
                        .and_then(|r| r.first())
                        .copied()
                        .unwrap_or(Point::new(0, 0)),
                    Some(&region.layer),
                )),
                format!("region `{}` has a feature below minimum width", region.id),
            ));
        }
    }
}

fn copper_clearance(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    let n = model.copper.len();
    for a in 0..n {
        for b in (a + 1)..n {
            let oa = &model.copper[a];
            let ob = &model.copper[b];
            // Same non-null net is exempt.
            if let (Some(na), Some(nb)) = (&oa.net_id, &ob.net_id)
                && na == nb
            {
                continue;
            }
            let required = rules.required_clearance(oa.net_id.as_deref(), ob.net_id.as_deref());
            for la in obj_layers(oa) {
                for lb in obj_layers(ob) {
                    if la.layer != lb.layer {
                        continue;
                    }
                    let expanded = la.bounds.union(&lb.bounds);
                    // Approximate broad-phase: check the required clearance radius.
                    let _ = expanded;
                    for sa in &la.shapes {
                        for sb in &lb.shapes {
                            if !bounds_intersect_shape(sa, sb) {
                                continue;
                            }
                            let touch = shapes_touch(sa, sb);
                            let ok =
                                crate::geometry::shape2d::shapes_clearance_ok(sa, sb, required);
                            if touch || !ok {
                                let actual = if touch { 0 } else { shapes_distance_um(sa, sb) };
                                let mut objects =
                                    vec![oa.object_ref.clone(), ob.object_ref.clone()];
                                objects.sort();
                                errors.push(build_diagnostic_at(
                                    "DRC_CLEARANCE",
                                    &objects,
                                    &[um("actual_um", actual), um("required_um", required)],
                                    Some(loc(midpoint(sa, sb), Some(&la.layer))),
                                    format!(
                                        "copper clearance {} below required {}",
                                        actual, required
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn bounds_intersect_shape(_a: &Shape, _b: &Shape) -> bool {
    // Narrow-phase broad phase: shapes always considered candidates (exact
    // distance predicates decide). This keeps correctness at small scale.
    true
}

fn midpoint(a: &Shape, b: &Shape) -> Point {
    let pa = shape_critical_points(a)
        .into_iter()
        .next()
        .unwrap_or(Point::new(0, 0));
    let pb = shape_critical_points(b)
        .into_iter()
        .next()
        .unwrap_or(Point::new(0, 0));
    Point::new((pa.x_um + pb.x_um) / 2, (pa.y_um + pb.y_um) / 2)
}

fn copper_edge(
    model: &BoardModel,
    rules: &EffectiveRules,
    edges: &[(Point, Point)],
    errors: &mut Vec<Diagnostic>,
) {
    for obj in &model.copper {
        for l in obj_layers(obj) {
            for shape in &l.shapes {
                let inside = shape_critical_points(shape)
                    .iter()
                    .all(|p| point_inside_board(*p, &model.outline_rings, &model.cutout_rings));
                if !inside {
                    errors.push(build_diagnostic_at(
                        "DRC_COPPER_OUTSIDE_BOARD",
                        std::slice::from_ref(&obj.object_ref),
                        &[],
                        Some(loc(
                            shape_critical_points(shape)
                                .into_iter()
                                .next()
                                .unwrap_or(Point::new(0, 0)),
                            Some(&l.layer),
                        )),
                        format!("copper `{}` leaves the board", obj.object_ref),
                    ));
                } else {
                    let dist = shape_edge_distance_um(shape, edges);
                    if dist < rules.min_edge_clearance_um {
                        errors.push(build_diagnostic_at(
                            "DRC_EDGE_CLEARANCE",
                            std::slice::from_ref(&obj.object_ref),
                            &[
                                um("actual_um", dist),
                                um("required_um", rules.min_edge_clearance_um),
                            ],
                            Some(loc(
                                shape_critical_points(shape)
                                    .into_iter()
                                    .next()
                                    .unwrap_or(Point::new(0, 0)),
                                Some(&l.layer),
                            )),
                            format!("copper `{}` too close to board edge", obj.object_ref),
                        ));
                    }
                }
            }
        }
    }
}

fn via_rules(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    for via in &model.vias {
        let req_d = rules.required_via_diameter(Some(&via.net_id));
        if via.diameter_um < req_d {
            errors.push(build_diagnostic_at(
                "DRC_VIA_DIAMETER",
                std::slice::from_ref(&via.id),
                &[um("actual_um", via.diameter_um), um("required_um", req_d)],
                Some(loc(via.position, via.span.first().map(String::as_str))),
                format!("via `{}` diameter below minimum", via.id),
            ));
        }
        let req_drill = rules.required_via_drill(Some(&via.net_id));
        if via.drill_um < req_drill {
            errors.push(build_diagnostic_at(
                "DRC_VIA_DRILL",
                std::slice::from_ref(&via.id),
                &[um("actual_um", via.drill_um), um("required_um", req_drill)],
                Some(loc(via.position, via.span.first().map(String::as_str))),
                format!("via `{}` drill below minimum", via.id),
            ));
        }
        let ring = (via.diameter_um - via.drill_um) / 2;
        if ring < rules.min_annular_ring_um {
            errors.push(build_diagnostic_at(
                "DRC_VIA_ANNULAR_RING",
                std::slice::from_ref(&via.id),
                &[
                    um("actual_um", ring),
                    um("required_um", rules.min_annular_ring_um),
                ],
                Some(loc(via.position, via.span.first().map(String::as_str))),
                format!("via `{}` annular ring below minimum", via.id),
            ));
        }
    }
}

fn drill_rules(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    for drill in &model.drills {
        // Determine pad kind (pth/npth) via the owning pad.
        let pad_kind = model
            .pads
            .iter()
            .find(|p| p.object_ref == drill.object_ref)
            .map(|p| p.kind.as_str());

        match drill.slot {
            Some((_len, wid, _rot)) => {
                if wid < rules.min_slot_width_um {
                    errors.push(build_diagnostic_at(
                        "DRC_SLOT_WIDTH",
                        std::slice::from_ref(&drill.object_ref),
                        &[
                            um("actual_um", wid),
                            um("required_um", rules.min_slot_width_um),
                        ],
                        Some(loc(drill.center, None)),
                        format!("slot `{}` width below minimum", drill.object_ref),
                    ));
                }
            }
            None => {
                if let Some(d) = drill.diameter_um {
                    let (code, req) = match pad_kind {
                        Some("pth") => ("DRC_PTH_DRILL", rules.min_pth_drill_um),
                        Some("npth") => ("DRC_NPTH_DRILL", rules.min_npth_drill_um),
                        // Via drills are checked under via rules; a round drill
                        // with no pad is a via.
                        _ => ("DRC_VIA_DRILL", rules.min_via_drill_um),
                    };
                    if d < req {
                        errors.push(build_diagnostic_at(
                            code,
                            std::slice::from_ref(&drill.object_ref),
                            &[um("actual_um", d), um("required_um", req)],
                            Some(loc(drill.center, None)),
                            format!("drill `{}` below minimum", drill.object_ref),
                        ));
                    }
                }
            }
        }
    }
}

fn hole_rules(
    model: &BoardModel,
    rules: &EffectiveRules,
    edges: &[(Point, Point)],
    errors: &mut Vec<Diagnostic>,
) {
    // Hole-to-hole.
    for i in 0..model.drills.len() {
        for j in (i + 1)..model.drills.len() {
            let a = &model.drills[i];
            let b = &model.drills[j];
            if !bounds_intersect(&a.bounds, &b.bounds) {
                continue;
            }
            let d = crate::geometry::engine::dist_sq(a.center, b.center);
            let dist_um = (crate::geometry::engine::isqrt_i128(d) / 2) as i64;
            let rad = a.diameter_um.map(|x| x / 2).unwrap_or(0)
                + b.diameter_um.map(|x| x / 2).unwrap_or(0);
            let gap = (dist_um - rad).max(0);
            if dist_um - rad < rules.min_hole_to_hole_um {
                errors.push(build_diagnostic_at(
                    "DRC_HOLE_TO_HOLE",
                    &[a.object_ref.clone(), b.object_ref.clone()],
                    &[
                        um("actual_um", gap),
                        um("required_um", rules.min_hole_to_hole_um),
                    ],
                    Some(loc(a.center, None)),
                    format!("holes too close: `{}` and `{}`", a.object_ref, b.object_ref),
                ));
            }
        }
    }

    // Copper-to-hole.
    for drill in &model.drills {
        for obj in &model.copper {
            // Exclude the hole's owning object.
            if obj.object_ref == drill.object_ref {
                continue;
            }
            for l in obj_layers(obj) {
                for shape in &l.shapes {
                    let hole_shape = drill_shape(drill);
                    if !shapes_touch(shape, &hole_shape) {
                        let d = shapes_distance_um(shape, &hole_shape);
                        if d < rules.min_copper_to_hole_um {
                            errors.push(build_diagnostic_at(
                                "DRC_COPPER_TO_HOLE",
                                &[obj.object_ref.clone(), drill.object_ref.clone()],
                                &[
                                    um("actual_um", d),
                                    um("required_um", rules.min_copper_to_hole_um),
                                ],
                                Some(loc(drill.center, Some(&l.layer))),
                                format!(
                                    "copper `{}` too close to hole `{}`",
                                    obj.object_ref, drill.object_ref
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }

    // Hole-to-edge and hole-outside-board.
    for drill in &model.drills {
        let inside = point_inside_board(drill.center, &model.outline_rings, &model.cutout_rings);
        if !inside {
            errors.push(build_diagnostic_at(
                "DRC_HOLE_OUTSIDE_BOARD",
                std::slice::from_ref(&drill.object_ref),
                &[],
                Some(loc(drill.center, None)),
                format!("hole `{}` leaves the board", drill.object_ref),
            ));
        } else {
            let mut best = i64::MAX;
            for (a, b) in edges {
                let f = crate::geometry::engine::point_segment_dist_sq(drill.center, *a, *b);
                best = best.min(f.floor_sqrt() / 2);
            }
            let rad = drill.diameter_um.map(|x| x / 2).unwrap_or(0);
            let gap = (best - rad).max(0);
            if best - rad < rules.min_hole_to_edge_um {
                errors.push(build_diagnostic_at(
                    "DRC_HOLE_TO_EDGE",
                    std::slice::from_ref(&drill.object_ref),
                    &[
                        um("actual_um", gap),
                        um("required_um", rules.min_hole_to_edge_um),
                    ],
                    Some(loc(drill.center, None)),
                    format!("hole `{}` too close to edge", drill.object_ref),
                ));
            }
        }
    }
}

fn drill_shape(drill: &crate::analysis::model::DrillInfo) -> Shape {
    match (drill.diameter_um, drill.slot) {
        (Some(d), None) => Shape::disk(drill.center, d),
        (None, Some((len, wid, rot))) => {
            let a = crate::transform::rotate(rot, -(len - wid), 0);
            let b = crate::transform::rotate(rot, len - wid, 0);
            Shape::capsule(
                Point::new(drill.center.x_um + a.x_um, drill.center.y_um + a.y_um),
                Point::new(drill.center.x_um + b.x_um, drill.center.y_um + b.y_um),
                wid,
            )
        }
        _ => Shape::disk(drill.center, 0),
    }
}

fn mask_rules(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    // Mask expansion: compare each mask opening to its pad's copper aperture.
    for opening in &model.mask_openings {
        let copper_layer = match opening.layer.as_str() {
            "F.Mask" => "F.Cu",
            "B.Mask" => "B.Cu",
            _ => continue,
        };
        let Some(pad_obj) = model
            .copper
            .iter()
            .find(|o| o.kind == CopperKind::Pad && o.object_ref == opening.object_ref)
        else {
            continue;
        };
        let Some(copper_layer_obj) = pad_obj.layers.iter().find(|l| l.layer == copper_layer) else {
            continue;
        };
        let Some(copper_shape) = copper_layer_obj.shapes.first() else {
            continue;
        };
        let expansion = disk_expansion(copper_shape, &opening.shape);
        if let Some(exp) = expansion
            && exp < rules.min_mask_expansion_um
        {
            errors.push(build_diagnostic_at(
                "DRC_MASK_EXPANSION",
                std::slice::from_ref(&opening.object_ref),
                &[
                    um("actual_um", exp),
                    um("required_um", rules.min_mask_expansion_um),
                ],
                Some(loc(
                    shape_critical_points(&opening.shape)
                        .into_iter()
                        .next()
                        .unwrap_or(Point::new(0, 0)),
                    Some(&opening.layer),
                )),
                format!(
                    "mask opening for `{}` expands less than minimum",
                    opening.object_ref
                ),
            ));
        }
    }

    // Mask sliver: distinct openings on the same layer with a positive gap.
    for i in 0..model.mask_openings.len() {
        for j in (i + 1)..model.mask_openings.len() {
            let a = &model.mask_openings[i];
            let b = &model.mask_openings[j];
            if a.layer != b.layer {
                continue;
            }
            let d = shapes_distance_um(&a.shape, &b.shape);
            if d > 0 && d < rules.min_mask_sliver_um {
                errors.push(build_diagnostic_at(
                    "DRC_MASK_SLIVER",
                    &[a.object_ref.clone(), b.object_ref.clone()],
                    &[
                        um("actual_um", d),
                        um("required_um", rules.min_mask_sliver_um),
                    ],
                    Some(loc(midpoint(&a.shape, &b.shape), Some(&a.layer))),
                    format!("mask sliver below minimum on `{}`", a.layer),
                ));
            }
        }
    }
}

fn disk_expansion(copper: &Shape, mask: &Shape) -> Option<i64> {
    match (&copper.body, &mask.body) {
        (crate::geometry::shape2d::Body::Point(_), crate::geometry::shape2d::Body::Point(_)) => {
            let cd = copper.radius;
            let md = mask.radius;
            Some((md - cd) / 2)
        }
        _ => None,
    }
}

fn silk_rules(model: &BoardModel, rules: &EffectiveRules, errors: &mut Vec<Diagnostic>) {
    for silk in &model.silk_graphics {
        if let Some(w) = silk.width_um
            && w < rules.min_silk_width_um
        {
            errors.push(build_diagnostic_at(
                "DRC_SILK_WIDTH",
                std::slice::from_ref(&silk.object_ref),
                &[
                    um("actual_um", w),
                    um("required_um", rules.min_silk_width_um),
                ],
                Some(loc(
                    shape_critical_points(&silk.shape)
                        .into_iter()
                        .next()
                        .unwrap_or(Point::new(0, 0)),
                    Some(&silk.layer),
                )),
                format!("silk stroke `{}` below minimum width", silk.object_ref),
            ));
        }

        // Silk-to-mask: distance to mask openings on the same side.
        let side_mask = match silk.layer.as_str() {
            "F.SilkS" => "F.Mask",
            "B.SilkS" => "B.Mask",
            _ => continue,
        };
        for opening in &model.mask_openings {
            if opening.layer != side_mask {
                continue;
            }
            let d = shapes_distance_um(&silk.shape, &opening.shape);
            if d < rules.min_silk_to_mask_um {
                errors.push(build_diagnostic_at(
                    "DRC_SILK_TO_MASK",
                    &[silk.object_ref.clone(), opening.object_ref.clone()],
                    &[
                        um("actual_um", d),
                        um("required_um", rules.min_silk_to_mask_um),
                    ],
                    Some(loc(
                        midpoint(&silk.shape, &opening.shape),
                        Some(&silk.layer),
                    )),
                    format!("silk `{}` too close to mask opening", silk.object_ref),
                ));
            }
        }
    }
}

/// Convenience: a helper for tests.
pub fn measurement(name: &str, value: i64) -> Measurement {
    um(name, value)
}

#[allow(dead_code)]
fn _d2(x: i64, y: i64) -> Point {
    d2(x, y)
}
