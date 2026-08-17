//! Physical connectivity: union-find over resolved pads, traces, vias, and
//! regions via exact closed-set overlap, plus per-net completeness, opens,
//! shorts, and dangling-copper analysis.

pub mod union_find;

use std::collections::{BTreeMap, BTreeSet};

use okpcb_contracts::wire::common::{PinRef, pin_object_ref};
use okpcb_contracts::wire::{
    ConductiveComponent, ConnectivityResponse, ProjectSnapshot, ShortRecord,
};

use crate::analysis::model::{BoardModel, ConductiveObject, CopperKind, LayerCopper};
use crate::assets::binding::{conductive_pads, find_package_variant};
use crate::assets::catalog::AssetCatalog;
use crate::circuit::index::find_part;
use crate::connectivity::union_find::UnionFind;
use crate::geometry::shape2d::shapes_touch;
use crate::units::Bounds;

/// One physical connected component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub id: String,
    pub objects: Vec<String>,
    pub pads: Vec<String>,
    pub pins: Vec<PinRef>,
    pub net_ids: Vec<String>,
    pub has_route_copper: bool,
}

/// The full connectivity result for a snapshot.
#[derive(Debug, Clone, Default)]
pub struct ConnectivityResult {
    pub components: Vec<Component>,
    pub shorts: Vec<ShortRecord>,
}

fn bounds_intersect(a: &Bounds, b: &Bounds) -> bool {
    a.min_x <= b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y && b.min_y <= a.max_y
}

fn layer_shapes_touch(a: &LayerCopper, b: &LayerCopper) -> bool {
    for sa in &a.shapes {
        for sb in &b.shapes {
            if shapes_touch(sa, sb) {
                return true;
            }
        }
    }
    false
}

/// Build the union-find over conductive objects.
fn build_union_find(copper: &[ConductiveObject]) -> UnionFind {
    let n = copper.len();
    let mut uf = UnionFind::new(n);

    // Group indices by layer.
    let mut by_layer: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, obj) in copper.iter().enumerate() {
        for l in &obj.layers {
            by_layer.entry(l.layer.as_str()).or_default().push(i);
        }
    }

    for (_layer, indices) in &by_layer {
        let ids: Vec<usize> = indices.clone();
        for (a, &ia) in ids.iter().enumerate() {
            for &ib in ids.iter().skip(a + 1) {
                let la = copper[ia]
                    .layers
                    .iter()
                    .find(|l| l.layer == *_layer)
                    .expect("layer present");
                let lb = copper[ib]
                    .layers
                    .iter()
                    .find(|l| l.layer == *_layer)
                    .expect("layer present");
                if !bounds_intersect(&la.bounds, &lb.bounds) {
                    continue;
                }
                if layer_shapes_touch(la, lb) {
                    uf.union(ia, ib);
                }
            }
        }
    }
    uf
}

/// Compute physical connectivity over the resolved model.
pub fn compute_connectivity(_snapshot: &ProjectSnapshot, model: &BoardModel) -> ConnectivityResult {
    let copper = &model.copper;
    let n = copper.len();
    if n == 0 {
        return ConnectivityResult::default();
    }

    let mut uf = build_union_find(copper);

    // Group nodes by root.
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = uf.find(i);
        groups.entry(r).or_default().push(i);
    }

    // Build components.
    let mut components: Vec<Component> = Vec::new();
    for members in groups.values() {
        let mut objects: Vec<String> = members
            .iter()
            .map(|&i| copper[i].object_ref.clone())
            .collect();
        objects.sort();
        objects.dedup();

        let mut pads: Vec<String> = members
            .iter()
            .filter(|&&i| copper[i].kind == CopperKind::Pad)
            .map(|&i| copper[i].object_ref.clone())
            .collect();
        pads.sort();
        pads.dedup();

        let mut net_ids: Vec<String> = members
            .iter()
            .filter_map(|&i| copper[i].net_id.clone())
            .collect();
        net_ids.sort();
        net_ids.dedup();

        let has_route_copper = members.iter().any(|&i| {
            matches!(
                copper[i].kind,
                CopperKind::Trace | CopperKind::Via | CopperKind::Region
            )
        });

        // Pins represented by at least one pad in this component.
        let mut pins: Vec<PinRef> = Vec::new();
        for &i in members {
            if copper[i].kind != CopperKind::Pad {
                continue;
            }
            if let Some(pad) = model
                .pads
                .iter()
                .find(|p| p.object_ref == copper[i].object_ref)
                && let Some(pin_number) = &pad.pin_number
            {
                let pin = PinRef {
                    part_id: pad.part_id.clone(),
                    pin_number: pin_number.clone(),
                };
                if !pins.contains(&pin) {
                    pins.push(pin);
                }
            }
        }
        pins.sort_by(|a, b| {
            a.part_id
                .cmp(&b.part_id)
                .then_with(|| a.pin_number.cmp(&b.pin_number))
        });

        components.push(Component {
            id: String::new(), // assigned later
            objects,
            pads,
            pins,
            net_ids,
            has_route_copper,
        });
    }

    // Sort components by smallest object ref and assign cc_0001, cc_0002, ...
    components.sort_by(|a, b| {
        let a_min = a.objects.first().cloned().unwrap_or_default();
        let b_min = b.objects.first().cloned().unwrap_or_default();
        a_min.cmp(&b_min)
    });
    for (i, c) in components.iter_mut().enumerate() {
        c.id = format!("cc_{:04}", i + 1);
    }

    // Shorts: components with >= 2 distinct non-null net labels.
    let mut shorts = Vec::new();
    for c in &components {
        if c.net_ids.len() >= 2 {
            shorts.push(ShortRecord {
                component_id: c.id.clone(),
                net_ids: c.net_ids.clone(),
                objects: c.objects.clone(),
                locations: Vec::new(),
            });
        }
    }

    ConnectivityResult { components, shorts }
}

