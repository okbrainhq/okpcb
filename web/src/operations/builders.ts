// Typed operation builders (phase8 §7). Every persistent project edit is one of
// these exact generated `Operation` items inside the ordinary public envelope.
//
// The builders are exhaustive over the generated discriminated union: a
// TypeScript `never` assertion in `operationTypeLabel` makes generation fail at
// compile time if a new operation variant is added without an explicit UI
// decision. No operation is reconstructed, renamed, or partially serialized
// here; each builder emits the exact snake_case wire fields.

import type { components } from '../api/generated/v1';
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
import type { Operation, OperationType } from '../api/wire';

type Schemas = components['schemas'];

export type Point = Schemas['PointUm'];
export type AssetRef = Schemas['AssetRef'];
export type CircuitPartObject = Schemas['CircuitPart'];
export type NetObject = Schemas['Net'];
export type NetClassObject = Schemas['NetClass'];
export type PinRefObject = Schemas['PinRef'];
export type LineOrArcSegment = Schemas['LineOrArcSegment'];

/** Narrow an operation to a single discriminated member. */
type Op<T extends OperationType> = Extract<Operation, { type: T }>;

type StableId = string;
type Side = 'F' | 'B';

// --- Project ----------------------------------------------------------------

export function setProjectName(name: string): Op<'set_project_name'> {
  return { type: 'set_project_name', name };
}

// --- Parts ------------------------------------------------------------------

export function addPart(part: CircuitPartObject): Op<'add_part'> {
  return { type: 'add_part', part };
}

export function updatePart(partId: StableId, reference: string, value: string): Op<'update_part'> {
  return { type: 'update_part', part_id: partId, reference, value };
}

export function removePart(partId: StableId): Op<'remove_part'> {
  return { type: 'remove_part', part_id: partId };
}

export function migratePartAsset(
  partId: StableId,
  partType: AssetRef,
  packageVariantId: StableId,
): Op<'migrate_part_asset'> {
  return {
    type: 'migrate_part_asset',
    part_id: partId,
    part_type: partType,
    package_variant_id: packageVariantId,
  };
}

// --- Nets -------------------------------------------------------------------

export function addNet(net: NetObject): Op<'add_net'> {
  return { type: 'add_net', net };
}

export function updateNet(net: NetObject): Op<'update_net'> {
  return { type: 'update_net', net };
}

export function removeNet(netId: StableId): Op<'remove_net'> {
  return { type: 'remove_net', net_id: netId };
}

export function setNoConnect(pin: PinRefObject, present: boolean): Op<'set_no_connect'> {
  return { type: 'set_no_connect', pin, present };
}

// --- Net classes ------------------------------------------------------------

export function addNetClass(netClass: NetClassObject): Op<'add_net_class'> {
  return { type: 'add_net_class', net_class: netClass };
}

export function updateNetClass(netClass: NetClassObject): Op<'update_net_class'> {
  return { type: 'update_net_class', net_class: netClass };
}

export function removeNetClass(netClassId: StableId): Op<'remove_net_class'> {
  return { type: 'remove_net_class', net_class_id: netClassId };
}

// --- Board policy -----------------------------------------------------------

export function setOutline(outline: BoardOutlineObject): Op<'set_outline'> {
  return { type: 'set_outline', outline };
}

export function setStackup(stackup: StackupObject): Op<'set_stackup'> {
  return { type: 'set_stackup', stackup };
}

export function setRules(rules: RuleSetObject): Op<'set_rules'> {
  return { type: 'set_rules', rules };
}

// --- Placement --------------------------------------------------------------

export function placePart(
  partId: StableId,
  position: Point,
  rotationMdeg: number,
  side: Side,
): Op<'place_part'> {
  return { type: 'place_part', part_id: partId, position, rotation_mdeg: rotationMdeg, side };
}

export function movePart(partId: StableId, position: Point): Op<'move_part'> {
  return { type: 'move_part', part_id: partId, position };
}

export function rotatePart(partId: StableId, rotationMdeg: number): Op<'rotate_part'> {
  return { type: 'rotate_part', part_id: partId, rotation_mdeg: rotationMdeg };
}

export function flipPart(partId: StableId, side: Side): Op<'flip_part'> {
  return { type: 'flip_part', part_id: partId, side };
}

export function unplacePart(partId: StableId): Op<'unplace_part'> {
  return { type: 'unplace_part', part_id: partId };
}

// --- Fabrication ------------------------------------------------------------

