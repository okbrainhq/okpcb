# Phase 7 implementation plan — IMIX de novo integration

## 0. Status, authority, and definition of done

This document plans `DESIGN.md` §9 item 9 and §§11–12. `DESIGN.md` is normative; the Phase 1–6 plans and the frozen v1 JSON Schema/OpenAPI contracts remain in force. Phase 7 adds an integration fixture and harness, not an IMIX-specific kernel path.

**Definition of done:** against a fresh SQLite database and empty asset/artifact roots, an external-style agent replays a recorded sequence using only `http://127.0.0.1:<port>/api/v1`. That sequence creates every asset and an empty project, authors an independent four-channel IMIX circuit and board, routes it with explicit traces/vias/regions, and exports BOM/CPL/Gerber/Excellon. Internal checks and independent Phase 6 parse-back then prove circuit, mechanical, routing, and manufacturing semantics without importing or copying KiCad geometry.

Inherited invariants:

- Rust, Axum, rusqlite, immutable assets, reducer operations, and integer `i64` micrometre/millidegree geometry.
- Every persistent project-domain change uses `POST /projects/:id/ops`; project and immutable-asset creation use their existing public lifecycle endpoints.
- Views, connectivity, ratsnest, spatial results, checks, and fabrication models are derived, not written into the project.
- There is no autorouter, automatic placement solver, zone-fill engine, KiCad parser, or privileged IMIX endpoint.
- A `ZoneIntent` is non-conductive metadata. Only explicitly authored `ConductiveRegion` polygons are plane copper.

## 1. Mandatory reconciliation gates

Phase 7 must not freeze its fixture until these gates are resolved and recorded in the fixture README.

### 1.1 Net-count/no-connect gate

Manual intent review exposes a normative counting ambiguity that must not be hidden with a dummy net:

- The reference PCB has 33 non-empty net records. One is KiCad's generated singleton `unconnected-(INPUT1-Pin_5-Pad5)`; the other 32 are routable electrical endpoint sets.
- `DESIGN.md` §5.1 explicitly models `INPUT1.5` in `circuit.no_connects`.
- The frozen v1 invariant says a pin may be on at most one net and never both a net and `no_connects`.
- Phase 3 emits `ERC_NET_SINGLE_PIN` for a singleton net.

The internally consistent, preferred interpretation is therefore **32 `Circuit.nets` plus one explicit no-connect, i.e. 33 logical connectivity intents**. The full 33-row reference inventory is listed in §5.3, with the final row marked `set_no_connect` rather than `add_net`. Before implementation, the owner must clarify the “33 nets” wording in `DESIGN.md` §§11.1/12.1 or explicitly approve that interpretation. The fixture must not both add the singleton and declare it NC, invent a 33rd routable net, or silently allow-list a single-pin ERC error.

If the normative decision instead requires 33 `Net` objects, it must also state which real two-or-more-pin endpoint set is missing from the curated graph. Until then, the preferred 32+NC model is the only one that satisfies the existing contract and clean ERC simultaneously.

### 1.2 Footprint-provenance gate

The reference establishes that seven footprint families are required, but reference pad/courtyard geometry is not copied. Each independently authored footprint needs a review record naming its mechanical source (manufacturer drawing, IPC land-pattern rule, or selected connector/pot drawing), revision, units, tolerances, pin-one convention, and reviewer. The two custom/mechanical families—Bread-style power connector and RV09 potentiometer—must be signed off before placement or routing; a family name is not evidence that its holes or pins fit.

### 1.3 Prerequisite capability gate

The Phase 1–6 acceptance chains must be green, including four-layer placement transforms, explicit-region connectivity, complete DRC, JLCPCB BOM/CPL transforms, deterministic Gerber/Excellon export, and independent parse-back. If IMIX exposes a generic defect, fix and conformance-test the generic capability first. Do not work around it in `fixtures/imix/`, reach into SQLite, or weaken an IMIX expectation.

## 2. Clean-room use of the reference

### 2.1 Permitted intent extraction

A human/agent may inspect `golden/bread-modular/modules/imix/` only to manually curate these specification facts:

- `imix.kicad_sch`: fitted physical references, values, logical pin identities, pin-level endpoint sets, multi-unit MCP6002 meaning, and intentional opens.
- `production/bom.csv`: inventory/value/package grouping and LCSC field presence.
- `production/positions.csv` plus mechanical inspection of `imix.kicad_pcb`: board outline/stackup and only the connector/pot interface centers, sides, and keyed orientations.
- `production/imix.zip`: read-only confirmation of layer functions, board profile, drill/slot classes, and the quality bar consumed by the Phase 6 semantic checker.

The resulting bounded facts are:

- four-channel buffered/inverting mixer intent;
- seven footprint families;
- 58 fitted parts: 54 front/top and four back/bottom;
- 33 reference named net records, one of which is the generated INPUT1.5 unconnected singleton, normalized as §1.1 requires;
- one 30.48 mm × 68.58 mm rectangular board, four copper layers, 1.6 mm FR4, nominal 1 oz/35 µm copper;
- mechanically anchored connector and pot features in §6;
- minimum 0.20 mm clearance, 0.20 mm ordinary track, 0.60 mm via diameter, and 0.30 mm via drill.

`bom.csv` contains an empty `LCSC Part #` field for every group. The implementation records `lcsc_part: null` rather than inventing supplier numbers. All 58 entries are fitted (`dnp: false`).

### 2.2 Explicitly forbidden use

The implementation, fixture generator, replay runner, and tests must not:

1. parse/import/convert a `.kicad_sch` or `.kicad_pcb` into project operations;
2. generate JSON from KiCad board geometry;
3. transcribe or transform reference track endpoints, bends, widths, via coordinates, zone boundaries, filled polygons, or keepouts;
4. point-clone unconstrained reference placements, including by applying a global translation/reflection/scale or copying relative deltas;
5. use reference segment/via/zone counts as targets;
6. invoke KiCad, a fabrication website, the network, or the golden tree while authoring/replaying the project;
7. feed normalized golden geometry back into project creation, candidate checks, or operation bodies.

Mechanically constrained anchor coordinates are permitted because they define the mating interface. All other placement and all copper are independent decisions. The final script contains no `.kicad_*` path or golden coordinate source.

### 2.3 One-way reference comparison

Use two isolated jobs:

- **De novo replay:** golden tree unreadable; creates assets/project, checks, and outputs solely from `fixtures/imix/` through HTTP.
- **Read-only reference comparison:** after replay is complete, the Phase 6 checker may normalize the generated archive and reference production archive and compare only §12 stable signatures (layer functions, profile, inventory, required mechanical anchors, drill classes, and connected-component meaning where identity survives). That process receives no project write capability and its output is never an authoring input.

This separation proves the golden board is a specification/check oracle, not a runtime dependency.

