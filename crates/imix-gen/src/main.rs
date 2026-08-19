//! OKPCB Phase 7 dev-time generator.
//!
//! Deterministically authors the independent IMIX de novo design (assets,
//! circuit, placement, routing, planes) using only `okpcb-core`/`okpcb-contracts`,
//! verifies it through the reducer + checks + independent fab-check, and emits the
//! frozen fixtures under `fixtures/imix/`.
//!
//! This tool reads NO golden/KiCad geometry. It is not part of the product kernel
//! and is never invoked by the replay harness.

use std::collections::BTreeMap;

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{
    AssetRef, CandidateCheckRequest, CandidateCopper, CircuitPart, ConductiveRegion, Net,
    NetClass, Operation, OperationEnvelope, PinRef, PointUm, Trace, Via, ZoneIntent,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::checks::compute_checks;
use okpcb_core::empty_project::new;
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_core::reducer::reduce_batch;
use okpcb_core::routing::candidate::check_candidates;
use serde_json::{Value, json};

// ---------------------------------------------------------------------------
// Footprints
// ---------------------------------------------------------------------------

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

fn build_footprints() -> Vec<Value> {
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
            pads.push(json!({
                "number": (k + 1).to_string(), "kind": "smd",
                "at": { "x_um": -2475, "y_um": y }, "rotation_mdeg": 0,
                "shape": { "kind": "roundrect", "size": { "w_um": 1950, "h_um": 600 }, "radius_um": 150 },
                "copper": { "mode": "surface", "layer": "*.Cu" },
                "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [], "drill": null, "zone_connect": "inherit", "thermal": null
            }));
            // Pins 5..8 on the right (bottom-to-top, standard SOIC-8 order).
            let y2 = ys[ys.len() - 1 - k];
            pads.push(json!({
                "number": (k + 5).to_string(), "kind": "smd",
                "at": { "x_um": 2475, "y_um": y2 }, "rotation_mdeg": 0,
                "shape": { "kind": "roundrect", "size": { "w_um": 1950, "h_um": 600 }, "radius_um": 150 },
                "copper": { "mode": "surface", "layer": "*.Cu" },
                "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [], "drill": null, "zone_connect": "inherit", "thermal": null
            }));
        }
        // MCP6002-xSN is a standard SOIC-8 (no exposed pad); no EP pad.
        out.push(finish_footprint(
            "fp-soic8-ep-3p9x4p9-p127", "SOIC-8 3.9x4.9mm 1.27mm pitch", pads,
            courtyard(&[(-4500, -3300), (4500, -3300), (4500, 3300), (-4500, 3300)]),
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// Part types
// ---------------------------------------------------------------------------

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

fn build_part_types(fps: &BTreeMap<String, Value>) -> Vec<Value> {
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

// ---------------------------------------------------------------------------
// Circuit
// ---------------------------------------------------------------------------

struct PartSpec {
    id: &'static str,
    reference: &'static str,
    value: &'static str,
    pt: &'static str,
    variant: &'static str,
}

fn push_part(v: &mut Vec<PartSpec>, id: String, reference: String, value: &'static str, pt: &'static str, variant: &'static str) {
    v.push(PartSpec { id: id.leak(), reference: reference.leak(), value, pt, variant });
}

fn part_specs() -> Vec<PartSpec> {
    let mut v = Vec::new();
    let cap = |v: &mut Vec<PartSpec>, n: i64, val: &'static str| {
        let variant = if n == 16 { "c1206" } else { "c0402" };
        push_part(v, format!("part_c{n}"), format!("C{n}"), val, "pt-passive-capacitor", variant);
    };
    let res = |v: &mut Vec<PartSpec>, n: i64, val: &'static str| {
        push_part(v, format!("part_r{n}"), format!("R{n}"), val, "pt-passive-resistor", "r0402");
    };
    for (num, val) in [
        (1i64, "100pf"), (2, "100pf"), (3, "100pf"), (4, "100pf"), (5, "10uf"),
        (6, "10uf"), (7, "0.1uf"), (8, "10uf"), (9, "10uf"), (10, "0.1uf"),
        (11, "0.1uf"), (12, "0.1uf"), (13, "100pf"), (14, "0.1uf"), (15, "0.1uf"),
        (16, "100uf"), (17, "0.1uf"), (18, "0.1uf"),
    ] {
        cap(&mut v, num, val);
    }
    for (num, val) in [
        (1i64, "1M"), (2, "1M"), (3, "1M"), (4, "1M"), (5, "22k"), (6, "22k"),
        (7, "22k"), (8, "22k"), (9, "22k"), (10, "22k"), (11, "22k"), (12, "22k"),
        (13, "100"), (14, "100"), (15, "100"), (16, "100"), (17, "22k"), (18, "22k"),
        (19, "22k"), (20, "22k"), (21, "100"), (22, "100"), (23, "100"), (24, "100"),
        (25, "22k"), (26, "1k"), (27, "10k"), (28, "10k"), (29, "10"),
    ] {
        res(&mut v, num, val);
    }
    push_part(&mut v, "part_input1".into(), "INPUT1".into(), "Conn_01x05_Socket", "pt-connector-1x05", "socket");
    push_part(&mut v, "part_output1".into(), "OUTPUT1".into(), "Conn_01x05_Socket", "pt-connector-1x05", "socket");
    push_part(&mut v, "part_gnd1".into(), "GND1".into(), "Conn_01x05_Pin", "pt-power-connector-1x05", "header");
    push_part(&mut v, "part_v_supply1".into(), "V_SUPPLY1".into(), "Conn_01x05_Pin", "pt-power-connector-1x05", "header");
    for (n, reference) in [("rv1", "RV1"), ("rv2", "RV2"), ("rv3", "RV3"), ("rv4", "RV4")] {
        push_part(&mut v, format!("part_{n}"), reference.to_string(), "50k", "pt-potentiometer", "rv09");
    }
    for (n, reference) in [("u1", "U1"), ("u2", "U2"), ("u3", "U3")] {
        push_part(&mut v, format!("part_{n}"), reference.to_string(), "MCP6002-xSN", "pt-mcp6002", "soic8_ep");
    }
    v
}

struct NetSpec {
    id: &'static str,
    name: &'static str,
    class: &'static str,
    pins: Vec<(&'static str, &'static str)>,
}

fn net_specs() -> Vec<NetSpec> {
    vec![
        NetSpec { id: "net_gnd", name: "GND", class: "power", pins: vec![
            ("part_c5", "2"), ("part_c6", "2"), ("part_c7", "2"), ("part_c8", "2"),
            ("part_c9", "2"), ("part_c10", "2"), ("part_c11", "2"), ("part_c12", "2"),
            ("part_c14", "2"), ("part_c15", "2"), ("part_c16", "2"), ("part_c17", "2"),
            ("part_c18", "2"), ("part_gnd1", "1"), ("part_gnd1", "2"), ("part_gnd1", "3"),
            ("part_gnd1", "4"), ("part_gnd1", "5"), ("part_r28", "2"), ("part_u1", "4"),
            ("part_u2", "4"), ("part_u3", "4"),
        ]},
        NetSpec { id: "net_v_supply", name: "V_SUPPLY", class: "power", pins: vec![
            ("part_c14", "1"), ("part_c17", "1"), ("part_c18", "1"), ("part_r27", "1"),
            ("part_u1", "8"), ("part_u2", "8"), ("part_u3", "8"),
            ("part_v_supply1", "1"), ("part_v_supply1", "2"), ("part_v_supply1", "3"),
            ("part_v_supply1", "4"), ("part_v_supply1", "5"),
        ]},
        NetSpec { id: "net_v_mid", name: "V_MID", class: "audio", pins: vec![
            ("part_r21", "2"), ("part_r22", "2"), ("part_r23", "2"), ("part_r24", "2"),
            ("part_r29", "2"), ("part_u3", "3"),
        ]},
        NetSpec { id: "net_v_mid_1", name: "V_MID_1", class: "audio", pins: vec![
            ("part_c5", "1"), ("part_c7", "1"), ("part_r4", "1"), ("part_r21", "1"),
            ("part_rv1", "1"), ("part_u2", "3"),
        ]},
        NetSpec { id: "net_v_mid_2", name: "V_MID_2", class: "audio", pins: vec![
            ("part_c6", "1"), ("part_c10", "1"), ("part_r3", "1"), ("part_r22", "1"),
            ("part_rv2", "1"), ("part_u2", "5"),
        ]},
        NetSpec { id: "net_v_mid_3", name: "V_MID_3", class: "audio", pins: vec![
            ("part_c9", "1"), ("part_c12", "1"), ("part_r1", "1"), ("part_r24", "1"),
            ("part_rv3", "1"), ("part_u1", "3"),
        ]},
        NetSpec { id: "net_v_mid_4", name: "V_MID_4", class: "audio", pins: vec![
            ("part_c8", "1"), ("part_c11", "1"), ("part_r2", "1"), ("part_r23", "1"),
            ("part_rv4", "1"), ("part_u1", "5"),
        ]},
        NetSpec { id: "net_in_1", name: "IN_1", class: "audio", pins: vec![
            ("part_input1", "1"), ("part_r4", "2"), ("part_r8", "1"),
        ]},
        NetSpec { id: "net_in_2", name: "IN_2", class: "audio", pins: vec![
            ("part_input1", "2"), ("part_r3", "2"), ("part_r7", "1"),
        ]},
        NetSpec { id: "net_in_3", name: "IN_3", class: "audio", pins: vec![
            ("part_input1", "3"), ("part_r1", "2"), ("part_r6", "1"),
        ]},
        NetSpec { id: "net_in_4", name: "IN_4", class: "audio", pins: vec![
            ("part_input1", "4"), ("part_r2", "2"), ("part_r5", "1"),
        ]},
        NetSpec { id: "net_mixout", name: "MIXOUT", class: "audio", pins: vec![
            ("part_output1", "1"), ("part_output1", "2"), ("part_output1", "3"),
            ("part_output1", "4"), ("part_output1", "5"), ("part_r26", "2"),
        ]},
        NetSpec { id: "net_ch1_preamp_inv", name: "CH1_PREAMP_INV", class: "audio", pins: vec![
            ("part_c3", "1"), ("part_r8", "2"), ("part_r11", "1"), ("part_u2", "2"),
        ]},
        NetSpec { id: "net_ch1_preamp_out", name: "CH1_PREAMP_OUT", class: "audio", pins: vec![
            ("part_c3", "2"), ("part_r11", "2"), ("part_r15", "1"), ("part_u2", "1"),
        ]},
        NetSpec { id: "net_ch1_gain_top", name: "CH1_GAIN_TOP", class: "audio", pins: vec![
            ("part_r15", "2"), ("part_rv1", "3"),
        ]},
        NetSpec { id: "net_ch1_gain_wiper", name: "CH1_GAIN_WIPER", class: "audio", pins: vec![
            ("part_r19", "1"), ("part_rv1", "2"),
        ]},
        NetSpec { id: "net_ch2_preamp_inv", name: "CH2_PREAMP_INV", class: "audio", pins: vec![
            ("part_c4", "1"), ("part_r7", "2"), ("part_r12", "1"), ("part_u2", "6"),
        ]},
        NetSpec { id: "net_ch2_preamp_out", name: "CH2_PREAMP_OUT", class: "audio", pins: vec![
            ("part_c4", "2"), ("part_r12", "2"), ("part_r16", "1"), ("part_u2", "7"),
        ]},
        NetSpec { id: "net_ch2_gain_top", name: "CH2_GAIN_TOP", class: "audio", pins: vec![
            ("part_r16", "2"), ("part_rv2", "3"),
        ]},
        NetSpec { id: "net_ch2_gain_wiper", name: "CH2_GAIN_WIPER", class: "audio", pins: vec![
            ("part_r20", "1"), ("part_rv2", "2"),
        ]},
        NetSpec { id: "net_ch3_preamp_inv", name: "CH3_PREAMP_INV", class: "audio", pins: vec![
            ("part_c1", "1"), ("part_r6", "2"), ("part_r9", "1"), ("part_u1", "2"),
        ]},
        NetSpec { id: "net_ch3_preamp_out", name: "CH3_PREAMP_OUT", class: "audio", pins: vec![
            ("part_c1", "2"), ("part_r9", "2"), ("part_r13", "1"), ("part_u1", "1"),
        ]},
        NetSpec { id: "net_ch3_gain_top", name: "CH3_GAIN_TOP", class: "audio", pins: vec![
            ("part_r13", "2"), ("part_rv3", "3"),
        ]},
        NetSpec { id: "net_ch3_gain_wiper", name: "CH3_GAIN_WIPER", class: "audio", pins: vec![
            ("part_r17", "1"), ("part_rv3", "2"),
        ]},
        NetSpec { id: "net_ch4_preamp_inv", name: "CH4_PREAMP_INV", class: "audio", pins: vec![
            ("part_c2", "1"), ("part_r5", "2"), ("part_r10", "1"), ("part_u1", "6"),
        ]},
        NetSpec { id: "net_ch4_preamp_out", name: "CH4_PREAMP_OUT", class: "audio", pins: vec![
            ("part_c2", "2"), ("part_r10", "2"), ("part_r14", "1"), ("part_u1", "7"),
        ]},
        NetSpec { id: "net_ch4_gain_top", name: "CH4_GAIN_TOP", class: "audio", pins: vec![
            ("part_r14", "2"), ("part_rv4", "3"),
        ]},
        NetSpec { id: "net_ch4_gain_wiper", name: "CH4_GAIN_WIPER", class: "audio", pins: vec![
            ("part_r18", "1"), ("part_rv4", "2"),
        ]},
        NetSpec { id: "net_mix_sum_inv", name: "MIX_SUM_INV", class: "audio", pins: vec![
            ("part_c13", "1"), ("part_r17", "2"), ("part_r18", "2"), ("part_r19", "2"),
            ("part_r20", "2"), ("part_r25", "1"), ("part_u3", "2"),
        ]},
        NetSpec { id: "net_mix_sum_out", name: "MIX_SUM_OUT", class: "audio", pins: vec![
            ("part_c13", "2"), ("part_r25", "2"), ("part_r26", "1"), ("part_u3", "1"),
        ]},
        NetSpec { id: "net_vref_div", name: "VREF_DIV", class: "audio", pins: vec![
            ("part_c15", "1"), ("part_c16", "1"), ("part_r27", "2"), ("part_r28", "1"),
            ("part_u3", "5"),
        ]},
        NetSpec { id: "net_vref_follower", name: "VREF_FOLLOWER", class: "audio", pins: vec![
            ("part_r29", "1"), ("part_u3", "6"), ("part_u3", "7"),
        ]},
    ]
}

// ---------------------------------------------------------------------------
// Placement (independent, except the 8 mechanical anchors from §6.2)
// ---------------------------------------------------------------------------

/// part_id -> (x_um, y_um, rotation_mdeg, side)
fn placement() -> BTreeMap<&'static str, (i64, i64, i64, &'static str)> {
    let mut m = BTreeMap::new();
    // Anchors (§6.2) — the only reference-derived positions.
    m.insert("part_output1", (3810, 58420, 0, "F"));
    m.insert("part_v_supply1", (16510, 58420, 90000, "F"));
    m.insert("part_input1", (26670, 58420, 0, "F"));
    m.insert("part_gnd1", (16510, 12700, 90000, "F"));
    m.insert("part_rv1", (22987, 45720, 0, "B"));
    m.insert("part_rv2", (7747, 45720, 0, "B"));
    m.insert("part_rv3", (22987, 17018, 0, "B"));
    m.insert("part_rv4", (7747, 17018, 0, "B"));
    // Op-amps (independent). U1/U2 rotated 180 so A-unit faces the right pots,
    // B-unit faces the left pots. U3 central, unit A (summing) left, B (VREF) right.
    m.insert("part_u1", (15240, 25500, 180000, "F"));
    m.insert("part_u2", (15240, 39000, 180000, "F"));
    m.insert("part_u3", (15240, 31000, 0, "F"));
    // Independent passive placement. TWO columns per side at ~4000um spacing so
    // the inter-column gap is wide enough for via fanout (two vias need 800um
    // each) while the op-amp↔passive corridors stay ~4.0mm. Left L0=4000
    // L1=7000, right R0=24000 R1=28000. Vertical bands avoid pot PTH terminals
    // (top y=49720, bottom y=21018; 1400um keepout) and support holes (top
    // y=45720, bottom y=17018; 1100um keepout).
    let f = |m: &mut BTreeMap<&'static str, (i64, i64, i64, &'static str)>, id: &'static str, x: i64, y: i64| {
        m.insert(id, (x, y, 0, "F"));
    };
    // Pot terminals (back-side mirroring): gain pad3 = pot_x-2500, wiper pad2 =
    // pot_x, v_mid pad1 = pot_x+2500. Right pots (x=22987): gain 20487 / wiper
    // 22987 / v_mid 25487. Left pots (x=7747): gain 5247 / wiper 7747 /
    // v_mid 10247. Terminal pads (1800um) at y=21018 (bottom) / 49720 (top).
    //
    // Gain resistors seat at their gain-terminal x, just off the terminal row.
    // Wiper + mid resistors + summing feedback cluster at U3 (short summing
    // loop and short V_MID trunk). Feedback R+C stacked per channel.
    //
    // ---- CH4 (bottom-left, U1B pins x=12765; RV4 terminals y=21018).
    f(&mut m, "part_r14", 2000, 22500);  // gain (out/gain-term 5247)
    f(&mut m, "part_c8", 4600, 22500);   // 10u decouple
    f(&mut m, "part_r5", 2000, 24300);   // in (in_4/inv)
    f(&mut m, "part_r10", 4600, 24300);  // fb R (inv/out)
    f(&mut m, "part_r2", 2000, 26100);   // bias (v_mid_4/in_4)
    f(&mut m, "part_c2", 4600, 26100);   // fb C (inv/out)
    f(&mut m, "part_c11", 2000, 27900);  // 0.1u decouple
    // ---- CH3 (bottom-right, U1A pins x=17715; RV3 terminals y=21018).
    f(&mut m, "part_r13", 20500, 22500); // gain (out/gain-term 20487)
    f(&mut m, "part_c12", 23000, 22500); // 0.1u decouple
    f(&mut m, "part_r6", 23000, 24300);  // in (in_3/inv)
    f(&mut m, "part_r9", 25000, 24300);  // fb R (inv/out)
    f(&mut m, "part_r1", 23000, 26100);  // bias (v_mid_3/in_3)
    f(&mut m, "part_c1", 25000, 26100);  // fb C (inv/out)
    f(&mut m, "part_c9", 25000, 27900);  // 10u decouple
    // ---- U3 summing + wipers (left of U3, U3A pins x=12765). The four wiper
    // resistors (r17-r20) + summing feedback (r25/c13/r26) stay here; the four
    // MID resistors (r21-r24) live between the VREF trunk and their channel per
    // §7.2, which relieves the summing region of eight via fanouts.
    f(&mut m, "part_r25", 9800, 31600); // summing fb 22k
    f(&mut m, "part_c13", 9800, 33400); // summing fb 100p
    f(&mut m, "part_r26", 7200, 31600);  // output 1k
    f(&mut m, "part_r17", 7200, 28600);  // CH3 wiper (pin1->rv3, pin2->mix_sum_inv)
    f(&mut m, "part_r18", 9800, 28600); // CH4 wiper (pin1->rv4, pin2->mix_sum_inv)
    f(&mut m, "part_r19", 7200, 35200);  // CH1 wiper (pin1->rv1, pin2->mix_sum_inv)
    f(&mut m, "part_r20", 9800, 35200); // CH2 wiper (pin1->rv2, pin2->mix_sum_inv)
    // ---- Mid resistors R21-R24 (between VREF trunk and each channel).
    f(&mut m, "part_r21", 25000, 38000);  // CH1 mid (pin1->v_mid_1, pin2->net_v_mid)
    f(&mut m, "part_r22", 4600, 37200);   // CH2 mid (pin1->v_mid_2, pin2->net_v_mid)
    f(&mut m, "part_r23", 4600, 30000);   // CH4 mid (pin1->v_mid_4, pin2->net_v_mid)
    f(&mut m, "part_r24", 24000, 28800);  // CH3 mid (pin1->v_mid_3, pin2->net_v_mid)
    // ---- U3 VREF (right of U3, U3B pins x=17715).
    f(&mut m, "part_r29", 20000, 30000);
    f(&mut m, "part_r27", 20000, 32000);
    f(&mut m, "part_r28", 20000, 34000);
    f(&mut m, "part_c15", 22000, 32000);
    f(&mut m, "part_c18", 22000, 30000);
    f(&mut m, "part_c16", 22000, 36200); // 1206 VREF bulk
    // ---- CH1 (top-right, U2A pins x=17715; RV1 terminals y=49720).
    f(&mut m, "part_r11", 25000, 39000); // fb R (inv/out)
    f(&mut m, "part_c3", 25000, 40800);  // fb C (inv/out)
    f(&mut m, "part_r8", 22000, 39000);  // in (in_1/inv) — pulled inward to expose net_in_1 left-side via site
    f(&mut m, "part_r4", 23000, 40800);  // bias (v_mid_1/in_1)
    f(&mut m, "part_r15", 20500, 47000); // gain (out/gain-term 20487)
    f(&mut m, "part_c5", 23000, 42800);  // 10u decouple
    f(&mut m, "part_c7", 25000, 42800);  // 0.1u decouple
    // ---- CH2 (top-left, U2B pins x=12765; RV2 terminals y=49720).
    f(&mut m, "part_r12", 4600, 39000);
    f(&mut m, "part_c4", 4600, 40800);
    f(&mut m, "part_r7", 2000, 39000);
    f(&mut m, "part_r3", 2000, 40800);
    f(&mut m, "part_r16", 2000, 47000);
    f(&mut m, "part_c6", 4600, 42800);
    f(&mut m, "part_c10", 2000, 42800);
    // ---- Supply decoupling: c14 (U2), c17 (U1). c17 seats in the clear
    // bottom-left corner (its V_SUPPLY/GND nets are B.Cu planes, so physical
    // proximity to U1 is not required).
    f(&mut m, "part_c14", 25000, 47000);
    f(&mut m, "part_c17", 4500, 13000);
    // CH2 feedback R∥C: rotate 180° so inv pads (R12.1/C4.1) face U2B (x=12765, to
    // the right) and out pads face U2.7 — mirrors CH1 (inv closer to op-amp) and
    // stops the inv trace from crossing the out pad.
    if let Some(e) = m.get_mut("part_r12") { e.2 = 180_000; }
    if let Some(e) = m.get_mut("part_c4") { e.2 = 180_000; }
    m
}

