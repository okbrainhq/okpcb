//! Index and lookup helpers over the logical circuit collections.

use okpcb_contracts::wire::circuit::{CircuitPart, Net, NetClass};
use okpcb_contracts::wire::project::Circuit;
use okpcb_contracts::wire::{PinRef, ProjectSnapshot};

pub fn find_part<'a>(snapshot: &'a ProjectSnapshot, id: &str) -> Option<&'a CircuitPart> {
    snapshot.circuit.parts.iter().find(|p| p.id == id)
}

pub fn find_part_index(snapshot: &ProjectSnapshot, id: &str) -> Option<usize> {
    snapshot.circuit.parts.iter().position(|p| p.id == id)
}

pub fn find_part_by_reference<'a>(
    snapshot: &'a ProjectSnapshot,
    reference: &str,
) -> Option<&'a CircuitPart> {
    snapshot
        .circuit
        .parts
        .iter()
        .find(|p| p.reference == reference)
}

pub fn find_net<'a>(snapshot: &'a ProjectSnapshot, id: &str) -> Option<&'a Net> {
    snapshot.circuit.nets.iter().find(|n| n.id == id)
}

pub fn find_net_index(snapshot: &ProjectSnapshot, id: &str) -> Option<usize> {
    snapshot.circuit.nets.iter().position(|n| n.id == id)
}

pub fn find_net_by_name<'a>(snapshot: &'a ProjectSnapshot, name: &str) -> Option<&'a Net> {
    snapshot.circuit.nets.iter().find(|n| n.name == name)
}

pub fn find_net_class<'a>(snapshot: &'a ProjectSnapshot, id: &str) -> Option<&'a NetClass> {
    snapshot.circuit.net_classes.iter().find(|c| c.id == id)
}

/// The id of the net that nets `(part_id, pin_number)`, if any.
pub fn pin_net<'a>(circuit: &'a Circuit, part_id: &str, pin_number: &str) -> Option<&'a str> {
    circuit.nets.iter().find_map(|n| {
        n.pins
            .iter()
            .any(|p| p.part_id == part_id && p.pin_number == pin_number)
            .then_some(n.id.as_str())
    })
}

/// True when `(part_id, pin_number)` is declared no-connect.
pub fn pin_is_no_connected(circuit: &Circuit, part_id: &str, pin_number: &str) -> bool {
    circuit
        .no_connects
        .iter()
        .any(|p| p.part_id == part_id && p.pin_number == pin_number)
}

/// Sort the circuit collections canonically by id.
pub fn sort_circuit(circuit: &mut Circuit) {
    circuit.parts.sort_by(|a, b| a.id.cmp(&b.id));
    circuit.nets.sort_by(|a, b| a.id.cmp(&b.id));
    circuit.no_connects.sort_by(|a, b| {
        a.part_id
            .cmp(&b.part_id)
            .then_with(|| a.pin_number.cmp(&b.pin_number))
    });
    circuit.net_classes.sort_by(|a, b| a.id.cmp(&b.id));
}

/// True when a part id is already used by a board placement. (Phase 3 has no
/// placements, but the check is kept for correctness against future phases.)
pub fn part_has_placement(snapshot: &ProjectSnapshot, part_id: &str) -> bool {
    snapshot
        .board
        .placements
        .iter()
        .any(|p| p.get("part_id").and_then(|v| v.as_str()) == Some(part_id))
}

/// The id of the net referencing the given endpoint, if any (searchable form).
pub fn net_for_pin(snapshot: &ProjectSnapshot, pin: &PinRef) -> Option<String> {
    pin_net(&snapshot.circuit, &pin.part_id, &pin.pin_number).map(str::to_string)
}
