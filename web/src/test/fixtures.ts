// Schema-shaped fixtures built from the generated wire aliases. Fixtures are
// used only by tests; they are never shipped and never drive kernel semantics.

import type {
  Airwire,
  BoardResponse,
  ChecksEnvelope,
  CheckSection,
  CircuitPart,
  ConnectivityResponse,
  CopperResponse,
  Diagnostic,
  DiagnosticLocation,
  FabSection,
  LeaseState,
  Net,
  NetClass,
  NetsResponse,
  PartsResponse,
  PointUm,
  ProjectSnapshot,
  RatsnestResponse,
  RouteSection,
} from '../api/wire';
import type { RevisionBundle } from '../api/revision-bundle';

export const PROJ = 'proj_1';
export const PART_A = 'part_1';
export const PART_B = 'part_2';
export const NET_A = 'net_1';

export function makeSnapshot(id: string, revision: number, name: string): ProjectSnapshot {
  return {
    id,
    schema_version: 2,
    revision,
    name,
    coordinate_system: {
      linear_unit: 'um',
      angle_unit: 'mdeg',
      x_axis: 'right',
      y_axis: 'up',
      positive_rotation: 'counter_clockwise_front_view',
      bottom_transform: 'mirror_local_x_then_rotate',
    },
    circuit: { parts: [], nets: [], no_connects: [], net_classes: [] },
    board: {
      outline: { contours: [] },
      stackup: {
        board_thickness_um: 1600,
        layers: [{ name: 'F.Cu', kind: 'copper', thickness_um: 35 }],
      },
      placements: [],
      copper: { traces: [], vias: [], zone_intents: [], regions: [] },
      rules: null,
    },
    fab: { parts: [], profile: 'jlcpcb' },
  };
}

export function makeCircuitPart(id: string, reference: string, value: string): CircuitPart {
  return {
    id,
    reference,
    value,
    part_type: { id: 'pt_1', version: 1, digest: `sha256:${'0'.repeat(64)}` },
    package_variant_id: 'pkg_1',
  };
}

export function makePartsResponse(
  id: string,
  revision: number,
  parts: CircuitPart[],
): PartsResponse {
  return { project_id: id, revision, parts };
}

export function makeNet(
  id: string,
  name: string,
  pins: Array<{ part_id: string; pin_number: string }>,
): Net {
  return { id, name, net_class_id: 'nc_1', pins };
}

export function makeNetClass(id: string): NetClass {
  return {
    id,
    track_width_um: 200,
    clearance_um: 150,
    via_diameter_um: 600,
    via_drill_um: 300,
    layer_preference: ['F.Cu', 'B.Cu'],
  };
}

export function makeNetsResponse(id: string, revision: number, nets: Net[]): NetsResponse {
  return { project_id: id, revision, nets, net_classes: [makeNetClass('nc_1')] };
}

export function makeBoardResponse(
  id: string,
  revision: number,
  placements: Array<{
    part_id: string;
    position: PointUm;
    rotation_mdeg: number;
    side: 'F' | 'B';
  }>,
): BoardResponse {
  return {
    project_id: id,
    revision,
    board: {
      outline: { contours: [] },
      stackup: {
        board_thickness_um: 1600,
        layers: [
          { name: 'F.Cu', kind: 'copper', thickness_um: 35 },
          { name: 'B.Cu', kind: 'copper', thickness_um: 35 },
        ],
      },
      placements,
      copper: { traces: [], vias: [], zone_intents: [], regions: [] },
      rules: null,
    },
  };
}

export function makeCopperResponse(id: string, revision: number): CopperResponse {
  return {
    project_id: id,
    revision,
    copper: { traces: [], vias: [], zone_intents: [], regions: [] },
  };
}

export function makeAirwire(net_id: string, from: PointUm, to: PointUm): Airwire {
  return { net_id, from, to, length_um: 1000 };
}

export function makeRatsnestResponse(
  id: string,
  revision: number,
  airwires: Airwire[],
): RatsnestResponse {
  return { project_id: id, revision, airwires };
}

export function makeDiagnostic(
  id: string,
  code: string,
  message: string,
  location: DiagnosticLocation | null,
): Diagnostic {
  return {
    id,
    code,
    objects: [],
    location,
    measurements: [],
    message,
  };
}

export function makeCheckSection(
  status: 'pass' | 'warn' | 'fail',
  errors: Diagnostic[],
  warnings: Diagnostic[],
): CheckSection {
  return { status, errors, warnings };
}

export function makeRouteSection(status: 'complete' | 'incomplete' | 'fail'): RouteSection {
  return {
    status,
    errors: [],
    warnings: [],
    unrouted_nets: [],
    disconnected_components: {},
    airwires: 0,
    via_count: 0,
    total_trace_um: 0,
  };
}

export function makeFabSection(status: 'pass' | 'warn' | 'fail'): FabSection {
  return { status, errors: [], warnings: [], missing_lcsc: [], dnp_parts: [] };
}

export function makeChecksEnvelope(id: string, revision: number): ChecksEnvelope {
  return {
    project_id: id,
    revision,
    erc: makeCheckSection(
      'fail',
      [
        makeDiagnostic('d_1', 'ERC_MISSING_PIN', 'pin is unconnected', {
          x_um: 1000,
          y_um: 2000,
          layer: 'F.Cu',
        }),
      ],
      [],
    ),
    placement: makeCheckSection('pass', [], []),
    drc: makeCheckSection(
      'warn',
      [],
      [makeDiagnostic('d_2', 'DRC_TIGHT', 'clearance is tight', null)],
    ),
    route: makeRouteSection('incomplete'),
    fab: makeFabSection('pass'),
  };
}

