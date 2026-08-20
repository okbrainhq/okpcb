//! Independently authored immutable assets: seven footprint families and six
//! part types, encoded directly in integer micrometres.
//!
//! These mirror the frozen `footprint.schema.json` / `part-type.schema.json`
//! shapes and carry self-consistent `sha256:` digests. They are the exact
//! fixture bytes posted through the public asset endpoints during replay.

use std::collections::BTreeMap;

use okpcb_contracts::asset_digest::compute_asset_digest;
use serde_json::{Value, json};

fn smd_pad(number: &str, at: (i64, i64), w: i64, h: i64) -> Value {
    json!({
        "number": number, "kind": "smd",
        "at": { "x_um": at.0, "y_um": at.1 }, "rotation_mdeg": 0,
        "shape": { "kind": "rect", "size": { "w_um": w, "h_um": h } },
        "copper": { "mode": "surface", "layer": "*.Cu" },
        "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": null, "zone_connect": "inherit", "thermal": null
    })
}

fn roundrect_pad(number: &str, at: (i64, i64), w: i64, h: i64, radius: i64) -> Value {
    json!({
        "number": number, "kind": "smd",
        "at": { "x_um": at.0, "y_um": at.1 }, "rotation_mdeg": 0,
        "shape": { "kind": "roundrect", "size": { "w_um": w, "h_um": h }, "radius_um": radius },
        "copper": { "mode": "surface", "layer": "*.Cu" },
        "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": null, "zone_connect": "inherit", "thermal": null
    })
}

fn pth_pad(number: &str, at: (i64, i64), pad_d: i64, drill_d: i64) -> Value {
    json!({
        "number": number, "kind": "pth",
        "at": { "x_um": at.0, "y_um": at.1 }, "rotation_mdeg": 0,
        "shape": { "kind": "circle", "diameter_um": pad_d },
        "copper": { "mode": "span", "from_layer": "F.Cu", "to_layer": "B.Cu" },
        "mask_layers": ["F.Mask", "B.Mask"], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [],
        "drill": { "kind": "round", "diameter_um": drill_d, "offset": { "x_um": 0, "y_um": 0 } },
        "zone_connect": "solid", "thermal": null
    })
}

fn npth_pad(number: &str, at: (i64, i64), drill_d: i64) -> Value {
    json!({
        "number": number, "kind": "npth",
        "at": { "x_um": at.0, "y_um": at.1 }, "rotation_mdeg": 0,
        "shape": { "kind": "circle", "diameter_um": drill_d },
        "copper": null, "mask_layers": [], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [],
        "drill": { "kind": "round", "diameter_um": drill_d, "offset": { "x_um": 0, "y_um": 0 } },
        "zone_connect": "inherit", "thermal": null
    })
}

fn courtyard(pts: &[(i64, i64)]) -> Value {
    json!({ "rings": [ pts.iter().map(|&(x, y)| json!({"x_um": x, "y_um": y})).collect::<Vec<_>>() ] })
}

fn finish_footprint(id: &str, name: &str, pads: Vec<Value>, cy: Value) -> Value {
    let mut fp = json!({
        "id": id, "version": 1, "digest": "", "name": name,
        "origin": { "x_um": 0, "y_um": 0 }, "pads": pads, "graphics": [], "courtyard": cy
    });
    let digest = compute_asset_digest(&fp).expect("digest");
    fp["digest"] = json!(digest);
    fp
}

