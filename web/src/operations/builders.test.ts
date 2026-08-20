import { describe, expect, it } from 'vitest';
import {
  addNet,
  addNetClass,
  addPart,
  addRegion,
  addTrace,
  addVia,
  addZoneIntent,
  flipPart,
  migratePartAsset,
  movePart,
  operationTypeLabel,
  placePart,
  removeNet,
  removeNetClass,
  removePart,
  removeRegion,
  removeTrace,
  removeVia,
  removeZoneIntent,
  rotatePart,
  setFabPart,
  setFabProfile,
  setNoConnect,
  setOutline,
  setProjectName,
  setRules,
  setStackup,
  unplacePart,
  updateNet,
  updateNetClass,
  updatePart,
  updateRegion,
  updateTrace,
  updateVia,
  updateZoneIntent,
} from './builders';
import type {
  AssetRef,
  CircuitPartObject,
  NetClassObject,
  NetObject,
  PinRefObject,
  Point,
} from './builders';
import type {
  BoardOutlineObject,
  FabPartObject,
  RegionObject,
  RuleSetObject,
  StackupObject,
  TraceObject,
  ViaObject,
  ZoneIntentObject,
} from '../api/wire';
import type { Operation } from '../api/wire';

const DIGEST = `sha256:${'0'.repeat(64)}`;
const assetRef: AssetRef = { id: 'pt1', version: 1, digest: DIGEST };
const part: CircuitPartObject = {
  id: 'p1',
  reference: 'R1',
  value: '10k',
  part_type: assetRef,
  package_variant_id: 'pv1',
};
const net: NetObject = {
  id: 'n1',
  name: 'VCC',
  net_class_id: 'nc1',
  pins: [{ part_id: 'p1', pin_number: '1' }],
};
const netClass: NetClassObject = {
  id: 'nc1',
  track_width_um: 200,
  clearance_um: 150,
  via_diameter_um: 600,
  via_drill_um: 300,
  layer_preference: ['F.Cu', 'B.Cu'],
};
const pin: PinRefObject = { part_id: 'p1', pin_number: '1' };
const point: Point = { x_um: 100, y_um: 200 };
const outline: BoardOutlineObject = { contours: [] };
const stackup: StackupObject = {
  board_thickness_um: 1600,
  layers: [{ name: 'F.Cu', kind: 'copper', thickness_um: 35 }],
};
const rules: RuleSetObject = {
  copper: {
    min_track_width_um: 100,
    min_clearance_um: 100,
    min_edge_clearance_um: 100,
    min_region_width_um: 100,
  },
  vias: { min_diameter_um: 300, min_drill_um: 150, min_annular_ring_um: 75 },
  drills: {
    min_pth_drill_um: 150,
    min_npth_drill_um: 150,
    min_slot_width_um: 150,
    min_hole_to_hole_um: 100,
    min_copper_to_hole_um: 100,
    min_hole_to_edge_um: 100,
  },
  mask: { min_sliver_um: 100, min_expansion_um: 25 },
  silk: { min_width_um: 100, min_clearance_to_mask_um: 50 },
  placement: { courtyard_clearance_um: 100, component_to_edge_um: 100 },
};
const fabPart: FabPartObject = {
  part_id: 'p1',
  lcsc_part: null,
  dnp: false,
  rotation_offset_mdeg: 0,
};
const trace: TraceObject = {
  id: 't1',
  net_id: 'n1',
  layer: 'F.Cu',
  width_um: 200,
  start: { x_um: 0, y_um: 0 },
  path: [{ kind: 'line', to: { x_um: 1000, y_um: 0 } }],
};
const via: ViaObject = {
  id: 'v1',
  net_id: 'n1',
  position: { x_um: 500, y_um: 500 },
  diameter_um: 600,
  drill_um: 300,
  span: ['F.Cu', 'B.Cu'],
};
const zoneIntent: ZoneIntentObject = {
  id: 'z1',
  net_id: 'n1',
  layer: 'F.Cu',
  boundary: { rings: [] },
  clearance_um: 200,
  priority: 0,
  thermal: { mode: 'solid' },
};
const region: RegionObject = {
  id: 'r1',
  zone_intent_id: null,
  net_id: 'n1',
  layer: 'F.Cu',
  rings: [],
};