## 3. Planned deliverables and operation-script contract

Follow existing repository naming rather than adding a new application. Planned files are:

```text
fixtures/imix/
  README.md                         # provenance boundary, gate decisions, replay command
  manifest.json                     # schema version and SHA-256 of every fixture member
  intent.json                       # curated inventory, graph, NC, interface, tolerances
  assets/
    fp-r-0402-1005.v1.json
    fp-c-0402-1005.v1.json
    fp-c-1206-3216.v1.json
    fp-conn-socket-1x05-p254.v1.json
    fp-power-conn-1x05-p254.v1.json
    fp-pot-rv09.v1.json
    fp-soic8-ep-3p9x4p9-p127.v1.json
    pt-passive-resistor.v1.json
    pt-passive-capacitor.v1.json
    pt-connector-1x05.v1.json
    pt-potentiometer.v1.json
    pt-mcp6002.v1.json
  api-script.jsonl                  # complete ordered public-HTTP replay
  expected-semantics.json           # normalized state/check/BOM/CPL/CAM assertions
crates/api/tests/imix_de_novo.rs     # real Axum/TCP integration harness
scripts/replay-imix.sh               # optional thin curl runner; no design logic
```

`api-script.jsonl` is canonical UTF-8 JSON Lines. It is data, not shell or executable code. Each non-comment line has one of these closed record shapes:

```json
{"kind":"meta","script_version":1,"name":"imix-de-novo","manifest_sha256":"..."}
{"kind":"request","seq":10,"id":"post-fp-r0402","method":"POST","path":"/api/v1/footprints","body_file":"assets/fp-r-0402-1005.v1.json","body_sha256":"...","expect_status":201}
{"kind":"request","seq":100,"id":"create-project","method":"POST","path":"/api/v1/projects","body":{"name":"IMIX independent rebuild"},"expect_status":201,"capture":{"project_id":"/id","revision":"/revision"}}
{"kind":"request","seq":200,"id":"circuit-01","method":"POST","path":"/api/v1/projects/${project_id}/ops","body_file":"requests/circuit-01.json","body_sha256":"...","expect_status":200,"capture":{"revision":"/revision"}}
{"kind":"assert","seq":900,"id":"checks-final","method":"GET","path":"/api/v1/projects/${project_id}/checks","expect_status":200,"expect_file":"expected/checks-final.json"}
```

If request bodies are split out for review, add `fixtures/imix/requests/*.json` and hash every file in `manifest.json`; no glob or unpinned include is allowed. The runner supports only `${project_id}` and `${revision}` values captured from previous JSON responses. Asset IDs, versions/digests, part/net/copper IDs, `op_id`s, author, ordering, geometry, and export profile are fixed fixture data. Unknown fields, duplicate/gapped `seq`, unresolved substitutions, hash mismatches, response-schema failures, or unexpected status stop replay.

The script includes asset POSTs, project creation, every operation envelope, accepted candidate checks, state/check reads at stage boundaries, and final export GETs. It does not include failed exploratory routes; the accepted candidate request immediately preceding a copper commit must describe the same geometry. Stable operation batches use names such as `imix_circuit_001` and explicit `expected_revision`; retrying the identical batch must return the original result, while changed content under the same `op_id` must return `409`.

A deterministic test server uses the existing injectable project-ID source and fake clock, but all design interaction still crosses the public HTTP routes. Running twice with the same fixed ID source must produce byte-identical canonical snapshots. A separate production-ID run compares material state after replacing only the opaque project ID; no geometry or diagnostic field is normalized away.

## 4. Independently authored asset set

### 4.1 Seven footprint families

The family IDs below are OKPCB names, not imported KiCad names. Numeric pad/courtyard details are selected from the approved source named by §1.2, encoded directly in integer micrometres, and reviewed as rendered SVG plus drill/paste output.

| Footprint family | Technology and users | Required authored features and checks |
|---|---|---|
| `fp-r-0402-1005` | two-pad front SMD; R1–R29 | IPC/vendor 0402 resistor land pattern; pads 1/2, body and courtyard, symmetric assembly origin, unambiguous 0° axis |
| `fp-c-0402-1005` | two-pad front SMD; all capacitors except C16 | independently sized 0402 capacitor lands; pads 1/2, mask/paste, body/courtyard; do not alias resistor geometry merely because both are 1005 metric |
| `fp-c-1206-3216` | two-pad front SMD; C16 | 1206 lands and polarity policy from the selected part; pads 1/2, body/courtyard, pin-1/polarity mark if the selected 100 µF device requires one |
| `fp-conn-socket-1x05-p254` | five-pin PTH socket; INPUT1/OUTPUT1 | 2.54 mm pitch, five plated drills/pads, pin-1 shape/mark, mating-side body/courtyard; local origin at row center; pin 1 at local +Y for the §6 orientation convention |
| `fp-power-conn-1x05-p254` | five-pin PTH power/ground connector; V_SUPPLY1/GND1 | selected Bread-compatible header drawing, five plated drills/pads, key/mating direction, body/courtyard; local origin at row center and the same pin-1/+Y convention |
| `fp-pot-rv09` | three-pin PTH pot on back; RV1–RV4 | selected RV09 shaft/body/terminal drawing, pads 1–3, required unnumbered support holes/slots, shaft/body courtyard and key; local origin at shaft center; support pads excluded from logical binding |
| `fp-soic8-ep-3p9x4p9-p127` | front SMD; U1–U3 | 3.9 mm × 4.9 mm, 1.27 mm pitch SOIC lands 1–8; exposed pad 9 with independently designed mask/paste windows; pin-1 mark/body/courtyard; EP9 omitted from logical binding and kept netless as in the intent |

Asset validation must prove unique pad numbers, valid side-relative layers, legal SMD/PTH/NPTH combinations, drill/annular-ring and slot legality, non-overlapping lands, mask sliver/paste policy, body/courtyard containment, and a known centroid/orientation for CPL. Bottom transformation tests explicitly resolve every RV09 terminal, support slot, courtyard vertex, and silk/fab feature.

### 4.2 Five part types and seven package bindings

| Part type | Logical pins / units | Package binding(s) |
|---|---|---|
| `pt-passive-resistor` | pins 1,2 `passive`; one unit | 1→pad1, 2→pad2 on `fp-r-0402-1005` |
| `pt-passive-capacitor` | pins 1,2 `passive`; one unit | separate `c0402` and `c1206` variants, each 1→pad1 and 2→pad2 |
| `pt-connector-1x05` | pins 1–5 `passive`; one unit | separate socket and power-header variants, one-to-one pins 1–5 |
| `pt-potentiometer` | pin1 end, pin2 wiper, pin3 end, all `passive`; one unit | 1→pad1, 2→pad2, 3→pad3 on `fp-pot-rv09`; support holes/slots unmapped |
| `pt-mcp6002` | 1 OUTA output, 2 INA− input, 3 INA+ input; 4 V− power_in; 5 INB+ input, 6 INB− input, 7 OUTB output; 8 V+ power_in. Units A={1,2,3}, B={5,6,7}, POWER={4,8} | one-to-one pins 1–8 on `fp-soic8-ep-3p9x4p9-p127`; EP9 is an unmapped thermal/mechanical pad, not a logical pin |