export function setFabPart(fabPart: FabPartObject): Op<'set_fab_part'> {
  return { type: 'set_fab_part', fab_part: fabPart };
}

export function setFabProfile(profile: 'jlcpcb'): Op<'set_fab_profile'> {
  return { type: 'set_fab_profile', profile };
}

// --- Copper: traces ---------------------------------------------------------

export function addTrace(trace: TraceObject): Op<'add_trace'> {
  return { type: 'add_trace', trace };
}

export function updateTrace(trace: TraceObject): Op<'update_trace'> {
  return { type: 'update_trace', trace };
}

export function removeTrace(traceId: StableId): Op<'remove_trace'> {
  return { type: 'remove_trace', trace_id: traceId };
}

// --- Copper: vias -----------------------------------------------------------

export function addVia(via: ViaObject): Op<'add_via'> {
  return { type: 'add_via', via };
}

export function updateVia(via: ViaObject): Op<'update_via'> {
  return { type: 'update_via', via };
}

export function removeVia(viaId: StableId): Op<'remove_via'> {
  return { type: 'remove_via', via_id: viaId };
}

// --- Copper: zone intents ---------------------------------------------------

export function addZoneIntent(zoneIntent: ZoneIntentObject): Op<'add_zone_intent'> {
  return { type: 'add_zone_intent', zone_intent: zoneIntent };
}

export function updateZoneIntent(zoneIntent: ZoneIntentObject): Op<'update_zone_intent'> {
  return { type: 'update_zone_intent', zone_intent: zoneIntent };
}

export function removeZoneIntent(zoneIntentId: StableId): Op<'remove_zone_intent'> {
  return { type: 'remove_zone_intent', zone_intent_id: zoneIntentId };
}

// --- Copper: explicit regions ----------------------------------------------

export function addRegion(region: RegionObject): Op<'add_region'> {
  return { type: 'add_region', region };
}

export function updateRegion(region: RegionObject): Op<'update_region'> {
  return { type: 'update_region', region };
}

export function removeRegion(regionId: StableId): Op<'remove_region'> {
  return { type: 'remove_region', region_id: regionId };
}

// --- Exhaustiveness ---------------------------------------------------------

/**
 * Human-readable label for an operation item (used in conflict/confirmation
 * dialogs). The switch is exhaustive over the generated `Operation` union: the
 * `never` assertion in the default arm fails to compile if a new variant is
 * introduced without a matching builder/label decision.
 */
export function operationTypeLabel(op: Operation): string {
  switch (op.type) {
    case 'set_project_name':
      return 'Rename project';
    case 'add_part':
      return 'Add part';
    case 'update_part':
      return 'Update part';
    case 'remove_part':
      return 'Remove part';
    case 'migrate_part_asset':
      return 'Migrate part asset';
    case 'add_net':
      return 'Add net';
    case 'update_net':
      return 'Update net';
    case 'remove_net':
      return 'Remove net';
    case 'set_no_connect':
      return 'Set no-connect';
    case 'add_net_class':
      return 'Add net class';
    case 'update_net_class':
      return 'Update net class';
    case 'remove_net_class':
      return 'Remove net class';
    case 'set_outline':
      return 'Set outline';
    case 'set_stackup':
      return 'Set stackup';
    case 'set_rules':
      return 'Set rules';
    case 'place_part':
      return 'Place part';
    case 'move_part':
      return 'Move part';
    case 'rotate_part':
      return 'Rotate part';
    case 'flip_part':
      return 'Flip part';
    case 'unplace_part':
      return 'Unplace part';
    case 'set_fab_part':
      return 'Set fab part';
    case 'set_fab_profile':
      return 'Set fab profile';
    case 'add_trace':
      return 'Add trace';
    case 'update_trace':
      return 'Update trace';
    case 'remove_trace':
      return 'Remove trace';
    case 'add_via':
      return 'Add via';
    case 'update_via':
      return 'Update via';
    case 'remove_via':
      return 'Remove via';
    case 'add_zone_intent':
      return 'Add zone intent';
    case 'update_zone_intent':
      return 'Update zone intent';
    case 'remove_zone_intent':
      return 'Remove zone intent';
    case 'add_region':
      return 'Add region';
    case 'update_region':
      return 'Update region';
    case 'remove_region':
      return 'Remove region';
    default: {
      // Compile-time exhaustiveness gate: if a new union member exists, `op`
      // is not `never` here and this assignment fails type-checking.
      const exhaustive: never = op;
      return exhaustive;
    }
  }
}