/// The seven independently authored footprint families (family-ID order).
pub fn build_footprints() -> Vec<Value> {
    let mut out = Vec::new();
    out.push(finish_footprint(
        "fp-r-0402-1005", "Resistor 0402 (1005 metric)",
        vec![smd_pad("1", (-500, 0), 600, 600), smd_pad("2", (500, 0), 600, 600)],
        courtyard(&[(-1000, -600), (1000, -600), (1000, 600), (-1000, 600)]),
    ));
    out.push(finish_footprint(
        "fp-c-0402-1005", "Capacitor 0402 (1005 metric)",
        vec![smd_pad("1", (-500, 0), 550, 650), smd_pad("2", (500, 0), 550, 650)],
        courtyard(&[(-1000, -600), (1000, -600), (1000, 600), (-1000, 600)]),
    ));
    out.push(finish_footprint(
        "fp-c-1206-3216", "Capacitor 1206 (3216 metric)",
        vec![smd_pad("1", (-1550, 0), 1500, 1800), smd_pad("2", (1550, 0), 1500, 1800)],
        courtyard(&[(-1750, -1200), (1750, -1200), (1750, 1200), (-1750, 1200)]),
    ));
    {
        let mut pads = Vec::new();
        for i in 0..5i64 {
            let y = (2 - i) * 2540;
            pads.push(pth_pad(&(i + 1).to_string(), (0, y), 1800, 1000));
        }
        out.push(finish_footprint(
            "fp-conn-socket-1x05-p254", "1x05 socket header 2.54mm", pads,
            courtyard(&[(-1800, -6800), (1800, -6800), (1800, 6800), (-1800, 6800)]),
        ));
    }
    {
        let mut pads = Vec::new();
        for i in 0..5i64 {
            let y = (2 - i) * 2540;
            pads.push(pth_pad(&(i + 1).to_string(), (0, y), 1800, 1000));
        }
        out.push(finish_footprint(
            "fp-power-conn-1x05-p254", "1x05 power header 2.54mm", pads,
            courtyard(&[(-1800, -6800), (1800, -6800), (1800, 6800), (-1800, 6800)]),
        ));
    }
    {
        // Terminals on the +Y side of the shaft (toward the board interior for the
        // bottom pots, clear of the GND1 header). Support tabs on the +/-X axis.
        let pads = vec![
            pth_pad("1", (-2500, 4000), 1800, 800),
            pth_pad("2", (0, 4000), 1800, 800),
            pth_pad("3", (2500, 4000), 1800, 800),
            npth_pad("MH1", (-5000, 0), 1200),
            npth_pad("MH2", (5000, 0), 1200),
        ];
        out.push(finish_footprint(
            "fp-pot-rv09", "RV09 potentiometer (back mount)", pads,
            courtyard(&[(-6500, -1500), (6500, -1500), (6500, 6500), (-6500, 6500)]),
        ));
    }
    {
        let mut pads = Vec::new();
        let ys = [1905i64, 635, -635, -1905];
        for (k, &y) in ys.iter().enumerate() {
            // Pins 1..4 on the left (top-to-bottom).
            pads.push(roundrect_pad(&(k + 1).to_string(), (-2475, y), 1950, 600, 150));
            // Pins 5..8 on the right (bottom-to-top, standard SOIC-8 order).
            let y2 = ys[ys.len() - 1 - k];
            pads.push(roundrect_pad(&(k + 5).to_string(), (2475, y2), 1950, 600, 150));
        }
        // MCP6002-xSN is a standard SOIC-8 (no exposed pad); no EP pad.
        out.push(finish_footprint(
            "fp-soic8-ep-3p9x4p9-p127", "SOIC-8 3.9x4.9mm 1.27mm pitch", pads,
            courtyard(&[(-4500, -3300), (4500, -3300), (4500, 3300), (-4500, 3300)]),
        ));
    }
    out
}

fn finish_part_type(id: &str, name: &str, pins: Vec<Value>, units: Vec<Value>, variants: Vec<Value>) -> Value {
    let mut pt = json!({
        "id": id, "version": 1, "digest": "", "name": name, "manufacturer": null,
        "pins": pins, "symbol_units": units, "package_variants": variants
    });
    let digest = compute_asset_digest(&pt).expect("digest");
    pt["digest"] = json!(digest);
    pt
}

fn passive_pin(n: &str) -> Value {
    json!({ "number": n, "name": n, "type": "passive" })
}

fn one_to_one_map(pins: &[&str]) -> Vec<Value> {
    pins.iter().map(|p| json!({ "pin_number": p, "pad_numbers": [p] })).collect()
}

fn fp_ref(fp: &Value) -> Value {
    json!({ "id": fp["id"], "version": fp["version"], "digest": fp["digest"] })
}

fn unit(id: &str, pins: &[&str]) -> Value {
    json!({ "id": id, "name": null, "pin_numbers": pins })
}

