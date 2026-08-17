//! Deterministic board SVG rendering (plan §9).
//!
//! Pure function of the snapshot and exact asset catalog. UTF-8, LF-only,
//! exactly one trailing newline, fixed attribute order, and complete XML
//! escaping. SVG Y is down, so `svg_y = -world_y`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_contracts::wire::common::dom_token;
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::board::outline::flatten_contour;
use okpcb_core::footprint::resolved::{
    ResolvedAperture, ResolvedDrill, ResolvedDrillKind, ResolvedFootprint, ResolvedGraphic,
};
use okpcb_core::geometry::ResolvedShape;
use okpcb_core::transform::ArcDirection;
use okpcb_core::units::Point;

use crate::board::model::{BoardRenderError, build_model};
use crate::board::style;
use crate::xml::escape;

/// Render the board projection as UTF-8 SVG bytes.
pub fn render_board_svg(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<Vec<u8>, BoardRenderError> {
    let model = build_model(snapshot, assets)?;

    let (min_x, min_y, max_x, max_y) = if model.render_bounds.is_empty() {
        (0, 0, style::EMPTY_BOUNDS_UM, style::EMPTY_BOUNDS_UM)
    } else {
        (
            model.render_bounds.min_x,
            model.render_bounds.min_y,
            model.render_bounds.max_x,
            model.render_bounds.max_y,
        )
    };
    let vb_x = min_x - style::MARGIN_UM;
    let vb_y = -(max_y + style::MARGIN_UM);
    let vb_w = max_x - min_x + 2 * style::MARGIN_UM;
    let vb_h = max_y - min_y + 2 * style::MARGIN_UM;

    let mut layers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut drills: Vec<String> = Vec::new();
    for resolved in &model.placements {
        emit_placement(&mut layers, &mut drills, resolved);
    }

    // Copper (traces, vias, regions, zone intents).
    for (layer, elements) in crate::board::copper::copper_elements(snapshot) {
        layers.entry(layer).or_default().extend(elements);
    }

    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\"");
    write!(out, " viewBox=\"{vb_x} {vb_y} {vb_w} {vb_h}\"").expect("write");
    write!(out, " width=\"{vb_w}\"").expect("write");
    write!(out, " height=\"{vb_h}\"").expect("write");
    out.push_str(" role=\"img\"");
    out.push_str(" aria-labelledby=\"board-title board-desc\"");
    push_attr(&mut out, "data-project-id", &snapshot.id);
    out.push_str(" data-linear-unit=\"um\"");
    writeln!(out, " data-revision=\"{}\">", snapshot.revision).expect("write");

    out.push_str("  <title id=\"board-title\">Board projection</title>\n");
    writeln!(
        out,
        "  <desc id=\"board-desc\">Board projection for project {} at revision {}</desc>",
        escape(&snapshot.id),
        snapshot.revision
    )
    .expect("write");
    out.push_str("  <style>");
    out.push_str(style::CSS);
    out.push_str("</style>\n");

    out.push_str("  <g id=\"layer-background\">\n");
    writeln!(
        out,
        "    <rect x=\"{vb_x}\" y=\"{vb_y}\" width=\"{vb_w}\" height=\"{vb_h}\" fill=\"#ffffff\"/>"
    )
    .expect("write");
    out.push_str("  </g>\n");

    out.push_str("  <g id=\"board-substrate\">\n");
    emit_substrate(&mut out, &model);
    out.push_str("  </g>\n");

    for layer in model.stackup.iter().rev() {
        emit_layer_group(&mut out, layer, layers.get(layer));
    }
    for layer in [
        "B.Mask",
        "B.Paste",
        "B.Fab",
        "B.SilkS",
        "F.Mask",
        "F.Paste",
        "F.Fab",
        "F.SilkS",
        "User.Drawings",
        "User.Comments",
        "B.CrtYd",
        "F.CrtYd",
    ] {
        emit_layer_group(&mut out, layer, layers.get(layer));
    }

    out.push_str("  <g id=\"layer-drills\">\n");
    for d in &drills {
        out.push_str(d);
    }
    out.push_str("  </g>\n");

    out.push_str("  <g id=\"layer-outline\">\n");
    for contour in &model.outline.contours {
        let token = dom_token(&contour.id);
        let d = path_d_from_points(&flatten_contour(contour));
        write!(
            out,
            "    <path id=\"outline--{token}\" d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"",
            style::OUTLINE_COLOR,
            style::OUTLINE_WIDTH_UM
        )
        .expect("write");
        push_attr(&mut out, "data-contour-id", &contour.id);
        out.push_str("/>\n");
    }
    out.push_str("  </g>\n");

    out.push_str("</svg>\n");
    Ok(out.into_bytes())
}