// ---------------------------------------------------------------------------
// Routing (deterministic obstacle-aware maze router on F.Cu)
// ---------------------------------------------------------------------------

const CELL: i64 = 100;
const BOARD_W: i64 = 30480;
const BOARD_H: i64 = 68580;
const CLEARANCE: i64 = 200;
const COPPER_TO_HOLE: i64 = 200;
const VIA_DIAM: i64 = 600;
const VIA_DRILL: i64 = 300;
const VIA_ANNULUS: i64 = VIA_DIAM / 2;

/// Whether a candidate via disk is clear of the current grid's obstacles.
fn via_clear(vx: i64, vy: i64, g: &Grid) -> bool {
    if vx < CLEARANCE || vx > BOARD_W - CLEARANCE || vy < CLEARANCE || vy > BOARD_H - CLEARANCE {
        return false;
    }
    for (i, j) in disk_cells(vx, vy, VIA_ANNULUS) {
        if g.cost[j * g.gw + i] == BLOCKED {
            return false;
        }
    }
    true
}

/// Find a legal via site for an SMD pad by scanning expanding rings (in CELL
/// steps) around the pad center, returning the nearest cell whose via disk is
/// fully clear. No grid traversal is needed, so blocked pad keep-outs don't
/// wall off the search. Handles boxed-in op-amp pins and shared column gaps.
/// Return up to `limit` nearest legal via sites for a cluster anchor, ordered by
/// distance (expanding Chebyshev rings). The nearest site is not always routable
/// end-to-end (its F.Cu stub or B.Cu trunk may be walled), so bounded retry needs
/// the full candidate list, not just the first hit.
fn choose_vias(p: &PadInfo, g: &Grid, limit: usize) -> Vec<(i64, i64)> {
    let gw = g.gw as i64;
    let gh = g.gh as i64;
    let pi = (p.x / CELL) as i64;
    let pj = (p.y / CELL) as i64;
    // Search expanding rings up to ~3mm (radius in cells scales with CELL).
    let max_r = (3000 / CELL).max(15);
    let mut out = Vec::new();
    for r in 0i64..=max_r {
        // Chebyshev ring at radius r.
        for dj in -r..=r {
            for di in -r..=r {
                if di.abs().max(dj.abs()) != r {
                    continue;
                }
                let ci = pi + di;
                let cj = pj + dj;
                if ci < 0 || cj < 0 || ci >= gw || cj >= gh {
                    continue;
                }
                let vx = ci * CELL + CELL / 2;
                let vy = cj * CELL + CELL / 2;
                if via_clear(vx, vy, g) {
                    out.push((vx, vy));
                    if out.len() >= limit {
                        return out;
                    }
                }
            }
        }
    }
    out
}

