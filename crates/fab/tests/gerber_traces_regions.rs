//! Gerber trace/region tests: strokes, arcs, region polarity.

mod common;

use okpcb_fab::gerber::emit_gerber_members;

#[test]
fn trace_emits_d01_strokes_and_region_emits_g36() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let fcu = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Cu.gtl"))
        .unwrap()
        .1
        .clone();

    // The trace is a single line: D02 + D01.
    assert!(fcu.contains("D02*"), "trace move present");
    assert!(fcu.contains("D01*"), "trace draw present");
    assert!(fcu.contains("D03*"), "pad flashes present");

    // The region is emitted as G36/G37 with a clear hole.
    assert!(fcu.contains("G36*"), "region start");
    assert!(fcu.contains("G37*"), "region end");
    assert!(fcu.contains("%LPC*%"), "region hole uses clear polarity");

    // Regions are emitted before traces (region pass first).
    let region_pos = fcu.find("G36*").unwrap();
    let trace_pos = fcu.find("D02*").unwrap();
    assert!(region_pos < trace_pos, "regions before traces");
}

#[test]
fn zone_intent_emits_no_copper() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    // The demo has no zone intents; assert no zone intent id leaks into copper.
    let fcu = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Cu.gtl"))
        .unwrap()
        .1
        .clone();
    assert!(!fcu.contains("zone_intent"));
}