Post footprints before part types so every embedded immutable footprint reference resolves to an exact `{id,version,digest}`. Read each asset back and compare canonical bytes/digest before project creation. No changed asset may reuse version 1.

## 5. Curated IMIX circuit definition

### 5.1 Functional intent

IMIX is four inverting, VREF-biased input buffers feeding four gain pots and one inverting summing/output stage:

- Channel 1 uses U2A/RV1, channel 2 U2B/RV2, channel 3 U1A/RV3, and channel 4 U1B/RV4.
- Each input is biased to its local `V_MID_n` by 1 MΩ, enters an op-amp summing node through 22 kΩ, and has 22 kΩ ∥ 100 pF feedback.
- Each preamp output reaches pot terminal 3 through 100 Ω; terminal 1 is local midrail; the wiper reaches U3A's summing node through 22 kΩ.
- U3A uses 22 kΩ ∥ 100 pF feedback. Its output reaches five paralleled MIXOUT connector pins through R26=1 kΩ.
- R27/R28 form the supply midpoint; C15/C16 filter it; U3B is a follower; R29 isolates the distributed `V_MID`. R21–R24 isolate the four channel midrails, each locally decoupled by 10 µF and 0.1 µF.
- U1/U2/U3 each receive V_SUPPLY/GND and local 0.1 µF supply decoupling (C17/C14/C18 respectively by endpoint graph).

Simulation-only VDC/VSIN and power-symbol instances in the schematic are not fitted physical parts and are not added to the API project.

### 5.2 Exact 58-part inventory

`—` in the LCSC column means the production BOM field is blank and the fixture uses `lcsc_part:null`. Every row has `dnp:false`. Package-family IDs refer to §4; side is the canonical OKPCB placement side.

| Ref | Value | Package family | Side | LCSC |
|---|---|---|---|---|
| C1 | 100pf | `fp-c-0402-1005` | F | — |
| C2 | 100pf | `fp-c-0402-1005` | F | — |
| C3 | 100pf | `fp-c-0402-1005` | F | — |
| C4 | 100pf | `fp-c-0402-1005` | F | — |
| C5 | 10uf | `fp-c-0402-1005` | F | — |
| C6 | 10uf | `fp-c-0402-1005` | F | — |
| C7 | 0.1uf | `fp-c-0402-1005` | F | — |
| C8 | 10uf | `fp-c-0402-1005` | F | — |
| C9 | 10uf | `fp-c-0402-1005` | F | — |
| C10 | 0.1uf | `fp-c-0402-1005` | F | — |
| C11 | 0.1uf | `fp-c-0402-1005` | F | — |
| C12 | 0.1uf | `fp-c-0402-1005` | F | — |
| C13 | 100pf | `fp-c-0402-1005` | F | — |
| C14 | 0.1uf | `fp-c-0402-1005` | F | — |
| C15 | 0.1uf | `fp-c-0402-1005` | F | — |
| C16 | 100uf | `fp-c-1206-3216` | F | — |
| C17 | 0.1uf | `fp-c-0402-1005` | F | — |
| C18 | 0.1uf | `fp-c-0402-1005` | F | — |
| GND1 | Conn_01x05_Pin | `fp-power-conn-1x05-p254` | F | — |
| INPUT1 | Conn_01x05_Socket | `fp-conn-socket-1x05-p254` | F | — |
| OUTPUT1 | Conn_01x05_Socket | `fp-conn-socket-1x05-p254` | F | — |
| V_SUPPLY1 | Conn_01x05_Pin | `fp-power-conn-1x05-p254` | F | — |
| R1 | 1M | `fp-r-0402-1005` | F | — |
| R2 | 1M | `fp-r-0402-1005` | F | — |
| R3 | 1M | `fp-r-0402-1005` | F | — |
| R4 | 1M | `fp-r-0402-1005` | F | — |
| R5 | 22k | `fp-r-0402-1005` | F | — |
| R6 | 22k | `fp-r-0402-1005` | F | — |
| R7 | 22k | `fp-r-0402-1005` | F | — |
| R8 | 22k | `fp-r-0402-1005` | F | — |
| R9 | 22k | `fp-r-0402-1005` | F | — |
| R10 | 22k | `fp-r-0402-1005` | F | — |
| R11 | 22k | `fp-r-0402-1005` | F | — |
| R12 | 22k | `fp-r-0402-1005` | F | — |
| R13 | 100 | `fp-r-0402-1005` | F | — |
| R14 | 100 | `fp-r-0402-1005` | F | — |
| R15 | 100 | `fp-r-0402-1005` | F | — |
| R16 | 100 | `fp-r-0402-1005` | F | — |
| R17 | 22k | `fp-r-0402-1005` | F | — |
| R18 | 22k | `fp-r-0402-1005` | F | — |
| R19 | 22k | `fp-r-0402-1005` | F | — |
| R20 | 22k | `fp-r-0402-1005` | F | — |
| R21 | 100 | `fp-r-0402-1005` | F | — |
| R22 | 100 | `fp-r-0402-1005` | F | — |
| R23 | 100 | `fp-r-0402-1005` | F | — |
| R24 | 100 | `fp-r-0402-1005` | F | — |
| R25 | 22k | `fp-r-0402-1005` | F | — |
| R26 | 1k | `fp-r-0402-1005` | F | — |
| R27 | 10k | `fp-r-0402-1005` | F | — |
| R28 | 10k | `fp-r-0402-1005` | F | — |
| R29 | 10 | `fp-r-0402-1005` | F | — |
| RV1 | 50k | `fp-pot-rv09` | B | — |
| RV2 | 50k | `fp-pot-rv09` | B | — |
| RV3 | 50k | `fp-pot-rv09` | B | — |
| RV4 | 50k | `fp-pot-rv09` | B | — |
| U1 | MCP6002-xSN | `fp-soic8-ep-3p9x4p9-p127` | F | — |
| U2 | MCP6002-xSN | `fp-soic8-ep-3p9x4p9-p127` | F | — |
| U3 | MCP6002-xSN | `fp-soic8-ep-3p9x4p9-p127` | F | — |

Cardinality assertions are exact: 18 capacitors + 29 resistors + four connectors + four pots + three op-amps = 58; 54 F + four B = 58. The normalized BOM is expected to contain 14 value/package groups with quantities summing to 58, while CPL contains 58 individual references.

### 5.3 Exact net/endpoint inventory

