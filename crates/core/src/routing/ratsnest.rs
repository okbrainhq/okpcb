//! Deterministic ratsnest: a minimum inter-component forest of airwires.

use okpcb_contracts::wire::{Airwire, PointUm, ProjectSnapshot};

use crate::analysis::model::BoardModel;
use crate::assets::catalog::AssetCatalog;
use crate::connectivity::{compute_connectivity, required_pads_of};
use crate::units::Point;

fn um(p: Point) -> PointUm {
    PointUm {
        x_um: p.x_um / 2,
        y_um: p.y_um / 2,
    }
}

/// The squared distance between two doubled pad centers.
fn dist_sq(a: Point, b: Point) -> i128 {
    let dx = a.x_um as i128 - b.x_um as i128;
    let dy = a.y_um as i128 - b.y_um as i128;
    dx * dx + dy * dy
}

/// Round a doubled distance (`2 * um`) to micrometres, half-away-from-zero.
fn round_um(doubled: i128) -> i64 {
    ((doubled + 1) / 2) as i64
}

/// Compute the airwires for every incomplete net.
pub fn compute_ratsnest(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
    model: &BoardModel,
) -> Vec<Airwire> {
    let _ = assets;
    let result = compute_connectivity(snapshot, model);
    let mut airwires: Vec<Airwire> = Vec::new();

    for net in &snapshot.circuit.nets {
        let required = required_pads_of(model, &net.id);
        if required.is_empty() {
            continue;
        }

        // Group required pads by physical component id.
        let mut by_component: std::collections::BTreeMap<String, Vec<(String, Point)>> =
            std::collections::BTreeMap::new();
        for pad_ref in &required {
            let Some(pad) = model.pads.iter().find(|p| &p.object_ref == pad_ref) else {
                continue;
            };
            let comp = result
                .components
                .iter()
                .find(|c| c.objects.contains(pad_ref))
                .map(|c| c.id.clone());
            let Some(comp) = comp else {
                continue;
            };
            by_component
                .entry(comp)
                .or_default()
                .push((pad_ref.clone(), pad.center));
        }

        let components: Vec<(String, Vec<(String, Point)>)> = by_component.into_iter().collect();
        if components.len() < 2 {
            continue;
        }

        // For each component pair, choose the minimum-distance pad-center pair.
        let mut edges: Vec<(i128, String, Point, String, Point)> = Vec::new();
        for i in 0..components.len() {
            for j in (i + 1)..components.len() {
                let (cid_a, pads_a) = &components[i];
                let (cid_b, pads_b) = &components[j];
                let mut best: Option<(i128, Point, Point)> = None;
                for (_ra, pa) in pads_a {
                    for (_rb, pb) in pads_b {
                        let d = dist_sq(*pa, *pb);
                        let candidate = (d, *pa, *pb);
                        let take = match &best {
                            None => true,
                            Some((bd, ba, bb)) => {
                                d < *bd || (d == *bd && lex_less(*pa, *pb, *ba, *bb))
                            }
                        };
                        if take {
                            best = Some(candidate);
                        }
                    }
                }
                if let Some((d, a, b)) = best {
                    edges.push((d, cid_a.clone(), a, cid_b.clone(), b));
                }
            }
        }

        // Kruskal over the component-pair edges.
        edges.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.3.cmp(&b.3))
        });

        let n_comp = components.len();
        let mut parent: Vec<usize> = (0..n_comp).collect();
        fn find(parent: &mut [usize], x: usize) -> usize {
            let mut r = x;
            while parent[r] != r {
                r = parent[r];
            }
            r
        }
        // Map component id -> index.
        let index_of = |id: &str| -> usize {
            components
                .iter()
                .position(|(cid, _)| cid == id)
                .unwrap_or(0)
        };

        let mut used = 0usize;
        for (d, ca, a, cb, b) in &edges {
            if used == n_comp - 1 {
                break;
            }
            let ia = index_of(ca);
            let ib = index_of(cb);
            let ra = find(&mut parent, ia);
            let rb = find(&mut parent, ib);
            if ra == rb {
                continue;
            }
            parent[rb] = ra;
            let (from, to) = if ca < cb { (a, b) } else { (b, a) };
            let doubled_dist = crate::geometry::engine::isqrt_i128(*d);
            airwires.push(Airwire {
                net_id: net.id.clone(),
                from: um(*from),
                to: um(*to),
                length_um: round_um(doubled_dist),
            });
            used += 1;
        }
    }

    // Sort by (net_id, from.x, from.y, to.x, to.y, length_um).
    airwires.sort_by(|a, b| {
        a.net_id
            .cmp(&b.net_id)
            .then_with(|| a.from.x_um.cmp(&b.from.x_um))
            .then_with(|| a.from.y_um.cmp(&b.from.y_um))
            .then_with(|| a.to.x_um.cmp(&b.to.x_um))
            .then_with(|| a.to.y_um.cmp(&b.to.y_um))
            .then_with(|| a.length_um.cmp(&b.length_um))
    });
    airwires
}

fn lex_less(a1: Point, b1: Point, a2: Point, b2: Point) -> bool {
    (a1.x_um, a1.y_um, b1.x_um, b1.y_um) < (a2.x_um, a2.y_um, b2.x_um, b2.y_um)
}
