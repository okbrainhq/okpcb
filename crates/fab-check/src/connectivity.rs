//! Checker-owned conductive reconstruction (plan §12.4).
//!
//! Rebuilds connected copper components from plotted material and plated drill
//! spans, independently of `okpcb-core` connectivity. X2 net labels are ignored
//! for physical union; they are validated only as metadata.

use std::collections::HashMap;

use crate::expected::{ExpectedModel, ExpectedShape};
use crate::geometry::{
    disk_intersects_polygon, point_in_polygon, point_segment_dist_sq, polygons_overlap,
    segments_intersect,
};
use crate::model::{CamGeometry, CamLayer, ParsedDrill};
use crate::transform::Pt;

/// A materialized copper piece.
#[derive(Debug, Clone)]
pub enum Piece {
    Disk { center: Pt, radius: i64 },
    Polygon { rings: Vec<Vec<Pt>> },
    Capsule { a: Pt, b: Pt, width: i64 },
}

impl Piece {
    fn contains(&self, p: Pt) -> bool {
        match self {
            Piece::Disk { center, radius } => {
                let dx = (p.x - center.x) as i128;
                let dy = (p.y - center.y) as i128;
                let r = *radius as i128;
                dx * dx + dy * dy <= r * r
            }
            Piece::Polygon { rings } => point_in_polygon(p, rings),
            Piece::Capsule { a, b, width } => {
                let d = point_segment_dist_sq(p, *a, *b);
                let r = (*width as i128) / 2;
                d <= r * r
            }
        }
    }

    fn sample_points(&self) -> Vec<Pt> {
        match self {
            Piece::Disk { center, radius } => {
                vec![
                    *center,
                    Pt::new(center.x + radius, center.y),
                    Pt::new(center.x, center.y + radius),
                ]
            }
            Piece::Polygon { rings } => {
                let mut pts = Vec::new();
                for ring in rings {
                    for p in ring {
                        pts.push(*p);
                    }
                }
                pts
            }
            Piece::Capsule { a, b, .. } => vec![*a, *b],
        }
    }

    fn edges(&self) -> Vec<(Pt, Pt)> {
        match self {
            Piece::Polygon { rings } => {
                let mut e = Vec::new();
                for ring in rings {
                    let n = ring.len();
                    for i in 0..n {
                        e.push((ring[i], ring[(i + 1) % n]));
                    }
                }
                e
            }
            Piece::Capsule { a, b, .. } => vec![(*a, *b)],
            Piece::Disk { .. } => Vec::new(),
        }
    }
}

/// Whether two pieces overlap (closed-set material contact).
pub fn piece_overlap(a: &Piece, b: &Piece) -> bool {
    for p in a.sample_points() {
        if b.contains(p) {
            return true;
        }
    }
    for p in b.sample_points() {
        if a.contains(p) {
            return true;
        }
    }
    // Edge intersections (polygon/capsule edges; disk is handled by containment).
    if let (Piece::Polygon { rings: ra }, Piece::Polygon { rings: rb }) = (a, b)
        && polygons_overlap(ra, rb)
    {
        return true;
    }
    for ea in a.edges() {
        for eb in b.edges() {
            if segments_intersect(ea.0, ea.1, eb.0, eb.1) {
                return true;
            }
        }
    }
    // Disk vs polygon via exact distance.
    match (a, b) {
        (Piece::Disk { center, radius }, Piece::Polygon { rings })
        | (Piece::Polygon { rings }, Piece::Disk { center, radius }) => {
            disk_intersects_polygon(*center, *radius, rings)
        }
        _ => false,
    }
}

struct Uf {
    parent: Vec<usize>,
}

impl Uf {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }
    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let r = self.find(self.parent[x]);
            self.parent[x] = r;
        }
        self.parent[x]
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent[rb] = ra;
        }
    }
}

/// Build a polygon-with-holes from a grouped region contour stream.
fn region_piece(group: &[(bool, Vec<Pt>)]) -> Piece {
    let rings: Vec<Vec<Pt>> = group.iter().map(|(_, pts)| pts.clone()).collect();
    Piece::Polygon { rings }
}

/// The result of independent connectivity reconstruction.
pub struct Connectivity {
    /// `part:pad` object ref -> component id (smallest stable piece index).
    pub pad_component: HashMap<String, usize>,
    /// component id -> distinct net ids present.
    pub component_nets: HashMap<usize, Vec<String>>,
}

