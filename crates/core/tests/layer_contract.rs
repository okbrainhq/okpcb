//! Layer-resolution contract vectors (plan §3.5).

use okpcb_core::layer::{Side, expand_pth_span, is_relative, is_valid_stackup, resolve_layer};

fn stackup2() -> Vec<String> {
    ["F.Cu", "B.Cu"].map(String::from).to_vec()
}

fn stackup4() -> Vec<String> {
    ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
        .map(String::from)
        .to_vec()
}

#[test]
fn relative_selectors_front_and_back() {
    let cases = [
        ("*.Cu", "F.Cu", "B.Cu"),
        ("*.Mask", "F.Mask", "B.Mask"),
        ("*.Paste", "F.Paste", "B.Paste"),
        ("*.SilkS", "F.SilkS", "B.SilkS"),
        ("*.Fab", "F.Fab", "B.Fab"),
        ("*.CrtYd", "F.CrtYd", "B.CrtYd"),
    ];
    for (rel, front, back) in cases {
        assert!(is_relative(rel));
        assert_eq!(resolve_layer(rel, Side::Front), front);
        assert_eq!(resolve_layer(rel, Side::Back), back);
    }
}

#[test]
fn absolute_layers_never_rename() {
    for layer in [
        "F.Cu",
        "In1.Cu",
        "In2.Cu",
        "B.Cu",
        "F.Mask",
        "B.Mask",
        "Edge.Cuts",
        "User.Drawings",
        "User.Comments",
    ] {
        assert!(!is_relative(layer));
        assert_eq!(resolve_layer(layer, Side::Front), layer);
        assert_eq!(resolve_layer(layer, Side::Back), layer);
    }
}

#[test]
fn pth_span_physical_and_expanded() {
    assert_eq!(expand_pth_span("F.Cu", "B.Cu", &stackup2()), stackup2());
    assert_eq!(expand_pth_span("F.Cu", "B.Cu", &stackup4()), stackup4());
    // A back placement never reverses a through span.
    assert_eq!(
        expand_pth_span("F.Cu", "B.Cu", &stackup4()),
        ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
    );
}

#[test]
fn stackup_sequence_is_strict() {
    assert!(is_valid_stackup(&stackup2()));
    assert!(is_valid_stackup(
        &["F.Cu", "In1.Cu", "B.Cu"].map(String::from)
    ));
    assert!(is_valid_stackup(&stackup4()));
    assert!(!is_valid_stackup(&[]));
    assert!(!is_valid_stackup(&["F.Cu"].map(String::from)));
    assert!(!is_valid_stackup(
        &["F.Cu", "In2.Cu", "B.Cu"].map(String::from)
    ));
}