fn push_attr(out: &mut String, name: &str, value: &str) {
    write!(out, " {name}=\"{}\"", escape(value)).expect("write");
}

fn svg_y(y: i64) -> i64 {
    -y
}

fn pt_svg(p: Point) -> (i64, i64) {
    (p.x_um, svg_y(p.y_um))
}

/// Format a world rotation (mdeg) as an SVG rotation in degrees (Y-flipped).
fn rotation_deg(mdeg: i64) -> String {
    if mdeg % 1000 == 0 {
        return format!("{}", -(mdeg / 1000));
    }
    let v = -(mdeg as f64) / 1000.0;
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn emit_substrate(out: &mut String, model: &crate::board::model::BoardRenderModel) {
    let mut d = String::new();
    for contour in &model.outline.contours {
        if !d.is_empty() {
            d.push(' ');
        }
        d.push_str(&path_d_from_points(&flatten_contour(contour)));
    }
    if d.is_empty() {
        return;
    }
    writeln!(
        out,
        "    <path d=\"{d}\" fill=\"{}\" fill-rule=\"evenodd\" opacity=\"{}\"/>",
        style::SUBSTRATE_FILL,
        style::SUBSTRATE_OPACITY
    )
    .expect("write");
}

fn emit_layer_group(out: &mut String, layer: &str, elements: Option<&Vec<String>>) {
    let token = dom_token(layer);
    write!(out, "    <g id=\"layer--{token}\"").expect("write");
    push_attr(out, "data-layer", layer);
    out.push_str(">\n");
    if let Some(elements) = elements {
        for e in elements {
            out.push_str(e);
        }
    }
    out.push_str("    </g>\n");
}

fn emit_placement(
    layers: &mut BTreeMap<String, Vec<String>>,
    drills: &mut Vec<String>,
    resolved: &ResolvedFootprint,
) {
    let part_token = dom_token(&resolved.part_id);

    for pad in &resolved.pads {
        let pad_token = dom_token(&pad.number);
        for ap in &pad.copper {
            layers
                .entry(ap.layer.clone())
                .or_default()
                .push(aperture_element(
                    &resolved.part_id,
                    &part_token,
                    &pad.number,
                    &pad_token,
                    ap,
                    "copper",
                    &pad.zone_connect,
                ));
        }
        for ap in &pad.mask {
            layers
                .entry(ap.layer.clone())
                .or_default()
                .push(aperture_element(
                    &resolved.part_id,
                    &part_token,
                    &pad.number,
                    &pad_token,
                    ap,
                    "mask",
                    &pad.zone_connect,
                ));
        }
        for ap in &pad.paste {
            layers
                .entry(ap.layer.clone())
                .or_default()
                .push(aperture_element(
                    &resolved.part_id,
                    &part_token,
                    &pad.number,
                    &pad_token,
                    ap,
                    "paste",
                    &pad.zone_connect,
                ));
        }
        if let Some(drill) = &pad.drill {
            drills.push(drill_element(
                &resolved.part_id,
                &part_token,
                &pad.number,
                &pad_token,
                drill,
            ));
        }
    }

    for graphic in &resolved.graphics {
        layers
            .entry(graphic.layer().to_string())
            .or_default()
            .push(graphic_element(&resolved.part_id, &part_token, graphic));
    }

    if let Some(courtyard) = &resolved.courtyard {
        let token = dom_token(&courtyard.layer);
        let d = path_d_from_rings(&courtyard.rings);
        let mut el = String::new();
        write!(
            el,
            "      <path id=\"courtyard--{part_token}--{token}\" d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-dasharray=\"200 100\"",
            style::COURTYARD_COLOR,
            style::COURTYARD_WIDTH_UM
        )
        .expect("write");
        push_attr(&mut el, "data-part-id", &resolved.part_id);
        el.push_str("/>\n");
        layers.entry(courtyard.layer.clone()).or_default().push(el);
    }
}

/// Emit one copper/mask/paste aperture element.
fn aperture_element(
    part_id: &str,
    part_token: &str,
    pad_number: &str,
    pad_token: &str,
    ap: &ResolvedAperture,
    kind: &str,
    zone_connect: &str,
) -> String {
    let layer_token = dom_token(&ap.layer);
    let id = format!("pad--{part_token}--{pad_token}--{kind}--{layer_token}");
    let (fill, opacity) = match kind {
        "mask" => (style::MASK_FILL, style::MASK_OPACITY),
        "paste" => (style::PASTE_FILL, style::PASTE_OPACITY),
        _ => style::copper_style(&ap.layer),
    };
    let mut el = String::new();
    shape_element(&mut el, &id, &ap.shape, Some((fill, opacity)));
    push_attr(&mut el, "data-part-id", part_id);
    push_attr(&mut el, "data-pad-number", pad_number);
    if zone_connect != "inherit" {
        push_attr(&mut el, "data-zone-connect", zone_connect);
    }
    el.push_str("/>\n");
    el
}

/// Emit the geometry for a resolved shape into `el` (opening tag only).
fn shape_element(
    el: &mut String,
    id: &str,
    shape: &ResolvedShape,
    fill: Option<(&'static str, &'static str)>,
) {
    match shape {
        ResolvedShape::Circle {
            center,
            diameter_um,
        } => {
            let (cx, cy) = pt_svg(*center);
            let r = (diameter_um + 1) / 2;
            write!(
                el,
                "      <circle id=\"{id}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\""
            )
            .expect("write");
        }
        ResolvedShape::Rect {
            center,
            size,
            rotation_mdeg,
        } => rect_geom(el, id, *center, size.w_um, size.h_um, None, *rotation_mdeg),
        ResolvedShape::RoundRect {
            center,
            size,
            radius_um,
            rotation_mdeg,
        } => rect_geom(
            el,
            id,
            *center,
            size.w_um,
            size.h_um,
            Some(*radius_um),
            *rotation_mdeg,
        ),
        ResolvedShape::Oval {
            center,
            size,
            rotation_mdeg,
        } => rect_geom(
            el,
            id,
            *center,
            size.w_um,
            size.h_um,
            Some(size.w_um.min(size.h_um) / 2),
            *rotation_mdeg,
        ),
        ResolvedShape::Polygon { rings } => {
            let d = path_d_from_rings(rings);
            write!(el, "      <path id=\"{id}\" d=\"{d}\"").expect("write");
        }
    }
    if let Some((fill, opacity)) = fill {
        write!(
            el,
            " fill=\"{fill}\" fill-rule=\"evenodd\" opacity=\"{opacity}\""
        )
        .expect("write");
    }
}

/// Emit a (possibly rounded) rectangle centered at `center` with the given
/// rotation, using a translate+rotate transform.
fn rect_geom(
    el: &mut String,
    id: &str,
    center: Point,
    w: i64,
    h: i64,
    radius: Option<i64>,
    rotation: i64,
) {
    let (cx, cy) = pt_svg(center);
    let x = -w / 2;
    let y = -h / 2;
    let deg = rotation_deg(rotation);
    let rx = match radius {
        Some(r) => format!(" rx=\"{r}\" ry=\"{r}\""),
        None => String::new(),
    };
    write!(
        el,
        "      <rect id=\"{id}\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"{rx} transform=\"translate({cx} {cy}) rotate({deg})\""
    )
    .expect("write");
}

fn drill_element(
    part_id: &str,
    part_token: &str,
    pad_number: &str,
    pad_token: &str,
    drill: &ResolvedDrill,
) -> String {
    let id = format!("drill--{part_token}--{pad_token}");
    let mut el = String::new();
    match &drill.kind {
        ResolvedDrillKind::Round {
            center,
            diameter_um,
        } => {
            let (cx, cy) = pt_svg(*center);
            let r = (diameter_um + 1) / 2;
            write!(
                el,
                "      <circle id=\"{id}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"",
                style::DRILL_FILL,
                style::DRILL_OUTLINE_COLOR,
                style::DRILL_OUTLINE_UM
            )
            .expect("write");
        }
        ResolvedDrillKind::Slot {
            center,
            length_um,
            width_um,
            rotation_mdeg,
            ..
        } => {
            let (cx, cy) = pt_svg(*center);
            let deg = rotation_deg(*rotation_mdeg);
            let x = -length_um / 2;
            let y = -width_um / 2;
            let r = width_um / 2;
            write!(
                el,
                "      <rect id=\"{id}\" x=\"{x}\" y=\"{y}\" width=\"{length_um}\" height=\"{width_um}\" rx=\"{r}\" ry=\"{r}\" transform=\"translate({cx} {cy}) rotate({deg})\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"",
                style::DRILL_FILL,
                style::DRILL_OUTLINE_COLOR,
                style::DRILL_OUTLINE_UM
            )
            .expect("write");
        }
    }
    push_attr(&mut el, "data-part-id", part_id);
    push_attr(&mut el, "data-pad-number", pad_number);
    push_attr(
        &mut el,
        "data-plated",
        if drill.plated { "true" } else { "false" },
    );
    el.push_str("/>\n");
    el
}

fn graphic_element(part_id: &str, part_token: &str, g: &ResolvedGraphic) -> String {
    let graphic_token = dom_token(g.id());
    let layer_token = dom_token(g.layer());
    let id = format!("graphic--{part_token}--{graphic_token}--{layer_token}");
    let (color, dash) = graphic_style(g.layer());
    let mut el = String::new();

    match g {
        ResolvedGraphic::Line {
            from, to, width_um, ..
        } => {
            let (x1, y1) = pt_svg(*from);
            let (x2, y2) = pt_svg(*to);
            write!(
                el,
                "      <line id=\"{id}\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"{color}\" stroke-width=\"{width_um}\"{dash}"
            )
            .expect("write");
        }
        ResolvedGraphic::Arc {
            from,
            to,
            center,
            direction,
            width_um,
            ..
        } => {
            let d = arc_path_d(*from, *to, *center, *direction);
            write!(
                el,
                "      <path id=\"{id}\" d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width_um}\"{dash}"
            )
            .expect("write");
        }
        ResolvedGraphic::Polygon {
            rings,
            filled,
            width_um,
            ..
        } => {
            let d = path_d_from_rings(rings);
            if *filled {
                write!(
                    el,
                    "      <path id=\"{id}\" d=\"{d}\" fill=\"{color}\" fill-rule=\"evenodd\""
                )
                .expect("write");
            } else {
                write!(
                    el,
                    "      <path id=\"{id}\" d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\"{dash}",
                    width_um.unwrap_or(0)
                )
                .expect("write");
            }
        }
        ResolvedGraphic::Rect {
            center,
            size,
            rotation_mdeg,
            filled,
            width_um,
            ..
        } => {
            rect_geom(
                &mut el,
                &id,
                *center,
                size.w_um,
                size.h_um,
                None,
                *rotation_mdeg,
            );
            if *filled {
                write!(el, " fill=\"{color}\"").expect("write");
            } else {
                write!(
                    el,
                    " fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\"{dash}",
                    width_um.unwrap_or(0)
                )
                .expect("write");
            }
        }
        ResolvedGraphic::Circle {
            center,
            radius_um,
            filled,
            width_um,
            ..
        } => {
            let (cx, cy) = pt_svg(*center);
            if *filled {
                write!(el, "      <circle id=\"{id}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{radius_um}\" fill=\"{color}\"").expect("write");
            } else {
                write!(
                    el,
                    "      <circle id=\"{id}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{radius_um}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\"{dash}",
                    width_um.unwrap_or(0)
                )
                .expect("write");
            }
        }
        ResolvedGraphic::Text {
            at,
            text,
            font_size,
            stroke_width_um,
            rotation_mdeg,
            mirrored,
            horizontal_justify,
            vertical_justify,
            ..
        } => {
            let (x, y) = pt_svg(*at);
            let scalar_count = text.chars().count();
            let text_length = scalar_count as i64 * font_size.w_um;
            let anchor = match horizontal_justify.as_str() {
                "left" => "start",
                "right" => "end",
                _ => "middle",
            };
            let baseline = match vertical_justify.as_str() {
                "top" => "text-before-edge",
                "bottom" => "text-after-edge",
                _ => "central",
            };
            let deg = rotation_deg(*rotation_mdeg);
            let mirror = if *mirrored { " scale(-1 1)" } else { "" };
            write!(
                el,
                "      <text id=\"{id}\" x=\"{x}\" y=\"{y}\" font-family=\"monospace\" font-size=\"{}\" textLength=\"{text_length}\" lengthAdjust=\"spacingAndGlyphs\" text-anchor=\"{anchor}\" dominant-baseline=\"{baseline}\" fill=\"{color}\" stroke=\"{color}\" stroke-width=\"{stroke_width_um}\" transform=\"rotate({deg} {x} {y}){mirror}\"",
                font_size.h_um
            )
            .expect("write");
            push_attr(&mut el, "data-text", text);
            el.push('>');
            el.push_str(&escape(text));
            el.push_str("</text>\n");
            return el;
        }
    }
    push_attr(&mut el, "data-part-id", part_id);
    push_attr(&mut el, "data-graphic-id", g.id());
    el.push_str("/>\n");
    el
}

fn graphic_style(layer: &str) -> (&'static str, &'static str) {
    match layer {
        "F.SilkS" => (style::SILK_F_FILL, ""),
        "B.SilkS" => (style::SILK_B_FILL, ""),
        "F.Fab" | "B.Fab" => (style::FAB_COLOR, " stroke-dasharray=\"100 100\""),
        "User.Drawings" | "User.Comments" => (style::USER_COLOR, ""),
        _ => (style::SILK_F_FILL, ""),
    }
}

fn path_d_from_rings(rings: &[Vec<Point>]) -> String {
    let mut d = String::new();
    for ring in rings {
        for (i, p) in ring.iter().enumerate() {
            let (sx, sy) = pt_svg(*p);
            if i == 0 {
                write!(d, "M {sx} {sy}").expect("write");
            } else {
                write!(d, " L {sx} {sy}").expect("write");
            }
        }
        d.push_str(" Z");
    }
    d
}

fn path_d_from_points(pts: &[Point]) -> String {
    let mut d = String::new();
    for (i, p) in pts.iter().enumerate() {
        let (sx, sy) = pt_svg(*p);
        if i == 0 {
            write!(d, "M {sx} {sy}").expect("write");
        } else {
            write!(d, " L {sx} {sy}").expect("write");
        }
    }
    d.push_str(" Z");
    d
}

fn arc_path_d(from: Point, to: Point, center: Point, direction: ArcDirection) -> String {
    let (x1, y1) = pt_svg(from);
    let (x2, y2) = pt_svg(to);
    let r = (((from.x_um - center.x_um) as f64).powi(2)
        + ((from.y_um - center.y_um) as f64).powi(2))
    .sqrt()
    .round() as i64;
    let sweep = match direction {
        ArcDirection::CounterClockwise => "1",
        ArcDirection::Clockwise => "0",
    };
    format!("M {x1} {y1} A {r} {r} 0 0 {sweep} {x2} {y2}")
}