#[derive(Clone)]
struct PadInfo {
    object_ref: String,
    net_id: Option<String>,
    x: i64,
    y: i64,
    hx: i64,
    hy: i64,
    drill_radius: Option<i64>,
}

fn shape_halfs(shape: &okpcb_core::geometry::ResolvedShape) -> (i64, i64) {
    let b = shape.bounds();
    ((b.max_x - b.min_x + 1) / 2, (b.max_y - b.min_y + 1) / 2)
}

/// Collect conductive pads (with net + half extent + drill radius) and all holes.
fn collect_pads(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
) -> (Vec<PadInfo>, Vec<(i64, i64, i64)>) {
    let stackup = snap.board.stackup.layer_names();
    let mut pads = Vec::new();
    let mut holes: Vec<(i64, i64, i64)> = Vec::new();
    for part in &snap.circuit.parts {
        let Some(placement) = snap.board.placements.iter().find(|p| p.part_id == part.id) else { continue };
        let Ok(fp) = okpcb_core::board::operations::resolve_part_footprint(part, catalog) else { continue };
        let Ok(resolved) = resolve_footprint(&fp, &part.id, placement, &stackup) else { continue };
        let pt = catalog.resolve_part_type(&part.part_type).unwrap();
        let variant = pt.package_variants.iter().find(|v| v.id == part.package_variant_id).unwrap();
        let mut pad_net: BTreeMap<String, String> = BTreeMap::new();
        for entry in &variant.pin_pad_map {
            let net_id = snap.circuit.nets.iter()
                .find(|n| n.pins.iter().any(|p| p.part_id == part.id && p.pin_number == entry.pin_number))
                .map(|n| n.id.clone());
            if let Some(n) = &net_id {
                for pn in &entry.pad_numbers { pad_net.insert(pn.clone(), n.clone()); }
            }
        }
        for pad in &resolved.pads {
            let halfs = pad.copper.first().map(|a| shape_halfs(&a.shape));
            let drill_radius = pad.drill.as_ref().map(|d| match &d.kind {
                okpcb_core::footprint::resolved::ResolvedDrillKind::Round { diameter_um, .. } => (diameter_um + 1) / 2,
                _ => 0,
            });
            if let Some(dr) = drill_radius {
                holes.push((pad.center.x_um, pad.center.y_um, dr));
            }
            let Some((hx, hy)) = halfs else {
                continue;
            };
            pads.push(PadInfo {
                object_ref: okpcb_contracts::wire::pad_object_ref(&part.id, &pad.number),
                net_id: pad_net.get(&pad.number).cloned(),
                x: pad.center.x_um,
                y: pad.center.y_um,
                hx,
                hy,
                drill_radius,
            });
        }
    }
    holes.sort();
    holes.dedup();
    pads.sort_by(|a, b| a.object_ref.cmp(&b.object_ref));
    (pads, holes)
}

fn width_for(net_class: &str) -> i64 {
    if net_class == "power" { 400 } else { 200 }
}

/// Layer assignment. Pot-terminal nets route on B.Cu FIRST (pots are the only
/// B-side parts, so B.Cu around the terminal rows is empty and unconstrained);
/// power/global trunks also go on B.Cu with shared-via fanout; everything else
/// (local feedback/bias/preamp nets) stays on F.Cu.
fn is_b_net(n: &str) -> bool {
    matches!(
        n,
        "net_gnd"
            | "net_v_supply"
            | "net_v_mid"
            | "net_v_mid_1"
            | "net_v_mid_2"
            | "net_v_mid_3"
            | "net_v_mid_4"
            | "net_in_1"
            | "net_in_2"
            | "net_in_3"
            | "net_in_4"
            | "net_mixout"
            | "net_ch1_gain_wiper"
            | "net_ch2_gain_top"
            | "net_ch2_gain_wiper"
            | "net_ch3_gain_wiper"
            | "net_ch4_gain_wiper"
    )
}

/// F.Cu routing phase: gap-crossing feedback/midrail nets first (they need the
/// straight shot across the op-amp↔passive corridor), local R↔pot gain nets
/// second, the rest last.
fn f_phase(n: &str) -> u8 {
    if n.contains("preamp") || n.contains("vref") || n.contains("mix_sum_out") {
        0
    } else if n.contains("gain") || n.starts_with("net_v_mid_") {
        1
    } else {
        2
    }
}

/// Verify no two pads of different parts overlap or are within clearance.
fn verify_no_pad_collisions(snap: &okpcb_contracts::wire::ProjectSnapshot, catalog: &AssetCatalog) -> Vec<String> {
    let stackup = snap.board.stackup.layer_names();
    let mut all: Vec<(String, i64, i64, i64, i64)> = Vec::new(); // (ref, x, y, hx, hy)
    for part in &snap.circuit.parts {
        let Some(placement) = snap.board.placements.iter().find(|p| p.part_id == part.id) else { continue };
        let Ok(fp) = okpcb_core::board::operations::resolve_part_footprint(part, catalog) else { continue };
        let Ok(resolved) = resolve_footprint(&fp, &part.id, placement, &stackup) else { continue };
        for pad in &resolved.pads {
            if let Some(a) = pad.copper.first() {
                let (hx, hy) = shape_halfs(&a.shape);
                all.push((part.reference.clone(), pad.center.x_um, pad.center.y_um, hx, hy));
            }
        }
    }
    let mut out = Vec::new();
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            let (ra, ax, ay, ahx, ahy) = &all[i];
            let (rb, bx, by, bhx, bhy) = &all[j];
            let dx = (ax - bx).abs();
            let dy = (ay - by).abs();
            if dx < ahx + bhx + 200 && dy < ahy + bhy + 200 {
                out.push(format!("{ra} pad ({ax},{ay}) vs {rb} pad ({bx},{by}) gap=({dx},{dy})"));
            }
        }
    }
    out
}

/// A coarse grid for maze routing. `cost[cell] == u32::MAX` means blocked; lower
/// costs are preferred, biasing traces toward free space.
struct Grid {
    gw: usize,
    gh: usize,
    cost: Vec<u32>,
}

const BLOCKED: u32 = u32::MAX;

impl Grid {
    fn new() -> Self {
        let gw = (BOARD_W / CELL) as usize + 1;
        let gh = (BOARD_H / CELL) as usize + 1;
        Grid { gw, gh, cost: vec![1; gw * gh] }
    }

    fn in_bounds(&self, i: i64, j: i64) -> bool {
        i >= 0 && j >= 0 && (i as usize) < self.gw && (j as usize) < self.gh
    }

    fn mark_rect(&mut self, cx: i64, cy: i64, hx: i64, hy: i64) {
        let gw = self.gw;
        let gh = self.gh;
        let i0 = ((cx - hx).max(0) / CELL) as usize;
        let i1 = (((cx + hx).min(BOARD_W)) / CELL) as usize;
        let j0 = ((cy - hy).max(0) / CELL) as usize;
        let j1 = (((cy + hy).min(BOARD_H)) / CELL) as usize;
        for j in j0..=j1.min(gh - 1) {
            for i in i0..=i1.min(gw - 1) {
                self.cost[j * gw + i] = BLOCKED;
            }
        }
    }

    fn mark_disk(&mut self, cx: i64, cy: i64, r: i64) {
        let gw = self.gw;
        let gh = self.gh;
        let i0 = ((cx - r).max(0) / CELL) as usize;
        let i1 = (((cx + r).min(BOARD_W)) / CELL) as usize;
        let j0 = ((cy - r).max(0) / CELL) as usize;
        let j1 = (((cy + r).min(BOARD_H)) / CELL) as usize;
        for j in j0..=j1.min(gh - 1) {
            for i in i0..=i1.min(gw - 1) {
                let wx = (i as i64) * CELL + CELL / 2;
                let wy = (j as i64) * CELL + CELL / 2;
                let dx = wx - cx;
                let dy = wy - cy;
                if dx * dx + dy * dy <= r * r {
                    self.cost[j * gw + i] = BLOCKED;
                }
            }
        }
    }

