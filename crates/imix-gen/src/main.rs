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
    AssetRef, CircuitPart, ConductiveRegion, Net, NetClass, Operation, OperationEnvelope, PinRef,
    PointUm, Trace, Via, ZoneIntent,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::checks::compute_checks;
use okpcb_core::empty_project::new;
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_core::reducer::reduce_batch;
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
        pads.push(json!({
            "number": "9", "kind": "smd",
            "at": { "x_um": 0, "y_um": 0 }, "rotation_mdeg": 0,
            "shape": { "kind": "rect", "size": { "w_um": 2290, "h_um": 3000 } },
            "copper": { "mode": "surface", "layer": "*.Cu" },
            "mask_layers": ["*.Mask"], "paste_layers": [],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null, "zone_connect": "solid", "thermal": null
        }));
        out.push(finish_footprint(
            "fp-soic8-ep-3p9x4p9-p127", "SOIC-8 EP 3.9x4.9mm 1.27mm pitch", pads,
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
    // Three columns per side (left 2000/5000/8000, right 22500/25500/28500) so
    // each channel spans ~3 rows and the board has breathing room. Feedback R+C
    // are stacked in the same column (inv/out pads align vertically). Gain and
    // wiper resistors sit nearest their pot terminal.
    //
    // ---- CH3 (bottom-right, U1A; op pins x=17715). RV3 terminals y=21018.
    f(&mut m, "part_r9", 25500, 25000);  // fb R (inv/out)
    f(&mut m, "part_c1", 25500, 27000);  // fb C (inv/out)
    f(&mut m, "part_r6", 22500, 25000);  // in (in_3/inv)
    f(&mut m, "part_r1", 22500, 27000);  // bias (v_mid_3/in_3)
    f(&mut m, "part_r13", 28500, 23200); // gain (out/pot3)
    f(&mut m, "part_r17", 28500, 25200); // wiper (pot2/sum)
    f(&mut m, "part_r24", 25500, 29000); // mid (v_mid_3/v_mid)
    f(&mut m, "part_c9", 22500, 29000);  // 10u decouple
    f(&mut m, "part_c12", 28500, 27200); // 0.1u decouple
    // ---- CH4 (bottom-left, U1B; op pins x=12765). RV4 terminals y=21018.
    f(&mut m, "part_r10", 5000, 25000);
    f(&mut m, "part_c2", 5000, 27000);
    f(&mut m, "part_r5", 2000, 25000);
    f(&mut m, "part_r2", 2000, 27000);
    f(&mut m, "part_r14", 8000, 23200);
    f(&mut m, "part_r18", 8000, 25200);
    f(&mut m, "part_r23", 5000, 29000);
    f(&mut m, "part_c8", 2000, 29000);
    f(&mut m, "part_c11", 8000, 27200);
    // ---- U3 summing (left, U3A) + VREF (right, U3B).
    f(&mut m, "part_r25", 8000, 31800);
    f(&mut m, "part_r26", 5000, 31800);
    f(&mut m, "part_c13", 2000, 31800);
    f(&mut m, "part_r29", 22500, 31800);
    f(&mut m, "part_r27", 25500, 31800);
    f(&mut m, "part_r28", 28500, 31800);
    f(&mut m, "part_c15", 22500, 34000);
    f(&mut m, "part_c18", 25500, 34000);
    f(&mut m, "part_c16", 28500, 36200); // 1206 VREF bulk
    // ---- CH1 (top-right, U2A; op pins x=17715). RV1 terminals y=49720.
    f(&mut m, "part_r11", 25500, 37200); // fb R (inv/out)
    f(&mut m, "part_c3", 25500, 39200);  // fb C (inv/out)
    f(&mut m, "part_r8", 22500, 37200);  // in (in_1/inv)
    f(&mut m, "part_r4", 22500, 39200);  // bias (v_mid_1/in_1)
    f(&mut m, "part_r15", 28500, 44000); // gain (out/pot3)
    f(&mut m, "part_r19", 28500, 41600); // wiper (pot2/sum)
    f(&mut m, "part_r21", 25500, 41600); // mid (v_mid_1/v_mid)
    f(&mut m, "part_c5", 22500, 41600);  // 10u decouple
    f(&mut m, "part_c7", 28500, 39200);  // 0.1u decouple
    // ---- CH2 (top-left, U2B; op pins x=12765). RV2 terminals y=49720.
    f(&mut m, "part_r12", 5000, 37200);
    f(&mut m, "part_c4", 5000, 39200);
    f(&mut m, "part_r7", 2000, 37200);
    f(&mut m, "part_r3", 2000, 39200);
    f(&mut m, "part_r16", 8000, 44000);
    f(&mut m, "part_r20", 8000, 41600);
    f(&mut m, "part_r22", 5000, 41600);
    f(&mut m, "part_c6", 2000, 41600);
    f(&mut m, "part_c10", 8000, 39200);
    // ---- Supply decoupling + VREF bulk cap, in pot-clear spots.
    // c16 (1206) top-right between the RV1 support holes; c14 (U2) / c17 (U1).
    f(&mut m, "part_c14", 22500, 47200);
    f(&mut m, "part_c17", 8000, 34000);
    f(&mut m, "part_c16", 24000, 45200);
    m
}

// ---------------------------------------------------------------------------
// Routing (deterministic obstacle-aware maze router on F.Cu)
// ---------------------------------------------------------------------------

const CELL: i64 = 200;
const BOARD_W: i64 = 30480;
const BOARD_H: i64 = 68580;
const CLEARANCE: i64 = 200;
const COPPER_TO_HOLE: i64 = 200;
const VIA_DIAM: i64 = 600;
const VIA_DRILL: i64 = 300;
const VIA_ANNULUS: i64 = VIA_DIAM / 2;

/// The via position for an SMD pad that must transition to B.Cu: fanned outward
/// (away from the footprint origin) just beyond the pad edge + clearance. The
/// connection point (for both the F.Cu stub and the B.Cu trace) is the via
/// center, which sits inside the reserved-via exclusion zone.
fn via_pos(p: &PadInfo) -> (i64, i64) {
    let half_fan = if p.fan_x != 0 { p.hx } else { p.hy };
    let off = half_fan + CLEARANCE + VIA_ANNULUS;
    (p.x + p.fan_x * off, p.y + p.fan_y * off)
}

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
fn choose_via(p: &PadInfo, g: &Grid) -> Option<(i64, i64)> {
    let gw = g.gw as i64;
    let gh = g.gh as i64;
    let pi = (p.x / CELL) as i64;
    let pj = (p.y / CELL) as i64;
    // Search expanding rings up to ~3mm.
    for r in 0i64..=15 {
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
                    return Some((vx, vy));
                }
            }
        }
    }
    None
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
    /// Unit fanout direction (away from the footprint origin) for SMD→via stubs.
    fan_x: i64,
    fan_y: i64,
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
            // Fanout direction: dominant axis away from the placement (footprint)
            // origin, so dense SMD pads fan outward instead of into each other.
            let dx = pad.center.x_um - placement.position.x_um;
            let dy = pad.center.y_um - placement.position.y_um;
            let (fan_x, fan_y) = if dx.abs() >= dy.abs() {
                (dx.signum(), 0)
            } else {
                (0, dy.signum())
            };
            pads.push(PadInfo {
                object_ref: okpcb_contracts::wire::pad_object_ref(&part.id, &pad.number),
                net_id: pad_net.get(&pad.number).cloned(),
                x: pad.center.x_um,
                y: pad.center.y_um,
                hx,
                hy,
                drill_radius,
                fan_x,
                fan_y,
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

/// Long/global nets that route on B.Cu with via fanout. Everything else stays
/// on F.Cu. Explicit list (not a span heuristic) so the layer assignment is
/// stable and matches the functional intent.
///
/// GND and V_SUPPLY route on F.Cu: their SMD caps are clustered near the op-amps
/// and connect to the GND1/V_SUPPLY1 PTH headers (reachable on F.Cu), so they
/// need ZERO vias. The channel "gain" nets (R↔pot terminal) also route on F.Cu
/// (pot terminals are PTH). Only the genuinely board-spanning signal trunks go
/// on B.Cu.
fn is_b_net(n: &str) -> bool {
    matches!(
        n,
        "net_gnd"
            | "net_v_supply"
            | "net_v_mid"
            | "net_in_1"
            | "net_in_2"
            | "net_in_3"
            | "net_in_4"
            | "net_mixout"
            | "net_mix_sum_inv"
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

/// The trace connection point for a pad: center for SMD, annular ring (+X) for PTH.
fn connection_point(pad: &PadInfo) -> (i64, i64) {
    match pad.drill_radius {
        Some(_) => (pad.x + pad.hx - 50, pad.y),
        None => (pad.x, pad.y),
    }
}

fn cell_of(x: i64, y: i64) -> (usize, usize) {
    ((x / CELL) as usize, (y / CELL) as usize)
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

/// Debug: report what blocks a pad's connection cell on the current layer.
fn why_blocked(
    pad: &PadInfo,
    on_b: bool,
    pads: &[PadInfo],
    holes: &[(i64, i64, i64)],
    vias: &[(i64, i64)],
    prev_traces: &[(i64, i64, i64)],
    th: i64,
) -> String {
    let (cx, cy) = if pad.drill_radius.is_some() || !on_b {
        (pad.x, pad.y)
    } else {
        via_pos(pad)
    };
    let mut out = Vec::new();
    for &(hx, hy, hr) in holes {
        let d = (hx - cx).abs() + (hy - cy).abs();
        if d <= hr + COPPER_TO_HOLE + th + CELL {
            out.push(format!("hole@({hx},{hy}) r={hr}"));
        }
    }
    for &(vx, vy) in vias {
        let d = (vx - cx).abs() + (vy - cy).abs();
        if d <= VIA_ANNULUS + CLEARANCE + th + CELL {
            out.push(format!("via@({vx},{vy})"));
        }
    }
    for p in pads {
        if p.object_ref == pad.object_ref {
            continue;
        }
        if on_b && p.drill_radius.is_none() {
            continue;
        }
        let dx = (p.x - cx).abs();
        let dy = (p.y - cy).abs();
        if dx <= p.hx + CLEARANCE + th + CELL && dy <= p.hy + CLEARANCE + th + CELL {
            out.push(format!("pad {}@({},{}) hx={} hy={}", p.object_ref, p.x, p.y, p.hx, p.hy));
        }
    }
    for &(tx, ty, pt_th) in prev_traces {
        let d = (tx - cx).abs() + (ty - cy).abs();
        if d <= pt_th + CLEARANCE + th + CELL {
            out.push(format!("trace@({tx},{ty})"));
        }
    }
    if out.is_empty() {
        "no obvious blocker".to_string()
    } else {
        out.join("; ")
    }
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

    // For B.Cu SMD fanout, via placement must clear copper on BOTH layers (the
    // via spans F.Cu..B.Cu). Build a separate via-clearance grid that marks ALL
    // pads (no same-net skip) plus holes, prior vias, and BOTH F.Cu and B.Cu
    // traces (a via's F.Cu disk must clear F.Cu traces and its B.Cu disk must
    // clear B.Cu traces).
    let via_grid = if on_b {
        let mut both = Vec::with_capacity(prev_f.len() + prev_b.len());
        both.extend_from_slice(prev_f);
        both.extend_from_slice(prev_b);
        build_grid(pads, holes, &both, vias, "", th, false)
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

        for cl in &clusters {
            // Shared via site: nearest clear cell to the cluster centroid.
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
                fan_x: 0,
                fan_y: 0,
            };
            let (vx, vy) = choose_via(&anchor, &via_grid)
                .ok_or_else(|| format!("{net_id}: no via site near ({cx},{cy}) on B.Cu"))?;
            *via_seq += 1;
            let vid = format!("via_{via_seq:04}");
            stub_ops.push(Operation::AddVia {
                via: Via {
                    id: vid,
                    net_id: net_id.to_string(),
                    position: PointUm { x_um: vx, y_um: vy },
                    diameter_um: VIA_DIAM,
                    drill_um: VIA_DRILL,
                    span: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                },
            });
            new_vias.push((vx, vy));

            // Route F.Cu stubs: MST over the cluster pads + the via site, on F.Cu.
            let mut cconn: Vec<(i64, i64)> = cl.iter().map(|p| (p.x, p.y)).collect();
            let mut ccells: Vec<Vec<(usize, usize)>> = cl.iter().map(|p| pad_cells(p)).collect();
            cconn.push((vx, vy));
            ccells.push(disk_cells(vx, vy, VIA_ANNULUS));
            let stubs = route_mst_on(&f_stub_grid, &cconn, &ccells, net_id, width, "F.Cu", tr_seq)?;
            stub_ops.extend(stubs.ops);
            stub_pts.extend(stubs.pts);

            // The via site is this cluster's B.Cu connection point.
            conn.push((vx, vy));
            cells.push(disk_cells(vx, vy, VIA_ANNULUS));
            labels.push(format!("cluster@{vx},{vy}"));
        }

        for p in pth {
            let (cx2, cy2) = (p.x + p.hx - 100, p.y);
            conn.push((cx2, cy2));
            cells.push(pad_cells(p));
            labels.push(p.object_ref.clone());
        }

        // B.Cu trunk: MST over the shared via sites + PTH connection points.
        let trunk = route_mst_on(&g, &conn, &cells, net_id, width, "B.Cu", tr_seq)?;
        let mut ops = stub_ops;
        ops.extend(trunk.ops);
        Ok(RouteOut { ops, f_pts: stub_pts, b_pts: trunk.pts, vias: new_vias })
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
    // MST over connection points.
    let mut edges: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let d = (conn[i].0 - conn[j].0).abs() + (conn[i].1 - conn[j].1).abs();
            edges.push((d, i, j));
        }
    }
    edges.sort();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            let r = find(parent, parent[x]);
            parent[x] = r;
        }
        parent[x]
    }
    let mut mst: Vec<(usize, usize)> = Vec::new();
    for (_, i, j) in edges {
        let ri = find(&mut parent, i);
        let rj = find(&mut parent, j);
        if ri != rj {
            parent[rj] = ri;
            mst.push((i, j));
        }
    }

    let mut ops = Vec::new();
    let mut pts: Vec<(i64, i64, i64)> = Vec::new();
    let gw = g.gw;
    for (i, j) in &mst {
        let src_cells: Vec<(usize, usize)> = cells[*i]
            .iter()
            .copied()
            .filter(|&(i, j)| g.cost[j * gw + i] != BLOCKED)
            .collect();
        let goal_cells: std::collections::HashSet<usize> = cells[*j]
            .iter()
            .copied()
            .filter(|&(i, j)| g.cost[j * gw + i] != BLOCKED)
            .map(|(i, j)| j * gw + i)
            .collect();
        if src_cells.is_empty() || goal_cells.is_empty() {
            return Err(format!(
                "{net_id} on {layer}: blocked pad in MST edge ({i}->{j}) src={} goals={}",
                src_cells.len(),
                goal_cells.len()
            ));
        }
        let path = bfs_route(g, &src_cells, &goal_cells).ok_or_else(|| {
            format!(
                "{net_id} on {layer}: no path {i}({},{})->{j}({},{}) src={} goals={}",
                conn[*i].0, conn[*i].1, conn[*j].0, conn[*j].1, src_cells.len(), goal_cells.len()
            )
        })?;
        let path_pts: Vec<(i64, i64)> = path
            .iter()
            .map(|&(i, j)| ((i as i64) * CELL + CELL / 2, (j as i64) * CELL + CELL / 2))
            .collect();
        let sp = simplify(&path_pts);
        if sp.len() < 2 {
            continue;
        }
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
    Ok(MstOut { ops, pts })
}

/// Build all routing operations: local nets on F.Cu, long nets on B.Cu (with
/// 600/300 µm through vias), plus the two inner planes connected via the
/// power-header PTH pads.
fn route_ops(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
    classes: &BTreeMap<String, &'static str>,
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
    // F.Cu: gap-crossing feedback/midrail nets first, then the rest.
    f_nets.sort_by_key(|n| (f_phase(n), span(n), n.clone()));
    // B.Cu: route the widest/most-constrained trunks first (V_SUPPLY, GND,
    // input bus), then V_MID, then the channel/pot locals.
    b_nets.sort_by_key(|n| {
        let phase = match n.as_str() {
            "net_v_supply" => 0,
            "net_gnd" => 1,
            "net_in_1" | "net_in_2" | "net_in_3" | "net_in_4" => 2,
            "net_v_mid" => 3,
            "net_mix_sum_inv" => 4,
            "net_mixout" => 5,
            _ => 6,
        };
        (phase, std::cmp::Reverse(span(n)), n.clone())
    });

    let mut ops: Vec<Operation> = Vec::new();
    let mut prev_f: Vec<(i64, i64, i64)> = Vec::new();
    let mut prev_b: Vec<(i64, i64, i64)> = Vec::new();
    let mut vias: Vec<(i64, i64)> = Vec::new();
    let mut tr_seq = 0u64;
    let mut via_seq = 0u64;
    let mut failures: Vec<String> = Vec::new();
    // Route F.Cu locals FIRST (they get a clean board), then B.Cu trunks with
    // via-sharing weave their fanouts around the already-routed F.Cu copper.
    for (layer, nets) in [("F.Cu", &f_nets), ("B.Cu", &b_nets)] {
        for net_id in nets {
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
    }
    if !failures.is_empty() {
        eprintln!("unroutable nets ({}): {:?}", failures.len(), failures);
        std::process::exit(2);
    }

    // Planes (connected via GND1/V_SUPPLY1 PTH pads; those span all four layers).
    let gnd_aps = antipads(snap, catalog, "net_gnd");
    let vsupply_aps = antipads(snap, catalog, "net_v_supply");
    ops.push(Operation::AddZoneIntent { zone_intent: zone_intent("zone_gnd_in1", "net_gnd", "In1.Cu") });
    ops.push(Operation::AddZoneIntent { zone_intent: zone_intent("zone_v_supply_in2", "net_v_supply", "In2.Cu") });
    ops.push(Operation::AddRegion { region: plane_region("region_gnd_in1", "zone_gnd_in1", "net_gnd", "In1.Cu", &gnd_aps) });
    ops.push(Operation::AddRegion { region: plane_region("region_v_supply_in2", "zone_v_supply_in2", "net_v_supply", "In2.Cu", &vsupply_aps) });

    ops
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

    // ---- Stage D: routing + planes ----
    let route = route_ops(&snap, &catalog, &classes);
    let env = OperationEnvelope { op_id: "op_imix_routing_001".into(), author: "gen".into(), expected_revision: snap.revision, strict_drc: false, operations: route };
    snap = reduce_batch(&snap, &env, &catalog).expect("reduce routing").snapshot;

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