export function makeConnectivityResponse(
  id: string,
  revision: number,
  netId: string,
): ConnectivityResponse {
  return {
    project_id: id,
    revision,
    net_id: netId,
    complete: false,
    components: [],
    remaining_endpoints: [],
    shorts: [],
  };
}

export function makeLeaseState(author: string): LeaseState {
  return { author, acquired_at: 1000, expires_at: 2000 };
}

export function makeBoardSvg(projectId: string, revision: number): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1000" width="1000" height="1000" role="img" aria-labelledby="board-title board-desc" data-project-id="${projectId}" data-linear-unit="um" data-revision="${revision}">
  <title id="board-title">Board projection</title>
  <desc id="board-desc">Board projection for project ${projectId} at revision ${revision}</desc>
  <style>.pad { fill: #000; }</style>
  <g id="layer-background"><rect x="0" y="0" width="1000" height="1000" fill="#ffffff"/></g>
  <g id="layer--F.Cu" data-layer="F.Cu">
    <circle id="pad--p1--1--copper--F.Cu" cx="100" cy="100" r="50" fill="#000" data-part-id="${PART_A}" data-pad-number="1"/>
  </g>
  <g id="layer--B.Cu" data-layer="B.Cu">
    <circle id="pad--p2--1--copper--B.Cu" cx="500" cy="500" r="50" fill="#000" data-part-id="${PART_B}" data-pad-number="1"/>
  </g>
  <g id="layer-drills"></g>
  <g id="layer-outline"></g>
</svg>
`;
}

export function makeWiringSvg(projectId: string, revision: number): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 320" width="640" height="320" role="img" aria-labelledby="wiring-title wiring-desc" data-project-id="${projectId}" data-revision="${revision}">
  <title id="wiring-title">Wiring projection</title>
  <desc id="wiring-desc">Wiring projection for project ${projectId} at revision ${revision}</desc>
  <style>.wire { stroke: #000; }</style>
  <g id="layer-net-rails"></g>
  <g id="layer-wires">
    <path id="wire--n1--p1--1" class="wire" d="M 10 10 H 100" data-net-id="${NET_A}" data-part-id="${PART_A}" data-pin-number="1"/>
  </g>
  <g id="layer-symbols">
    <g id="part--p1" class="part" data-part-id="${PART_A}" data-reference="R1" data-value="10k">
      <g id="unit--p1--u1" data-unit-id="u1">
        <circle id="pin--p1--1" class="pin" cx="10" cy="10" r="3" data-pin-number="1" data-pin-type="passive"/>
      </g>
    </g>
  </g>
  <g id="layer-markers"></g>
  <g id="layer-labels"></g>
</svg>
`;
}

export interface ProjectFixture {
  readonly snapshot: ProjectSnapshot;
  readonly parts: PartsResponse;
  readonly nets: NetsResponse;
  readonly board: BoardResponse;
  readonly copper: CopperResponse;
  readonly ratsnest: RatsnestResponse;
  readonly checks: ChecksEnvelope;
  readonly wiringSvg: string;
  readonly boardSvg: string;
  readonly lease: LeaseState | null;
}

export function makeProjectFixture(id = PROJ, revision = 1, name = 'Demo board'): ProjectFixture {
  const partA = makeCircuitPart(PART_A, 'R1', '10k');
  const partB = makeCircuitPart(PART_B, 'C1', '100n');
  return {
    snapshot: makeSnapshot(id, revision, name),
    parts: makePartsResponse(id, revision, [partA, partB]),
    nets: makeNetsResponse(id, revision, [
      makeNet(NET_A, 'VCC', [
        { part_id: PART_A, pin_number: '1' },
        { part_id: PART_B, pin_number: '1' },
      ]),
    ]),
    board: makeBoardResponse(id, revision, [
      { part_id: PART_A, position: { x_um: 1000, y_um: 2000 }, rotation_mdeg: 90000, side: 'F' },
      { part_id: PART_B, position: { x_um: 3000, y_um: 4000 }, rotation_mdeg: 0, side: 'F' },
    ]),
    copper: makeCopperResponse(id, revision),
    ratsnest: makeRatsnestResponse(id, revision, [
      makeAirwire(NET_A, { x_um: 1000, y_um: 2000 }, { x_um: 3000, y_um: 4000 }),
    ]),
    checks: makeChecksEnvelope(id, revision),
    wiringSvg: makeWiringSvg(id, revision),
    boardSvg: makeBoardSvg(id, revision),
    lease: null,
  };
}

/** Assemble a coherent `RevisionBundle` from a fixture (mirrors `toBundle`). */
export function toRevisionBundle(fixture: ProjectFixture): RevisionBundle {
  return {
    projectId: fixture.snapshot.id,
    revision: fixture.snapshot.revision,
    etag: null,
    snapshot: fixture.snapshot,
    board: fixture.board,
    parts: fixture.parts,
    nets: fixture.nets,
    copper: fixture.copper,
    ratsnest: fixture.ratsnest,
    checks: fixture.checks,
    wiringSvg: fixture.wiringSvg,
    boardSvg: fixture.boardSvg,
  };
}