    /// Soft penalty (higher cost) for a rectangular region (prefer to avoid).
    fn penalize_rect(&mut self, cx: i64, cy: i64, hx: i64, hy: i64, c: u32) {
        let gw = self.gw;
        let gh = self.gh;
        let i0 = ((cx - hx).max(0) / CELL) as usize;
        let i1 = (((cx + hx).min(BOARD_W)) / CELL) as usize;
        let j0 = ((cy - hy).max(0) / CELL) as usize;
        let j1 = (((cy + hy).min(BOARD_H)) / CELL) as usize;
        for j in j0..=j1.min(gh - 1) {
            for i in i0..=i1.min(gw - 1) {
                let idx = j * gw + i;
                if self.cost[idx] != BLOCKED {
                    self.cost[idx] = self.cost[idx].saturating_add(c);
                }
            }
        }
    }
}

/// Dijkstra from any of `sources` to any cell in `goals`.
fn bfs_route(
    g: &Grid,
    sources: &[(usize, usize)],
    goals: &std::collections::HashSet<usize>,
) -> Option<Vec<(usize, usize)>> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut parent = vec![usize::MAX; g.gw * g.gh];
    let mut dist = vec![u32::MAX; g.gw * g.gh];
    let mut heap = BinaryHeap::new();
    for &(si, sj) in sources {
        let s = sj * g.gw + si;
        if g.cost[s] == BLOCKED {
            continue;
        }
        parent[s] = s;
        dist[s] = g.cost[s];
        heap.push(Reverse((dist[s], s)));
    }
    let dirs = [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)];
    while let Some(Reverse((d, cur))) = heap.pop() {
        if d != dist[cur] {
            continue;
        }
        if goals.contains(&cur) {
            let mut path = Vec::new();
            let mut c = cur;
            loop {
                let j = c / g.gw;
                let i = c % g.gw;
                path.push((i, j));
                if parent[c] == c {
                    break;
                }
                c = parent[c];
            }
            path.reverse();
            return Some(path);
        }
        let ci = (cur % g.gw) as i64;
        let cj = (cur / g.gw) as i64;
        for (di, dj) in dirs {
            let ni = ci + di;
            let nj = cj + dj;
            if !g.in_bounds(ni, nj) {
                continue;
            }
            let nidx = nj as usize * g.gw + ni as usize;
            if g.cost[nidx] == BLOCKED {
                continue;
            }
            let nd = d + g.cost[nidx];
            if nd < dist[nidx] {
                dist[nidx] = nd;
                parent[nidx] = cur;
                heap.push(Reverse((nd, nidx)));
            }
        }
    }
    None
}

/// The grid cells covered by a pad's copper (excluding the drill for PTH).
fn pad_cells(pad: &PadInfo) -> Vec<(usize, usize)> {
    let mut cells = Vec::new();
    let i0 = ((pad.x - pad.hx) / CELL) as usize;
    let i1 = ((pad.x + pad.hx) / CELL) as usize;
    let j0 = ((pad.y - pad.hy) / CELL) as usize;
    let j1 = ((pad.y + pad.hy) / CELL) as usize;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let wx = (i as i64) * CELL + CELL / 2;
            let wy = (j as i64) * CELL + CELL / 2;
            if (wx - pad.x).abs() > pad.hx || (wy - pad.y).abs() > pad.hy {
                continue;
            }
            if let Some(dr) = pad.drill_radius {
                let dx = wx - pad.x;
                let dy = wy - pad.y;
                if dx * dx + dy * dy <= dr * dr {
                    continue;
                }
            }
            cells.push((i, j));
        }
    }
    cells
}

/// The grid cells covered by a disk (used as a via's reachable connection cells).
fn disk_cells(cx: i64, cy: i64, r: i64) -> Vec<(usize, usize)> {
    let mut cells = Vec::new();
    let i0 = ((cx - r).max(0) / CELL) as usize;
    let i1 = ((cx + r).min(BOARD_W) / CELL) as usize;
    let j0 = ((cy - r).max(0) / CELL) as usize;
    let j1 = ((cy + r).min(BOARD_H) / CELL) as usize;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let wx = (i as i64) * CELL + CELL / 2;
            let wy = (j as i64) * CELL + CELL / 2;
            let dx = wx - cx;
            let dy = wy - cy;
            if dx * dx + dy * dy <= r * r {
                cells.push((i, j));
            }
        }
    }
    cells
}