Fixture names are semantic and independent; the alias column records the reference label used to review equivalence. Endpoint order is irrelevant, but the endpoint set is exact. Rows 1–32 become `add_net` operations. Row 33 becomes `set_no_connect` per §1.1.

| # | Fixture net / intent | Reference alias | Exact logical endpoints |
|---:|---|---|---|
| 1 | `GND` | `GND` | C5.2, C6.2, C7.2, C8.2, C9.2, C10.2, C11.2, C12.2, C14.2, C15.2, C16.2, C17.2, C18.2, GND1.1, GND1.2, GND1.3, GND1.4, GND1.5, R28.2, U1.4, U2.4, U3.4 |
| 2 | `V_SUPPLY` | `V_SUPPLY` | C14.1, C17.1, C18.1, R27.1, U1.8, U2.8, U3.8, V_SUPPLY1.1, V_SUPPLY1.2, V_SUPPLY1.3, V_SUPPLY1.4, V_SUPPLY1.5 |
| 3 | `V_MID` | `V_MID` | R21.2, R22.2, R23.2, R24.2, R29.2, U3.3 |
| 4 | `V_MID_1` | `V_MID_1` | C5.1, C7.1, R4.1, R21.1, RV1.1, U2.3 |
| 5 | `V_MID_2` | `V_MID_2` | C6.1, C10.1, R3.1, R22.1, RV2.1, U2.5 |
| 6 | `V_MID_3` | `V_MID_3` | C9.1, C12.1, R1.1, R24.1, RV3.1, U1.3 |
| 7 | `V_MID_4` | `V_MID_4` | C8.1, C11.1, R2.1, R23.1, RV4.1, U1.5 |
| 8 | `IN_1` | `IN_1` | INPUT1.1, R4.2, R8.1 |
| 9 | `IN_2` | `IN_2` | INPUT1.2, R3.2, R7.1 |
| 10 | `IN_3` | `IN_3` | INPUT1.3, R1.2, R6.1 |
| 11 | `IN_4` | `IN_4` | INPUT1.4, R2.2, R5.1 |
| 12 | `MIXOUT` | `MIXOUT` | OUTPUT1.1, OUTPUT1.2, OUTPUT1.3, OUTPUT1.4, OUTPUT1.5, R26.2 |
| 13 | `CH1_PREAMP_INV` | `Net-(U2A--)` | C3.1, R8.2, R11.1, U2.2 |
| 14 | `CH1_PREAMP_OUT` | `Net-(C3-Pad2)` | C3.2, R11.2, R15.1, U2.1 |
| 15 | `CH1_GAIN_TOP` | `Net-(R15-Pad2)` | R15.2, RV1.3 |
| 16 | `CH1_GAIN_WIPER` | `Net-(R19-Pad1)` | R19.1, RV1.2 |
| 17 | `CH2_PREAMP_INV` | `Net-(U2B--)` | C4.1, R7.2, R12.1, U2.6 |
| 18 | `CH2_PREAMP_OUT` | `Net-(C4-Pad2)` | C4.2, R12.2, R16.1, U2.7 |
| 19 | `CH2_GAIN_TOP` | `Net-(R16-Pad2)` | R16.2, RV2.3 |
| 20 | `CH2_GAIN_WIPER` | `Net-(R20-Pad1)` | R20.1, RV2.2 |
| 21 | `CH3_PREAMP_INV` | `Net-(U1A--)` | C1.1, R6.2, R9.1, U1.2 |
| 22 | `CH3_PREAMP_OUT` | `Net-(C1-Pad2)` | C1.2, R9.2, R13.1, U1.1 |
| 23 | `CH3_GAIN_TOP` | `Net-(R13-Pad2)` | R13.2, RV3.3 |
| 24 | `CH3_GAIN_WIPER` | `Net-(R17-Pad1)` | R17.1, RV3.2 |
| 25 | `CH4_PREAMP_INV` | `Net-(U1B--)` | C2.1, R5.2, R10.1, U1.6 |
| 26 | `CH4_PREAMP_OUT` | `Net-(C2-Pad2)` | C2.2, R10.2, R14.1, U1.7 |
| 27 | `CH4_GAIN_TOP` | `Net-(R14-Pad2)` | R14.2, RV4.3 |
| 28 | `CH4_GAIN_WIPER` | `Net-(R18-Pad1)` | R18.1, RV4.2 |
| 29 | `MIX_SUM_INV` | `Net-(U3A--)` | C13.1, R17.2, R18.2, R19.2, R20.2, R25.1, U3.2 |
| 30 | `MIX_SUM_OUT` | `Net-(C13-Pad2)` | C13.2, R25.2, R26.1, U3.1 |
| 31 | `VREF_DIV` | `Net-(U3B-+)` | C15.1, C16.1, R27.2, R28.1, U3.5 |
| 32 | `VREF_FOLLOWER` | `Net-(U3B--)` | R29.1, U3.6, U3.7 |
| 33 | `NC_INPUT1_5` | `unconnected-(INPUT1-Pin_5-Pad5)` | INPUT1.5 — **declare NC; do not create a singleton `Net`** |

Coverage check: rows 1–32 contain 149 logical pin endpoints; row 33 contains the sole remaining logical pin. Together they cover all 150 logical pins of the 58 fitted parts exactly once. The graph checker rejects any missing, duplicate, or extra endpoint.

### 5.4 No-connect and unmapped-pad semantics

- The declared logical no-connect set is exactly `{INPUT1.5}`.
- U1/U2/U3 exposed pads 9 are footprint copper omitted from `pt-mcp6002`'s pin map. They are not logical pins and therefore are not put in `circuit.no_connects`; they remain netless DRC obstacles and must not touch a plane or signal.
- RV support holes/slots are numbered mechanically (for example `MH1`, `MH2`) but omitted from `pt-potentiometer`'s map. Their plating classification follows the approved RV09 drawing, not the reference geometry.
- No other logical pin may be open. No ERC waiver is permitted for a missing/extra endpoint, unknown binding, duplicate reference, single-pin net, or undeclared open.

### 5.5 Net classes and rules

Create at least two explicit classes through `add_net_class`:

- `audio`: 200 µm track, 200 µm clearance, 600/300 µm through via, F.Cu/B.Cu preference.
- `power`: track width chosen conservatively at or above 400 µm, 200 µm clearance, 600/300 µm through via, with `GND`, `V_SUPPLY`, `V_MID`, and `V_MID_1..4` assigned to it.

The `RuleSet` hard floors are `min_track_width_um=200`, `min_clearance_um=200`, `min_region_width_um>=200`, `min_diameter_um=600`, `min_drill_um=300`, and `min_annular_ring_um>=150`. Edge, hole, mask, silk, slot, and placement values are pinned to the stricter of the Phase 6 JLCPCB profile and the independently approved footprints. No field may be set to zero merely to make IMIX pass; exact non-reference choices and rationale are recorded in `intent.json`.

