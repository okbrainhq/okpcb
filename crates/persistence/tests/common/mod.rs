//! Shared test support for the persistence crate.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validators::Validators;
use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_persistence::clock::ManualClock;
use okpcb_persistence::{ProjectIdGenerator, Repository};

/// A deterministic project-ID generator (`proj_000000`, `proj_000001`, ...).
pub struct FixedIds {
    counter: AtomicU64,
}

impl FixedIds {
    pub fn new() -> Self {
        Self {
            counter: AtomicU64::new(0),
        }
    }
}

impl ProjectIdGenerator for FixedIds {
    fn generate(&self) -> String {
        let n = self.counter.fetch_add(1, Ordering::SeqCst);
        format!("proj_{n:06}")
    }
}

pub fn validators() -> Arc<Validators> {
    let catalog = Catalog::load().expect("catalog");
    Arc::new(Validators::load(&catalog).expect("validators"))
}

/// An in-memory repository with a pinned ID generator and fake clock.
pub fn repo() -> Repository {
    Repository::open_in_memory(validators())
        .expect("open")
        .with_clock(ManualClock::new(0))
        .with_id_generator(FixedIds::new())
}

pub fn rename(name: &str) -> Operation {
    Operation::SetProjectName {
        name: name.to_string(),
    }
}

pub fn envelope(
    op_id: &str,
    revision: u64,
    strict: bool,
    ops: Vec<Operation>,
) -> OperationEnvelope {
    OperationEnvelope {
        op_id: op_id.to_string(),
        author: "agent:test".to_string(),
        expected_revision: revision,
        strict_drc: strict,
        operations: ops,
    }
}

// --- Phase 3 helpers -------------------------------------------------------

use okpcb_contracts::asset_digest::compute_asset_digest;
use serde_json::{Value, json};

/// A two-pad SMD footprint with a real digest.
pub fn footprint_two_pad() -> Value {
    let pad = |number: &str| {
        json!({
            "number": number, "kind": "smd",
            "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
            "shape": {"kind": "rect", "size": {"w_um": 1200, "h_um": 800}},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "inherit", "thermal": null
        })
    };
    let mut fp = json!({
        "id": "fp_two_pad", "version": 1, "name": "Two pad",
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [pad("1"), pad("2")],
        "graphics": [], "courtyard": null
    });
    let digest = compute_asset_digest(&fp).unwrap();
    fp["digest"] = json!(digest);
    fp
}

/// A passive two-pin part type with a real digest, pinned to the two-pad
/// footprint.
pub fn part_type_passive() -> Value {
    let fp = footprint_two_pad();
    let fp_ref = json!({"id": fp["id"], "version": fp["version"], "digest": fp["digest"]});
    let mut pt = json!({
        "id": "pt_passive", "version": 1, "name": "Passive", "manufacturer": null,
        "pins": [
            {"number": "1", "name": "1", "type": "passive"},
            {"number": "2", "name": "2", "type": "passive"}
        ],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1", "2"]}],
        "package_variants": [{
            "id": "pkg", "name": null, "footprint": fp_ref,
            "pin_pad_map": [
                {"pin_number": "1", "pad_numbers": ["1"]},
                {"pin_number": "2", "pad_numbers": ["2"]}
            ]
        }]
    });
    let digest = compute_asset_digest(&pt).unwrap();
    pt["digest"] = json!(digest);
    pt
}

/// Insert the two-pad footprint and passive part type into the repository.
/// Returns the part type value.
pub fn seed_assets(repo: &Repository) -> Value {
    let fp = footprint_two_pad();
    repo.put_asset("footprint", "fp_two_pad", 1, &fp)
        .expect("footprint");
    let pt = part_type_passive();
    let pt_typed: okpcb_contracts::wire::PartType =
        serde_json::from_value(pt.clone()).expect("part type");
    repo.put_part_type(&pt_typed).expect("part type");
    pt
}

/// Build an `add_part` operation referencing `pt`.
pub fn add_part_op(id: &str, reference: &str, pt: &Value) -> Operation {
    Operation::AddPart {
        part: okpcb_contracts::wire::CircuitPart {
            id: id.to_string(),
            reference: reference.to_string(),
            value: "v".to_string(),
            part_type: okpcb_contracts::wire::AssetRef {
                id: pt["id"].as_str().unwrap().to_string(),
                version: pt["version"].as_u64().unwrap(),
                digest: pt["digest"].as_str().unwrap().to_string(),
            },
            package_variant_id: "pkg".to_string(),
        },
    }
}

pub fn add_net_class_op(id: &str) -> Operation {
    Operation::AddNetClass {
        net_class: okpcb_contracts::wire::NetClass {
            id: id.to_string(),
            track_width_um: 200,
            clearance_um: 200,
            via_diameter_um: 600,
            via_drill_um: 300,
            layer_preference: vec!["F.Cu".to_string(), "B.Cu".to_string()],
        },
    }
}

pub fn add_net_op(id: &str, name: &str, pins: Vec<(&str, &str)>) -> Operation {
    Operation::AddNet {
        net: okpcb_contracts::wire::Net {
            id: id.to_string(),
            name: name.to_string(),
            net_class_id: "nc".to_string(),
            pins: pins
                .into_iter()
                .map(|(part_id, pin_number)| okpcb_contracts::wire::PinRef {
                    part_id: part_id.to_string(),
                    pin_number: pin_number.to_string(),
                })
                .collect(),
        },
    }
}