fn simplify(points: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = Vec::new();
    for &p in points {
        if out.len() >= 2 {
            let a = out[out.len() - 2];
            let b = out[out.len() - 1];
            if (b.0 - a.0) * (p.1 - b.1) == (p.0 - b.0) * (b.1 - a.1) {
                out.pop();
            }
        }
        out.push(p);
    }
    if out.len() >= 2 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Build the obstacle grid for routing one net on one layer.
/// `on_b` controls whether only PTH pads (B.Cu) or all pads (F.Cu) are obstacles.
fn build_grid(
    pads: &[PadInfo],
    holes: &[(i64, i64, i64)],
    prev_traces: &[(i64, i64, i64)],
    vias: &[(i64, i64)],
    net_id: &str,
    th: i64,
    on_b: bool,
) -> Grid {
    let mut g = Grid::new();
    for i in 0..g.gw {
        for j in 0..g.gh {
            let wx = (i as i64) * CELL + CELL / 2;
            let wy = (j as i64) * CELL + CELL / 2;
            if wx < CLEARANCE || wx > BOARD_W - CLEARANCE || wy < CLEARANCE || wy > BOARD_H - CLEARANCE {
                let gw = g.gw;
                g.cost[j * gw + i] = BLOCKED;
            }
        }
    }
    for &(hx, hy, hr) in holes {
        g.mark_disk(hx, hy, hr + COPPER_TO_HOLE + th);
    }
    for &(vx, vy) in vias {
        g.mark_disk(vx, vy, VIA_ANNULUS + CLEARANCE + th);
    }
    for p in pads {
        if p.net_id.as_deref() == Some(net_id) {
            continue;
        }
        if on_b && p.drill_radius.is_none() {
            continue; // SMD pads have no B.Cu copper.
        }
        g.mark_rect(p.x, p.y, p.hx + CLEARANCE + th, p.hy + CLEARANCE + th);
        g.penalize_rect(p.x, p.y, p.hx + CLEARANCE + th + 1200, p.hy + CLEARANCE + th + 1200, 3);
    }
    for &(tx, ty, pt_th) in prev_traces {
        g.mark_disk(tx, ty, pt_th + CLEARANCE + th);
        g.penalize_rect(tx, ty, pt_th + CLEARANCE + th + 800, pt_th + CLEARANCE + th + 800, 2);
    }
    g
}

struct RouteOut {
    ops: Vec<Operation>,
    f_pts: Vec<(i64, i64, i64)>,
    b_pts: Vec<(i64, i64, i64)>,
    vias: Vec<(i64, i64)>,
}

/// Route one net as a minimum spanning tree on `layer`.
///
/// For B.Cu nets, SMD pads are clustered spatially and each cluster shares ONE
/// via (via-sharing): a short F.Cu MST stubs the cluster's pads to a single via,
/// and the B.Cu trunk then connects only the shared via sites and PTH pads.
/// This cuts via count from ~one-per-pad to ~one-per-cluster, the decisive lever
/// for the dense 58-part tile.
fn route_net(
    net_id: &str,
    ps: &[PadInfo],
    width: i64,
    pads: &[PadInfo],
    holes: &[(i64, i64, i64)],
    prev_f: &[(i64, i64, i64)],
    prev_b: &[(i64, i64, i64)],
    vias: &[(i64, i64)],
    tr_seq: &mut u64,
    via_seq: &mut u64,
    layer: &str,
) -> Result<RouteOut, String> {
    let on_b = layer == "B.Cu";
    let th = width / 2;

    // Build the obstacle grid up front so via fanout candidates can be tested
    // against actual obstacles instead of fanning blindly outward.
    let g = build_grid(pads, holes, if on_b { prev_b } else { prev_f }, vias, net_id, th, on_b);

    if std::env::var("IMIX_DEBUG_OBST").is_ok() && net_id == "net_v_mid_2" && on_b {
        eprintln!("DEBUG OBST net_v_mid_2 B.Cu — vias + B.Cu traces in x[1000,7000] y[37000,45000]:");
        for &(vx, vy) in vias {
            if (1000..=7000).contains(&vx) && (37000..=45000).contains(&vy) {
                eprintln!("  via @ ({vx},{vy})");
            }
        }
        for &(tx, ty, _) in prev_b {
            if (1000..=7000).contains(&tx) && (37000..=45000).contains(&ty) {
                eprintln!("  B.Cu trace pt @ ({tx},{ty})");
            }
        }
    }

    // For B.Cu SMD fanout, via placement must clear copper on BOTH layers (the
    // via spans F.Cu..B.Cu). Build a separate via-clearance grid that marks ALL
    // pads (no same-net skip) plus holes, prior vias, and BOTH F.Cu and B.Cu
    // traces (a via's F.Cu disk must clear F.Cu traces and its B.Cu disk must
    // clear B.Cu traces).
    let via_grid = if on_b {
        let mut both = Vec::with_capacity(prev_f.len() + prev_b.len());
        both.extend_from_slice(prev_f);
        both.extend_from_slice(prev_b);
        // th=0: `via_clear` already adds the via's own disk (VIA_ANNULUS). Marking
        // pads/traces/holes with a non-zero th here double-counts the via radius
        // and makes dense regions appear to have no legal via site.
        build_grid(pads, holes, &both, vias, "", 0, false)
    } else {
        Grid::new()
    };
    // F.Cu grid for routing the shared-via stubs (foreign pads are obstacles).
    let f_stub_grid = if on_b {
        build_grid(pads, holes, prev_f, vias, net_id, th, false)
    } else {
        Grid::new()
    };

    // Connection points + reachable cells for the MST.
    let mut conn: Vec<(i64, i64)> = Vec::new();
    let mut cells: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut stub_ops: Vec<Operation> = Vec::new();
    let mut new_vias: Vec<(i64, i64)> = Vec::new();
    let mut stub_pts: Vec<(i64, i64, i64)> = Vec::new();

    if on_b {
        // ---- B.Cu: via sharing over SMD clusters + PTH pads. ----
        let (smd, pth): (Vec<&PadInfo>, Vec<&PadInfo>) = ps.iter().partition(|p| p.drill_radius.is_none());

        // Greedy spatial clustering of SMD pads (Manhattan <= CLUSTER_GAP).
        const CLUSTER_GAP: i64 = 2200;
        let mut clusters: Vec<Vec<&PadInfo>> = Vec::new();
        for p in smd {
            // Find a cluster whose centroid is within CLUSTER_GAP of this pad.
            let mut best: Option<usize> = None;
            let mut best_d = i64::MAX;
            for (ci, cl) in clusters.iter().enumerate() {
                let cx = cl.iter().map(|q| q.x).sum::<i64>() / cl.len() as i64;
                let cy = cl.iter().map(|q| q.y).sum::<i64>() / cl.len() as i64;
                let d = (p.x - cx).abs() + (p.y - cy).abs();
                if d < best_d && d <= CLUSTER_GAP {
                    best_d = d;
                    best = Some(ci);
                }
            }
            if let Some(ci) = best {
                clusters[ci].push(p);
            } else {
                clusters.push(vec![p]);
            }
        }

        // Candidate via sites per cluster (up to 8, nearest first), so the whole
        // cluster->stub->trunk chain can be retried at a different via site when a
        // given site is walled on F.Cu (stub) or B.Cu (trunk).
        let mut cand_lists: Vec<Vec<(i64, i64)>> = Vec::new();
        for cl in &clusters {
            let cx = cl.iter().map(|q| q.x).sum::<i64>() / cl.len() as i64;
            let cy = cl.iter().map(|q| q.y).sum::<i64>() / cl.len() as i64;
            let anchor = PadInfo {
                object_ref: String::new(),
                net_id: None,
                x: cx,
                y: cy,
                hx: 0,
                hy: 0,
                drill_radius: None,
            };
            cand_lists.push(choose_vias(&anchor, &via_grid, 8));
        }
        let mut cand_idx = vec![0usize; clusters.len()];

        // PTH connection points (fixed, appended after the cluster vias).
        let mut pth_conn: Vec<(i64, i64)> = Vec::new();
        let mut pth_cells: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut pth_labels: Vec<String> = Vec::new();
        for p in pth {
            pth_conn.push((p.x + p.hx - 100, p.y));
            pth_cells.push(pad_cells(p));
            pth_labels.push(p.object_ref.clone());
        }

        let power_net = net_id == "net_gnd" || net_id == "net_v_supply";
        let max_attempts = (8 * clusters.len()).max(8) + 1;
        // (ops, f_pts, b_pts, vias)
        let mut done: Option<(Vec<Operation>, Vec<(i64, i64, i64)>, Vec<(i64, i64, i64)>, Vec<(i64, i64)>)> = None;
        let mut last_err = String::new();

        for _ in 0..max_attempts {
            let via_seq_snap = *via_seq;
            let tr_seq_snap = *tr_seq;
            let mut s_ops: Vec<Operation> = Vec::new();
            let mut s_pts: Vec<(i64, i64, i64)> = Vec::new();
            let mut n_vias: Vec<(i64, i64)> = Vec::new();
            let mut conn: Vec<(i64, i64)> = Vec::new();
            let mut cells: Vec<Vec<(usize, usize)>> = Vec::new();
            let mut labels: Vec<String> = Vec::new();
            let mut fail_cluster: Option<usize> = None;

            // Route the F.Cu via stubs for every cluster.
            for (ci, cl) in clusters.iter().enumerate() {
                let Some(&(vx, vy)) = cand_lists[ci].get(cand_idx[ci]) else {
                    fail_cluster = Some(ci);
                    break;
                };
                let mut cconn: Vec<(i64, i64)> = cl.iter().map(|p| (p.x, p.y)).collect();
                let mut ccells: Vec<Vec<(usize, usize)>> = cl.iter().map(|p| pad_cells(p)).collect();
                cconn.push((vx, vy));
                ccells.push(disk_cells(vx, vy, VIA_ANNULUS));
                match route_mst_on(&f_stub_grid, &cconn, &ccells, net_id, width, "F.Cu", tr_seq) {
                    Ok(stubs) => {
                        *via_seq += 1;
                        let vid = format!("via_{via_seq:04}");
                        s_ops.push(Operation::AddVia {
                            via: Via {
                                id: vid,
                                net_id: net_id.to_string(),
                                position: PointUm { x_um: vx, y_um: vy },
                                diameter_um: VIA_DIAM,
                                drill_um: VIA_DRILL,
                                span: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                            },
                        });
                        n_vias.push((vx, vy));
                        s_ops.extend(stubs.ops);
                        s_pts.extend(stubs.pts);
                        conn.push((vx, vy));
                        cells.push(disk_cells(vx, vy, VIA_ANNULUS));
                        labels.push(format!("cluster@{vx},{vy}"));
                    }
                    Err(_) => {
                        fail_cluster = Some(ci);
                        break;
                    }
                }
            }
            if let Some(ci) = fail_cluster {
                *via_seq = via_seq_snap;
                *tr_seq = tr_seq_snap;
                cand_idx[ci] += 1;
                continue;
            }

            // Append PTH points.
            conn.extend(pth_conn.iter().copied());
            cells.extend(pth_cells.iter().cloned());
            labels.extend(pth_labels.iter().cloned());

            if power_net {
                done = Some((s_ops, s_pts, Vec::new(), n_vias));
                break;
            }

            match route_mst_on(&g, &conn, &cells, net_id, width, "B.Cu", tr_seq) {
                Ok(trunk) => {
                    let mut ops = s_ops;
                    ops.extend(trunk.ops);
                    done = Some((ops, s_pts, trunk.pts, n_vias));
                    break;
                }
                Err(e) => {
                    *via_seq = via_seq_snap;
                    *tr_seq = tr_seq_snap;
                    // If the failing MST point is one of this net's cluster vias,
                    // advance that cluster's via candidate and retry; a PTH-pad
                    // failure cannot be fixed by moving a via, so surface it.
                    if let Some(p) = parse_fail_point(&e) {
                        if p < clusters.len() {
                            cand_idx[p] += 1;
                            last_err = e;
                            continue;
                        }
                    }
                    return Err(e);
                }
            }
        }

        match done {
            Some((ops, f_pts, b_pts, n_vias)) => {
                Ok(RouteOut { ops, f_pts, b_pts, vias: n_vias })
            }
            None => Err(if last_err.is_empty() {
                format!("{net_id}: via retry exhausted on B.Cu")
            } else {
                last_err
            }),
        }
    } else {
        // ---- F.Cu: plain MST over all pads. ----
        for p in ps {
            if p.drill_radius.is_some() {
                let (cx, cy) = (p.x + p.hx - 100, p.y);
                conn.push((cx, cy));
                cells.push(pad_cells(p));
            } else {
                conn.push((p.x, p.y));
                cells.push(pad_cells(p));
            }
            labels.push(p.object_ref.clone());
        }
        let mst = route_mst_on(&g, &conn, &cells, net_id, width, "F.Cu", tr_seq)?;
        Ok(RouteOut { ops: mst.ops, f_pts: mst.pts, b_pts: Vec::new(), vias: Vec::new() })
    }
}

/// Result of routing an MST over a set of connection points on one grid.
struct MstOut {
    ops: Vec<Operation>,
    pts: Vec<(i64, i64, i64)>,
}

/// Route a minimum spanning tree over `conn` points (with `cells` reachable
/// cells each) on grid `g`, producing traces on `layer`. Used for both F.Cu
/// local nets and B.Cu trunks / F.Cu via-stub clusters.
fn route_mst_on(
    g: &Grid,
    conn: &[(i64, i64)],
    cells: &[Vec<(usize, usize)>],
    net_id: &str,
    width: i64,
    layer: &str,
    tr_seq: &mut u64,
) -> Result<MstOut, String> {
    let n = conn.len();
    let th = width / 2;

    let mut ops = Vec::new();
    let mut pts: Vec<(i64, i64, i64)> = Vec::new();
    let gw = g.gw;
    let flat = |a: usize, b: usize| b * gw + a;

    // Greedy Steiner (Prim on the grid): grow one connected component, each step
    // routing the nearest unconnected point to ANY cell of the net's already-routed
    // copper (pads + traces + vias), not to a specific pad. This lets a new pin
    // reach the closest part of the net instead of being walled off from one pad.
    let mut connected_pts: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut connected_cells: std::collections::HashSet<usize> = std::collections::HashSet::new();
    connected_pts.insert(0);
    for &(a, b) in &cells[0] {
        if g.cost[flat(a, b)] != BLOCKED {
            connected_cells.insert(flat(a, b));
        }
    }

    while connected_pts.len() < n {
        let mut best: Option<(i64, usize)> = None;
        for p in 0..n {
            if connected_pts.contains(&p) {
                continue;
            }
            let mut dmin = i64::MAX;
            for &q in &connected_pts {
                let d = (conn[p].0 - conn[q].0).abs() + (conn[p].1 - conn[q].1).abs();
                if d < dmin {
                    dmin = d;
                }
            }
            if best.map_or(true, |(bd, _)| dmin < bd) {
                best = Some((dmin, p));
            }
        }
        let Some((_, p)) = best else { break };

        let src_cells: Vec<(usize, usize)> = cells[p]
            .iter()
            .copied()
            .filter(|&(a, b)| g.cost[flat(a, b)] != BLOCKED)
            .collect();
        if src_cells.is_empty() {
            return Err(format!(
                "{net_id} on {layer}: all cells blocked for point {p} at ({},{})",
                conn[p].0, conn[p].1
            ));
        }
        if std::env::var("IMIX_DEBUG_ROUTE").is_ok() && bfs_route(g, &src_cells, &connected_cells).is_none() {
            // Dump a 60x60-cell window around the failing point for diagnosis.
            let ci = conn[p].0 / CELL;
            let cj = conn[p].1 / CELL;
            let gw_i = g.gw as i64;
            let gh_i = g.gh as i64;
            eprintln!(
                "DEBUG {net_id} {layer} point {p} ({},{}) src={} goals={}",
                conn[p].0, conn[p].1, src_cells.len(), connected_cells.len()
            );
            for jj in (cj - 30).max(0)..=(cj + 30).min(gh_i - 1) {
                let mut line = String::new();
                for ii in (ci - 30).max(0)..=(ci + 30).min(gw_i - 1) {
                    let idx = (jj * gw_i + ii) as usize;
                    let c = g.cost[idx];
                    let is_goal = connected_cells.contains(&idx);
                    let ch = if c == BLOCKED { '#' } else if is_goal { 'G' } else if c > 2 { '+' } else { '.' };
                    line.push(ch);
                }
                eprintln!("  y={:>5} |{}|", jj * CELL, line);
            }
        }
        let path = bfs_route(g, &src_cells, &connected_cells).ok_or_else(|| {
            format!(
                "{net_id} on {layer}: no path to net from point {p} ({},{}) src={} net={}",
                conn[p].0,
                conn[p].1,
                src_cells.len(),
                connected_cells.len()
            )
        })?;

        let path_pts: Vec<(i64, i64)> = path
            .iter()
            .map(|&(a, b)| ((a as i64) * CELL + CELL / 2, (b as i64) * CELL + CELL / 2))
            .collect();
        let sp = simplify(&path_pts);
        if sp.len() >= 2 {
            *tr_seq += 1;
            let id = format!("tr_{tr_seq:04}");
            let trace = Trace {
                id,
                net_id: net_id.to_string(),
                layer: layer.to_string(),
                width_um: width,
                start: PointUm { x_um: sp[0].0, y_um: sp[0].1 },
                path: sp[1..]
                    .iter()
                    .map(|&(x, y)| okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: x, y_um: y } })
                    .collect(),
            };
            ops.push(Operation::AddTrace { trace });
            pts.extend(path_pts.iter().map(|&(x, y)| (x, y, th)));
        }

        connected_pts.insert(p);
        for &(a, b) in &src_cells {
            connected_cells.insert(flat(a, b));
        }
        for &(a, b) in &path {
            connected_cells.insert(flat(a, b));
        }
    }
    Ok(MstOut { ops, pts })
}