describe('operation builders emit exact payloads', () => {
  it('project and parts', () => {
    expect(setProjectName('Demo')).toEqual({ type: 'set_project_name', name: 'Demo' });
    expect(addPart(part)).toEqual({ type: 'add_part', part });
    expect(updatePart('p1', 'R2', '20k')).toEqual({
      type: 'update_part',
      part_id: 'p1',
      reference: 'R2',
      value: '20k',
    });
    expect(removePart('p1')).toEqual({ type: 'remove_part', part_id: 'p1' });
    expect(migratePartAsset('p1', assetRef, 'pv2')).toEqual({
      type: 'migrate_part_asset',
      part_id: 'p1',
      part_type: assetRef,
      package_variant_id: 'pv2',
    });
  });

  it('nets and net classes', () => {
    expect(addNet(net)).toEqual({ type: 'add_net', net });
    expect(updateNet(net)).toEqual({ type: 'update_net', net });
    expect(removeNet('n1')).toEqual({ type: 'remove_net', net_id: 'n1' });
    expect(setNoConnect(pin, true)).toEqual({ type: 'set_no_connect', pin, present: true });
    expect(addNetClass(netClass)).toEqual({ type: 'add_net_class', net_class: netClass });
    expect(updateNetClass(netClass)).toEqual({ type: 'update_net_class', net_class: netClass });
    expect(removeNetClass('nc1')).toEqual({ type: 'remove_net_class', net_class_id: 'nc1' });
  });

  it('board policy', () => {
    expect(setOutline(outline)).toEqual({ type: 'set_outline', outline });
    expect(setStackup(stackup)).toEqual({ type: 'set_stackup', stackup });
    expect(setRules(rules)).toEqual({ type: 'set_rules', rules });
  });

  it('placement', () => {
    expect(placePart('p1', point, 90000, 'F')).toEqual({
      type: 'place_part',
      part_id: 'p1',
      position: point,
      rotation_mdeg: 90000,
      side: 'F',
    });
    expect(movePart('p1', point)).toEqual({ type: 'move_part', part_id: 'p1', position: point });
    expect(rotatePart('p1', 45000)).toEqual({
      type: 'rotate_part',
      part_id: 'p1',
      rotation_mdeg: 45000,
    });
    expect(flipPart('p1', 'B')).toEqual({ type: 'flip_part', part_id: 'p1', side: 'B' });
    expect(unplacePart('p1')).toEqual({ type: 'unplace_part', part_id: 'p1' });
  });

  it('fabrication', () => {
    expect(setFabPart(fabPart)).toEqual({ type: 'set_fab_part', fab_part: fabPart });
    expect(setFabProfile('jlcpcb')).toEqual({ type: 'set_fab_profile', profile: 'jlcpcb' });
  });

  it('copper: traces, vias, zone intents, regions', () => {
    expect(addTrace(trace)).toEqual({ type: 'add_trace', trace });
    expect(updateTrace(trace)).toEqual({ type: 'update_trace', trace });
    expect(removeTrace('t1')).toEqual({ type: 'remove_trace', trace_id: 't1' });
    expect(addVia(via)).toEqual({ type: 'add_via', via });
    expect(updateVia(via)).toEqual({ type: 'update_via', via });
    expect(removeVia('v1')).toEqual({ type: 'remove_via', via_id: 'v1' });
    expect(addZoneIntent(zoneIntent)).toEqual({ type: 'add_zone_intent', zone_intent: zoneIntent });
    expect(updateZoneIntent(zoneIntent)).toEqual({
      type: 'update_zone_intent',
      zone_intent: zoneIntent,
    });
    expect(removeZoneIntent('z1')).toEqual({ type: 'remove_zone_intent', zone_intent_id: 'z1' });
    expect(addRegion(region)).toEqual({ type: 'add_region', region });
    expect(updateRegion(region)).toEqual({ type: 'update_region', region });
    expect(removeRegion('r1')).toEqual({ type: 'remove_region', region_id: 'r1' });
  });
});

describe('operationTypeLabel is exhaustive', () => {
  const all: Array<{ op: Operation; label: string }> = [
    { op: setProjectName('x'), label: 'Rename project' },
    { op: addPart(part), label: 'Add part' },
    { op: updatePart('p1', 'R2', 'v'), label: 'Update part' },
    { op: removePart('p1'), label: 'Remove part' },
    { op: migratePartAsset('p1', assetRef, 'pv2'), label: 'Migrate part asset' },
    { op: addNet(net), label: 'Add net' },
    { op: updateNet(net), label: 'Update net' },
    { op: removeNet('n1'), label: 'Remove net' },
    { op: setNoConnect(pin, true), label: 'Set no-connect' },
    { op: addNetClass(netClass), label: 'Add net class' },
    { op: updateNetClass(netClass), label: 'Update net class' },
    { op: removeNetClass('nc1'), label: 'Remove net class' },
    { op: setOutline(outline), label: 'Set outline' },
    { op: setStackup(stackup), label: 'Set stackup' },
    { op: setRules(rules), label: 'Set rules' },
    { op: placePart('p1', point, 0, 'F'), label: 'Place part' },
    { op: movePart('p1', point), label: 'Move part' },
    { op: rotatePart('p1', 0), label: 'Rotate part' },
    { op: flipPart('p1', 'F'), label: 'Flip part' },
    { op: unplacePart('p1'), label: 'Unplace part' },
    { op: setFabPart(fabPart), label: 'Set fab part' },
    { op: setFabProfile('jlcpcb'), label: 'Set fab profile' },
    { op: addTrace(trace), label: 'Add trace' },
    { op: updateTrace(trace), label: 'Update trace' },
    { op: removeTrace('t1'), label: 'Remove trace' },
    { op: addVia(via), label: 'Add via' },
    { op: updateVia(via), label: 'Update via' },
    { op: removeVia('v1'), label: 'Remove via' },
    { op: addZoneIntent(zoneIntent), label: 'Add zone intent' },
    { op: updateZoneIntent(zoneIntent), label: 'Update zone intent' },
    { op: removeZoneIntent('z1'), label: 'Remove zone intent' },
    { op: addRegion(region), label: 'Add region' },
    { op: updateRegion(region), label: 'Update region' },
    { op: removeRegion('r1'), label: 'Remove region' },
  ];

  it('labels every operation variant (34)', () => {
    expect(all).toHaveLength(34);
    for (const { op, label } of all) {
      expect(operationTypeLabel(op)).toBe(label);
    }
  });
});