/// The six part types, each pinning its footprint by exact digest.
pub fn build_part_types(fps: &BTreeMap<String, Value>) -> Vec<Value> {
    let mut out = Vec::new();
    let r0402 = &fps["fp-r-0402-1005"];
    let c0402 = &fps["fp-c-0402-1005"];
    let c1206 = &fps["fp-c-1206-3216"];
    let socket = &fps["fp-conn-socket-1x05-p254"];
    let power = &fps["fp-power-conn-1x05-p254"];
    let rv09 = &fps["fp-pot-rv09"];
    let soic8 = &fps["fp-soic8-ep-3p9x4p9-p127"];

    out.push(finish_part_type(
        "pt-passive-resistor", "Passive resistor",
        vec![passive_pin("1"), passive_pin("2")], vec![unit("R", &["1", "2"])],
        vec![json!({ "id": "r0402", "name": "0402", "footprint": fp_ref(r0402), "pin_pad_map": one_to_one_map(&["1", "2"]) })],
    ));
    out.push(finish_part_type(
        "pt-passive-capacitor", "Passive capacitor",
        vec![passive_pin("1"), passive_pin("2")], vec![unit("C", &["1", "2"])],
        vec![
            json!({ "id": "c0402", "name": "0402", "footprint": fp_ref(c0402), "pin_pad_map": one_to_one_map(&["1", "2"]) }),
            json!({ "id": "c1206", "name": "1206", "footprint": fp_ref(c1206), "pin_pad_map": one_to_one_map(&["1", "2"]) }),
        ],
    ));
    out.push(finish_part_type(
        "pt-connector-1x05", "Signal connector 1x05",
        vec![passive_pin("1"), passive_pin("2"), passive_pin("3"), passive_pin("4"), passive_pin("5")],
        vec![unit("J", &["1", "2", "3", "4", "5"])],
        vec![json!({ "id": "socket", "name": "Socket", "footprint": fp_ref(socket), "pin_pad_map": one_to_one_map(&["1", "2", "3", "4", "5"]) })],
    ));
    // Power header: pin 1 = power_out (single supply-entry driver), pins 2-5 passive.
    out.push(finish_part_type(
        "pt-power-connector-1x05", "Power header 1x05",
        vec![
            json!({ "number": "1", "name": "1", "type": "power_out" }),
            passive_pin("2"), passive_pin("3"), passive_pin("4"), passive_pin("5"),
        ],
        vec![unit("P", &["1", "2", "3", "4", "5"])],
        vec![json!({ "id": "header", "name": "Header", "footprint": fp_ref(power), "pin_pad_map": one_to_one_map(&["1", "2", "3", "4", "5"]) })],
    ));
    out.push(finish_part_type(
        "pt-potentiometer", "RV09 potentiometer",
        vec![passive_pin("1"), passive_pin("2"), passive_pin("3")],
        vec![unit("RV", &["1", "2", "3"])],
        vec![json!({ "id": "rv09", "name": "RV09", "footprint": fp_ref(rv09), "pin_pad_map": one_to_one_map(&["1", "2", "3"]) })],
    ));
    out.push(finish_part_type(
        "pt-mcp6002", "MCP6002 dual op-amp",
        vec![
            json!({ "number": "1", "name": "OUTA", "type": "output" }),
            json!({ "number": "2", "name": "INA-", "type": "input" }),
            json!({ "number": "3", "name": "INA+", "type": "input" }),
            json!({ "number": "4", "name": "V-", "type": "power_in" }),
            json!({ "number": "5", "name": "INB+", "type": "input" }),
            json!({ "number": "6", "name": "INB-", "type": "input" }),
            json!({ "number": "7", "name": "OUTB", "type": "output" }),
            json!({ "number": "8", "name": "V+", "type": "power_in" }),
        ],
        vec![unit("A", &["1", "2", "3"]), unit("B", &["5", "6", "7"]), unit("POWER", &["4", "8"])],
        vec![json!({ "id": "soic8_ep", "name": "SOIC-8 EP", "footprint": fp_ref(soic8), "pin_pad_map": one_to_one_map(&["1", "2", "3", "4", "5", "6", "7", "8"]) })],
    ));
    out
}
