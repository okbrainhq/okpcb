//! Deterministic wiring SVG rendering (plan §7).
//!
//! Pure function of the snapshot and exact asset catalog: no I/O, no clock, no
//! randomness. Emits UTF-8 SVG with LF line endings and exactly one trailing
//! newline.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_contracts::wire::common::dom_token;
use okpcb_core::assets::catalog::AssetCatalog;

use crate::wiring::layout::{
    BOTTOM_PADDING, LEFT_MARGIN, MIN_HEIGHT, MIN_WIDTH, PIN_ROW_H, RIGHT_PADDING, TOP_MARGIN,
    UNIT_GAP_Y, UNIT_HEADER_H, UNIT_WIDTH, pin_x, pin_y, rail_x, unit_height,
};
use crate::wiring::model::{NetEndpoint, build_model};
use crate::wiring::xml::escape;

/// A wiring-render failure. Rendering is deterministic and effectively
/// infallible; this type exists for the projected `Result` contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WiringRenderError {
    Message(String),
}

impl std::fmt::Display for WiringRenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WiringRenderError::Message(m) => write!(f, "wiring render failed: {m}"),
        }
    }
}

const CSS: &str = "\
.part { stroke:#000; stroke-width:1; fill:none; }
.unit-body { stroke:#000; stroke-width:1.5; fill:#ffffff; }
.unit-header { stroke:#000; stroke-width:1; }
.pin { stroke:#000; stroke-width:1; fill:#ffffff; }
.net-rail { stroke:#555; stroke-width:2; fill:none; }
.wire { stroke:#000; stroke-width:1.5; fill:none; }
.junction { stroke:#000; fill:#000; }
.nc-marker { stroke:#0055cc; stroke-width:1.5; fill:none; }
.open-marker { stroke:#cc0000; stroke-width:1.5; fill:none; }
.part-label { font:600 14px sans-serif; fill:#000; }
.part-value { font:12px sans-serif; fill:#333; }
.pin-label { font:10px sans-serif; fill:#000; }
.net-label { font:11px sans-serif; fill:#555; }";

fn push_attr(out: &mut String, name: &str, value: &str) {
    write!(out, " {name}=\"{}\"", escape(value)).expect("write");
}

/// Render the wiring projection as UTF-8 SVG bytes.
pub fn render_wiring_svg(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<Vec<u8>, WiringRenderError> {
    let model = build_model(snapshot, assets);

    // --- Layout -----------------------------------------------------------
    let mut pin_ys: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut first_unit_y: BTreeMap<String, i64> = BTreeMap::new();
    let mut units: Vec<(&str, &str, i64, usize)> = Vec::new(); // (part_id, unit_id, y, pin_count)
    let mut y = TOP_MARGIN;
    let mut last_bottom: Option<i64> = None;

    for part in &model.parts {
        first_unit_y.insert(part.id.clone(), y);
        for unit in &part.units {
            let h = unit_height(unit.pins.len());
            for (i, pin) in unit.pins.iter().enumerate() {
                pin_ys.insert((part.id.clone(), pin.number.clone()), pin_y(y, i));
            }
            units.push((part.id.as_str(), unit.id.as_str(), y, unit.pins.len()));
            last_bottom = Some(y + h);
            y += h + UNIT_GAP_Y;
        }
    }

    let height = match last_bottom {
        Some(bottom) => (bottom + BOTTOM_PADDING).max(MIN_HEIGHT),
        None => MIN_HEIGHT,
    };
    let width = if model.nets.is_empty() {
        MIN_WIDTH
    } else {
        (rail_x(model.nets.len() - 1) + RIGHT_PADDING).max(MIN_WIDTH)
    };

    // Rail top/bottom per net.
    let mut rail_ys: Vec<(i64, i64)> = Vec::new();
    for net in &model.nets {
        let ys: Vec<i64> = net
            .endpoints
            .iter()
            .filter_map(|e| {
                pin_ys
                    .get(&(e.part_id.clone(), e.pin_number.clone()))
                    .copied()
            })
            .collect();
        let (top, bottom) = match (ys.iter().min(), ys.iter().max()) {
            (Some(min), Some(max)) => (min - 6, max + 6),
            _ => (0, 0),
        };
        rail_ys.push((top, bottom));
    }

    // Undeclared open pins: netted or no-connected set.
    let netted: BTreeMap<(String, String), bool> = model
        .nets
        .iter()
        .flat_map(|n| n.endpoints.iter())
        .map(|e| ((e.part_id.clone(), e.pin_number.clone()), true))
        .collect();
    let no_connected: BTreeMap<(String, String), bool> = model
        .no_connects
        .iter()
        .map(|n| ((n.part_id.clone(), n.pin_number.clone()), true))
        .collect();

    let mut opens: Vec<NetEndpoint> = Vec::new();
    for part in &model.parts {
        for unit in &part.units {
            for pin in &unit.pins {
                let key = (part.id.clone(), pin.number.clone());
                if !netted.contains_key(&key) && !no_connected.contains_key(&key) {
                    opens.push(NetEndpoint {
                        part_id: part.id.clone(),
                        pin_number: pin.number.clone(),
                    });
                }
            }
        }
    }

    // --- Emit document ----------------------------------------------------
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\"");
    write!(out, " viewBox=\"0 0 {width} {height}\"").expect("write");
    write!(out, " width=\"{width}\"").expect("write");
    write!(out, " height=\"{height}\"").expect("write");
    out.push_str(" role=\"img\"");
    out.push_str(" aria-labelledby=\"wiring-title wiring-desc\"");
    push_attr(&mut out, "data-project-id", &snapshot.id);
    writeln!(out, " data-revision=\"{}\">", snapshot.revision).expect("write");

    out.push_str("  <title id=\"wiring-title\">Wiring projection</title>\n");
    writeln!(
        out,
        "  <desc id=\"wiring-desc\">Wiring projection for project {} at revision {}</desc>",
        escape(&snapshot.id),
        snapshot.revision
    )
    .expect("write");

    out.push_str("  <style>");
    out.push_str(CSS);
    out.push_str("</style>\n");

    // layer-background
    out.push_str("  <g id=\"layer-background\">\n");
    writeln!(
        out,
        "    <rect width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>"
    )
    .expect("write");
    out.push_str("  </g>\n");

    // layer-net-rails
    out.push_str("  <g id=\"layer-net-rails\">\n");
    for (i, net) in model.nets.iter().enumerate() {
        let (top, bottom) = rail_ys[i];
        let net_token = dom_token(&net.id);
        write!(
            out,
            "    <line id=\"net--{net_token}\" class=\"net-rail\" x1=\"{}\" y1=\"{top}\" x2=\"{}\" y2=\"{bottom}\"",
            rail_x(i),
            rail_x(i)
        )
        .expect("write");
        push_attr(&mut out, "data-net-id", &net.id);
        push_attr(&mut out, "data-net-name", &net.name);
        out.push_str("/>\n");
    }
    out.push_str("  </g>\n");

    // layer-wires
    out.push_str("  <g id=\"layer-wires\">\n");
    for (i, net) in model.nets.iter().enumerate() {
        let net_token = dom_token(&net.id);
        let rx = rail_x(i);
        for endpoint in &net.endpoints {
            let Some(&py) = pin_ys.get(&(endpoint.part_id.clone(), endpoint.pin_number.clone()))
            else {
                continue;
            };
            let part_token = dom_token(&endpoint.part_id);
            let pin_token = dom_token(&endpoint.pin_number);
            write!(
                out,
                "    <path id=\"wire--{net_token}--{part_token}--{pin_token}\" class=\"wire\" d=\"M {px} {py} H {rx}\"",
                px = pin_x(),
                py = py,
                rx = rx
            )
            .expect("write");
            push_attr(&mut out, "data-net-id", &net.id);
            push_attr(&mut out, "data-part-id", &endpoint.part_id);
            push_attr(&mut out, "data-pin-number", &endpoint.pin_number);
            out.push_str("/>\n");

            write!(
                out,
                "    <circle class=\"junction\" cx=\"{rx}\" cy=\"{py}\" r=\"3\""
            )
            .expect("write");
            push_attr(&mut out, "data-net-id", &net.id);
            out.push_str("/>\n");
        }
    }
    out.push_str("  </g>\n");

    // layer-symbols
    out.push_str("  <g id=\"layer-symbols\">\n");
    for part in &model.parts {
        let part_token = dom_token(&part.id);
        write!(out, "    <g id=\"part--{part_token}\" class=\"part\"").expect("write");
        push_attr(&mut out, "data-part-id", &part.id);
        push_attr(&mut out, "data-reference", &part.reference);
        push_attr(&mut out, "data-value", &part.value);
        out.push_str(">\n");
        for unit in &part.units {
            let unit_token = dom_token(&unit.id);
            let uy = units
                .iter()
                .find(|(pid, uid, _, _)| *pid == part.id && *uid == unit.id)
                .map(|(_, _, y, _)| *y)
                .unwrap_or(0);
            let h = unit_height(unit.pins.len());
            write!(
                out,
                "      <g id=\"unit--{part_token}--{unit_token}\" class=\"unit\""
            )
            .expect("write");
            push_attr(&mut out, "data-unit-id", &unit.id);
            out.push_str(">\n");
            writeln!(
                out,
                "        <rect class=\"unit-body\" x=\"{LEFT_MARGIN}\" y=\"{uy}\" width=\"{UNIT_WIDTH}\" height=\"{h}\"/>"
            )
            .expect("write");
            writeln!(
                out,
                "        <line class=\"unit-header\" x1=\"{LEFT_MARGIN}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                uy + UNIT_HEADER_H,
                pin_x(),
                uy + UNIT_HEADER_H
            )
            .expect("write");
            for (i, pin) in unit.pins.iter().enumerate() {
                let pin_token = dom_token(&pin.number);
                let py = pin_y(uy, i);
                write!(
                    out,
                    "        <circle id=\"pin--{part_token}--{pin_token}\" class=\"pin\" cx=\"{}\" cy=\"{py}\" r=\"3\"",
                    pin_x()
                )
                .expect("write");
                push_attr(&mut out, "data-pin-number", &pin.number);
                push_attr(&mut out, "data-pin-type", &pin.pin_type);
                out.push_str("/>\n");
            }
            out.push_str("      </g>\n");
        }
        out.push_str("    </g>\n");
    }
    out.push_str("  </g>\n");

    // layer-markers
    out.push_str("  <g id=\"layer-markers\">\n");
    for nc in &model.no_connects {
        let Some(&py) = pin_ys.get(&(nc.part_id.clone(), nc.pin_number.clone())) else {
            continue;
        };
        let part_token = dom_token(&nc.part_id);
        let pin_token = dom_token(&nc.pin_number);
        let px = pin_x();
        write!(
            out,
            "    <g id=\"nc--{part_token}--{pin_token}\" class=\"nc-marker\""
        )
        .expect("write");
        push_attr(&mut out, "data-part-id", &nc.part_id);
        push_attr(&mut out, "data-pin-number", &nc.pin_number);
        out.push_str(">\n");
        writeln!(
            out,
            "      <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
            px + 4,
            py - 4,
            px + 12,
            py + 4
        )
        .expect("write");
        writeln!(
            out,
            "      <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
            px + 12,
            py - 4,
            px + 4,
            py + 4
        )
        .expect("write");
        out.push_str("    </g>\n");
    }
    for open in &opens {
        let Some(&py) = pin_ys.get(&(open.part_id.clone(), open.pin_number.clone())) else {
            continue;
        };
        let part_token = dom_token(&open.part_id);
        let pin_token = dom_token(&open.pin_number);
        let px = pin_x();
        write!(
            out,
            "    <g id=\"open--{part_token}--{pin_token}\" class=\"open-marker\""
        )
        .expect("write");
        push_attr(&mut out, "data-part-id", &open.part_id);
        push_attr(&mut out, "data-pin-number", &open.pin_number);
        out.push_str(">\n");
        writeln!(
            out,
            "      <line x1=\"{px}\" y1=\"{py}\" x2=\"{}\" y2=\"{py}\"/>",
            px + 8
        )
        .expect("write");
        writeln!(
            out,
            "      <circle cx=\"{}\" cy=\"{py}\" r=\"3\"/>",
            px + 12
        )
        .expect("write");
        out.push_str("    </g>\n");
    }
    out.push_str("  </g>\n");

    // layer-labels
    out.push_str("  <g id=\"layer-labels\">\n");
    for part in &model.parts {
        let Some(&fy) = first_unit_y.get(&part.id) else {
            continue;
        };
        writeln!(
            out,
            "    <text class=\"part-label\" x=\"{LEFT_MARGIN}\" y=\"{}\">{}</text>",
            fy - 10,
            escape(&part.reference)
        )
        .expect("write");
        writeln!(
            out,
            "    <text class=\"part-value\" x=\"{}\" y=\"{}\">{}</text>",
            LEFT_MARGIN + 120,
            fy - 10,
            escape(&part.value)
        )
        .expect("write");
        for unit in &part.units {
            let uy = units
                .iter()
                .find(|(pid, uid, _, _)| *pid == part.id && *uid == unit.id)
                .map(|(_, _, y, _)| *y)
                .unwrap_or(0);
            for (i, pin) in unit.pins.iter().enumerate() {
                let py = pin_y(uy, i);
                writeln!(
                    out,
                    "    <text class=\"pin-label\" x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text>",
                    pin_x() - 8,
                    py + PIN_ROW_H / 4,
                    escape(&format!("{} {}", pin.number, pin.name))
                )
                .expect("write");
            }
        }
    }
    for (i, net) in model.nets.iter().enumerate() {
        let (top, _) = rail_ys[i];
        writeln!(
            out,
            "    <text class=\"net-label\" x=\"{}\" y=\"{}\">{}</text>",
            rail_x(i),
            top - 6,
            escape(&net.name)
        )
        .expect("write");
    }
    out.push_str("  </g>\n");

    out.push_str("</svg>\n");

    Ok(out.into_bytes())
}