/// Resolve the logical pins of a net to their mapped conductive pad numbers.
fn net_pin_pads<'a>(
    snapshot: &'a ProjectSnapshot,
    assets: &'a AssetCatalog,
    net_id: &str,
) -> Vec<(PinRef, Vec<String>)> {
    let Some(net) = snapshot.circuit.nets.iter().find(|n| n.id == net_id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for pin in &net.pins {
        let mut pads = Vec::new();
        if let Some(part) = find_part(snapshot, &pin.part_id)
            && let Some(part_type) = assets.resolve_part_type(&part.part_type)
            && let Some(variant) = find_package_variant(&part_type, &part.package_variant_id)
            && let Some(footprint) = assets.resolve_footprint(&variant.footprint)
            && let Some(mapped) = conductive_pads(
                &part_type,
                &footprint,
                &part.package_variant_id,
                &pin.pin_number,
            )
        {
            pads = mapped;
        }
        out.push((pin.clone(), pads));
    }
    out
}

/// Build the connectivity response for one net.
pub fn connectivity_response(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
    model: &BoardModel,
    net_id: &str,
) -> Option<ConnectivityResponse> {
    if snapshot.circuit.nets.iter().all(|n| n.id != net_id) {
        return None;
    }

    let result = compute_connectivity(snapshot, model);

    // Required pads: resolved pads labelled with this net.
    let required_pads: Vec<String> = model
        .pads
        .iter()
        .filter(|p| p.net_id.as_deref() == Some(net_id))
        .map(|p| p.object_ref.clone())
        .collect();

    // Components containing a required pad or net-labelled route copper.
    let relevant: Vec<&Component> = result
        .components
        .iter()
        .filter(|c| {
            c.objects.iter().any(|o| required_pads.contains(o))
                || c.net_ids.contains(&net_id.to_string())
        })
        .collect();

    let mut components: Vec<ConductiveComponent> = relevant
        .iter()
        .map(|c| ConductiveComponent {
            id: c.id.clone(),
            objects: c.objects.clone(),
            pins: c.pins.clone(),
            pads: c.pads.clone(),
        })
        .collect();
    components.sort_by(|a, b| a.id.cmp(&b.id));

    // Anchor component: the one containing the lexicographically smallest
    // required pad object ref.
    let anchor = required_pads
        .iter()
        .min()
        .and_then(|min_pad| {
            result
                .components
                .iter()
                .find(|c| c.objects.contains(min_pad))
        })
        .map(|c| c.id.clone());

    // Remaining endpoints.
    let pin_pads = net_pin_pads(snapshot, assets, net_id);
    let mut remaining: Vec<PinRef> = Vec::new();
    for (pin, mapped_pads) in &pin_pads {
        // Pin remains if: part unplaced, no conductive pad, or any mapped pad
        // outside the anchor component.
        let placed = snapshot
            .board
            .placements
            .iter()
            .any(|p| p.part_id == pin.part_id);
        if !placed {
            remaining.push(pin.clone());
            continue;
        }
        if mapped_pads.is_empty() {
            remaining.push(pin.clone());
            continue;
        }
        if let Some(anchor) = &anchor {
            let any_outside = mapped_pads.iter().any(|pad_number| {
                let object_ref = okpcb_contracts::wire::pad_object_ref(&pin.part_id, pad_number);
                !result
                    .components
                    .iter()
                    .find(|c| c.id == *anchor)
                    .map(|c| c.objects.contains(&object_ref))
                    .unwrap_or(false)
            });
            if any_outside {
                remaining.push(pin.clone());
            }
        }
    }
    remaining.sort_by(|a, b| {
        a.part_id
            .cmp(&b.part_id)
            .then_with(|| a.pin_number.cmp(&b.pin_number))
    });
    remaining.dedup();

    // Completeness rule.
    let complete = complete(
        snapshot,
        assets,
        model,
        &result,
        net_id,
        &required_pads,
        &anchor,
    );

    // Shorts involving this net.
    let shorts: Vec<ShortRecord> = result
        .shorts
        .iter()
        .filter(|s| s.net_ids.contains(&net_id.to_string()))
        .cloned()
        .collect();

    Some(ConnectivityResponse {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        net_id: net_id.to_string(),
        complete,
        components,
        remaining_endpoints: remaining,
        shorts,
    })
}

/// The exact one-component completeness rule (§6.8).
#[allow(clippy::too_many_arguments)]
fn complete(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
    model: &BoardModel,
    result: &ConnectivityResult,
    net_id: &str,
    required_pads: &[String],
    anchor: &Option<String>,
) -> bool {
    // 1. Every logical pin resolves through its package binding.
    let pin_pads = net_pin_pads(snapshot, assets, net_id);
    for (_pin, mapped) in &pin_pads {
        if mapped.is_empty() {
            return false;
        }
    }

    // 2. Every mapped conductive pad is placed and resolved.
    for (pin, mapped) in &pin_pads {
        let placed = snapshot
            .board
            .placements
            .iter()
            .any(|p| p.part_id == pin.part_id);
        if !placed {
            return false;
        }
        for pad_number in mapped {
            let object_ref = okpcb_contracts::wire::pad_object_ref(&pin.part_id, pad_number);
            if !model.pads.iter().any(|p| p.object_ref == object_ref) {
                return false;
            }
        }
    }

    // 3/4/5/6: all required pads and net copper in exactly one component, with
    // no foreign net labels and no additional same-net component.
    let Some(anchor) = anchor else {
        return false;
    };

    let anchor_component = result.components.iter().find(|c| &c.id == anchor);
    let Some(anchor_component) = anchor_component else {
        return false;
    };

    // 3. Every required pad belongs to the anchor.
    for pad in required_pads {
        if !anchor_component.objects.contains(pad) {
            return false;
        }
    }

    // 4. Every net-labelled route object belongs to the anchor.
    for obj in &model.copper {
        if obj.net_id.as_deref() == Some(net_id)
            && obj.kind != CopperKind::Pad
            && !anchor_component.objects.contains(&obj.object_ref)
        {
            return false;
        }
    }

    // 5. Anchor contains no foreign net labels.
    if anchor_component.net_ids.iter().any(|n| n != net_id) {
        return false;
    }

    // 6. No additional same-net component remains.
    let same_net_components = result
        .components
        .iter()
        .filter(|c| {
            c.net_ids.contains(&net_id.to_string())
                || c.objects.iter().any(|o| required_pads.contains(o))
        })
        .count();
    if same_net_components != 1 {
        return false;
    }

    true
}

/// Produce `ROUTE_DANGLING_COPPER` warnings: same-net components with route
/// copper but no required pad. Returns the object refs of dangling components.
pub fn dangling_components(snapshot: &ProjectSnapshot, model: &BoardModel) -> Vec<Vec<String>> {
    let result = compute_connectivity(snapshot, model);
    let mut dangling = Vec::new();
    for c in &result.components {
        let net_id = c.net_ids.first().cloned();
        let has_required_pad = net_id.as_ref().is_some_and(|n| {
            model
                .pads
                .iter()
                .any(|p| p.net_id.as_deref() == Some(n.as_str()))
        });
        if c.has_route_copper && !has_required_pad {
            dangling.push(c.objects.clone());
        }
    }
    dangling
}

/// Pin object ref (base64url) for a `PinRef`.
pub fn pin_ref_token(pin: &PinRef) -> String {
    pin_object_ref(&pin.part_id, &pin.pin_number)
}

/// The required pad object refs for a net.
pub fn required_pads_of(model: &BoardModel, net_id: &str) -> Vec<String> {
    model
        .pads
        .iter()
        .filter(|p| p.net_id.as_deref() == Some(net_id))
        .map(|p| p.object_ref.clone())
        .collect()
}

/// All non-null net labels present in the model (sorted, deduplicated).
pub fn all_net_labels(model: &BoardModel) -> Vec<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for obj in &model.copper {
        if let Some(n) = &obj.net_id {
            set.insert(n.clone());
        }
    }
    set.into_iter().collect()
}