## 6. Mechanical interface

### 6.1 Datum, contour, stackup, and cutouts

Use a new OKPCB datum at the board's lower-left corner in front view, X right and Y up. Author the exact CCW outer contour:

```text
(0,0) → (30480,0) → (30480,68580) → (0,68580) → (0,0) µm
```

There are no required internal `Edge.Cuts` contour cutouts in the curated interface. Pot support slots are footprint-owned drills, not outline cutouts. Do not reinterpret silk/fab graphics or the reference's unconnected free-via geometry as a contour. Any later decision to require standalone mounting holes is a separate mechanical-intent/schema decision; it must not be copied as a netless `Via` workaround.

Set `board_thickness_um=1600` and the ordered stackup `F.Cu`, `In1.Cu`, `In2.Cu`, `B.Cu`, each with nominal `thickness_um=35`. Phase 6 output/check profiles carry the remaining fabrication convention; the project does not pretend the copper-layer sum is dielectric thickness.

### 6.2 Anchored connector and potentiometer features

The independently authored connector footprints use their row center as origin; the pot uses shaft center. Thus the API placement position is the mechanical anchor directly. Zero-degree conventions are defined by §4, not inherited from KiCad footprint origins. Coordinates below are canonical OKPCB µm relative to the new datum.

| Ref | Feature constrained | Position `(x_um,y_um)` | Side | API rotation | Position tolerance | Orientation tolerance |
|---|---|---:|---|---:|---:|---:|
| OUTPUT1 | five-pin row center; pin-1/mating direction | `(3810,58420)` | F | `0` | ±100 µm per axis | ±1000 mdeg |
| V_SUPPLY1 | five-pin row center; pin-1/mating direction | `(16510,58420)` | F | `90000` | ±100 µm per axis | ±1000 mdeg |
| INPUT1 | five-pin row center; pin-1/mating direction | `(26670,58420)` | F | `0` | ±100 µm per axis | ±1000 mdeg |
| GND1 | five-pin row center; pin-1/mating direction | `(16510,12700)` | F | `90000` | ±100 µm per axis | ±1000 mdeg |
| RV1 | shaft center and keyed terminal/body axis | `(22987,45720)` | B | `0` | ±100 µm per axis | ±1000 mdeg |
| RV2 | shaft center and keyed terminal/body axis | `(7747,45720)` | B | `0` | ±100 µm per axis | ±1000 mdeg |
| RV3 | shaft center and keyed terminal/body axis | `(22987,17018)` | B | `0` | ±100 µm per axis | ±1000 mdeg |
| RV4 | shaft center and keyed terminal/body axis | `(7747,17018)` | B | `0` | ±100 µm per axis | ±1000 mdeg |

The harness checks transformed feature points, not only raw placement angles: connector row axis, pin-1 end, pot shaft, terminal row, support slots, and body key. Angular error is the minimum modulo-360 difference. This avoids accepting a wrong part merely because two independently defined local origins use the same number.

### 6.3 Mechanical checks

After the anchor batch and after every later placement batch:

1. read `/board`, `/parts`, `/spatial`, and `/checks` at that revision;
2. assert one closed non-self-intersecting outer contour, no cutout, exact 30,480 × 68,580 µm bounds, four ordered copper layers, and 1,600 µm thickness;
3. resolve each anchor's independently declared mechanical features and enforce the table tolerances;
4. assert every pad, drill/slot, component body, and courtyard is inside the allowed board/assembly envelope and does not cross an outline/cutout;
5. assert no prohibited front/front, back/back, or through-hole courtyard collision; any intentional mating-body overlap needs an explicit object-pair exception and rationale, never a global relaxation;
6. assert all four bottom transformations preserve terminal numbering and all PTH spans remain F.Cu→B.Cu.

## 7. Public-API authoring sequence

The checked-in script is a deterministic replay of the accepted design. The interactive routing work that produces it still follows the same public query/check/mutate loop; no database snapshot is converted into fixture data.

### 7.1 Stage A — fresh environment and immutable assets

1. Start Axum on an ephemeral loopback port with a new SQLite file and empty asset/export roots; deny outbound network.
2. Assert GETs for a fabricated project/asset ID return 404 and that no preloaded asset is assumed.
3. POST the seven canonical footprint bodies to `/footprints` in family-ID order; read each exact version back and verify digest/canonical bytes.
4. POST the five part types to `/part-types` only after all referenced footprints exist; read back and resolve every package binding.
5. Retry one identical footprint and one identical part type to prove immutable-create idempotency; changing the body under the same identity must fail without affecting later replay.
6. POST `/projects` with `{"name":"IMIX independent rebuild"}` and assert revision 0 has no parts, nets, NCs, placements, outline, rules, or copper.

### 7.2 Stage B — board policy, circuit, and fab metadata

Use small, reviewable atomic operation batches with fixed IDs and exact expected revisions:

1. `set_stackup`, `set_outline`, `set_rules`, `set_fab_profile:jlcpcb`, and `add_net_class` for `audio`/`power`.
2. `add_part` all 58 instances in natural-reference order using stable IDs (`part_c1`, …, `part_v_supply1`). References/values come from §5.2; asset refs pin exact digests.
3. `add_net` the approved 32 rows in §5.3 with stable semantic IDs, assigning power/audio classes. If §1.1 is normatively resolved differently, update this plan/manifest first—never adjust only the script.
4. `set_no_connect` for `part_input1` pin `5`.
5. `set_fab_part` for every instance: `dnp:false`, `lcsc_part:null`, and the reviewed family rotation offset. Do not derive offsets from unconstrained reference CPL coordinates.
6. Read `/projects/:id`, `/parts`, `/nets`, `/checks`, and wiring SVG. Compare normalized `(reference,value,asset,variant)` and net endpoint multisets against `intent.json`. Require exact 58/54/4 counts, 149 net endpoints + one NC, complete pin-to-pad resolution, and clean ERC except an explicitly reviewed missing-LCSC fabrication warning set.

No ERC waiver is stored in v1. If a power-input diagnostic remains because the existing ERC cannot express an external supply, resolve it generically through the approved connector/pin-role modeling; do not suppress an arbitrary IMIX diagnostic.

### 7.3 Stage C — mechanically constrained and independent placement

1. Place the eight anchors from §6 first in one or more strict batches and run all mechanical checks.
2. Lay out the remaining front-side parts independently by functional block, on an explicit integer grid with routing corridors:
   - U2A/CH1 near RV1's routing corridor and U2B/CH2 near RV2;
   - U1A/CH3 near RV3 and U1B/CH4 near RV4;
   - each 22 kΩ/100 pF feedback pair immediately adjacent to its op-amp pins;
   - R13–R20 near the relevant op-amp/pot transition;
   - U3, R25/R26, and the four wiper summing resistors around a short central summing corridor;
   - R27–R29/C15/C16 around U3B, with C14/C17/C18 adjacent to the corresponding IC supply pins;
   - R21–R24 and each 10 µF/0.1 µF midrail pair between the VREF trunk and its channel.