/// Extract the failing MST point index from a `route_mst_on` error string of the
/// form `"... from point {p} ({x},{y}) src=..."`.
fn parse_fail_point(e: &str) -> Option<usize> {
    let start = e.find("point ")? + "point ".len();
    let rest = &e[start..];
    let end = rest.find(' ')?;
    rest[..end].parse().ok()
}

/// Build a single explicit trace operation (hand-authored copper).
fn h_trace(id: &str, net: &str, layer: &str, width: i64, pts: &[(i64, i64)]) -> Operation {
    let start = PointUm { x_um: pts[0].0, y_um: pts[0].1 };
    let path: Vec<_> = pts[1..]
        .iter()
        .map(|&(x, y)| okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: x, y_um: y } })
        .collect();
    Operation::AddTrace {
        trace: Trace {
            id: id.to_string(),
            net_id: net.to_string(),
            layer: layer.to_string(),
            width_um: width,
            start,
            path,
        },
    }
}

/// Build a single explicit 600/300 through via operation.
fn h_via(id: &str, net: &str, x: i64, y: i64) -> Operation {
    Operation::AddVia {
        via: Via {
            id: id.to_string(),
            net_id: net.to_string(),
            position: PointUm { x_um: x, y_um: y },
            diameter_um: VIA_DIAM,
            drill_um: VIA_DRILL,
            span: vec!["F.Cu".to_string(), "B.Cu".to_string()],
        },
    }
}

/// Rasterize a polyline into ~CELL-spaced obstacle points (x, y, half_width),
/// matching the maze router's own trace-obstacle representation.
fn rasterize(pts: &[(i64, i64)], th: i64) -> Vec<(i64, i64, i64)> {
    let mut out = Vec::new();
    for w in pts.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = ((dx.abs().max(dy.abs()) + CELL - 1) / CELL).max(1);
        for i in 0..=steps {
            let x = x0 + dx * i / steps;
            let y = y0 + dy * i / steps;
            out.push((x, y, th));
        }
    }
    out
}

/// Nets hand-authored as explicit deterministic copper (the connector/edge
/// escapes that the maze router cannot reliably close). Emitted FIRST so the
/// maze router treats them as committed obstacles.
const HAND_NETS: [&str; 7] = ["net_mixout", "net_in_1", "net_in_2", "net_in_3", "net_in_4", "net_v_mid", "net_v_mid_2"];

