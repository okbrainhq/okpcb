//! The curated IMIX circuit: the exact 58-part inventory and the exact
//! 32-net + one no-connect endpoint inventory (`docs/phase7-plan.md` §5).

/// One circuit part instance.
pub struct PartSpec {
    pub id: String,
    pub reference: String,
    pub value: String,
    pub part_type: String,
    pub variant: String,
}

/// One logical net (or the sole no-connect intent).
pub struct NetSpec {
    pub id: String,
    pub name: String,
    pub class: String,
    pub pins: Vec<(String, String)>,
}

/// The exact 58-part inventory in natural reference order.
pub fn part_specs() -> Vec<PartSpec> {
    let mut v: Vec<PartSpec> = Vec::new();
    let cap = |v: &mut Vec<PartSpec>, n: i64, val: &str| {
        let variant = if n == 16 { "c1206" } else { "c0402" };
        v.push(PartSpec {
            id: format!("part_c{n}"),
            reference: format!("C{n}"),
            value: val.to_string(),
            part_type: "pt-passive-capacitor".to_string(),
            variant: variant.to_string(),
        });
    };
    let res = |v: &mut Vec<PartSpec>, n: i64, val: &str| {
        v.push(PartSpec {
            id: format!("part_r{n}"),
            reference: format!("R{n}"),
            value: val.to_string(),
            part_type: "pt-passive-resistor".to_string(),
            variant: "r0402".to_string(),
        });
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
    let mut push = |id: &str, reference: &str, value: &str, pt: &str, variant: &str| {
        v.push(PartSpec {
            id: id.to_string(),
            reference: reference.to_string(),
            value: value.to_string(),
            part_type: pt.to_string(),
            variant: variant.to_string(),
        });
    };
    push("part_input1", "INPUT1", "Conn_01x05_Socket", "pt-connector-1x05", "socket");
    push("part_output1", "OUTPUT1", "Conn_01x05_Socket", "pt-connector-1x05", "socket");
    push("part_gnd1", "GND1", "Conn_01x05_Pin", "pt-power-connector-1x05", "header");
    push("part_v_supply1", "V_SUPPLY1", "Conn_01x05_Pin", "pt-power-connector-1x05", "header");
    for (n, reference) in [("rv1", "RV1"), ("rv2", "RV2"), ("rv3", "RV3"), ("rv4", "RV4")] {
        push(&format!("part_{n}"), reference, "50k", "pt-potentiometer", "rv09");
    }
    for (n, reference) in [("u1", "U1"), ("u2", "U2"), ("u3", "U3")] {
        push(&format!("part_{n}"), reference, "MCP6002-xSN", "pt-mcp6002", "soic8_ep");
    }
    v
}

/// The exact 32 nets plus the `part_input1.5` no-connect intent.
///
/// Rows 1–32 mirror `docs/phase7-plan.md` §5.3; the 33rd row is the declared
/// no-connect (never a singleton net), returned separately below.
pub fn net_specs() -> Vec<NetSpec> {
    vec![
        NetSpec { id: "net_gnd".into(), name: "GND".into(), class: "power".into(), pins: vec![
            ("part_c5", "2"), ("part_c6", "2"), ("part_c7", "2"), ("part_c8", "2"),
            ("part_c9", "2"), ("part_c10", "2"), ("part_c11", "2"), ("part_c12", "2"),
            ("part_c14", "2"), ("part_c15", "2"), ("part_c16", "2"), ("part_c17", "2"),
            ("part_c18", "2"), ("part_gnd1", "1"), ("part_gnd1", "2"), ("part_gnd1", "3"),
            ("part_gnd1", "4"), ("part_gnd1", "5"), ("part_r28", "2"), ("part_u1", "4"),
            ("part_u2", "4"), ("part_u3", "4"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_supply".into(), name: "V_SUPPLY".into(), class: "power".into(), pins: vec![
            ("part_c14", "1"), ("part_c17", "1"), ("part_c18", "1"), ("part_r27", "1"),
            ("part_u1", "8"), ("part_u2", "8"), ("part_u3", "8"),
            ("part_v_supply1", "1"), ("part_v_supply1", "2"), ("part_v_supply1", "3"),
            ("part_v_supply1", "4"), ("part_v_supply1", "5"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_mid".into(), name: "V_MID".into(), class: "audio".into(), pins: vec![
            ("part_r21", "2"), ("part_r22", "2"), ("part_r23", "2"), ("part_r24", "2"),
            ("part_r29", "2"), ("part_u3", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_mid_1".into(), name: "V_MID_1".into(), class: "audio".into(), pins: vec![
            ("part_c5", "1"), ("part_c7", "1"), ("part_r4", "1"), ("part_r21", "1"),
            ("part_rv1", "1"), ("part_u2", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_mid_2".into(), name: "V_MID_2".into(), class: "audio".into(), pins: vec![
            ("part_c6", "1"), ("part_c10", "1"), ("part_r3", "1"), ("part_r22", "1"),
            ("part_rv2", "1"), ("part_u2", "5"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_mid_3".into(), name: "V_MID_3".into(), class: "audio".into(), pins: vec![
            ("part_c9", "1"), ("part_c12", "1"), ("part_r1", "1"), ("part_r24", "1"),
            ("part_rv3", "1"), ("part_u1", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_v_mid_4".into(), name: "V_MID_4".into(), class: "audio".into(), pins: vec![
            ("part_c8", "1"), ("part_c11", "1"), ("part_r2", "1"), ("part_r23", "1"),
            ("part_rv4", "1"), ("part_u1", "5"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_in_1".into(), name: "IN_1".into(), class: "audio".into(), pins: vec![
            ("part_input1", "1"), ("part_r4", "2"), ("part_r8", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_in_2".into(), name: "IN_2".into(), class: "audio".into(), pins: vec![
            ("part_input1", "2"), ("part_r3", "2"), ("part_r7", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_in_3".into(), name: "IN_3".into(), class: "audio".into(), pins: vec![
            ("part_input1", "3"), ("part_r1", "2"), ("part_r6", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_in_4".into(), name: "IN_4".into(), class: "audio".into(), pins: vec![
            ("part_input1", "4"), ("part_r2", "2"), ("part_r5", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_mixout".into(), name: "MIXOUT".into(), class: "audio".into(), pins: vec![
            ("part_output1", "1"), ("part_output1", "2"), ("part_output1", "3"),
            ("part_output1", "4"), ("part_output1", "5"), ("part_r26", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch1_preamp_inv".into(), name: "CH1_PREAMP_INV".into(), class: "audio".into(), pins: vec![
            ("part_c3", "1"), ("part_r8", "2"), ("part_r11", "1"), ("part_u2", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch1_preamp_out".into(), name: "CH1_PREAMP_OUT".into(), class: "audio".into(), pins: vec![
            ("part_c3", "2"), ("part_r11", "2"), ("part_r15", "1"), ("part_u2", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch1_gain_top".into(), name: "CH1_GAIN_TOP".into(), class: "audio".into(), pins: vec![
            ("part_r15", "2"), ("part_rv1", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch1_gain_wiper".into(), name: "CH1_GAIN_WIPER".into(), class: "audio".into(), pins: vec![
            ("part_r19", "1"), ("part_rv1", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch2_preamp_inv".into(), name: "CH2_PREAMP_INV".into(), class: "audio".into(), pins: vec![
            ("part_c4", "1"), ("part_r7", "2"), ("part_r12", "1"), ("part_u2", "6"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch2_preamp_out".into(), name: "CH2_PREAMP_OUT".into(), class: "audio".into(), pins: vec![
            ("part_c4", "2"), ("part_r12", "2"), ("part_r16", "1"), ("part_u2", "7"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch2_gain_top".into(), name: "CH2_GAIN_TOP".into(), class: "audio".into(), pins: vec![
            ("part_r16", "2"), ("part_rv2", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch2_gain_wiper".into(), name: "CH2_GAIN_WIPER".into(), class: "audio".into(), pins: vec![
            ("part_r20", "1"), ("part_rv2", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch3_preamp_inv".into(), name: "CH3_PREAMP_INV".into(), class: "audio".into(), pins: vec![
            ("part_c1", "1"), ("part_r6", "2"), ("part_r9", "1"), ("part_u1", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch3_preamp_out".into(), name: "CH3_PREAMP_OUT".into(), class: "audio".into(), pins: vec![
            ("part_c1", "2"), ("part_r9", "2"), ("part_r13", "1"), ("part_u1", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch3_gain_top".into(), name: "CH3_GAIN_TOP".into(), class: "audio".into(), pins: vec![
            ("part_r13", "2"), ("part_rv3", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch3_gain_wiper".into(), name: "CH3_GAIN_WIPER".into(), class: "audio".into(), pins: vec![
            ("part_r17", "1"), ("part_rv3", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch4_preamp_inv".into(), name: "CH4_PREAMP_INV".into(), class: "audio".into(), pins: vec![
            ("part_c2", "1"), ("part_r5", "2"), ("part_r10", "1"), ("part_u1", "6"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch4_preamp_out".into(), name: "CH4_PREAMP_OUT".into(), class: "audio".into(), pins: vec![
            ("part_c2", "2"), ("part_r10", "2"), ("part_r14", "1"), ("part_u1", "7"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch4_gain_top".into(), name: "CH4_GAIN_TOP".into(), class: "audio".into(), pins: vec![
            ("part_r14", "2"), ("part_rv4", "3"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_ch4_gain_wiper".into(), name: "CH4_GAIN_WIPER".into(), class: "audio".into(), pins: vec![
            ("part_r18", "1"), ("part_rv4", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_mix_sum_inv".into(), name: "MIX_SUM_INV".into(), class: "audio".into(), pins: vec![
            ("part_c13", "1"), ("part_r17", "2"), ("part_r18", "2"), ("part_r19", "2"),
            ("part_r20", "2"), ("part_r25", "1"), ("part_u3", "2"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_mix_sum_out".into(), name: "MIX_SUM_OUT".into(), class: "audio".into(), pins: vec![
            ("part_c13", "2"), ("part_r25", "2"), ("part_r26", "1"), ("part_u3", "1"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_vref_div".into(), name: "VREF_DIV".into(), class: "audio".into(), pins: vec![
            ("part_c15", "1"), ("part_c16", "1"), ("part_r27", "2"), ("part_r28", "1"),
            ("part_u3", "5"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
        NetSpec { id: "net_vref_follower".into(), name: "VREF_FOLLOWER".into(), class: "audio".into(), pins: vec![
            ("part_r29", "1"), ("part_u3", "6"), ("part_u3", "7"),
        ].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
    ]
}

/// The sole declared no-connect: `INPUT1.5` (`part_input1` pin `5`).
pub fn no_connect() -> (String, String) {
    ("part_input1".to_string(), "5".to_string())
}