3. Reserve B.Cu corridors to the bottom-pot PTH terminals and keep all front SMD courtyards clear of pot bodies, slots, and through-hole antipads.
4. Store the final independently selected coordinates directly in placement operations. Every non-anchor placement receives a short rationale/block label in fixture review metadata, not a golden coordinate.
5. Re-query bounds/courtyards after each block and run full placement DRC before any copper. Render front/back board SVGs for review.

The fixture does not require the reference's remaining placement and must not compare against it. A provenance review confirms that only the eight `mechanical_anchor` records contain reference-derived position facts.

## 8. Agent routing and explicit-plane strategy

### 8.1 Independent layer plan

Use an independently declared plan, not reference-zone geometry:

- F.Cu: short local op-amp feedback, decoupling, and dense SMD fan-out.
- B.Cu: longer channel-to-pot and pot-to-summing routes, with clearance from bottom body/terminal geometry.
- In1.Cu: explicitly authored, largely continuous GND regions.
- In2.Cu: explicitly authored V_SUPPLY regions; route `V_MID`/channel midrails as deliberate wider traces or separate checked regions only if this improves connectivity without splitting returns.

Signals may change F/B through 600/300 µm through vias only after checking all four annuli and plane clearances. Use wider power/midrail tracks where space permits. Reference counts of 311 segments, 34 vias, and six zones are never asserted.

### 8.2 Per-route query/check/commit loop

For each accepted connection, the agent performs this loop over HTTP:

1. `GET /projects/:id/nets` and `/ratsnest`; choose the next unresolved component pair deterministically by route phase, then net ID and endpoint/pad-ref tie-break.
2. `GET /nets/:netId/connectivity`; identify the anchor component, exact remaining logical endpoints, and any same-net islands/dangling copper.
3. `GET /spatial?bbox=...&layers=...` around the proposed corridor and `GET /clearance?...` for candidate centerlines/waypoints. Do not infer clearance from an SVG.
4. Build one candidate set containing the complete trace and any via(s) needed for the layer transition. `POST /copper/candidates/check` with `strict_rules:true`; candidates interact simultaneously.
5. Require `legal:true`, no collision/short/error diagnostic, correct net/layer/dimensions, and the expected `connectivity_delta.joined`. A candidate that is merely legal but creates no intended join is not accepted blindly.
6. Commit the identical geometry using `add_trace`/`add_via` in a fixed-ID operation batch with the current revision. A candidate check never substitutes for the commit.
7. Re-read that net's connectivity plus `/checks` and `/ratsnest`. Verify the component count decreased as expected, no new split/foreign label/dangling member appeared, and diagnostic deltas match.
8. If it fails, remove/update only through public operations, re-check the replacement while the old object is named in `ignore_objects`, then commit atomically. Never patch stored JSON.

Recommended deterministic route phases:

1. local VREF divider/follower, supply decoupling, and U3 power;
2. the four op-amp feedback loops and input bias/input-resistor nodes, keeping all high-impedance inverting nodes minimal;
3. preamp output→100 Ω→pot-terminal routes;
4. pot wipers→22 kΩ→U3A summing node, then U3A feedback/output;
5. INPUT1, OUTPUT1, per-channel `V_MID_n`, and remaining power trunks;
6. plane stitching/explicit regions and final cleanup.

Within a phase, route by canonical net ID. Prefer 45°/orthogonal paths, keep audio summing/feedback nodes away from output and V_SUPPLY corridors, avoid stubs, and keep a direct ground-return path for every decoupler. Routing quality is manually reviewed in addition to DRC.

### 8.3 Manual planes—no fill operation

There is no “refill zone” step.

1. Add `zone_gnd_in1` and `zone_v_supply_in2` only as policy/provenance metadata with independently chosen board-inset boundaries, 200 µm clearance, and thermal guidance.
2. Query all inner-layer pad/via/trace obstacles.
3. Manually construct final `ConductiveRegion` rings/holes that leave required antipads around foreign/netless copper and board edges. Split a plane into simple reviewable polygons where that is safer than one complex ring.
4. Author every required spoke, neck, bridge, and plane stitch as actual region geometry or trace/via copper. Zone thermal metadata creates nothing.
5. Candidate-check each region set, then commit fixed region IDs linked to the zone intent. Require every same-net region to join the intended plane component; reject isolated islands and sub-minimum necks.
6. Re-run all affected net connectivity, shorts, region-width/clearance DRC, and ratsnest after every region batch. Visually overlapping metadata is not evidence of connection.

Plane acceptance requires GND and V_SUPPLY each to be one actual conductive component containing their required pads/traces/vias/regions, no foreign-net object, and no dangling region island. Every foreign through-hole/via crossing a plane must have a real clearance opening in the explicit polygon.

### 8.4 Routing completion condition

Stop only when all are true:

- `/ratsnest` contains zero airwires;
- `/checks.route.status == "complete"` for every approved `Circuit.net`;
- each routed net has exactly one physical component, no `remaining_endpoints`, no extra same-net island, and no foreign-net member;
- every trace/via/region is in its net's anchor component; no dangling copper warning remains;
- every via has same-net contact on each layer it is expected to use;
- both planes and every manually authored spoke/bridge are physically connected;
- full-project DRC has zero errors and zero unexplained warnings; ERC remains clean; only the exact approved missing-LCSC fab warnings may remain;
- a second full recomputation returns the same checks/connectivity/ratsnest ordering and IDs.

The accepted query/candidate/commit sequence is then frozen in `api-script.jsonl`; replay performs no search, random choice, clock-based geometry, filesystem enumeration, or hash-map-order-dependent generation.

## 9. Automated acceptance chain

Run from a clean temporary root. Persist machine-readable reports and hashes as CI artifacts, but never use them as project input.

### 9.1 De novo API authorship

- Start with an empty DB, asset root, and export root; run with `golden/` unreadable and network denied.
- Record an HTTP access log. Every persisted state transition must correspond to a public asset/project/ops request in `api-script.jsonl`; reject direct SQLite/filesystem mutation, reducer calls, fixture snapshot loading, import routes, and test-only design endpoints.
- Validate script/member hashes and scan production/fixture dependencies for `.kicad_`, KiCad libraries/executables, golden paths, generated route coordinate dumps, and unpinned includes.
- Compare `/history` with the ordered mutating envelope records, including revisions and `op_id`s.

### 9.2 Logical equivalence

Normalize by references and logical pin numbers, never XY geometry:

- exact §5.2 inventory, values, package variants, known/null fab fields, `dnp:false`, 54 F/four B;
- exact §5.3 endpoint-set multiset under the §1.1 decision;
- exact no-connect set `{INPUT1.5}`;
- all 150 logical pins accounted for once, all used pins resolving to conductive mapped pads, and only documented footprint pads unmapped;
- five part-type and seven package-binding contracts, including MCP6002 multi-unit pin roles;
- clean ERC and no unnamed/accidental/dummy net.

Add block-level assertions so equal counts cannot hide a wrong mixer: four channel templates match the stated U/R/C/RV mappings; U3A is the shared summing stage; U3B is the VREF follower; connector pin groups and supply/ground endpoints are exact.

### 9.3 Physical validity and routing completeness

- Exact contour, datum-independent 30,480 × 68,580 µm dimensions, no required cutouts, four ordered 35 µm copper layers, and 1,600 µm board thickness.
- All eight interface features meet §6 tolerance and key/orientation checks; all other geometry passes bounds, courtyard, cutout/edge, drill/slot, and side/layer checks.
- Full Phase 5 DRC passes width, clearance, edge, hole, annular ring, mask, silk, region-width, and short rules with no non-allow-listed error.
- Every required net is one geometric component; ratsnest empty; no bridge between net labels; no unconnected mapped pad, dangling copper, or isolated plane region.
- GND/V_SUPPLY plane evidence names actual parsed/authored regions and contacts, not zone intent IDs alone.

### 9.4 Fabrication semantics

Request only the public endpoints:

```text
GET /projects/:id/export/bom.csv
GET /projects/:id/export/cpl.csv
GET /projects/:id/export/gerber.zip
```

Feed the returned bytes to the independent Phase 6 parsers and require:

- deterministic archive membership, syntax, units, polarity, X2 layer functions, registration, and profile;
- four copper layers plus the mask/paste/silk/profile/drill files required by the authored snapshot/profile;
- one closed 30.48 mm × 68.58 mm profile and no unintended contour/cutout;
- every authored copper pad/trace/via/region, mask opening, paste aperture, PTH/NPTH hole, and slot represented exactly once under parse-back semantics;
- checker-owned reconstructed connectivity: one component per routed net, no mixed-net component, declared NC excluded, connected planes, and no allow-listed island unless named in intent (the preferred fixture has none);
- parsed minimum width/clearance/edge/drill/annular-ring compliance;
- BOM exactly 14 normalized groups with quantities totaling 58, exact references/values/family identities, all DNP false, and null LCSC fields preserved;
- CPL exactly 58 unique rows, all own placement coordinates/sides/rotations matching the project under the Phase 6 JLCPCB transform, including all four B-side pots and family rotation offsets.

Then run the isolated §2.3 read-only comparison. Compare only stable reference signatures allowed by `DESIGN.md` §7.4; ignore unconstrained CPL coordinates, route topology, segment/via/region count, polygon tessellation, aperture/tool IDs, command order, timestamps, and ZIP metadata.

### 9.5 Determinism and idempotency

1. Replay the full script against clean server A and server B with the same fixed test ID source/clock.
2. Require byte-identical canonical final snapshots, check envelopes, connectivity responses, ratsnest, board/wiring SVGs, operation results, and history.
3. Require byte-identical Phase 6 deterministic export bytes where that phase promises reproducibility, plus identical independent normalized BOM/CPL/CAM models and semantic reports.
4. Repeat with production ULID sources and compare material snapshots after replacing only root project IDs; revisions, assets, object IDs, geometry, ordering, diagnostics, and export semantics remain exact.
5. Retry selected asset requests and every operation envelope: identical retries return original results without revision changes. Reuse an `op_id` with one changed byte and assert 409/no mutation.
6. Send one stale-revision envelope and assert 409/current revision/no partial state; then resume with the documented current revision and unchanged script body.
7. Restart each server from SQLite and require restored output equal to its pre-restart output.

### 9.6 No hidden dependency

Repeat de novo replay offline with KiCad absent, golden tree renamed/unreadable, empty caches/HOME, and writes limited to test temp roots. Observe process/file/network access where CI permits. The run fails if it needs a pre-existing asset, seeded project, reference archive, fabrication site, nondeterministic router, or unrecorded environment value.

## 10. Integration harness and regression plan

### 10.1 Harness behavior

`crates/api/tests/imix_de_novo.rs` starts the real Axum listener on `127.0.0.1:0` and drives it with an HTTP client; router `oneshot` shortcuts are insufficient for the primary milestone test. The harness:

- schema-validates the fixture and every request/response;
- verifies manifest SHA-256 values before the first request;
- captures only declared JSON pointers and substitutes only declared variables;
- tracks expected revision after each successful batch;
- runs stage assertions immediately, not only after export;
- on failure prints script `seq/id`, HTTP status/error envelope, pre/post revision, candidate diagnostics, per-net connectivity delta, and a bounded canonical state diff;
- never edits/re-records fixture expectations automatically;
- applies explicit stage/export timeouts and reports runtime/primitive counts as performance observations, not correctness thresholds.

Provide an opt-in `scripts/replay-imix.sh` using curl for human reproduction. It delegates validation/comparison to existing binaries or the Rust harness and contains no coordinates, asset generation, routing policy, or fallback DB writes.

### 10.2 Required regression catalog

**Fixture and provenance**

- JSONL closed-schema, sequence, hash, substitution, unknown-field, path-traversal, duplicate ID, and unpinned-file rejection.
- Golden-hidden replay and forbidden-dependency/source scan.
- Sentinel that introduces a copied/golden path and proves the audit fails.

**Assets and bindings**

- Seven immutable footprint digests and five part-type digests; identical create retry/change conflict.
- Pin/pad completeness, EP9 and RV support-pad unmapped behavior, pin-one/origin/rotation, PTH span, slot, paste/mask, and bottom transform.
- Footprint mutation sentinels: swap MCP pins, swap pot ends, wrong connector pin order, coppered NPTH, undersized annulus, wrong paste on EP, or clipped courtyard must fail.

**Circuit/ERC**

- 58/54/4 cardinality, reference/value/family/DNP/LCSC checks, 14 BOM groups.
- Exact endpoint-set/no-connect comparison and 150-pin coverage.
- Missing/extra/swapped endpoint, singleton NC net, duplicate pin, wrong op-amp unit, missing binding, undeclared open, and simulation-part insertion sentinels.
- Explicit regression for the approved §1.1 net-count interpretation.

**Mechanical/placement**

- Contour closure/winding/dimensions, cutout absence, stackup/order/thickness/rule floors.
- Each anchor at nominal, exactly on tolerance, and 1 µm/1 mdeg beyond tolerance; modulo-360 angle cases.
- Connector pin-one and pot keyed-feature checks, not only centroid.
- F/B bounds, body/courtyard overlap, through-hole conflict, support slot, and edge violations.
- Assertion that only anchor records carry reference-derived provenance.