/// The hand-authored critical nets, as explicit deterministic copper.
///
/// Validated against the PRE-route snapshot via the kernel candidate check; the
/// returned obstacle sets are seeded into the maze router so it routes the
/// remaining nets around these committed traces/vias.
fn hand_authored(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
) -> (Vec<Operation>, Vec<(i64, i64, i64)>, Vec<(i64, i64, i64)>, Vec<(i64, i64)>) {
    let mut ops: Vec<Operation> = Vec::new();
    let mut f_pts: Vec<(i64, i64, i64)> = Vec::new();
    let mut b_pts: Vec<(i64, i64, i64)> = Vec::new();
    let mut vias: Vec<(i64, i64)> = Vec::new();

    fn emit_trace(
        ops: &mut Vec<Operation>,
        f_pts: &mut Vec<(i64, i64, i64)>,
        b_pts: &mut Vec<(i64, i64, i64)>,
        id: &str,
        net: &str,
        layer: &str,
        width: i64,
        pts: &[(i64, i64)],
    ) {
        let rast = rasterize(pts, width / 2);
        if layer == "F.Cu" {
            f_pts.extend_from_slice(&rast);
        } else {
            b_pts.extend_from_slice(&rast);
        }
        ops.push(h_trace(id, net, layer, width, pts));
    }
    fn emit_via(ops: &mut Vec<Operation>, vias: &mut Vec<(i64, i64)>, id: &str, net: &str, x: i64, y: i64) {
        vias.push((x, y));
        ops.push(h_via(id, net, x, y));
    }

    // ---- net_mixout: R26.2 -> via -> OUTPUT1.1..5 (up the right of RV2, no v_mid_2 conflict). ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_mixout_stub", "net_mixout", "F.Cu", 200, &[(7700, 31600), (8200, 31000)]);
    emit_via(&mut ops, &mut vias, "hvia_mixout", "net_mixout", 8200, 31000);
    emit_trace(
        &mut ops, &mut f_pts, &mut b_pts,
        "htr_mixout_trunk", "net_mixout", "B.Cu", 200,
        &[(8200, 31000), (11500, 31000), (11500, 53340), (3810, 53340), (3810, 63500)],
    );

    // ---- net_in_1: INPUT1.1 <- R8.1/R4.2 (left lane through the RV1 gap). ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in1_join", "net_in_1", "F.Cu", 200, &[(21500, 39000), (23500, 40800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in1_stub", "net_in_1", "F.Cu", 200, &[(21500, 39000), (20500, 39000)]);
    emit_via(&mut ops, &mut vias, "hvia_in1", "net_in_1", 20500, 39000);
    emit_trace(
        &mut ops, &mut f_pts, &mut b_pts,
        "htr_in1_trunk", "net_in_1", "B.Cu", 200,
        &[(20500, 39000), (24237, 39000), (24237, 63500), (26200, 63500)],
    );

    // ---- net_in_2: INPUT1.2 <- R7.1/R3.2 (bottom U-route to outer lane x=30000). ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in2_join", "net_in_2", "F.Cu", 200, &[(1500, 39000), (2500, 40800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in2_stub", "net_in_2", "F.Cu", 200, &[(2500, 40800), (3900, 38000)]);
    emit_via(&mut ops, &mut vias, "hvia_in2", "net_in_2", 3900, 38000);
    emit_trace(
        &mut ops, &mut f_pts, &mut b_pts,
        "htr_in2_trunk", "net_in_2", "B.Cu", 200,
        &[(3900, 38000), (3900, 14600), (30000, 14600), (30000, 60960), (26670, 60960)],
    );

    // ---- net_in_3: INPUT1.3 <- R6.1/R1.2 (down the x=24237 gap, lane x=29500). ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in3_join", "net_in_3", "F.Cu", 200, &[(22500, 24300), (23500, 26100)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in3_stub", "net_in_3", "F.Cu", 200, &[(23500, 26100), (24237, 27000)]);
    emit_via(&mut ops, &mut vias, "hvia_in3", "net_in_3", 24237, 27000);
    emit_trace(
        &mut ops, &mut f_pts, &mut b_pts,
        "htr_in3_trunk", "net_in_3", "B.Cu", 200,
        &[(24237, 27000), (24237, 15200), (29500, 15200), (29500, 58420), (26670, 58420)],
    );

    // ---- net_in_4: INPUT1.4 <- R5.1/R2.2 (stub rises over C2, inner lane x=29000). ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in4_join", "net_in_4", "F.Cu", 200, &[(1500, 24300), (2500, 26100)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_in4_stub", "net_in_4", "F.Cu", 200, &[(2500, 26100), (2500, 27200), (6500, 27200)]);
    emit_via(&mut ops, &mut vias, "hvia_in4", "net_in_4", 6500, 27200);
    emit_trace(
        &mut ops, &mut f_pts, &mut b_pts,
        "htr_in4_trunk", "net_in_4", "B.Cu", 200,
        &[(6500, 27200), (7000, 27200), (7000, 27600), (29000, 27600), (29000, 55880), (26670, 55880)],
    );

    // ---- net_v_mid: six via sites joined by a B.Cu spine. ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_s21", "net_v_mid", "F.Cu", 200, &[(25500, 38000), (26400, 38000)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_s22", "net_v_mid", "F.Cu", 200, &[(5100, 37200), (6400, 36600)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_s23", "net_v_mid", "F.Cu", 200, &[(5100, 30000), (5100, 30800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_s24", "net_v_mid", "F.Cu", 200, &[(24500, 28800), (25400, 28800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_s29", "net_v_mid", "F.Cu", 200, &[(20500, 30000), (20500, 28800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_su3", "net_v_mid", "F.Cu", 200, &[(12765, 30365), (11200, 30365)]);
    emit_via(&mut ops, &mut vias, "hvia_vmid_21", "net_v_mid", 26400, 38000);
    emit_via(&mut ops, &mut vias, "hvia_vmid_22", "net_v_mid", 6400, 36600);
    emit_via(&mut ops, &mut vias, "hvia_vmid_23", "net_v_mid", 5100, 30800);
    emit_via(&mut ops, &mut vias, "hvia_vmid_24", "net_v_mid", 25400, 28800);
    emit_via(&mut ops, &mut vias, "hvia_vmid_29", "net_v_mid", 20500, 28800);
    emit_via(&mut ops, &mut vias, "hvia_vmid_u3", "net_v_mid", 11200, 30365);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spine", "net_v_mid", "B.Cu", 200, &[(5100, 29800), (26400, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_a", "net_v_mid", "B.Cu", 200, &[(26400, 38000), (26400, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_b", "net_v_mid", "B.Cu", 200, &[(6400, 36600), (6400, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_b2", "net_v_mid", "B.Cu", 200, &[(5100, 30800), (5100, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_f", "net_v_mid", "B.Cu", 200, &[(11200, 30365), (11200, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_e", "net_v_mid", "B.Cu", 200, &[(20500, 28800), (20500, 29800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vmid_spur_d", "net_v_mid", "B.Cu", 200, &[(25400, 28800), (25400, 29800)]);

    // ---- net_v_mid_2: CH2 midrail. Cluster pads fan out on F.Cu to a left-column
    // via rail (x=1500, clear of in_2 x=3900 and the maze gain-net L). U2.5 is on the
    // far side of the mixout trunk's x=11500 wall, so it hops F.Cu across to a via at
    // x=10800 (via disk clears the B.Cu mixout wall) and joins RV2.1 on B.Cu. ----
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_r22", "net_v_mid_2", "F.Cu", 200, &[(4100, 37200), (1500, 37200)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_r3", "net_v_mid_2", "F.Cu", 200, &[(1500, 40800), (1500, 41800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_c10", "net_v_mid_2", "F.Cu", 200, &[(1500, 42800), (1500, 43800)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_c6", "net_v_mid_2", "F.Cu", 200, &[(4100, 42800), (1500, 45500)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_u25", "net_v_mid_2", "F.Cu", 200, &[(12765, 40905), (10800, 40905)]);
    emit_via(&mut ops, &mut vias, "hvia_vm2_r22", "net_v_mid_2", 1500, 37200);
    emit_via(&mut ops, &mut vias, "hvia_vm2_r3", "net_v_mid_2", 1500, 41800);
    emit_via(&mut ops, &mut vias, "hvia_vm2_c10", "net_v_mid_2", 1500, 43800);
    emit_via(&mut ops, &mut vias, "hvia_vm2_c6", "net_v_mid_2", 1500, 45500);
    emit_via(&mut ops, &mut vias, "hvia_vm2_u25", "net_v_mid_2", 10800, 40905);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_spine", "net_v_mid_2", "B.Cu", 200, &[(1500, 37200), (1500, 45500)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_rv21", "net_v_mid_2", "B.Cu", 200, &[(1500, 44500), (9800, 44500), (9800, 49720)]);
    emit_trace(&mut ops, &mut f_pts, &mut b_pts, "htr_vm2_u25t", "net_v_mid_2", "B.Cu", 200, &[(10800, 40905), (9800, 40905), (9800, 44500)]);

    // Validate the whole hand-authored batch through the kernel candidate check.
    let cands: Vec<CandidateCopper> = ops
        .iter()
        .map(|op| match op {
            Operation::AddTrace { trace } => CandidateCopper::Trace(trace.clone()),
            Operation::AddVia { via } => CandidateCopper::Via(via.clone()),
            _ => unreachable!("hand-authored ops are only traces and vias"),
        })
        .collect();
    let req = CandidateCheckRequest { candidates: cands, ignore_objects: vec![], strict_rules: true };
    match check_candidates(snap, catalog, &req) {
        Ok(resp) if resp.legal => {}
        Ok(resp) => {
            eprintln!("HAND-AUTHORED ILLEGAL ({} collisions, {} diagnostics):", resp.collisions.len(), resp.diagnostics.len());
            for c in &resp.collisions {
                eprintln!("  collision {} on {} @ ({},{})", c.object_ref, c.layer, c.point.x_um, c.point.y_um);
            }
            for d in &resp.diagnostics {
                eprintln!("  diag {}: {} [objects: {:?}]", d.code, d.message, d.objects);
            }
            std::process::exit(2);
        }
        Err(e) => {
            eprintln!("HAND-AUTHORED candidate check error: {e}");
            std::process::exit(2);
        }
    }

    (ops, f_pts, b_pts, vias)
}

/// Build all routing operations for the easy nets (local nets on F.Cu, long
/// nets on B.Cu with 600/300 µm through vias). The hand-authored critical nets
/// are committed first and passed in as initial obstacles.
fn route_ops(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
    classes: &BTreeMap<String, &'static str>,
    init_f: Vec<(i64, i64, i64)>,
    init_b: Vec<(i64, i64, i64)>,
    init_vias: Vec<(i64, i64)>,
) -> Vec<Operation> {
    let (pads, holes) = collect_pads(snap, catalog);
    let mut net_pads: BTreeMap<String, Vec<PadInfo>> = BTreeMap::new();
    for p in &pads {
        if let Some(n) = &p.net_id {
            net_pads.entry(n.clone()).or_default().push(p.clone());
        }
    }

    let span = |n: &String| -> i64 {
        let ps = &net_pads[n];
        let minx = ps.iter().map(|p| p.x).min().unwrap_or(0);
        let maxx = ps.iter().map(|p| p.x).max().unwrap_or(0);
        let miny = ps.iter().map(|p| p.y).min().unwrap_or(0);
        let maxy = ps.iter().map(|p| p.y).max().unwrap_or(0);
        (maxx - minx) + (maxy - miny)
    };

    // Long/global nets route on B.Cu (with via fanout); everything local on F.Cu.
    let mut f_nets: Vec<String> = Vec::new();
    let mut b_nets: Vec<String> = Vec::new();
    for n in net_pads.keys() {
        if is_b_net(n) {
            b_nets.push(n.clone());
        } else {
            f_nets.push(n.clone());
        }
    }
    // F.Cu: gap-crossing feedback nets first, then the rest.
    f_nets.sort_by_key(|n| (f_phase(n), span(n), n.clone()));
    // B.Cu order (claimed resource is scarce, so claim in priority order):
    //   0. pot-terminal nets (v_mid_1..4, gain_top/wiper) — pots are the only
    //      B-side parts, so the terminal rows are empty and must be claimed first.
    //   1. connector/mix trunks (in_*, v_mid, mix_sum_inv, mixout) — the 5-pin
    //      header is a solid wall with 740um inter-pad gaps, so these must escape
    //      around the pin-5 end before anything else walls them in.
    //   2. power trunks (gnd, v_supply) LAST — they anchor to the In1/In2 planes
    //      and attach anywhere via route-to-net.
    b_nets.sort_by_key(|n| {
        let phase: u8 = if n.starts_with("net_v_mid_") || n.contains("gain_top") || n.contains("gain_wiper") {
            0
        } else if n.starts_with("net_in_") || n == "net_v_mid" || n == "net_mix_sum_inv" || n == "net_mixout" {
            1
        } else {
            2 // net_gnd, net_v_supply
        };
        let s = span(n);
        let span_key = if phase == 0 { s } else { std::i64::MAX - s };
        (phase, span_key, n.clone())
    });

    let mut ops: Vec<Operation> = Vec::new();
    let mut prev_f: Vec<(i64, i64, i64)> = init_f;
    let mut prev_b: Vec<(i64, i64, i64)> = init_b;
    let mut vias: Vec<(i64, i64)> = init_vias;
    let mut tr_seq = 0u64;
    let mut via_seq = 0u64;
    let mut failures: Vec<String> = Vec::new();

    // F.Cu locals first (clean board), then B.Cu nets (pot-terminal first, then
    // trunks) weave their via fanouts around the already-routed F.Cu copper and
    // the hand-authored critical nets.
    for net_id in f_nets.iter().chain(b_nets.iter()) {
        if HAND_NETS.contains(&net_id.as_str()) {
            continue; // hand-authored in `hand_authored`
        }
        let layer = if is_b_net(net_id) { "B.Cu" } else { "F.Cu" };
        let mut ps = net_pads[net_id].clone();
        ps.sort_by_key(|p| (p.y, p.x, p.object_ref.clone()));
        let width = width_for(classes.get(net_id.as_str()).copied().unwrap_or("audio"));
        match route_net(net_id, &ps, width, &pads, &holes, &prev_f, &prev_b, &vias, &mut tr_seq, &mut via_seq, layer) {
            Ok(out) => {
                ops.extend(out.ops);
                prev_f.extend(out.f_pts);
                prev_b.extend(out.b_pts);
                vias.extend(out.vias);
            }
            Err(msg) => {
                eprintln!("ROUTE FAIL: {msg}");
                failures.push(net_id.clone());
            }
        }
    }

    if std::env::var("IMIX_DEBUG_BCU").is_ok() {
        dump_bcu_ascii(&ops, &pads, &vias);
    }

    if !failures.is_empty() {
        eprintln!("unroutable nets ({}): {:?}", failures.len(), failures);
        std::process::exit(2);
    }

    ops
}

/// Debug-only: render B.Cu copper (PTH pads, vias, B.Cu traces) as ASCII.
fn dump_bcu_ascii(ops: &[Operation], pads: &[PadInfo], vias: &[(i64, i64)]) {
    const CS: i64 = 200;
    let gw = (BOARD_W / CS) as usize + 1;
    let gh = (BOARD_H / CS) as usize + 1;
    let mut grid = vec![b'.'; gw * gh];
    let set = |grid: &mut Vec<u8>, x: i64, y: i64| {
        let i = (x / CS) as usize;
        let j = (y / CS) as usize;
        if i < gw && j < gh {
            grid[j * gw + i] = b'#';
        }
    };
    for p in pads {
        if p.drill_radius.is_some() {
            for dy in (-p.hy..=p.hy).step_by(100) {
                for dx in (-p.hx..=p.hx).step_by(100) {
                    set(&mut grid, p.x + dx, p.y + dy);
                }
            }
        }
    }
    for &(vx, vy) in vias {
        for dy in (-VIA_ANNULUS..=VIA_ANNULUS).step_by(100) {
            for dx in (-VIA_ANNULUS..=VIA_ANNULUS).step_by(100) {
                set(&mut grid, vx + dx, vy + dy);
            }
        }
    }
    for op in ops {
        if let Operation::AddTrace { trace } = op {
            if trace.layer == "B.Cu" {
                let mut prev = (trace.start.x_um, trace.start.y_um);
                set(&mut grid, prev.0, prev.1);
                for seg in &trace.path {
                    let to = match seg {
                        okpcb_contracts::wire::LineOrArcSegment::Line { to } => (to.x_um, to.y_um),
                        _ => continue,
                    };
                    let dx = to.0 - prev.0;
                    let dy = to.1 - prev.1;
                    let steps = ((dx.abs().max(dy.abs()) + 100 - 1) / 100).max(1);
                    for k in 0..=steps {
                        let x = prev.0 + dx * k / steps;
                        let y = prev.1 + dy * k / steps;
                        set(&mut grid, x, y);
                    }
                    prev = to;
                }
            }
        }
    }
    let mut out = String::new();
    for j in (0..gh).rev() {
        let y = (j as i64) * CS;
        out.push_str(&format!("{y:5} "));
        for i in 0..gw {
            out.push(grid[j * gw + i] as char);
        }
        out.push('\n');
    }
    eprintln!("BCU ASCII (CS=200, y descending):\n{out}");
}

/// Build the inner-plane closure operations from the POST-ROUTE snapshot, so
/// every foreign via gets an antipad and every same-net via connects to its
/// plane (planes must never be built from the pre-route copper).
fn plane_ops(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
) -> Vec<Operation> {
    let gnd_aps = antipads(snap, catalog, "net_gnd");
    let vsupply_aps = antipads(snap, catalog, "net_v_supply");
    vec![
        Operation::AddZoneIntent { zone_intent: zone_intent("zone_gnd_in1", "net_gnd", "In1.Cu") },
        Operation::AddZoneIntent { zone_intent: zone_intent("zone_v_supply_in2", "net_v_supply", "In2.Cu") },
        Operation::AddRegion { region: plane_region("region_gnd_in1", "zone_gnd_in1", "net_gnd", "In1.Cu", &gnd_aps) },
        Operation::AddRegion { region: plane_region("region_v_supply_in2", "zone_v_supply_in2", "net_v_supply", "In2.Cu", &vsupply_aps) },
    ]
}

fn zone_intent(id: &str, net_id: &str, layer: &str) -> ZoneIntent {
    ZoneIntent {
        id: id.to_string(),
        net_id: net_id.to_string(),
        layer: layer.to_string(),
        boundary: okpcb_contracts::wire::PolygonUm {
            rings: vec![vec![
                PointUm { x_um: 500, y_um: 500 },
                PointUm { x_um: 29980, y_um: 500 },
                PointUm { x_um: 29980, y_um: 68080 },
                PointUm { x_um: 500, y_um: 68080 },
            ]],
        },
        clearance_um: 200,
        priority: 0,
        thermal: okpcb_contracts::wire::ZoneThermal::Thermal { spoke_count: 4, spoke_width_um: 250, gap_um: 200, angle_offset_mdeg: 0 },
    }
}

/// Build a plane region: outer ring inset from the board, with square antipad holes.
fn plane_region(id: &str, zone_id: &str, net_id: &str, layer: &str, antipads: &[(i64, i64, i64)]) -> ConductiveRegion {
    let mut rings: Vec<Vec<PointUm>> = vec![vec![
        PointUm { x_um: 500, y_um: 500 },
        PointUm { x_um: 29980, y_um: 500 },
        PointUm { x_um: 29980, y_um: 68080 },
        PointUm { x_um: 500, y_um: 68080 },
    ]];
    for &(cx, cy, half) in antipads {
        // Square hole (CCW winding not required for holes; kernel tolerates).
        rings.push(vec![
            PointUm { x_um: cx - half, y_um: cy - half },
            PointUm { x_um: cx + half, y_um: cy - half },
            PointUm { x_um: cx + half, y_um: cy + half },
            PointUm { x_um: cx - half, y_um: cy + half },
        ]);
    }
    ConductiveRegion { id: id.to_string(), zone_intent_id: Some(zone_id.to_string()), net_id: net_id.to_string(), layer: layer.to_string(), rings }
}

/// Compute antipad obstacles for a plane: every foreign-net PTH pad, every NPTH
/// hole, and every foreign via. Returns (center_x, center_y, half_size_um).
fn antipads(snap: &okpcb_contracts::wire::ProjectSnapshot, catalog: &AssetCatalog, plane_net: &str) -> Vec<(i64, i64, i64)> {
    let stackup = snap.board.stackup.layer_names();
    let mut out = Vec::new();
    for part in &snap.circuit.parts {
        let Some(placement) = snap.board.placements.iter().find(|p| p.part_id == part.id) else { continue };
        let Ok(fp) = okpcb_core::board::operations::resolve_part_footprint(part, catalog) else { continue };
        let Ok(resolved) = resolve_footprint(&fp, &part.id, placement, &stackup) else { continue };
        let pt = catalog.resolve_part_type(&part.part_type).unwrap();
        let variant = pt.package_variants.iter().find(|v| v.id == part.package_variant_id).unwrap();
        let mut pad_net: BTreeMap<String, String> = BTreeMap::new();
        for entry in &variant.pin_pad_map {
            let net_id = snap.circuit.nets.iter()
                .find(|n| n.pins.iter().any(|p| p.part_id == part.id && p.pin_number == entry.pin_number))
                .map(|n| n.id.clone());
            if let Some(n) = &net_id {
                for pn in &entry.pad_numbers { pad_net.insert(pn.clone(), n.clone()); }
            }
        }
        for pad in &resolved.pads {
            let net = pad_net.get(&pad.number).cloned();
            if pad.kind == "pth" {
                // Foreign PTH pad -> antipad. Same-net -> leave solid (plane connects).
                if net.as_deref() != Some(plane_net) {
                    // half = (pad diameter + 400)/2. Pad diameter read from shape.
                    let d = pad.copper.first().and_then(|a| match &a.shape {
                        okpcb_core::geometry::ResolvedShape::Circle { diameter_um, .. } => Some(*diameter_um),
                        _ => None,
                    }).unwrap_or(1700);
                    out.push((pad.center.x_um, pad.center.y_um, (d + 400) / 2));
                }
            } else if pad.kind == "npth" {
                // Netless hole -> antipad.
                let d = pad.drill.as_ref().map(|dr| match &dr.kind {
                    okpcb_core::footprint::resolved::ResolvedDrillKind::Round { diameter_um, .. } => *diameter_um,
                    _ => 1200,
                }).unwrap_or(1200);
                out.push((pad.center.x_um, pad.center.y_um, (d + 400) / 2));
            }
        }
    }
    // Vias.
    for via in &snap.board.copper.vias {
        if via.net_id != plane_net {
            out.push((via.position.x_um, via.position.y_um, (via.diameter_um + 400) / 2));
        }
    }
    out.sort();
    out.dedup();
    out
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    let footprints = build_footprints();
    let fp_map: BTreeMap<String, Value> = footprints.iter().map(|f| (f["id"].as_str().unwrap().to_string(), f.clone())).collect();
    let part_types = build_part_types(&fp_map);

    let mut catalog = AssetCatalog::new();
    for fp in &footprints {
        catalog.insert(AssetKind::Footprint, fp["id"].as_str().unwrap(), 1, fp.clone());
    }
    for pt_ in &part_types {
        catalog.insert(AssetKind::PartType, pt_["id"].as_str().unwrap(), 1, pt_.clone());
    }

    let parts = part_specs();
    let nets = net_specs();
    let classes: BTreeMap<String, &'static str> = nets.iter().map(|n| (n.id.to_string(), n.class)).collect();
    let pt_by_id: BTreeMap<&str, &Value> = part_types.iter().map(|p| (p["id"].as_str().unwrap(), p)).collect();

    let mut snap = new("proj_imix", "IMIX independent rebuild");

    // ---- Stage B: board config + circuit ----
    let mut ops: Vec<Operation> = Vec::new();
    ops.push(Operation::SetOutline { outline: okpcb_contracts::wire::BoardOutline { contours: vec![
        okpcb_contracts::wire::OutlineContour {
            id: "outline".into(), kind: "outer".into(),
            start: PointUm { x_um: 0, y_um: 0 },
            segments: vec![
                okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 30480, y_um: 0 } },
                okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 30480, y_um: 68580 } },
                okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 0, y_um: 68580 } },
                okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 0, y_um: 0 } },
            ],
        },
    ]}});
    ops.push(Operation::SetStackup { stackup: okpcb_contracts::wire::Stackup {
        board_thickness_um: 1600,
        layers: vec![
            okpcb_contracts::wire::StackupLayer { name: "F.Cu".into(), kind: "copper".into(), thickness_um: 35 },
            okpcb_contracts::wire::StackupLayer { name: "In1.Cu".into(), kind: "copper".into(), thickness_um: 35 },
            okpcb_contracts::wire::StackupLayer { name: "In2.Cu".into(), kind: "copper".into(), thickness_um: 35 },
            okpcb_contracts::wire::StackupLayer { name: "B.Cu".into(), kind: "copper".into(), thickness_um: 35 },
        ],
    }});
    ops.push(Operation::SetRules { rules: okpcb_contracts::wire::RuleSet {
        copper: okpcb_contracts::wire::CopperRules { min_track_width_um: 200, min_clearance_um: 200, min_edge_clearance_um: 200, min_region_width_um: 200 },
        vias: okpcb_contracts::wire::ViaRules { min_diameter_um: 600, min_drill_um: 300, min_annular_ring_um: 150 },
        drills: okpcb_contracts::wire::DrillRules { min_pth_drill_um: 300, min_npth_drill_um: 300, min_slot_width_um: 500, min_hole_to_hole_um: 500, min_copper_to_hole_um: 200, min_hole_to_edge_um: 300 },
        mask: okpcb_contracts::wire::MaskRules { min_sliver_um: 100, min_expansion_um: 0 },
        silk: okpcb_contracts::wire::SilkRules { min_width_um: 100, min_clearance_to_mask_um: 100 },
        placement: okpcb_contracts::wire::PlacementRules { courtyard_clearance_um: 200, component_to_edge_um: 200 },
    }});
    ops.push(Operation::AddNetClass { net_class: NetClass { id: "audio".into(), track_width_um: 200, clearance_um: 200, via_diameter_um: 600, via_drill_um: 300, layer_preference: vec!["F.Cu".into(), "B.Cu".into()] }});
    ops.push(Operation::AddNetClass { net_class: NetClass { id: "power".into(), track_width_um: 400, clearance_um: 200, via_diameter_um: 600, via_drill_um: 300, layer_preference: vec!["F.Cu".into(), "In1.Cu".into(), "In2.Cu".into(), "B.Cu".into()] }});
    for spec in &parts {
        let ptv = pt_by_id[spec.pt];
        let aref = AssetRef { id: ptv["id"].as_str().unwrap().into(), version: 1, digest: ptv["digest"].as_str().unwrap().into() };
        ops.push(Operation::AddPart { part: CircuitPart { id: spec.id.to_string(), reference: spec.reference.to_string(), value: spec.value.to_string(), part_type: aref, package_variant_id: spec.variant.to_string() }});
    }
    for net in &nets {
        ops.push(Operation::AddNet { net: Net { id: net.id.to_string(), name: net.name.to_string(), net_class_id: net.class.to_string(), pins: net.pins.iter().map(|&(pid, pn)| PinRef { part_id: pid.to_string(), pin_number: pn.to_string() }).collect() }});
    }
    ops.push(Operation::SetNoConnect { pin: PinRef { part_id: "part_input1".into(), pin_number: "5".into() }, present: true });

    let env = OperationEnvelope { op_id: "op_imix_board_circuit_001".into(), author: "gen".into(), expected_revision: 0, strict_drc: false, operations: ops };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce circuit").snapshot;

    // ---- Stage C: placement ----
    let place = placement();
    let mut place_ops = Vec::new();
    for spec in &parts {
        let (x, y, rot, side) = place[spec.id];
        place_ops.push(Operation::PlacePart { part_id: spec.id.to_string(), position: PointUm { x_um: x, y_um: y }, rotation_mdeg: rot, side: side.to_string() });
    }
    let env = OperationEnvelope { op_id: "op_imix_placement_001".into(), author: "gen".into(), expected_revision: snap.revision, strict_drc: false, operations: place_ops };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce placement").snapshot;

    let collisions = verify_no_pad_collisions(&snap, &catalog);
    if !collisions.is_empty() {
        for c in collisions.iter().take(40) {
            eprintln!("COLLISION: {c}");
        }
        eprintln!("total collisions: {}", collisions.len());
        std::process::exit(2);
    }

    // ---- Stage D: routing (traces + vias), then planes from post-route copper ----
    // Hand-authored critical nets first (validated against the clean pre-route
    // snapshot), then the maze router closes the remaining easy nets around them.
    let (hand_ops, hand_f, hand_b, hand_vias) = hand_authored(&snap, &catalog);
    let route = route_ops(&snap, &catalog, &classes, hand_f, hand_b, hand_vias);
    let mut all_route = hand_ops;
    all_route.extend(route);
    let env = OperationEnvelope { op_id: "op_imix_routing_001".into(), author: "gen".into(), expected_revision: snap.revision, strict_drc: false, operations: all_route };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce routing").snapshot;

    let planes = plane_ops(&snap, &catalog);
    let env = OperationEnvelope { op_id: "op_imix_planes_001".into(), author: "gen".into(), expected_revision: snap.revision, strict_drc: false, operations: planes };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce planes").snapshot;

    // ---- Stage E: fab ----
    let mut fab_ops = Vec::new();
    for spec in &parts {
        fab_ops.push(Operation::SetFabPart { fab_part: json!({ "part_id": spec.id, "lcsc_part": null, "dnp": false, "rotation_offset_mdeg": 0 }) });
    }
    let env = OperationEnvelope { op_id: "op_imix_fab_001".into(), author: "gen".into(), expected_revision: snap.revision, strict_drc: false, operations: fab_ops };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce fab").snapshot;

    let checks = compute_checks(&snap, &catalog);
    println!("revision: {}", snap.revision);
    println!("ERC: {} ({})", checks.erc.status, checks.erc.errors.len());
    println!("placement: {} ({})", checks.placement.status, checks.placement.errors.len());
    println!("DRC: {} ({})", checks.drc.status, checks.drc.errors.len());
    println!("route: {} unrouted={} airwires={}", checks.route.status, checks.route.unrouted_nets.len(), checks.route.airwires);
    println!("fab: {} (err={}, warn={})", checks.fab.status, checks.fab.errors.len(), checks.fab.warnings.len());

    for e in &checks.erc.errors { println!("  ERC {}: {}", e.code, e.message); }
    for e in &checks.placement.errors { println!("  PLACE {}: {}", e.code, e.message); }
    for e in &checks.drc.errors { println!("  DRC {}: {} @ {:?}", e.code, e.message, e.location); }
    for e in &checks.fab.errors { println!("  FAB {}: {}", e.code, e.message); }
}
