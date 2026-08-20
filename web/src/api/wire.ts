// Typed aliases derived from the generated OpenAPI client. No DTO is
// re-declared here: every alias indexes the generated `paths` response content
// and wraps it in the same `Readable` transform openapi-fetch applies to
// response bodies. This makes the aliases exactly match what `apiClient`
// returns (in particular, tuple schemas such as `Via.span` arrive as arrays).
//
// Wire field names remain the exact snake_case from the schemas
// (`expected_revision`, `rotation_mdeg`, `x_um`, `net_class_id`, ...). There is
// deliberately no camelCase serialization layer.

import type { Readable } from 'openapi-typescript-helpers';
import type { components, paths } from './generated/v1';

export type ErrorEnvelope = components['schemas']['ErrorEnvelope'];
export type ErrorBody = components['schemas']['ErrorBody'];

export type ProjectSnapshot = Readable<
  paths['/projects/{id}']['get']['responses'][200]['content']['application/json']
>;
export type PartsResponse = Readable<
  paths['/projects/{id}/parts']['get']['responses'][200]['content']['application/json']
>;
export type NetsResponse = Readable<
  paths['/projects/{id}/nets']['get']['responses'][200]['content']['application/json']
>;
export type BoardResponse = Readable<
  paths['/projects/{id}/board']['get']['responses'][200]['content']['application/json']
>;
export type CopperResponse = Readable<
  paths['/projects/{id}/copper']['get']['responses'][200]['content']['application/json']
>;
export type RatsnestResponse = Readable<
  paths['/projects/{id}/ratsnest']['get']['responses'][200]['content']['application/json']
>;
export type ChecksEnvelope = Readable<
  paths['/projects/{id}/checks']['get']['responses'][200]['content']['application/json']
>;
export type ConnectivityResponse = Readable<
  paths['/projects/{id}/nets/{netId}/connectivity']['get']['responses'][200]['content']['application/json']
>;
export type LeaseState = Readable<
  paths['/projects/{id}/lease']['get']['responses'][200]['content']['application/json']
>;
export type PartType = Readable<
  paths['/part-types/{id}/versions/{version}']['get']['responses'][200]['content']['application/json']
>;

// Nested DTOs derived from the response wrappers above.
export type CircuitPart = PartsResponse['parts'][number];
export type Net = NetsResponse['nets'][number];
export type NetClass = NetsResponse['net_classes'][number];
export type PinRef = Net['pins'][number];

export type Board = BoardResponse['board'];
export type Placement = Board['placements'][number];
export type Copper = CopperResponse['copper'];
export type Trace = Copper['traces'][number];
export type Via = Copper['vias'][number];
export type ZoneIntent = Copper['zone_intents'][number];
export type ConductiveRegion = Copper['regions'][number];

export type Airwire = RatsnestResponse['airwires'][number];
export type PointUm = Airwire['from'];

export type Diagnostic = ChecksEnvelope['erc']['errors'][number];
export type DiagnosticLocation = NonNullable<Diagnostic['location']>;
export type Measurement = Diagnostic['measurements'][number];
export type CheckSection = ChecksEnvelope['erc'];
export type RouteSection = ChecksEnvelope['route'];
export type FabSection = ChecksEnvelope['fab'];
export type ObjectRef = Diagnostic['objects'][number];

// --- Mutation / request-body DTOs -------------------------------------------
//
// The projection aliases above wrap response bodies in `Readable`, which widens
// fixed tuples (notably `Via.span: ["F.Cu", "B.Cu"]`) into arrays. Request
// bodies must carry the *exact* component schema, so the mutation pipeline and
// candidate-check payloads reference `components["schemas"]` directly. These
// are not re-declared DTOs: each name indexes the generated contract.

export type Operation = components['schemas']['Operation'];
export type OperationType = Operation['type'];
export type OperationEnvelope = components['schemas']['OperationEnvelope'];
export type OperationResult = components['schemas']['OperationResult'];
export type OperationItemResult = components['schemas']['OperationItemResult'];

export type CandidateCopper = components['schemas']['CandidateCopper'];
export type CandidateCheckRequest = components['schemas']['CandidateCheckRequest'];
export type CandidateCheckResponse = components['schemas']['CandidateCheckResponse'];

// Exact copper object shapes for request bodies (tuple-preserving).
export type TraceObject = components['schemas']['Trace'];
export type ViaObject = components['schemas']['Via'];
export type ZoneIntentObject = components['schemas']['ZoneIntent'];
export type RegionObject = components['schemas']['ConductiveRegion'];

// Exact board/circuit object shapes for request bodies.
export type BoardOutlineObject = components['schemas']['BoardOutline'];
export type StackupObject = components['schemas']['Stackup'];
export type RuleSetObject = components['schemas']['RuleSet'];
export type FabPartObject = components['schemas']['FabPart'];