**Routing/regions**

- Every accepted candidate is legal and geometrically identical to the next committed copper operation.
- Candidate collisions for clearance, edge, hole, via annulus/drill, layer, netless EP, and pot support holes.
- Incremental/full connectivity agreement after each route stage; deterministic ratsnest reductions.
- Open, short, dangling stub, redundant island, via missing one-layer contact, stale spatial index, and wrong-net copper sentinels.
- Zone intent alone cannot close a net; region contact can; metadata thermal cannot create a spoke.
- Region antipad, narrow neck, isolated island, plane split, and foreign through-via clearance sentinels.

**Fabrication**

- BOM quantity/group/reference/value/package/null-LCSC/DNP checks.
- CPL F/B coordinate, origin, rotation-offset, and bottom-mirror checks for all families, with focused checks on RV1–RV4 and eight anchors.
- Gerber layer/profile/polarity/registration, copper/mask/paste/silk primitives, explicit region, and X2 semantics.
- Excellon PTH/NPTH/tool/hit/slot/plating semantics; reject missing, duplicated, extra, malformed, or off-board artifacts.
- Parse-back open/short/plane-disconnect/min-rule mutation sentinels independent of the Phase 5 engine.

**Persistence/API/determinism**

- Batch atomicity, expected revision, duplicate-op exact retry/conflict, dry-run non-persistence, restart/genesis replay, and history ordering.
- Two clean database replays and normalized production-ID replay.
- Byte/semantic export determinism and canonical diagnostic ordering.

Keep the full replay in an integration/acceptance target; reuse reduced Phase 1–6 fixtures for fast primitive regressions. Do not make the 58-part fixture the only test of any generic capability.

## 11. Manual release sanity check

After every automated gate passes, a reviewer must:

1. inspect wiring SVG and confirm four analogous buffered channels, four pots, one U3A summing path, U3B midpoint buffer, connector pin groups, polarities, and the sole INPUT1.5 NC;
2. inspect front/back board SVG/PNG at high zoom and at 1:1 scale: connector/pot mating direction, pin 1, shafts, body/slot clearance, U/C polarity, reference readability, and silk clear of pads;
3. inspect local feedback/summing routes for short high-impedance loops, supply/ground return quality, no stubs, sensible via use, and separation from output/power;
4. view each copper/mask/paste/silk/profile/drill layer and overlays in an independent CAM viewer, checking registration, inner-plane antipads/spokes/connectivity, profile dimensions, PTH/NPTH/slot plating, and no stray/off-board object;
5. open manufacturer-delivery BOM/CPL directly and spot-check all 58 references, 14 quantities/groups, all eight anchors, all four bottom parts, and rotations;
6. upload the final archive manually to a fabrication viewer such as JLCPCB's, record screenshots/result/reviewer/date and the semantic-report digest, then delete any upload credentials/artifacts from the repository.

Manual review may reject an unsafe design but may not waive a failed automated semantic check.

## 12. Risks and mitigations

| Risk | Failure mode | Mitigation / evidence |
|---|---|---|
| Normative 33-net wording conflicts with explicit NC | Dummy/singleton net or dirty ERC | Resolve §1.1 before freeze; exact 150-pin coverage; no dummy or net+NC endpoint. |
| Footprint family is trusted by name | Wrong holes/pins, unsolderable board | Independent datasheet/IPC provenance and review; render/drill/paste tests; pin-map and bottom-transform sentinels. |
| RV09/power connector source is ambiguous | Bread tile does not mate | Select and record exact physical part/drawing before placement; anchor feature checks; 1:1 mechanical review. |
| Routing effort/fixture size becomes unmanageable | Schedule slip, brittle unexplained copper | Functional placement/corridors; deterministic per-net loop; stable stage/net IDs; candidate before commit; bounded failure diffs. |
| High-impedance analog topology is DRC-clean but noisy | Electrically connected yet poor mixer | Keep feedback/summing loops short, local decoupling/direct returns, continuous GND plane, signal/power separation, manual analog review. |
| Plane polygon overlaps visually but not electrically | Open GND/supply or isolated island | Explicit regions/spokes only; candidate and connectivity after each batch; require every region in anchor component; parse-back plane reconstruction. |
| Netless EP/support copper touches a plane | Unintended short not represented by circuit | Treat unmapped copper as DRC obstacle; explicit antipads; dedicated candidate/parse-back sentinels. |
| CPL zero/origin/bottom convention is wrong | Misrotated/misplaced assembly | Family-local zero documented independently; Phase 6 transform only; exact project↔parsed CPL check; manual check all B-side pots. |
| Missing LCSC metadata is hidden or guessed | Unorderable/incorrect assembled parts | Preserve null from production BOM, exact allow-listed warning set, never invent C-numbers; release notes state sourcing remains manual. |
| Reference leakage enters operation geometry | Milestone ceases to be de novo | One-way job split, golden-hidden replay, source/access audit, anchor-only provenance, no geometric parity test. |
| Semantic normalizer hides real CAM differences | False pass | Normalize only Phase 6-declared syntax/ordering volatility; preserve profile/layers/polarity/geometry/drills/connectivity/CPL semantics; independent viewer review. |
| Integer rounding consumes tolerance | Anchor or clearance edge failure | Author exact integer anchor centers, use cardinal rotations, keep margin above manufacturing minima, and test boundary ±1 µm/mdeg. |
| Standalone reference holes are mistaken for required interface | Extra net/via or changed inventory | Curated scope declares no contour cutout/standalone hole; any later requirement goes through a mechanical/schema decision, never a copied netless-via hack. |

## 13. Worker execution order and completion gate

1. Resolve and document §1 gates.
2. Curate/freeze `intent.json` from §§4–6 and validate all counts/endpoints mechanically by review.
3. Author/review seven footprints and five part types through normal immutable-asset contracts.
4. Build JSONL runner/harness and pass empty/bootstrap/idempotency tests.
5. Author circuit/fab metadata; pass exact graph/ERC/BOM-intent assertions.
6. Author anchors and independent placement; pass mechanical/placement checks.
7. Route through the P5 query/check/commit loop; freeze accepted operations only after clean connectivity/DRC.
8. Author explicit planes; prove inner-layer connectivity and no islands.
9. Export and pass Phase 6 parse-back plus isolated stable-reference comparison.
10. Pass double replay, restart, stale/idempotency, forbidden-dependency, and mutation suites.
11. Complete and record manual release sanity review.

Phase 7 is complete only when all eleven steps are green from empty state through public HTTP. Part/net counts alone, a visually plausible render, a zone intent without region copper, any ratline/open/short/island, an unparsed fabrication archive, a copied unconstrained coordinate, or a runtime golden/KiCad dependency is a hard failure.
