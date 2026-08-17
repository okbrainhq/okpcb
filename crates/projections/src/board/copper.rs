//! Board copper SVG rendering: traces, via annuli, regions, and zone intents.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use okpcb_contracts::wire::{ArcDirection, LineOrArcSegment, ProjectSnapshot, Trace};
use okpcb_core::units::Point;

use crate::board::style;
use crate::xml::escape;

fn svg_y(y: i64) -> i64 {
    -y
}

fn pt_svg(p: Point) -> (i64, i64) {
    (p.x_um, svg_y(p.y_um))
}

/// Build the trace path `d` attribute (line/arc primitives with round caps).
fn trace_path_d(trace: &Trace) -> String {
    let mut d = String::new();
    let (sx, sy) = pt_svg(Point::new(trace.start.x_um, trace.start.y_um));
    write!(d, "M {sx} {sy}").expect("write");

    let mut current = Point::new(trace.start.x_um, trace.start.y_um);
    for seg in &trace.path {
        match seg {
            LineOrArcSegment::Line { to } => {
                let (tx, ty) = pt_svg(Point::new(to.x_um, to.y_um));
                write!(d, " L {tx} {ty}").expect("write");
                current = Point::new(to.x_um, to.y_um);
            }
            LineOrArcSegment::Arc {
                to,
                center,
                direction,
            } => {
                let (tx, ty) = pt_svg(Point::new(to.x_um, to.y_um));
                let r = (((current.x_um - center.x_um) as f64).powi(2)
                    + ((current.y_um - center.y_um) as f64).powi(2))
                .sqrt()
                .round() as i64;
                let sweep = match direction {
                    ArcDirection::Ccw => "1",
                    ArcDirection::Cw => "0",
                };
                // Large-arc flag: sweep > 180 degrees.
                let sx = current.x_um - center.x_um;
                let sy = current.y_um - center.y_um;
                let ex = to.x_um - center.x_um;
                let ey = to.y_um - center.y_um;
                let cross = (sx as i128) * (ey as i128) - (sy as i128) * (ex as i128);
                let large_arc = match direction {
                    ArcDirection::Ccw => (cross < 0) as u8,
                    ArcDirection::Cw => (cross > 0) as u8,
                };
                write!(d, " A {r} {r} 0 {large_arc} {sweep} {tx} {ty}").expect("write");
                current = Point::new(to.x_um, to.y_um);
            }
        }
    }
    d
}

/// Build the copper elements per layer.
pub fn copper_elements(snapshot: &ProjectSnapshot) -> BTreeMap<String, Vec<String>> {
    let mut layers: BTreeMap<String, Vec<String>> = BTreeMap::new();

    // Regions (sorted by id).
    let mut regions: Vec<_> = snapshot.board.copper.regions.iter().collect();
    regions.sort_by(|a, b| a.id.cmp(&b.id));
    for region in regions {
        let mut d = String::new();
        for ring in &region.rings {
            for (i, p) in ring.iter().enumerate() {
                let (x, y) = pt_svg(Point::new(p.x_um, p.y_um));
                if i == 0 {
                    write!(d, "M {x} {y}").expect("write");
                } else {
                    write!(d, " L {x} {y}").expect("write");
                }
            }
            d.push_str(" Z");
        }
        let token = okpcb_contracts::wire::dom_token(&region.id);
        let mut el = String::new();
        write!(
            el,
            "      <path id=\"region--{token}\" d=\"{d}\" fill=\"{}\" fill-rule=\"evenodd\" opacity=\"{}\"",
            style::copper_style(&region.layer).0,
            style::copper_style(&region.layer).1
        )
        .expect("write");
        el.push_str(&format!(" data-region-id=\"{}\"", escape(&region.id)));
        el.push_str("/>\n");
        layers.entry(region.layer.clone()).or_default().push(el);
    }

    // Traces (sorted by id).
    let mut traces: Vec<_> = snapshot.board.copper.traces.iter().collect();
    traces.sort_by(|a, b| a.id.cmp(&b.id));
    for trace in traces {
        let d = trace_path_d(trace);
        let token = okpcb_contracts::wire::dom_token(&trace.id);
        let mut el = String::new();
        write!(
            el,
            "      <path id=\"trace--{token}\" d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\" opacity=\"{}\"",
            style::copper_style(&trace.layer).0,
            trace.width_um,
            style::copper_style(&trace.layer).1
        )
        .expect("write");
        el.push_str(&format!(" data-trace-id=\"{}\"", escape(&trace.id)));
        el.push_str("/>\n");
        layers.entry(trace.layer.clone()).or_default().push(el);
    }

    // Via annuli (on every span layer).
    let mut vias: Vec<_> = snapshot.board.copper.vias.iter().collect();
    vias.sort_by(|a, b| a.id.cmp(&b.id));
    for via in vias {
        let r = (via.diameter_um + 1) / 2;
        let (cx, cy) = pt_svg(Point::new(via.position.x_um, via.position.y_um));
        for layer in &via.span {
            let token = okpcb_contracts::wire::dom_token(&via.id);
            let layer_token = okpcb_contracts::wire::dom_token(layer);
            let mut el = String::new();
            write!(
                el,
                "      <circle id=\"via--{token}--{layer_token}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{}\" opacity=\"{}\"",
                style::copper_style(layer).0,
                style::copper_style(layer).1
            )
            .expect("write");
            el.push_str(&format!(" data-via-id=\"{}\"", escape(&via.id)));
            el.push_str("/>\n");
            layers.entry(layer.clone()).or_default().push(el);
        }
    }

    // Zone intent overlays (dashed, non-conductive).
    let mut zones: Vec<_> = snapshot.board.copper.zone_intents.iter().collect();
    zones.sort_by(|a, b| a.id.cmp(&b.id));
    for zone in zones {
        let mut d = String::new();
        for ring in &zone.boundary.rings {
            for (i, p) in ring.iter().enumerate() {
                let (x, y) = pt_svg(Point::new(p.x_um, p.y_um));
                if i == 0 {
                    write!(d, "M {x} {y}").expect("write");
                } else {
                    write!(d, " L {x} {y}").expect("write");
                }
            }
            d.push_str(" Z");
        }
        let token = okpcb_contracts::wire::dom_token(&zone.id);
        let mut el = String::new();
        write!(
            el,
            "      <path id=\"zone--{token}\" d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"200\" stroke-dasharray=\"400 200\"",
            style::ZONE_INTENT_COLOR
        )
        .expect("write");
        el.push_str(&format!(
            " data-zone-id=\"{}\" data-conductive=\"false\"",
            escape(&zone.id)
        ));
        el.push_str("/>\n");
        layers.entry(zone.layer.clone()).or_default().push(el);
    }

    layers
}
