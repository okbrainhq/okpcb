//! Connectivity wire type round-trip tests.

use okpcb_contracts::wire::{ConductiveComponent, ConnectivityResponse, PinRef, PointUm};

#[test]
fn connectivity_response_round_trips() {
    let resp = ConnectivityResponse {
        project_id: "p".into(),
        revision: 1,
        net_id: "n1".into(),
        complete: true,
        components: vec![ConductiveComponent {
            id: "cc_0001".into(),
            objects: vec!["a".into(), "b".into()],
            pins: vec![PinRef {
                part_id: "part_a".into(),
                pin_number: "1".into(),
            }],
            pads: vec!["a".into()],
        }],
        remaining_endpoints: vec![],
        shorts: vec![],
    };
    let v = serde_json::to_value(&resp).unwrap();
    let back: ConnectivityResponse = serde_json::from_value(v).unwrap();
    assert_eq!(resp, back);
    let _ = PointUm { x_um: 0, y_um: 0 };
}
