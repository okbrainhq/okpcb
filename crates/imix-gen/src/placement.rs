//! Independent placement, plus a coarse pad-collision verification.
//!
//! Only the eight §6.2 mechanical anchors carry reference-derived positions;
//! all other placement is an independent decision on an explicit integer grid.

use std::collections::BTreeMap;

use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::footprint::resolver::resolve_footprint;

/// part_id -> (x_um, y_um, rotation_mdeg, side).
pub fn placement() -> BTreeMap<&'static str, (i64, i64, i64, &'static str)> {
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
    // ---- U3 summing + wipers (left of U3, U3A pins x=12765).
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

fn shape_halfs(shape: &okpcb_core::geometry::ResolvedShape) -> (i64, i64) {
    let b = shape.bounds();
    ((b.max_x - b.min_x + 1) / 2, (b.max_y - b.min_y + 1) / 2)
}

/// Verify no two pads of different parts overlap or are within clearance.
///
/// This is a coarse placement sanity gate, kept from the pre-routing generator;
/// the authoritative placement checks live in `compute_checks`.
pub fn verify_no_pad_collisions(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    catalog: &AssetCatalog,
) -> Vec<String> {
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