/// Compute reconstructed connectivity over parsed copper + plated drills.
#[allow(clippy::type_complexity, clippy::needless_range_loop)]
pub fn compute_connectivity(
    copper_layers: &[CamLayer],
    drills: &[ParsedDrill],
    expected: &ExpectedModel,
) -> Connectivity {
    // Build pieces with net and layer attribution.
    let mut pieces: Vec<(Piece, Option<String>, usize)> = Vec::new();
    for (li, layer) in copper_layers.iter().enumerate() {
        let mut region_group: Option<(Vec<(bool, Vec<Pt>)>, Option<String>)> = None;
        for obj in &layer.objects {
            match &obj.geometry {
                CamGeometry::Region { contours } => {
                    for (dark, pts) in contours {
                        match &mut region_group {
                            Some((g, _)) => g.push((*dark, pts.clone())),
                            None => {
                                region_group = Some((vec![(*dark, pts.clone())], obj.net.clone()))
                            }
                        }
                    }
                }
                other => {
                    if let Some((g, net)) = region_group.take() {
                        pieces.push((region_piece(&g), net, li));
                    }
                    pieces.push((piece_from_geometry(other), obj.net.clone(), li));
                }
            }
        }
        if let Some((g, net)) = region_group.take() {
            pieces.push((region_piece(&g), net, li));
        }
    }

    let n = pieces.len();
    let n_barrels = drills
        .iter()
        .filter(|d| d.plated && d.round.is_some())
        .count();
    let mut uf = Uf::new(n + n_barrels);

    // Same-layer copper unions.
    for i in 0..n {
        for j in (i + 1)..n {
            if pieces[i].2 == pieces[j].2 && piece_overlap(&pieces[i].0, &pieces[j].0) {
                uf.union(i, j);
            }
        }
    }

    // Plated drill barrels: union each barrel with copper touching it on any
    // layer (a through barrel joins every span layer).
    let mut barrel_idx = n;
    for drill in drills.iter().filter(|d| d.plated) {
        if let Some((center, diameter)) = &drill.round {
            let barrel = Piece::Disk {
                center: *center,
                radius: (diameter + 1) / 2,
            };
            for i in 0..n {
                if piece_overlap(&pieces[i].0, &barrel) {
                    uf.union(i, barrel_idx);
                }
            }
            barrel_idx += 1;
        }
    }

    // Map expected pads to components by geometry overlap on their own layer.
    let mut pad_component = HashMap::new();
    let mut component_nets: HashMap<usize, Vec<String>> = HashMap::new();
    for pad in &expected.pads {
        let Some(net) = &pad.net_id else {
            continue;
        };
        let center = Pt::new(
            pad.center.x - expected.origin.x,
            pad.center.y - expected.origin.y,
        );
        let piece = expected_shape_piece(&pad.shape, center);
        // Resolve the pad's copper layer to a copper-layer index (F.Cu = 0,
        // B.Cu = last; inner layers are positional).
        let li = pad
            .layers
            .first()
            .and_then(|name| copper_layer_index(copper_layers.len(), name));
        let mut found = None;
        for i in 0..n {
            if let Some(li) = li
                && pieces[i].2 != li
            {
                continue;
            }
            if piece_overlap(&pieces[i].0, &piece) {
                found = Some(uf.find(i));
                break;
            }
        }
        if let Some(c) = found {
            pad_component.insert(pad.object_ref.clone(), c);
            component_nets.entry(c).or_default().push(net.clone());
        }
    }
    for nets in component_nets.values_mut() {
        nets.sort();
        nets.dedup();
    }

    Connectivity {
        pad_component,
        component_nets,
    }
}

/// Map a physical copper layer name to its index in the ordered copper list.
fn copper_layer_index(n_layers: usize, name: &str) -> Option<usize> {
    match name {
        "F.Cu" => Some(0),
        "B.Cu" => Some(n_layers.saturating_sub(1)),
        "In1.Cu" => (n_layers >= 3).then_some(1),
        "In2.Cu" => (n_layers >= 4).then_some(2),
        _ => None,
    }
}

fn piece_from_geometry(g: &CamGeometry) -> Piece {
    match g {
        CamGeometry::Disk { center, radius } => Piece::Disk {
            center: *center,
            radius: *radius,
        },
        CamGeometry::Polygon { rings } => Piece::Polygon {
            rings: rings.clone(),
        },
        CamGeometry::Capsule { a, b, width } => Piece::Capsule {
            a: *a,
            b: *b,
            width: *width,
        },
        CamGeometry::Region { .. } => unreachable!(),
    }
}

fn expected_shape_piece(shape: &ExpectedShape, center: Pt) -> Piece {
    match shape {
        ExpectedShape::Disk { radius } => Piece::Disk {
            center,
            radius: *radius,
        },
        ExpectedShape::Rect { w, h, rotation } => {
            let hw = w / 2;
            let hh = h / 2;
            let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let ring: Vec<Pt> = corners
                .iter()
                .map(|(a, b)| {
                    let r = crate::transform::rotate(*rotation, *a, *b);
                    Pt::new(center.x + r.x, center.y + r.y)
                })
                .collect();
            Piece::Polygon { rings: vec![ring] }
        }
        ExpectedShape::RoundRect { w, h, rotation, .. } => {
            let hw = w / 2;
            let hh = h / 2;
            let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let ring: Vec<Pt> = corners
                .iter()
                .map(|(a, b)| {
                    let r = crate::transform::rotate(*rotation, *a, *b);
                    Pt::new(center.x + r.x, center.y + r.y)
                })
                .collect();
            Piece::Polygon { rings: vec![ring] }
        }
        ExpectedShape::Oval { w, h, rotation } => {
            let cap = (*w).min(*h);
            let (al, bl) = if w >= h {
                ((-(w - h), 0), (w - h, 0))
            } else {
                ((0, -(h - w)), (0, h - w))
            };
            let ra = crate::transform::rotate(*rotation, al.0, al.1);
            let rb = crate::transform::rotate(*rotation, bl.0, bl.1);
            Piece::Capsule {
                a: Pt::new(center.x + ra.x, center.y + ra.y),
                b: Pt::new(center.x + rb.x, center.y + rb.y),
                width: cap,
            }
        }
        ExpectedShape::Polygon { rings } => Piece::Polygon {
            rings: rings.clone(),
        },
    }
}
