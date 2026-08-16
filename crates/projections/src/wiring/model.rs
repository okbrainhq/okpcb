//! Wiring projection intermediate model, built from the snapshot and exact
//! asset catalog. Collections are canonicalized (sorted) independently of JSON
//! array order.

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_core::assets::catalog::AssetCatalog;

/// A logical pin as projected.
#[derive(Debug, Clone)]
pub struct PinView {
    pub number: String,
    pub name: String,
    pub pin_type: String,
}

/// A symbol unit as projected.
#[derive(Debug, Clone)]
pub struct UnitView {
    pub id: String,
    pub pins: Vec<PinView>,
}

/// A physical part as projected.
#[derive(Debug, Clone)]
pub struct PartView {
    pub id: String,
    pub reference: String,
    pub value: String,
    pub units: Vec<UnitView>,
}

/// A net endpoint reference.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NetEndpoint {
    pub part_id: String,
    pub pin_number: String,
}

/// A net as projected.
#[derive(Debug, Clone)]
pub struct NetView {
    pub id: String,
    pub name: String,
    pub endpoints: Vec<NetEndpoint>,
}

/// A declared no-connect.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoConnect {
    pub part_id: String,
    pub pin_number: String,
}

/// The complete projected model.
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub parts: Vec<PartView>,
    pub nets: Vec<NetView>,
    pub no_connects: Vec<NoConnect>,
}

/// Build the canonical projected model.
pub fn build_model(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> Model {
    // Parts sorted by (reference, part_id).
    let mut parts: Vec<_> = snapshot.circuit.parts.clone();
    parts.sort_by(|a, b| a.reference.cmp(&b.reference).then_with(|| a.id.cmp(&b.id)));

    let mut part_views = Vec::new();
    for part in parts {
        let Some(part_type) = assets.resolve_part_type(&part.part_type) else {
            continue;
        };

        let mut units = part_type.symbol_units.clone();
        units.sort_by(|a, b| a.id.cmp(&b.id));

        let mut unit_views = Vec::new();
        for unit in units {
            let mut pin_numbers = unit.pin_numbers.clone();
            pin_numbers.sort();
            let mut pins = Vec::new();
            for number in pin_numbers {
                let pin = part_type.pins.iter().find(|p| p.number == number);
                pins.push(PinView {
                    number: number.clone(),
                    name: pin.map(|p| p.name.clone()).unwrap_or_default(),
                    pin_type: pin.map(|p| p.pin_type.clone()).unwrap_or_default(),
                });
            }
            unit_views.push(UnitView { id: unit.id, pins });
        }

        part_views.push(PartView {
            id: part.id,
            reference: part.reference,
            value: part.value,
            units: unit_views,
        });
    }

    // Nets sorted by id; endpoints sorted by (part_id, pin_number).
    let mut nets = snapshot.circuit.nets.clone();
    nets.sort_by(|a, b| a.id.cmp(&b.id));
    let mut net_views = Vec::new();
    for net in nets {
        let mut endpoints: Vec<NetEndpoint> = net
            .pins
            .iter()
            .map(|p| NetEndpoint {
                part_id: p.part_id.clone(),
                pin_number: p.pin_number.clone(),
            })
            .collect();
        endpoints.sort();
        net_views.push(NetView {
            id: net.id,
            name: net.name,
            endpoints,
        });
    }

    // No-connects sorted by (part_id, pin_number).
    let mut no_connects: Vec<NoConnect> = snapshot
        .circuit
        .no_connects
        .iter()
        .map(|p| NoConnect {
            part_id: p.part_id.clone(),
            pin_number: p.pin_number.clone(),
        })
        .collect();
    no_connects.sort();

    Model {
        parts: part_views,
        nets: net_views,
        no_connects,
    }
}
