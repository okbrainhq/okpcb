# Phase 6 implementation plan — BOM/CPL and Gerber/Excellon export with independent semantic parse-back validation

## 0. Status, authority, and phase boundary

This document is the implementation plan for Phase 6 of OKPCB. `DESIGN.md` is normative; the frozen JSON Schemas remain the external contracts. This phase implements §9 items 7–8: deterministic BOM/CPL manufacturing exports and deterministic Gerber/Excellon manufacturing exports, followed by the independent semantic parse-back checks required by §7.3. It builds on the Phase 1–5 contracts, reducer/persistence/project API, circuit/assets/ERC, board geometry/placement, and routing/connectivity/DRC/zone-region work.

Planning invariants:

- Rust, Axum, rusqlite, and integer kernel geometry (`i64` micrometres and millidegrees) remain unchanged.
- No floating-point value participates in grouping, ordering, geometric predicates, connectivity, or pass/fail decisions. Decimal manufacturing coordinates are formatted from integers with one specified rounding rule.
- Existing frozen schemas (`fab.schema.json`, `read-models.schema.json`, and `checks-envelope.schema.json`) are extended only through already-permitted payloads/discriminators; any incompatible schema need is a separate contract-change gate, not an implementation shortcut.
- Exported bytes are reproducible for the same canonical project state, export profile, and tool version. ZIP metadata, member order, CSV quoting/newlines, aperture/tool allocation, and geometry traversal are deterministic.
- The semantic checker consumes emitted bytes through independent parsers and builds its own normalized manufacturing model. It must not call exporter internals or the Phase 5 kernel connectivity implementation.
- Phase 6 does not add CAM editing, panelization, automatic fiducials/tooling holes, arbitrary customer export profiles, or a full third-party CAM viewer.

## 1. Planned repository additions

Exact additions/edits relative to the completed Phase 5 workspace:

```text
Cargo.toml                                      # modify: members + pinned shared deps
Cargo.lock                                      # update only through locked Cargo workflow
crates/
  contracts/
    tests/
      phase6_fab_operation_wire.rs              # new: frozen set_fab_* DTO round trips
  core/
    src/
      operation_support.rs                      # modify: activate set_fab_part/profile
      reducer.rs                                # modify: dispatch + ChangeSet
      checks/envelope.rs                        # modify: source fab section inputs
      fab/
        mod.rs                                  # new
        operations.rs                           # new: set_fab_part/set_fab_profile
        checks.rs                               # new: source export-readiness diagnostics
    tests/
      fab_operations_phase6.rs                  # new
      fab_source_checks.rs                      # new
  persistence/
    tests/
      phase6_fab_replay.rs                      # new; no SQL migration
  fab/                                          # new package: okpcb-fab
    Cargo.toml
    src/
      lib.rs
      error.rs
      profile.rs                                # JlcpcbV1 constants/transforms
      snapshot.rs                               # canonical immutable export input
      decimal.rs                                # checked fixed-decimal formatter
      manifest.rs                               # names, hashes, ordered membership
      archive.rs                                # reproducible ZIP assembly
      csv/
        mod.rs
        writer.rs                               # deterministic UTF-8/RFC-4180 bytes
        bom.rs
        cpl.rs
      gerber/
        mod.rs
        aperture.rs                             # canonical descriptors/D-code allocation
        attributes.rs                           # X2 TF/TA/TO/TD state
        layers.rs                               # layer/function/name mapping
        path.rs                                 # flash/stroke/arc/region lowering
        emit.rs                                 # RS-274X/X2 serializer only
      excellon/
        mod.rs
        tool.rs                                 # canonical drill/slot tool table
        emit.rs                                 # PTH/NPTH Excellon 2 serializer
    tests/
      decimal_profile.rs
      bom_csv.rs
      cpl_csv.rs
      gerber_x2_headers.rs
      gerber_apertures.rs
      gerber_traces_regions.rs
      gerber_surface_layers.rs
      excellon_round_slots.rs
      archive_membership.rs
      export_determinism.rs
  fab-check/                                    # new package: okpcb-fab-check
    Cargo.toml
    src/
      lib.rs
      error.rs
      limits.rs                                 # parser/archive resource ceilings
      source.rs                                 # bounded member reader/dispatch
      expected.rs                               # independent raw-project expectation build
      transform.rs                              # checker-owned frozen transform math
      model.rs                                  # normalized CAM/CSV/drill model
      geometry.rs                               # checker-owned integer geometry
      connectivity.rs                           # checker-owned conductive reconstruction
      rules.rs                                  # §7.3 parsed-output assertions
      report.rs                                 # private FabSemanticReportV1
      gerber/
        mod.rs
        lexer.rs
        parser.rs                               # independent modal-state parser
        macro_eval.rs                           # bounded checked-rational AM evaluator
        normalize.rs
      excellon/
        mod.rs
        lexer.rs
        parser.rs
        normalize.rs
      csv/
        mod.rs
        bom.rs
        cpl.rs
    tests/
      gerber_parser.rs
      excellon_parser.rs
      csv_parser.rs
      malformed_rejection.rs
      primitive_roundtrip.rs
      cam_connectivity.rs
      cam_rules.rs
      plane_connectivity.rs
      report_stability.rs
      dependency_independence.rs
  api/
    src/
      lib.rs                                    # modify: activate frozen export routes
      handlers/
        mod.rs                                  # modify
        export.rs                               # new: three GET handlers
        checks.rs                               # modify: Phase 6 fab projection
      fab_service.rs                            # new: snapshot/export/check orchestration
    tests/
      api_fab_operations.rs
      api_exports.rs
      api_fab_checks.rs
      api_export_snapshot_consistency.rs
      data/phase6/                              # real-digest smoke assets/ops
  conformance/
    src/
      lib.rs                                    # modify
      phase6/
        mod.rs
        case.rs
        discover.rs
        runner.rs
        target.rs
        report.rs
      bin/
        okpcb-phase6-conformance.rs
    tests/
      phase6_conformance.rs
      phase6_malformed.rs
      phase6_mutation_sentinels.rs
      support/phase6_mutants.rs
fixtures/
  phase6/
    manifest.json
    primitives/                                # one round trip per CAM primitive
    bom-cpl/                                   # grouping/DNP/profile vectors
    malformed/                                 # strict rejection corpus
    mutations/                                 # one semantic defect per sentinel
    golden/                                    # reviewed text/ZIP semantic manifests
scripts/
  phase6-conformance.sh                        # reproducible local/API chain
.github/workflows/
  phase6.yml
docs/
  phase6-plan.md
```

Add exactly two production crates rather than a shared `cam` crate: `okpcb-fab` may depend on `okpcb-core` and `okpcb-contracts`, while `okpcb-fab-check` may depend only on frozen contract types plus low-level utility crates. Cargo topology and dependency-deny tests enforce the independence boundary.

---

## 2. Mandatory contract-reconciliation and baseline gate

Implementation starts only from a completed, green Phase 5 baseline matching `docs/phase3-plan.md` through `docs/phase5-plan.md`. The current public contract files are not edited as part of Phase 6. Before production code, record reviewer decisions for these representational gaps:

1. **Frozen round-trip fixtures are catalog stubs.** The six `fixtures/v1/roundtrip/*.fixture.json` cases contain small `authored` and already-`parsed` summaries, not self-contained projects, immutable assets, or files to export. Keep them byte-for-byte unchanged. The Phase 6 harness must add self-contained `fixtures/phase6`; it may claim the production `export_roundtrip` capability only for that suite unless a separately approved contract repair makes the v1 fixtures executable.
2. **No public semantic-report contract exists.** `read-models.schema.json` contains only parts/nets/board/copper wrappers, and OpenAPI exposes only the three output routes. Therefore `FabSemanticReportV1` is a private, versioned harness/internal Rust DTO. Do not invent `/fab/check`, add fields to a frozen read model, or return unvalidated ad-hoc JSON. Only its diagnostics are projected into the existing `ChecksEnvelope.fab` shape.
3. **The fab diagnostics envelope is intentionally narrow.** `FabSection` has `status/errors/warnings/missing_lcsc/dnp_parts`. All new diagnostics fit the existing `Diagnostic` type and stable ordering rules; detailed parsed inventories remain in the private report.
4. **No isolated-copper allow-list field exists.** For v1, the authored-copper allow-list is empty. Pads explicitly omitted from a package binding are known non-logical footprint pads and are inventoried but do not become required net endpoints. Any other disconnected authored trace/via/region is an error. Do not hide exceptions in fixture IDs.
5. **No edge-plating field exists.** The profile layer is always X2 `Profile,NP`; edge plating is unsupported and requires a future contract change.
6. **No manufacturing datum is persisted.** The `jlcpcb` profile derives the datum from the normalized outer profile as specified below. It is not written into the snapshot.
7. **The frozen operations are present but deferred.** Activate `set_fab_part` and `set_fab_profile` in this phase so users can actually author LCSC, DNP, and rotation-offset state through the public operation API.
8. **Profile semantics need approval.** Pin the exact transform vectors in §3 before coding. A vendor profile name without tested transform semantics is not sufficient.

Gate exit evidence:

- all Phase 1–5 commands pass before and after an empty Phase 6 scaffold;
- `spec/v1`, `fixtures/v1`, and `golden/` are unchanged;
- dependency inspection proves `okpcb-fab-check` has no path to `okpcb-fab` or `okpcb-core`;
- the profile vectors, CSV headers, archive member list, X2 attributes, and Excellon dialect below are approved as exact contracts;
- malformed input limits and parser behavior are approved before fuzzing begins.

### 2.1 External format references pinned for implementation

Use the current Ucamco Gerber Layer Format Specification as the writer/parser authority. It defines standard `C/R/O/P` apertures, macros, D01/D02/D03 operations, G75 circular interpolation, G36/G37 regions, and X2 attributes; it recommends metric output with six fractional digits. [source](https://www.ucamco.com/files/downloads/file_en/416/the-gerber-layer-format-specification-revision-2021-02_en.pdf)

JLCPCB's assembly documentation identifies BOM designator/value-package information and CPL designator, X/Y, rotation, and side as the required assembly data. [source](https://jlcpcb.com/help/article/bill-of-materials-for-pcb-assembly) [source](https://jlcpcb.com/help/article/pick-place-file-for-pcb-assembly)

The exact CSV headers intentionally match the project's reference production bundles (`Designator,Footprint,Quantity,Value,LCSC Part #` and the five standard CPL fields), with two trailing informational CPL columns added as specified below. Protel-style layer names are used because JLCPCB documents that convention as accepted/preferred. [source](https://jlcpcb.com/help/article/suggested-naming-patterns)

---

## 3. Frozen `jlcpcb` export profile

Represent the profile as data (`ExportProfile`) rather than scattered conditionals. `ExportProfile::JlcpcbV1` is selected by the existing literal `fab.profile == "jlcpcb"`; the `V1` is internal and does not alter wire data.

### 3.1 Manufacturing coordinate system

Let the normalized outer outline have exact integer bounds:

```text
outline_min = (outer_bbox.min_x_um, outer_bbox.min_y_um)
manufacturing_origin_board_um = outline_min

board_to_fab((x_um, y_um)) =
    (x_um - outline_min.x_um,
     y_um - outline_min.y_um)
```

Contract:

- Origin is the lower-left corner of the outer profile's exact board-space bounding box, including curved extrema; cutouts do not affect it.
- X increases right and Y increases up in all Gerber, Excellon, and CPL files when viewed from the front. There is **no Y inversion**.
- Every archive member and CPL row uses this same translation. No layer is mirrored, scaled, independently rebased, or auto-centered.
- Negative Gerber coordinates remain legal for artwork outside the profile, but every placement origin must resolve inside the board profile. A negative CPL coordinate is `FAB_CPL_POSITION_OUTSIDE_PROFILE`.
- Checked subtraction is mandatory. The profile rejects output whose six-decimal Gerber integer coordinate cannot fit the supported signed coordinate domain; it never clamps or wraps.

This derived datum makes independently generated Gerber, drill, and CPL files register while preserving canonical board coordinates in storage.

### 3.2 Numeric units, precision, and rounding

| Output field | Unit | Serialized precision | Rule |
|---|---:|---:|---|
| Gerber X/Y/I/J | mm | FS `4.6`, integer coordinate unit `0.000001 mm` | exact `um × 1000`; explicit sign as needed |
| Gerber aperture/macro dimensions | mm | exactly 6 decimals | exact `um / 1000`, zero padded |
| Excellon X/Y and tool sizes | mm | exactly 3 decimals with explicit decimal point | exact `um / 1000`, zero padded |
| CPL `Mid X`, `Mid Y` | mm | exactly 4 decimals | exact `um / 1000`, zero padded |
| CPL `Rotation` | degrees | exactly 3 decimals | exact `mdeg / 1000`, normalized first |
| BOM quantity | count | integer | canonical decimal, no leading zeros |

A single signed fixed-point formatter accepts `(integer numerator, scale, decimals)` and uses checked `i128` intermediates. If a future input is finer than the target grid, round to nearest with ties **away from zero**. Current `i64 um/mdeg` inputs are exactly representable in every table entry; tests assert a zero discarded remainder so the rounding branch cannot silently hide a current-model error. Never parse through or format from `f32/f64`.

Gerber uses `%FSLAX46Y46*%` and `%MOMM*%`. Because coordinate words are signed 32-bit in the pinned Gerber grammar at nanometre resolution, reject any translated X/Y/I/J outside `[-2_147_483_648, 2_147_483_647]` with `FAB_COORDINATE_RANGE` before emission.

### 3.3 Side and rotation convention

Canonical placements use front-view, CCW-positive angles and the frozen bottom transform `R(theta) · mirror_local_x`. The JLCPCB profile emits a bottom base orientation equivalent to mirroring a top component around its local X axis and then rotating in the front view. Conversion between those two reflection bases is exactly 180 degrees:

```text
side_adjustment_mdeg(F) = 0
side_adjustment_mdeg(B) = 180000

assembly_rotation_mdeg = normalize_0_360(
    placement.rotation_mdeg
  + side_adjustment_mdeg(placement.side)
  + fab.rotation_offset_mdeg
)
```

Rules:

- `rotation_offset_mdeg` is applied once, additively, **after** side conversion and with the same sign on Top and Bottom; it is never mirrored or subtracted.
- Layer is exactly `Top` for `F` and `Bottom` for `B`.
- Rotation is CCW-positive as viewed from the front/top coordinate system, including Bottom rows.
- The inverse checker subtracts the offset and side adjustment, normalizes, and must recover the canonical placement angle exactly.
- Pin profile vectors for both sides at placements `0`, `1`, `89999`, `90000`, `179999`, `180000`, `270000`, and `359999`, with offsets `-180000`, `-1`, `0`, `1`, and `179999`.

Gerber's standardized component rotation convention is likewise CCW from the top view, including bottom components, which is the reference used to make the side rule explicit rather than relying on a viewer preview. [source](https://www.ucamco.com/files/downloads/file_en/416/the-gerber-layer-format-specification-revision-2021-02_en.pdf)

### 3.4 Deterministic CPL projection pipeline

For each circuit part, join by `part_id` to exactly one fab row, selected package binding/footprint, and zero or one placement. Then:

1. Reject duplicate/missing aggregate rows as internal corruption.
2. Drop `dnp == true` from CPL.
3. Require a placement for every remaining part; otherwise emit `FAB_PART_UNPLACED` and block CPL/final-bundle success.
4. Use the placement origin—not pad centroid, courtyard centre, body centre, or bounding-box centre—as `Mid X/Mid Y`. The footprint asset's declared origin is the pick-and-place datum.
5. Translate through `board_to_fab` and format fixed decimals.
6. Apply the side/rotation formula above.
7. Preserve exact reference, value, and resolved footprint name.
8. Sort rows by ASCII/UTF-8 byte order of `(reference, part_id)`; references are unique, while `part_id` is a defensive tie-breaker.

A case-insensitive reference collision produces `FAB_REFERENCE_CASE_COLLISION` because JLCPCB normalizes designator case; do not uppercase silently and lose project identity.

---

## 4. Activate assembly metadata operations and readiness checks

### 4.1 `set_fab_part`

The frozen payload is a complete `FabPart`.

Preconditions:

- `fab_part.part_id` resolves to one circuit part;
- exactly one old fab row exists for that part;
- LCSC syntax and signed offset range have already passed schema validation;
- replacement does not create duplicate part rows.

Effect: replace the row, normalize defensively to canonical signed offset, sort `fab.parts` by `part_id`, and return the encoded part object reference. State-equivalent sets still advance one revision for a new operation envelope, matching prior set-operation conventions.

### 4.2 `set_fab_profile`

The only legal value is already frozen as `jlcpcb`. Validate the target literal, set it idempotently, and return the project ID. Do not add query-selected or user-defined profiles in this phase.

Both operations participate in atomic batches, dry-run, idempotent `op_id` replay, undo as a compensating operation, persistence, genesis replay, and diagnostics exactly like existing operations. They are DRC-neutral: `strict_drc` does not reject missing LCSC or DNP changes.

### 4.3 Source-state fabrication diagnostics

Before byte generation, deterministically compute and merge these into `ChecksEnvelope.fab`:

| Code | Severity | Meaning / export effect |
|---|---|---|
| `FAB_MISSING_LCSC` | warning | non-DNP BOM row has blank LCSC; BOM may still export |
| `FAB_DNP_PART` | informational via `dnp_parts`, not a diagnostic | part is omitted from BOM/CPL |
| `FAB_PART_UNPLACED` | error | non-DNP part cannot appear in CPL/final bundle |
| `FAB_REFERENCE_CASE_COLLISION` | error | two emitted designators collide under ASCII case fold |
| `FAB_MISSING_RULES` | error | semantic Gerber rule check has no declared constraints |
| `FAB_PROFILE_INVALID` | error | no single closed outer profile or unsupported profile geometry |
| `FAB_COORDINATE_RANGE` | error | profile conversion cannot be represented |
| `FAB_UNSUPPORTED_GEOMETRY` | error | a current-contract primitive lacks a safe emitter path |
| `FAB_EXPORT_SEMANTIC_FAILURE` | error | independent parse-back report contains errors |

`missing_lcsc` and `dnp_parts` remain sorted reference arrays exactly as frozen. Diagnostic objects, locations, and measurements follow the stable Phase 3/5 ID algorithm; no message text is used for comparisons.

---

## 5. BOM CSV contract

### 5.1 Exact bytes and columns

```text
Designator,Footprint,Quantity,Value,LCSC Part #
```

- Encoding: UTF-8 with one leading BOM (`EF BB BF`) for spreadsheet/JLC compatibility.
- Record separator: CRLF, including one final CRLF; no blank records.
- CSV: deterministic RFC-4180 quoting—quote a field iff it contains comma, quote, CR, or LF; double embedded quotes; never trim user values.
- Column meanings:
  - `Designator`: references in the group, bytewise sorted and joined by comma+space.
  - `Footprint`: exact `Footprint.name` reached through the selected immutable package binding.
  - `Quantity`: number of references in the row.
  - `Value`: exact `CircuitPart.value`, including an empty string if authored empty.
  - `LCSC Part #`: exact `FabPart.lcsc_part`, or empty for `null`.

### 5.2 Grouping, DNP, and order

1. Resolve every circuit part and its selected package binding/footprint by pinned digest.
2. Exclude every `dnp:true` part completely; never emit a zero-quantity row or a `DNP` pseudo-part.
3. Group non-DNP parts by the exact emitted tuple `(footprint_name, value, lcsc_part_or_empty)`. Do not group by reference prefix, part-type ID, manufacturer, package-variant ID, placement side, or case-folded text.
4. Sort references inside each group bytewise.
5. Set quantity from the reference vector and assert it is nonzero and equals the vector length.
6. Sort groups by `(smallest_reference, footprint_name, value, lcsc_part_or_empty)`.

Thus R1/R2 with identical value/package/LCSC produce one quantity-2 row; a different value, footprint, or LCSC produces another row; an R3 marked DNP produces no row and appears in `fab.dnp_parts`. Missing LCSC does not merge with a nonempty LCSC and remains a warning visible in checks.

---

## 6. CPL CSV contract

### 6.1 Exact bytes and columns

```text
Designator,Mid X,Mid Y,Rotation,Layer,Value,Package
```

The first five columns are the standard JLCPCB CPL fields. `Value` and `Package` are deterministic informational columns required by OKPCB parse-back and accepted as extra named columns by the profile. Encoding, BOM, quoting, CRLF, and final newline match BOM CSV.

- `Designator`: exact circuit reference.
- `Mid X`, `Mid Y`: profile-translated placement origin in mm, exactly four decimals, Y-up.
- `Rotation`: assembly rotation from §3.3, exactly three decimals and in `[0.000, 359.999]`.
- `Layer`: exactly `Top` or `Bottom`.
- `Value`: exact circuit value.
- `Package`: exact resolved footprint name.

Rows include every and only non-DNP circuit part. They are sorted by `(reference, part_id)`. Duplicate rows, duplicate designators, missing placements, non-canonical decimals, unexpected columns, or a BOM/CPL designator-set mismatch are semantic-checker failures.


---

## 7. Canonical export snapshot and dependency direction

`okpcb-fab` takes an immutable `FabExportInput` containing the project snapshot, exact resolved part-type/binding/footprint assets, the completed Phase 5 geometric board model, and `JlcpcbV1`. Build it under one repository read transaction so every asset and the project revision are coherent; perform CPU work after leaving SQLite on the existing blocking-task boundary.

The snapshot builder must:

- validate every pinned asset digest and selected package binding;
- build ID maps once and reject missing/duplicate joins as corruption;
- normalize outline, placement, pads, drills, graphics, traces, vias, and explicit regions through Phase 4/5 production geometry;
- omit zone intent from conductive output;
- retain stable source object refs on every lowered primitive for diagnostics and X2 object attributes;
- sort all collections at the boundary rather than relying on insertion, hash-map, SQLite, or polygon-library order;
- use checked `i64/i128` arithmetic only.

Allowed dependency direction:

```text
okpcb-api ──> okpcb-fab ──> okpcb-core ──> okpcb-contracts
     │              │
     └────────> okpcb-fab-check ─────────> okpcb-contracts

okpcb-conformance ──> okpcb-fab + okpcb-fab-check
```

Forbidden directions: `okpcb-fab-check -> okpcb-fab`, `okpcb-fab-check -> okpcb-core`, `okpcb-core -> either fab crate`, and exporter/checker access to rusqlite or Axum types.

---

## 8. Gerber RS-274X/X2 emitter

### 8.1 Supported dialect and file skeleton

Emit current Gerber X2 only—no Standard Gerber, deprecated commands, incremental notation, omitted operation codes, step-repeat, image transforms, timestamps, or external aperture wheel.

Every file has this canonical skeleton:

```text
G04 Generated by OKPCB; deterministic output*
%FSLAX46Y46*%
%MOMM*%
%TF.GenerationSoftware,OKPCB,okpcb-fab,<workspace-version>*%
%TF.Part,Single*%
%TF.SameCoordinates,<project-id>-r<revision>-jlcpcb*%
%TF.FileFunction,<exact function>*%
%TF.FilePolarity,<Positive|Negative>*%
<sorted AM definitions>
<sorted TA + AD definitions>
%TD*%
%LPD*%
G01*
[G75* if the file contains any circular interpolation]
<ordered objects, each coordinate word carrying explicit D01/D02/D03>
%LMN*%
%LR0*%
M02*
```

- One command per LF-terminated line and one final LF.
- No `CreationDate`; no host, path, locale, random ID, thread count, or clock data.
- X/Y are always both present. Arc operations also contain signed I/J offsets from start to centre.
- The emitter explicitly switches `G01/G02/G03`, `LPD/LPC`, `LM`, and `LR`; state is reset before changing object classes and before `M02`.
- Full-circle strokes are split at the exact antipode into two 180-degree arcs. Degenerate zero-length path segments are rejected by source validation, not emitted.
- Coordinate translation does not alter arc direction because the profile does not flip Y.

X2 file/pad attributes convey layer and object intent while remaining image-compatible with X1 readers. [source](https://www.ucamco.com/en/gerber/demo-1)

### 8.2 Exact layer mapping, file function, and polarity

Let `N` be the number of actual copper stackup layers (2–4), numbered top-to-bottom.

| OKPCB layer | Archive suffix | `%TF.FileFunction` | File polarity | Inclusion |
|---|---|---|---|---|
| `F.Cu` | `-F_Cu.gtl` | `Copper,L1,Top,Mixed` | `Positive` | always |
| `In1.Cu` | `-In1_Cu.g1` | `Copper,L2,Inr,Mixed` | `Positive` | iff in stackup |
| `In2.Cu` | `-In2_Cu.g2` | `Copper,L3,Inr,Mixed` | `Positive` | iff in stackup |
| `B.Cu` | `-B_Cu.gbl` | `Copper,L<N>,Bot,Mixed` | `Positive` | always |
| `F.Mask` | `-F_Mask.gts` | `Soldermask,Top` | `Negative` | always |
| `B.Mask` | `-B_Mask.gbs` | `Soldermask,Bot` | `Negative` | always |
| `F.Paste` | `-F_Paste.gtp` | `Paste,Top` | `Positive` | iff nonempty |
| `B.Paste` | `-B_Paste.gbp` | `Paste,Bot` | `Positive` | iff nonempty |
| `F.SilkS` | `-F_Silkscreen.gto` | `Legend,Top` | `Positive` | iff nonempty |
| `B.SilkS` | `-B_Silkscreen.gbo` | `Legend,Bot` | `Positive` | iff nonempty |
| board outline / `Edge.Cuts` | `-Edge_Cuts.gko` | `Profile,NP` | `Positive` | always |

`Mixed` is conservative because the frozen model does not classify an entire copper layer as signal/plane. Empty copper and mask files remain present so stackup and full-mask intent are unambiguous. `F.Fab`, `B.Fab`, courtyard, and user layers are not manufacturing image files. A footprint graphic authored directly on `Edge.Cuts` is `FAB_UNSUPPORTED_EDGE_GRAPHIC`; profile/cutout intent must live in `board.outline`.

A negative mask file still draws openings as ordinary dark image objects under `%LPD*%`; X2 file polarity says that the image denotes absent mask. Copper, paste, legend, and profile images denote present material/geometry and are positive. These meanings and exact `FileFunction` spellings follow the Gerber specification. [source](https://www.ucamco.com/files/downloads/file_en/416/the-gerber-layer-format-specification-revision-2021-02_en.pdf)

### 8.3 Deterministic aperture catalogue

First lower the complete layer to abstract flashes/strokes/regions, then collect apertures. `ApertureKey` contains:

```text
AperFunction
base shape kind
all integer dimensions / canonical local rings
hole transparency geometry, if any
```

The mirror/rotation used by an individual flash is graphics state, not part of the D-code key. Rules:

1. Sort keys by explicit function rank, shape rank (`circle < rect < oval < regular_polygon < roundrect < polygon`), dimensions, canonical rings, then encoded bytes.
2. Allocate `D10`, `D11`, … in that order. Never retain IDs from a hash map or source traversal.
3. Two equal shapes with different `.AperFunction` receive different D-codes; one aperture has one function.
4. Emit macro templates in canonical-name order before AD calls. Macro names are `OKPCB_RR` for the parameterized roundrect template and `OKPCB_POLY_<first-16-sha256-hex>` for a canonical polygon body; detect the impossible truncated-name collision and extend deterministically.
5. Format every macro parameter from integers with six decimals. Polygon outer rings are canonical CCW, holes CW, with the implicit closing point written explicitly where the macro grammar requires it.
6. Surround each AD with the exact `%TA.AperFunction,...*%` and clear it before the next function family.

Pad lowering:

| OKPCB pad shape | Gerber aperture |
|---|---|
| circle | standard `C` |
| axis-aligned rectangle | standard `R` |
| axis-aligned oval | standard `O` |
| exact regular 3–12-gon | standard `P`, circumscribed diameter + CCW angle |
| roundrect | `OKPCB_RR` macro: two centred rectangles plus four corner circles |
| arbitrary polygon, including transparent holes | canonical outline macro with exposure-on outer and exposure-off holes |

Rotated/mirrored flashes use current `%LMN|LMX*%` and `%LR<degrees>*%`, derived by the Phase 4 resolved-pad transform. Mirroring is loaded before rotation, matching Gerber semantics. Reset both before strokes/regions. A roundrect or arbitrary polygon is one flash, never painted with tiny strokes; all pads—including pads embedded in region copper—are D03 flashes.

### 8.4 X2 object-function and identity attributes

- SMD copper pads: `SMDPad,CuDef` unless resolved mask geometry makes the pad solder-mask-defined, then `SMDPad,SMDef`.
- PTH copper pads: `ComponentPad` on every layer in their span.
- Via annuli: `ViaPad` on every layer in the via span.
- Trace strokes and dark authored-region material: `Conductor`.
- Region clearances/holes emitted with clear polarity: `AntiPad` and no claimed net.
- Mask/paste/legend material: `Material`.
- Profile path: `Profile`.

Attach `%TO.N,<stable-net-id>*%` to every conductive pad/trace/via/region. Attach `%TO.P,<reference>,<logical-pin-number>*%` to component-pad flashes on component-bearing outer layers. One-to-many mapped pads intentionally repeat the same `.P` value at distinct geometry. A no-connect pin uses reserved `N/C`; a footprint pad omitted from the binding uses empty `.N` and an empty `.P` pin field. Clear object attributes with `%TD*%` at every object-family boundary so state cannot leak.

The checker treats attributes as identity hints and validates them, but never uses `.N` to decide whether geometry is physically connected.

### 8.5 Copper traces, arcs, vias, and explicit regions

Per copper layer, emit in this order:

1. normalized explicit-region material and holes;
2. traces sorted by `(net_id, trace_id)`, preserving path-segment order;
3. component pad flashes sorted by `(reference, pad_number, source_object_ref)`;
4. via annulus flashes sorted by `(net_id, via_id)`.

Trace line/arc segments use a solid `C` aperture equal to exact trace width, round ends, G01/G02/G03, G75, and explicit D01. A path starts with D02 at its translated start. Arc centre equality and radius consistency are validated before emission.

Only `ConductiveRegion` is plotted; `ZoneIntent` is never plotted. For each layer:

- Boolean-union explicit region material **per net** using the Phase 5 integer polygon adapter.
- Reject/treat as failed readiness any cross-net touch or overlap rather than assigning ambiguous X2 identity.
- Build a global containment tree for resulting boundaries. Emit even-depth material loops dark and odd-depth void loops clear, depth-first, so an island nested inside a void is re-darkened correctly.
- Emit all region material before traces/pads/vias, so later independent copper legitimately crossing a region void is preserved.
- Use G36/G37 contours with exact line boundaries; if Phase 5 ever admits curved conductive-region rings, that is a future contract and emitter extension rather than implicit tessellation.

This order makes polarity compositing produce the actual union without allowing one authored polygon hole to erase a separate trace or pad.

### 8.6 Mask, paste, silk, and profile geometry

- Resolve mask and paste shapes independently from copper, including per-layer overrides and signed expansions. Eliminated apertures are errors from Phase 4 semantics, not empty flashes.
- Emit each expected pad opening as a D03 aperture on its resolved physical layer. An empty paste list emits no aperture.
- Emit line/arc graphics as circular-aperture strokes; filled rect/circle/polygon graphics as flashes or G36/G37; unfilled shapes as closed strokes of exact `width_um`.
- Convert text to geometry with one repository-embedded, versioned, deterministic single-stroke ASCII font. No system font, shaping library, or host locale. Unsupported code points produce `FAB_UNSUPPORTED_TEXT` with the graphic object ref; never replace glyphs silently.
- Resolve bottom-side graphic mirroring and arc direction before lowering.
- Emit `board.outline` only in the profile file with a zero-diameter `C` aperture carrying `Profile`. Each outer/cutout contour is an exactly connected D02 + D01 line/arc chain whose final endpoint equals its start. Outer comes first, cutouts sorted by contour ID. No corner marks, duplicate outline on copper, or filled board silhouette.

---

## 9. Excellon 2 drill/slot emitter

### 9.1 File split and inventory

Use exactly two possible files:

| Member | Contents | Inclusion |
|---|---|---|
| `<stem>-PTH.drl` | all via drills and all PTH pad drills/slots | iff nonempty |
| `<stem>-NPTH.drl` | all NPTH pad drills/slots | iff nonempty |

PTH and NPTH are never merged. Current frozen vias and PTH pads are through from `F.Cu` to `B.Cu`; blind/buried/back drills are unsupported by the schemas and must not be inferred. Drill dimensions denote finished hole/slot dimensions.

### 9.2 Canonical dialect

```text
M48
;OKPCB deterministic Excellon 2
;FILE_FORMAT=6:3
;TYPE=<PTH|NPTH>
FMAT,2
METRIC,LZ
T01C0.300
...
%
G90
G05
T01
X12.345Y67.890
X20.000Y10.000G85X21.200Y10.000
G05
...
M30
```

- `M48` begins and `%` ends the header; `M30` is the sole final command.
- `FMAT,2`, metric, absolute coordinates, explicit decimal points, exactly three decimals, and no coordinate modality remove zero-suppression ambiguity.
- `G05` selects drill mode. A round hit is one full X/Y coordinate record.
- A slot is one `start G85 end` canned cycle using a tool whose diameter equals slot width, followed by explicit `G05`.
- Stored slot `length_um` is total finished capsule length. Its centreline endpoints are at `±(length-width)/2` in the resolved slot direction, matching Phase 4. Canonicalize the undirected endpoint pair lexicographically before output.
- Do not approximate a slot with a cloud of independent holes and do not move it to `Edge.Cuts`.

G85 represents a slot between start/end points using the selected tool; the implementation and checker support only this bounded dialect. [source](https://gist.github.com/katyo/5692b935abc085b1037e)

### 9.3 Tools and feature ordering

Within each file:

1. Gather unique finished diameters/slot widths.
2. Sort ascending by integer micrometres and allocate `T01` upward (`T` plus at least two decimal digits; no `T00`). Reject more than 999 tools as `FAB_EXCELLON_TOOL_LIMIT`.
3. Define every tool in the M48 header before `%`.
4. For each tool in number order, emit round features first sorted by `(x_um, y_um, source_kind_rank, source_object_ref)`, then slots sorted by `(start_x, start_y, end_x, end_y, source_object_ref)`.
5. Duplicate coincident features remain explicit and are detected by the checker; the exporter must not deduplicate authored drills accidentally.

---

## 10. Reproducible artifact and ZIP naming

Define the ASCII-safe stem exactly as:

```text
stem = <project_id> + "-r" + canonical_decimal(<revision>)
```

HTTP download names are `<stem>-bom.csv`, `<stem>-cpl.csv`, and `<stem>-gerber.zip`. ZIP members are flat (no directory entries) and use the suffixes in §§8.2/9.1.

Member order is fixed semantic order: top-to-bottom copper, top/bottom mask, top/bottom paste if present, top/bottom silk if present, profile, PTH if present, NPTH if present. The checker derives and compares the exact expected list; extra, duplicate, path-containing, case-colliding, or missing members fail.

Use a pinned ZIP crate in stored/no-compression mode. Every member has DOS timestamp `1980-01-01 00:00:00`, Unix mode `0644`, no comment, no extra fields, no data descriptor when size/CRC can be known, and deterministic CRC/size headers. The archive has no global comment and contains no manifest, BOM, CPL, source JSON, absolute path, or timestamp. An internal `ArtifactManifest` records ordered `(name, byte_len, sha256)` for tests/reporting but is not shipped to the fabricator.


---

## 11. Independent semantic parse-back checker

### 11.1 Independence boundary

`okpcb-fab-check` receives only:

```text
raw project snapshot + exact raw immutable assets + declared profile
Gerber/Excellon ZIP bytes
BOM CSV bytes
CPL CSV bytes
```

It must not receive `FabExportInput`, resolved exporter primitives, aperture keys, an exporter manifest, Phase 5 connectivity components, DRC results, or expected rows produced by `okpcb-fab`. Its Cargo dependencies must not include `okpcb-fab` or `okpcb-core`. It may use `okpcb-contracts` wire DTOs and independently resolves bindings, placement transforms, expected geometry, rules, and required net pads from those raw contracts.

Implement separate modules, types, sorting, transform code, geometry predicates, broad phase, union-find, and diagnostic construction. A dependency test walks `cargo metadata` and fails on a forbidden path. A source-level architecture test rejects imports containing `okpcb_fab::` or `okpcb_core::`. Sharing the frozen JSON types and a third-party low-level integer polygon library is acceptable; sharing OKPCB exporter/kernel logic is not.

The only meeting point between writer and checker is serialized bytes. This prevents an exporter bug from becoming the checker oracle.

### 11.2 Bounded input handling

Before parsing:

- ZIP maximum compressed bytes: 64 MiB; maximum total uncompressed bytes: 256 MiB; maximum 32 members; maximum member 64 MiB; maximum filename 200 bytes.
- Reject encryption, unsupported compression, directories, absolute paths, `..`, backslashes, NUL, duplicate names, case-folded duplicate names, symlinks, trailing archive data, CRC failure, and nested archives.
- Gerber/Excellon maximum 5 million commands/features per job, 10,000 apertures/tools, 5,000 vertices per macro primitive, 1 million region vertices per file, and bounded attribute/token length.
- CSV maximum 16 MiB each, 100,000 records, 64 fields, and 4 KiB per field.
- All counters use checked arithmetic. Limit errors are stable parser diagnostics, never allocation panics.

Generated-output mode is strict: unknown/deprecated constructs fail rather than being guessed. A later read-only golden-bundle mode may support a documented legacy superset, but it cannot weaken Phase 6 generated-file acceptance.

### 11.3 Independent Gerber parser

Implement a lexer over bytes, not regex replacement over the whole file. Track source member, byte offset, line, and command index. The parser independently maintains:

- one FS coordinate format and one MO unit declaration;
- TF/TA/TO/TD dictionaries and attachment timing;
- standard/macro aperture definitions and current D-code;
- current point, interpolation mode, G75 state;
- LP/LM/LR/LS state;
- region state and contour connectivity;
- explicit operation codes and final M02.

Supported generated dialect: comments, FS/MO, AD/AM, Dnn, D01/D02/D03, G01/G02/G03/G75, LP/LM/LR/LS, G36/G37, TF/TA/TO/TD, M02. Parse the full standard `C/R/O/P` apertures and the macro primitives used by the exporter with a bounded checked-rational expression evaluator. Reject undefined/redefined apertures, illegal transforms, missing state, malformed arcs, open/self-intersecting contours, D03 inside regions, commands after M02, or mandatory X2 attributes inconsistent with the filename.

Do not identify a layer from its filename alone. Parse and validate `.FileFunction`, `.FilePolarity`, `.Part`, and `.SameCoordinates`, then cross-check filename, expected stackup position, polarity, units, and shared datum.

### 11.4 Independent Excellon parser

Parse only the canonical M48/FMAT2 metric absolute dialect plus the exact round-hit and G85 slot cycles. Independently validate:

- one header, declared metric units/format/type, unique positive tools, and `%` terminator;
- tool selected before a hit/slot;
- exact decimal syntax and coordinate bounds;
- nonzero tool diameter;
- complete G85 start/end pair and explicit return to drill mode;
- PTH/NPTH file identity from expected member name plus header comment;
- one final M30 and no trailing commands.

Normalize each round hit to a circle and each G85 to an undirected capsule `(lexicographic endpoint pair, width)`. Preserve duplicate features in a multiset so accidental exporter duplication cannot disappear.

### 11.5 Normalized CAM model

Convert parsed decimals to checked signed `i64` nanometres; never use binary floating point. Preserve analytic circles, capsules, line/arc strokes, flashes, polygons, and profile arcs where possible. Macro evaluation and rotations use a checker-owned fixed-point implementation and one-nanometre output grid. Any operation whose conservative inner/outer bounds disagree at a rule boundary yields `FAB_CHECK_NUMERIC_AMBIGUITY` (failure), never a guessed pass.

```text
ParsedFabSet
  layers: [CamLayer]
    function, file_polarity, ordered dark/clear CamObject stream
  profile: normalized outer + cutouts
  drills: multiset<Round|Slot, PTH|NPTH>
  bom: [ParsedBomGroup]
  cpl: [ParsedCplPlacement]

CamObject
  source member/command
  polarity
  geometry
  AperFunction
  optional net/pin/component attributes
```

Apply the ordered dark/clear stream to obtain final material per physical layer. Keep the original object stream as evidence for aperture/pad/trace checks. Normalize but do not compare aperture numbers, command order, segment count, or polygon tessellation as semantic identity.

### 11.6 Independently derive authored expectations

From the raw project/assets, the checker separately:

1. validates exact asset identity and selects the package binding;
2. resolves footprint origin, two-stage pad/drill transforms, side-relative layers, expansions, and canonical rings using its own implementation of the frozen Q32 rules;
3. maps each logical net pin to all required physical pads; one-to-many remains one requirement per pad geometry;
4. classifies unmapped pads, no-connect pads, vias, explicit regions, and zone intent;
5. derives the manufacturing datum and profile transform from the outer outline;
6. derives effective per-net widths/clearances and all frozen board rules;
7. derives BOM groups and CPL rows directly, not by calling exporter projection code.

Transform vectors shared as fixture *data* are allowed; production functions are not shared.

---

## 12. Required semantic checks (§7.3)

### 12.1 Syntax, membership, units, functions, and registration

Fail on any parser error. Compare actual member names/order-independent membership to the exact profile-derived set, and separately verify deterministic ZIP order and metadata. Require one shared coordinate identifier, metric units, expected format precision, exact X2 file functions/polarities, and profile/Cu/mask/paste/drill registration.

### 12.2 Closed profile and dimensions

- Exactly one outer profile is present and closed; every expected cutout is present and closed.
- No open, self-touching, or self-intersecting profile chain; no extra profile contour.
- Parsed profile translated back by the manufacturing origin matches authored line/arc semantics, bounding box, width, height, cutout containment, and curved extrema within one Gerber coordinate unit.
- Drill, copper, mask, paste, and CPL coordinates use that same datum; a whole-layer shift is not accepted merely because its local shape matches.

### 12.3 Pad, mask, paste, and drill inventory

Build independent expected and parsed multisets keyed semantically, not by D-code/tool number:

```text
pad: part reference + logical pin/pad occurrence + layer + shape + position/orientation
opening: part/pad occurrence + Mask|Paste layer + expanded shape
round drill: source occurrence + PTH|NPTH + centre + finished diameter
slot: source occurrence + PTH|NPTH + centreline capsule + finished width/length/orientation modulo 180°
```

Require every expected item exactly once, reject extras/duplicates, and check registration. Copper pads must be flashes; mask/paste omissions explicitly authored by empty layer lists are expected omissions. A via requires annuli on every span layer and one PTH drill. NPTH has no conductive barrel and may have no copper.

### 12.4 Reconstruct actual conductive components

Do not trust `.N` for physical connectivity:

1. Create nodes from **final plotted** copper material pieces and expected component-pad flash occurrences on each copper layer.
2. Use a checker-owned deterministic broad phase and exact closed-set overlap predicates; same-layer touching/overlap unions nodes.
3. For every parsed PTH round/slot, create one barrel node. Union it only with copper material that actually contacts/encloses that finished drill geometry on each required span layer.
4. Never create a barrel for NPTH. Never create copper from mask, paste, silk, profile, or zone intent.
5. Number final components by the smallest stable evidence key after sorting; union-find root identity is not output identity.
6. Map each expected pad occurrence into the reconstructed component by geometry and `.P` identity hints, and reject ambiguous/missing matches.

Then enforce:

- no component contains required pads from two different expected net IDs (`FAB_CAM_SHORT`);
- all required pad occurrences of each circuit net belong to exactly one component (`FAB_CAM_OPEN` otherwise);
- a no-connect pad does not satisfy a net and is not shorted to a required net;
- disconnected authored trace/via/region material not associated with a required net is `FAB_CAM_ISOLATED_COPPER`, except known unmapped footprint pads described in the gate;
- X2 `.N` labels agree with the geometrically reconstructed result; a misleading attribute is an additional error, never a connectivity override.

### 12.5 Parsed-output manufacturing rules

Evaluate against parsed final files, independently of Phase 5 DRC:

- **Minimum conductor width:** every trace stroke aperture meets `max(global minimum, net-class width)`; region necks meet `min_region_width_um`; silk strokes meet silk minimum.
- **Copper clearance:** different reconstructed nets satisfy `max(global minimum, both class clearances)` on every layer. Same-net copper is exempt.
- **Edge clearance:** all copper satisfies `min_edge_clearance_um`; holes satisfy `min_hole_to_edge_um`, using the parsed profile and cutouts.
- **Drill:** PTH/NPTH diameters and slot widths meet their respective minima; hole-to-hole and copper-to-hole rules are checked for round and capsule geometry.
- **Annular ring:** for each via/PTH drill on every expected conductive layer, the checker-owned offset of the finished drill/slot by `min_annular_ring_um` is covered by associated copper. Also enforce net-class via diameter/drill minima.
- **Mask:** parsed openings obey expansion and sliver rules.
- **Silk:** parsed silk observes clearance to parsed mask openings.

Compare in nanometres against integral-micrometre thresholds. Diagnostics report integer micrometre measurements with a pinned conservative conversion (violating clearances round down; violating widths/rings round down; excess sizes round up), while the pass/fail predicate uses the full nanometre value.

### 12.6 Plane connectivity from actual regions

For every explicit authored conductive region, require corresponding plotted dark region material on the intended copper layer and include that material in reconstructed connectivity. A pad chain joined only through a region must become one component. A `ZoneIntent` without a `ConductiveRegion` must contribute no plotted copper and cannot make a net pass. Region holes must remain nonconductive unless a separately plotted trace/pad/region fills them.

### 12.7 BOM parse-back

Independently require the exact UTF-8 BOM, header, field count, CRLF contract, quoting validity, integer quantity, LCSC syntax-or-empty, and no duplicate designators. Expand group designator lists and prove:

- every non-DNP circuit part appears exactly once;
- every DNP part appears zero times and is present in report `dnp_parts`;
- each row's quantity equals its expanded unique designators;
- value, footprint/package, and LCSC match the raw project/assets;
- parsed grouping is exactly the grouping key in §5, while row order is checked separately for determinism.

### 12.8 CPL parse-back

Parse fixed decimals to integers exactly and invert the profile:

```text
board_x_um = parsed_mid_x_um + manufacturing_origin.x_um
board_y_um = parsed_mid_y_um + manufacturing_origin.y_um

canonical_rotation = normalize(
    parsed_rotation_mdeg
  - fab.rotation_offset_mdeg
  - side_adjustment_mdeg(parsed_side)
)
```

Require every and only non-DNP placed part once, exact designator/value/package/side, exact board position, and exact recovered canonical rotation. Prove BOM-expanded designators equal CPL designators. Reject alternate capitalization (`top`, `B`, etc.), excess decimal precision, exponent notation, NaN/Infinity, negative zero, duplicate headers, or unknown columns.

---

## 13. Machine-readable semantic report

Private `FabSemanticReportV1` is canonical JSON for the harness and logs:

```text
report_version: 1
project_id, revision, profile
status: pass | warn | fail
artifacts: ordered name/size/sha256 records
syntax: per-member parser status + function/polarity/unit/format
profile: outer/cutout counts and exact bounds/dimensions
inventory: expected/actual/missing/extra counts by pad/opening/drill/slot/layer
connectivity: deterministic component summaries and per-net component counts
rules: rule ID, required value, measured worst value, witness
bom: expected/actual groups, missing_lcsc, dnp
cpl: expected/actual placement count and transform signature
diagnostics: stable sorted frozen Diagnostic values
semantic_signature: sha256 of canonical report fields that exclude messages/raw command order
```

Status derives from errors/warnings exactly like existing check sections. Diagnostics sort by `(severity, code, objects, location, measurements, id)` and use stable IDs from canonical semantic evidence. The API projects `status/errors/warnings/missing_lcsc/dnp_parts` into the frozen `FabSection`; it does not expose the private report as a new endpoint.

---

## 14. API and persistence integration

Activate the frozen routes under the existing server prefix:

| Method | Route | Success media / download name |
|---|---|---|
| `GET` | `/api/v1/projects/{id}/export/bom.csv` | `text/csv; charset=utf-8`, `<stem>-bom.csv` |
| `GET` | `/api/v1/projects/{id}/export/cpl.csv` | `text/csv; charset=utf-8`, `<stem>-cpl.csv` |
| `GET` | `/api/v1/projects/{id}/export/gerber.zip` | `application/zip`, `<stem>-gerber.zip` |
| `GET` | `/api/v1/projects/{id}/checks` | existing frozen `ChecksEnvelope`, enriched fab section |

Use one `build_and_check_fab_set` service: load one revision/assets atomically, emit all artifacts in memory/tempfile with bounds, parse all bytes through `okpcb-fab-check`, and return artifacts only when the semantic report has no errors. Warnings such as missing LCSC allow 200 and remain visible in checks. An unknown project is 404; malformed stored state is internal corruption; a structurally valid but non-manufacturable project is 422 `SEMANTIC_INVALID` with stable fab diagnostics.

`Content-Disposition` is `attachment; filename="<deterministic-name>"`; `Content-Length` is exact. Do not stream partially validated bytes. Repeated GETs at one revision and restart/genesis replay must be byte-identical.

`GET /checks` runs cheap source-readiness checks first. If exportable, it builds/parses the complete set and merges parse-back diagnostics. If source blockers make output impossible, it returns those blockers without pretending parse-back ran. Existing ERC/placement/DRC/route sections remain owned by their engines.

No SQLite migration or artifact table is added. Fab operations persist in existing operation/snapshot machinery; exports/reports are pure derived state and write nothing.

---

## 15. Phase 6 conformance harness and fixtures

Add a dedicated `okpcb-phase6-conformance` target with `validate`, `self-test`, and `run --require ...`, following Phase 3–5 CLI/report conventions. Each case contains raw project JSON, exact immutable assets with real digests, expected artifact membership, expected semantic report subset, and optionally reviewed golden bytes. Fixture discovery rejects unlisted/duplicate files and network access.

Required capabilities:

```text
bom_csv
cpl_csv
jlcpcb_transform
gerber_x2
excellon2
fab_parse_back
fab_connectivity
fab_rules
fab_determinism
malformed_rejection
```

### 15.1 Primitive round-trip fixtures

- every circle/rect/roundrect/oval/polygon pad, including arbitrary polygon holes;
- SMD, PTH, and NPTH on front/back, rotations not limited to 90 degrees, nonzero footprint origin, layer overrides;
- independent positive/negative mask and paste expansion; intentionally omitted paste;
- trace line, CW arc, CCW arc, multi-segment path, width changes across traces;
- via on two- and four-layer stackups;
- PTH/NPTH round drills and horizontal/vertical/oblique slots;
- explicit region, multiple holes, nested island, same-net overlap, and pad connected only by region;
- zone intent with no region (must emit nothing);
- line/arc outer profile plus several cutouts and negative canonical board coordinates;
- front/back silk line/arc/filled/unfilled shapes and deterministic vector text;
- empty optional layers and exact 2-layer/4-layer member sets.

### 15.2 BOM/CPL fixtures

- same value/package/LCSC grouping; each key field split separately;
- null LCSC warning and exact empty field;
- DNP omitted from both files and reported;
- CSV comma, quote, Unicode, empty value, and long-but-valid fields;
- bytewise reference ordering (`C1`, `C10`, `C2`) and case-fold collision rejection;
- origin from a nonzero/negative outline bbox and Y-up vectors;
- Top/Bottom at all pinned rotations and signed offset extrema;
- unplaced non-DNP rejection; placed DNP omission;
- BOM/CPL designator-set equality and exact value/package columns.

### 15.3 Malformed-file rejection fixtures

Gerber: missing/duplicate FS or MO, malformed decimal, integer overflow, undefined/redefined D-code, illegal macro expression, missing G75, bad arc radius, D03 in region, open/self-intersecting contour, wrong TF function/polarity, leaked attribute, missing/extra M02, deprecated/modal command, and trailing bytes.

Excellon: missing M48/%/M30, unknown tool, duplicate tool, zero diameter, bad units/format, incremental mode, malformed/zero-length G85, slot endpoint omission, hit without selected tool, wrong PTH/NPTH member, and trailing command.

ZIP: duplicate/case-colliding/path-traversal member, directory/symlink, encrypted/unsupported method, CRC failure, zip bomb/limit breach, extra member, missing member, wrong member order, timestamp/permission/comment drift.

CSV: missing/duplicate/renamed header, wrong field count, bare quote, invalid UTF-8/BOM/newline, duplicate designator, zero/noninteger/wrong quantity, invalid LCSC, unknown column, exponent/overprecision/negative-zero coordinate, invalid side, and out-of-range rotation.

### 15.4 Mutation sentinels

Every mutant must be killed by a named fixture:

- zero datum instead of outline-min datum;
- flip CPL Y; lowercase side; omit Bottom +180; subtract/negate rotation offset;
- include DNP; omit missing-LCSC row; group without value/package/LCSC; use locale/natural ordering;
- random/hash-map aperture/tool ordering; swap inner layers; mask polarity positive; omit X2 function;
- paint pads; emit zone intent; fill a region hole; clear a later trace; reverse arc direction;
- connect NPTH as a barrel; merge PTH/NPTH; use full slot length as centreline length; drop slot rotation;
- trust `.N` instead of geometry; skip a required one-to-many pad; accept a short/open; skip edge/drill/annular/region-width check;
- compare exporter model instead of reparsing bytes; call Phase 5 connectivity; accept malformed files after parser recovery;
- inject ZIP clock metadata, unsorted members, missing final newlines, or nondeterministic compression.


---

## 16. Worker/reviewer implementation sequence

### Stage 0 — contract/profile spike

- Complete §2 decisions and freeze transform/table vectors.
- Produce hand-reviewed one-object Gerber, Excellon round/slot, BOM, and Top/Bottom CPL samples.
- Parse those samples with a disposable independent script or external viewer only as research; do not retain an external runtime dependency.
- Prove coordinate range, decimal formatter, ZIP metadata control, and Cargo independence topology.

Exit: approved vectors and no public-schema edit.

### Stage 1 — fab operations and canonical export input

- Activate both frozen fab operations, operation support matrix, undo, source diagnostics, persistence/replay.
- Add typed `JlcpcbV1`, checked fixed decimal formatting, manufacturing-origin derivation, and `FabExportInput` construction.
- Add unit/property tests for all joins, ordering, range boundaries, and rotations.

Exit: assembly state can be authored/replayed through the public API and profile vectors are exact.

### Stage 2 — BOM and CPL

- Implement deterministic CSV writer, BOM projection/grouping, CPL projection, byte goldens, and independent CSV parsers/checks.
- Land DNP, missing-LCSC, case-collision, malformed CSV, and transform mutation suites.

Exit: DESIGN build item 7 is independently parse-back green.

### Stage 3 — Gerber writer

- Implement layer lowering, X2 header/functions/polarity, aperture/macros, flashes, strokes/arcs, regions/holes, mask/paste/silk/profile, and deterministic naming.
- Add one primitive at a time; each primitive requires a writer golden and checker parser fixture before the next one.

Exit: every supported Gerber primitive parses to expected normalized geometry; zone intent is absent.

### Stage 4 — Excellon and archive

- Implement separate PTH/NPTH inventories, round/G85 slots, tool allocation, reproducible ZIP assembly, and limits.
- Add registration and malformed-archive suites.

Exit: exact expected member set and drill multiset parse back.

### Stage 5 — independent parser hardening

- Complete strict Gerber/Excellon state machines, macro evaluator, polarity composition, normalized model, bounds, fuzz/property tests, and failure offsets.
- Enforce Cargo/source independence and resource ceilings.

Exit: all malformed fixtures reject deterministically without panic, hang, or unbounded allocation.

### Stage 6 — semantic geometry/connectivity/rules

- Implement checker-owned expected-model resolution, exact/bounded predicates, plated-barrel union, pad mapping, shorts/opens/isolated copper, all §7.3 manufacturing rules, and plane-region checks.
- Add deliberate defects and prove every semantic mutant dies.

Exit: source Phase 5 checks and parsed-output checks agree on valid fixtures while remaining independent implementations.

### Stage 7 — API/checks orchestration

- Activate three frozen routes, full-set validation, headers/errors, `ChecksEnvelope.fab` projection, blocking-task behavior, and no-write guarantees.
- Verify concurrent edit/export yields one coherent revision, never mixed files.

Exit: repeated/restarted HTTP exports are byte-identical and invalid bundles are never partially returned.

### Stage 8 — conformance and CI

- Finish Phase 6 manifest, self-tests, mutation tests, exact command chain, fuzz seed corpus, and workflow.
- Keep all earlier suites green and perform one manual JLC/Ucamco viewer sanity upload as release evidence only.

Exit: all automated acceptance below passes offline; manual viewer output is not an oracle.

---

## 17. Required test matrix

### Unit/property tests

- checked decimal formatting at signs/ties/ranges; no float symbols in fab/check geometry modules;
- outline-derived datum and curved bounds;
- all front/back/offset transform vectors and inverse recovery;
- grouping equivalence relation, stable ordering, CSV escaping/newlines;
- aperture/macro canonicalization and D-code stability under shuffled input;
- arc command generation, region polarity containment, profile closure;
- tool allocation, slot endpoints, PTH/NPTH split;
- ZIP byte equality and metadata inspection;
- Gerber/Excellon lexer/parser state transitions and every limit boundary;
- checker geometry predicates versus a slow checker-owned brute-force oracle on generated small cases;
- union-find output stability under shuffled node/edge discovery.

### Integration tests

- raw project/assets -> artifacts -> independent parsed report for every primitive fixture;
- 2-layer and 4-layer complete boards with pads, trace arcs, vias, region plane, round/slot drills;
- one-to-many pin mapping, no-connect, unmapped pad, deliberate open, deliberate short, NPTH non-bridge;
- exact parsed DRC witnesses for width, clearance, edge, hole, and annular failures;
- persistence/restart/genesis replay and `set_fab_*` idempotency/atomicity;
- API media type, disposition, status/error envelope, no partial output, no DB writes;
- concurrent mutation during export resolves entirely to old or new revision based on snapshot acquisition;
- deterministic output after randomized source collection insertion/order.

### Parser robustness

- fixture corpus plus structured fuzz targets for Gerber command streams, AM expressions, region nesting, Excellon cycles, ZIP central directory/member names, BOM, and CPL;
- all fuzz entry points enforce small deterministic budgets in normal tests; long-running fuzzing is a separate CI/nightly job;
- no parser panic, quadratic unbounded behavior, unchecked allocation, or acceptance of a truncated file.

---

## 18. Acceptance criteria

Phase 6 is complete only when:

1. Phase 1–5 acceptance remains green.
2. The contract/profile gate has an approved written resolution and no unapproved frozen-schema change.
3. `set_fab_part` and `set_fab_profile` are typed, atomic, dry-runnable, idempotent, undoable, and replayable.
4. Every circuit part has exactly one fab row; DNP and missing-LCSC summaries are stable.
5. `jlcpcb` has one exact origin, Y, side, rotation, offset, precision, and rounding contract.
6. BOM bytes use exact columns/encoding/newlines, group only by emitted value/package/LCSC, and omit DNP.
7. CPL bytes include every and only non-DNP placement and invert exactly to canonical coordinates/rotation.
8. Every actual stackup copper layer has the correct X2 function and deterministic member name.
9. Mask, paste, silk, and profile functions/polarities are exact; optional membership is deterministic.
10. Every pad kind/shape emits as a flash/aperture and parses back semantically.
11. Trace lines/arcs and explicit regions/holes create the intended final copper image.
12. Zone intent creates no output copper.
13. Outer profile/cutouts are clean closed registered paths.
14. PTH/NPTH round/slot inventories are split, exact, and registered.
15. Excellon headers/tools/hits/G85 cycles are valid and deterministic.
16. ZIP member set/order/metadata and all output bytes repeat exactly across process restart.
17. The checker reads emitted bytes and has no dependency on exporter/core implementation code.
18. Gerber and Excellon malformed inputs reject with bounded stable errors.
19. Parsed copper—not X2 net labels—determines conductive components.
20. PTH barrels connect actual layer copper; NPTH never connects.
21. Every required net is exactly one parsed component and no parsed component bridges expected nets.
22. One-to-many mapped pads are all independently required.
23. Parsed output passes minimum width/region width, clearance, edge, drill, hole, mask, silk, and annular-ring rules.
24. Plane connectivity is supplied only by plotted explicit region material.
25. BOM/CPL independent checks prove inventory, grouping, quantities, metadata, side, positions, and rotations.
26. Private semantic reports are canonical, machine-readable, and diagnostically stable.
27. `GET /checks` stays within the frozen envelope and reports source/parse-back fab state truthfully.
28. Export routes return exact media/filenames and never return unvalidated partial bytes.
29. Exports and reports perform no persistence writes.
30. Every Phase 6 fixture and mutation sentinel passes offline.
31. No KiCad, JLC website, system font, floating-point geometry, clock, random seed, or golden-board special case is in the automated/runtime path.

---

## 19. Exact Cargo acceptance chain

Run from repository root after the implementation has updated and locked workspace dependencies:

```sh
set -euo pipefail

rustup toolchain install 1.97.0 \
  --profile minimal \
  --component rustfmt,clippy

cargo fmt --all -- --check

cargo clippy \
  --locked \
  --workspace \
  --all-targets \
  --all-features \
  -- \
  -D warnings

cargo test \
  --locked \
  --workspace \
  --all-targets \
  --all-features

cargo test --locked --workspace --doc

cargo test --locked -p okpcb-contracts --test phase6_fab_operation_wire
cargo test --locked -p okpcb-core --test fab_operations_phase6
cargo test --locked -p okpcb-core --test fab_source_checks
cargo test --locked -p okpcb-persistence --test phase6_fab_replay

cargo test --locked -p okpcb-fab --test decimal_profile
cargo test --locked -p okpcb-fab --test bom_csv
cargo test --locked -p okpcb-fab --test cpl_csv
cargo test --locked -p okpcb-fab --test gerber_x2_headers
cargo test --locked -p okpcb-fab --test gerber_apertures
cargo test --locked -p okpcb-fab --test gerber_traces_regions
cargo test --locked -p okpcb-fab --test gerber_surface_layers
cargo test --locked -p okpcb-fab --test excellon_round_slots
cargo test --locked -p okpcb-fab --test archive_membership
cargo test --locked -p okpcb-fab --test export_determinism

cargo test --locked -p okpcb-fab-check --test gerber_parser
cargo test --locked -p okpcb-fab-check --test excellon_parser
cargo test --locked -p okpcb-fab-check --test csv_parser
cargo test --locked -p okpcb-fab-check --test malformed_rejection
cargo test --locked -p okpcb-fab-check --test primitive_roundtrip
cargo test --locked -p okpcb-fab-check --test cam_connectivity
cargo test --locked -p okpcb-fab-check --test cam_rules
cargo test --locked -p okpcb-fab-check --test plane_connectivity
cargo test --locked -p okpcb-fab-check --test report_stability
cargo test --locked -p okpcb-fab-check --test dependency_independence

cargo test --locked -p okpcb-api --test api_fab_operations
cargo test --locked -p okpcb-api --test api_exports
cargo test --locked -p okpcb-api --test api_fab_checks
cargo test --locked -p okpcb-api --test api_export_snapshot_consistency

cargo test --locked -p okpcb-conformance --test phase6_conformance
cargo test --locked -p okpcb-conformance --test phase6_malformed
cargo test --locked -p okpcb-conformance --test phase6_mutation_sentinels

# The checker must have no normal/build dependency path to exporter or core.
cargo tree --locked -p okpcb-fab-check --edges normal,build > /tmp/okpcb-phase6-checker-tree.txt
if grep -Eq 'okpcb-(fab |core )' /tmp/okpcb-phase6-checker-tree.txt; then
  echo 'forbidden checker dependency' >&2
  exit 1
fi

# Preserve all earlier conformance targets.
cargo run --locked -p okpcb-conformance --bin okpcb-conformance -- \
  validate --fixtures fixtures/v1
cargo run --locked -p okpcb-conformance --bin okpcb-conformance -- \
  self-test --fixtures fixtures/v1
cargo run --locked -p okpcb-conformance --bin okpcb-conformance -- \
  run --target core --fixtures fixtures/v1 \
  --require-capability normalize_angle \
  --require-capability transform_geometry \
  --require-capability resolve_layers \
  --require-capability resolve_binding \
  --require-capability resolve_footprint \
  --require-capability normalize_outline \
  --require-capability connectivity

cargo run --locked -p okpcb-conformance --bin okpcb-phase3-conformance -- \
  run --target phase3 --fixtures fixtures/phase3 \
  --require erc --require wiring_svg

cargo run --locked -p okpcb-conformance --bin okpcb-phase4-conformance -- \
  run --target phase4 --fixtures fixtures/phase4 \
  --require footprint_geometry \
  --require outline_geometry \
  --require board_operations \
  --require placement_checks \
  --require board_svg

cargo run --locked -p okpcb-conformance --bin okpcb-phase5-conformance -- \
  run --target phase5 --fixtures fixtures/phase5 \
  --require copper_operations \
  --require geometry_overlap \
  --require spatial_query \
  --require clearance_query \
  --require connectivity \
  --require ratsnest \
  --require drc \
  --require candidate_check \
  --require zone_region_semantics

cargo run --locked -p okpcb-conformance --bin okpcb-phase6-conformance -- \
  validate --fixtures fixtures/phase6
cargo run --locked -p okpcb-conformance --bin okpcb-phase6-conformance -- \
  self-test --fixtures fixtures/phase6
cargo run --locked -p okpcb-conformance --bin okpcb-phase6-conformance -- \
  run --target phase6 --fixtures fixtures/phase6 \
  --require bom_csv \
  --require cpl_csv \
  --require jlcpcb_transform \
  --require gerber_x2 \
  --require excellon2 \
  --require fab_parse_back \
  --require fab_connectivity \
  --require fab_rules \
  --require fab_determinism \
  --require malformed_rejection

# Repeat every byte/semantic-order-sensitive suite.
cargo test --locked -p okpcb-fab --test export_determinism
cargo test --locked -p okpcb-fab-check --test primitive_roundtrip
cargo test --locked -p okpcb-fab-check --test report_stability
cargo test --locked -p okpcb-conformance --test phase6_mutation_sentinels
```

No ignored tests, fixture blessing, network access, external viewer, or environment-dependent locale is permitted in this chain.

---

## 20. Exact curl smoke chain

Commit real-digest Phase 6 smoke data under `crates/api/tests/data/phase6/`: one part type with two package variants as needed, footprints covering SMD/PTH/NPTH and a slot, project setup/routing/region operations, and fab metadata operations. The final board must be clean under both Phase 5 and independent parsed-output checks, include Top and Bottom non-DNP placements, one DNP placement, complete LCSC metadata, a region-connected net, and separate PTH/NPTH files.

```sh
set -euo pipefail

export BASE=http://127.0.0.1:18080/api/v1
export OKPCB_DB=/tmp/okpcb-phase6-smoke.sqlite3
rm -f "$OKPCB_DB" /tmp/phase6-*.csv /tmp/phase6-*.zip /tmp/phase6-*.hdr /tmp/phase6-*.json

cargo run --locked -p okpcb-api --bin okpcb-server -- \
  --bind 127.0.0.1:18080 --database "$OKPCB_DB" \
  >/tmp/okpcb-phase6-server.log 2>&1 &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT

python3 - <<'PY'
import time, urllib.request
for _ in range(100):
    try:
        urllib.request.urlopen('http://127.0.0.1:18080/health', timeout=.2)
        break
    except Exception:
        time.sleep(.05)
else:
    raise SystemExit('server did not become ready')
PY

curl -fsS -X POST "$BASE/footprints" \
  -H 'Content-Type: application/json' \
  --data-binary @crates/api/tests/data/phase6/footprint-assembly-demo-v1.json \
  >/tmp/phase6-footprint.json

curl -fsS -X POST "$BASE/part-types" \
  -H 'Content-Type: application/json' \
  --data-binary @crates/api/tests/data/phase6/part-type-assembly-demo-v1.json \
  >/tmp/phase6-part-type.json

curl -fsS -X POST "$BASE/projects" \
  -H 'Content-Type: application/json' \
  --data-binary '{"name":"phase6-smoke"}' \
  >/tmp/phase6-project.json

PROJECT_ID=$(python3 -c 'import json; print(json.load(open("/tmp/phase6-project.json"))["id"])')
export PROJECT_ID

for batch in \
  smoke-circuit-board-ops.json \
  smoke-routing-region-ops.json \
  smoke-fab-ops.json
do
  curl -fsS -X POST "$BASE/projects/$PROJECT_ID/ops" \
    -H 'Content-Type: application/json' \
    --data-binary "@crates/api/tests/data/phase6/$batch" \
    >"/tmp/phase6-$batch.response.json"
done

curl -fsS "$BASE/projects/$PROJECT_ID/checks" >/tmp/phase6-checks.json
python3 - <<'PY'
import json
j = json.load(open('/tmp/phase6-checks.json'))
assert j['fab']['status'] == 'pass', j['fab']
assert j['fab']['errors'] == [] and j['fab']['warnings'] == []
assert j['fab']['missing_lcsc'] == []
assert j['fab']['dnp_parts'] == ['R3']
assert j['drc']['status'] == 'pass'
assert j['route']['status'] == 'complete'
PY

curl -fsS -D /tmp/phase6-bom.hdr \
  "$BASE/projects/$PROJECT_ID/export/bom.csv" -o /tmp/phase6-bom.csv
curl -fsS -D /tmp/phase6-cpl.hdr \
  "$BASE/projects/$PROJECT_ID/export/cpl.csv" -o /tmp/phase6-cpl.csv
curl -fsS -D /tmp/phase6-gerber.hdr \
  "$BASE/projects/$PROJECT_ID/export/gerber.zip" -o /tmp/phase6-gerber.zip

python3 - <<'PY'
import csv, io, os, zipfile
pid = os.environ['PROJECT_ID']
for path, media in [
    ('/tmp/phase6-bom.hdr', 'content-type: text/csv'),
    ('/tmp/phase6-cpl.hdr', 'content-type: text/csv'),
    ('/tmp/phase6-gerber.hdr', 'content-type: application/zip'),
]:
    assert media in open(path, encoding='iso-8859-1').read().lower()

bom_raw = open('/tmp/phase6-bom.csv', 'rb').read()
cpl_raw = open('/tmp/phase6-cpl.csv', 'rb').read()
assert bom_raw.startswith(b'\xef\xbb\xbf') and b'\r\n' in bom_raw
assert cpl_raw.startswith(b'\xef\xbb\xbf') and b'\r\n' in cpl_raw
bom = list(csv.DictReader(io.StringIO(bom_raw[3:].decode('utf-8'), newline='')))
cpl = list(csv.DictReader(io.StringIO(cpl_raw[3:].decode('utf-8'), newline='')))
assert list(bom[0]) == ['Designator','Footprint','Quantity','Value','LCSC Part #']
assert list(cpl[0]) == ['Designator','Mid X','Mid Y','Rotation','Layer','Value','Package']
assert 'R3' not in {r for row in bom for r in row['Designator'].split(', ')}
assert 'R3' not in {row['Designator'] for row in cpl}
assert {'Top','Bottom'} <= {row['Layer'] for row in cpl}

with zipfile.ZipFile('/tmp/phase6-gerber.zip') as z:
    names = z.namelist()
    assert len(names) == len(set(names))
    assert any(n.endswith('-F_Cu.gtl') for n in names)
    assert any(n.endswith('-B_Cu.gbl') for n in names)
    assert any(n.endswith('-Edge_Cuts.gko') for n in names)
    assert any(n.endswith('-PTH.drl') for n in names)
    assert any(n.endswith('-NPTH.drl') for n in names)
    for i in z.infolist():
        assert i.date_time == (1980,1,1,0,0,0)
        assert '/' not in i.filename and '\\' not in i.filename
PY

# Same revision: byte-identical on repeated requests.
curl -fsS "$BASE/projects/$PROJECT_ID/export/bom.csv" -o /tmp/phase6-bom-2.csv
curl -fsS "$BASE/projects/$PROJECT_ID/export/cpl.csv" -o /tmp/phase6-cpl-2.csv
curl -fsS "$BASE/projects/$PROJECT_ID/export/gerber.zip" -o /tmp/phase6-gerber-2.zip
cmp /tmp/phase6-bom.csv /tmp/phase6-bom-2.csv
cmp /tmp/phase6-cpl.csv /tmp/phase6-cpl-2.csv
cmp /tmp/phase6-gerber.zip /tmp/phase6-gerber-2.zip

# Restart against the same SQLite file and prove replay determinism.
kill "$SERVER_PID"
wait "$SERVER_PID" || true
cargo run --locked -p okpcb-api --bin okpcb-server -- \
  --bind 127.0.0.1:18080 --database "$OKPCB_DB" \
  >/tmp/okpcb-phase6-server-restart.log 2>&1 &
SERVER_PID=$!
sleep 1
curl -fsS "$BASE/projects/$PROJECT_ID/export/bom.csv" -o /tmp/phase6-bom-restart.csv
curl -fsS "$BASE/projects/$PROJECT_ID/export/cpl.csv" -o /tmp/phase6-cpl-restart.csv
curl -fsS "$BASE/projects/$PROJECT_ID/export/gerber.zip" -o /tmp/phase6-gerber-restart.zip
cmp /tmp/phase6-bom.csv /tmp/phase6-bom-restart.csv
cmp /tmp/phase6-cpl.csv /tmp/phase6-cpl-restart.csv
cmp /tmp/phase6-gerber.zip /tmp/phase6-gerber-restart.zip
```

The committed smoke operation files must contain their exact expected revisions/op IDs; no script rewrites JSON or calculates asset digests at runtime.

---

## 21. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Vendor bottom rotation conventions/viewers disagree | Freeze the algebraic profile and inverse vectors; use per-part explicit offset; manual upload is sanity evidence only |
| Y/origin mismatch registers CPL but not CAM | One derived datum object feeds all exporters; checker cross-registers every member and inverts CPL |
| Gerber clear holes erase unrelated copper | Normalize region material/containment, emit region pass first, then independent traces/pads/vias; test nested and crossing cases |
| Aperture transform order mirrors asymmetric pads incorrectly | Pin asymmetric front/back polygon fixtures and independently parse LM-before-LR semantics |
| Mask file-polarity confusion | Exact X2 table and fixtures assert negative file polarity with dark opening objects |
| Gerber low precision destabilizes arcs/contours | Metric 4.6, source-um exact conversion, range rejection, robust contour/arc fixtures |
| Excellon zero suppression causes shifted drills | Emit explicit decimal metric coordinates plus format comment; strict parser rejects ambiguity |
| Slots are interpreted as hole clouds or wrong length | G85 only; total-length-to-centreline formula pinned; capsule parse-back compares width/length/orientation |
| PTH/NPTH intent is lost | Separate mandatory files and inventories; NPTH non-bridge sentinel |
| Hash iteration/ZIP metadata destroys reproducibility | Explicit sort keys, stored ZIP, epoch timestamp, fixed modes/comments, repeated/restart byte tests |
| Polygon/macro parser becomes an attack surface | Bounded lexer/state machine/rational evaluator, strict dialect, ZIP/file/vertex/command limits, fuzz corpus |
| Checker repeats the same OKPCB bug | Hard crate dependency ban, independently written transforms/geometry/connectivity, byte mutations and external hand vectors |
| Shared third-party polygon defect affects both paths | Keep separate adapters, analytic primitive fixtures, brute-force checker oracle, mutation tests, ambiguity failure |
| Region minimum-width test is numerically fragile | Nanometre predicates with conservative inner/outer bounds; fail ambiguous boundaries rather than pass |
| X2 net labels conceal bad copper | Labels are checked metadata only; union comes from plotted material and plated drills |
| One-to-many mapping is collapsed | Expected inventory keys physical pad occurrences; duplicate `.P` is allowed but every geometry is required |
| DNP accidentally changes bare-board/stencil geometry | DNP affects BOM/CPL only; Gerber mask/paste/copper still follows authored footprint; fixture pins this |
| Extra CPL value/package columns confuse a vendor importer | Keep the standard five columns first, pin JLC smoke/manual upload, and make any future reduced-column profile a new explicit profile version |
| Text output varies by host | Embed/version one vector font; reject unsupported glyphs; no system fonts |
| Export observes mixed project revisions | Repository snapshot/assets captured in one read transaction and detached before CPU work |
| Full parse-back makes GET expensive | Bounded artifacts, blocking pool, deterministic cache may be added later keyed by revision/profile/tool version without persisting truth |
| Frozen schemas cannot expose detailed report/allow-list | Keep report private and v1 allow-list empty; require a separately reviewed contract version for public expansion |
| A manual fab preview looks different | Automated semantic report remains authority; record viewer checks as non-blocking release evidence and investigate, never special-case pixels |

---

## 22. Definition of done for reviewer sign-off

The reviewer signs only after inspecting: profile vectors, one file of each layer/function/polarity, aperture and tool tables, round/slot registration, region-hole compositing, dependency graph, malformed corpus, one open and one short caught only after parse-back, all rule witnesses, BOM/CPL inverse checks, ZIP metadata, repeat/restart hashes, and the complete mutation-kill report. Any skipped primitive, parser recovery, hidden float/tolerance, unchecked warning, or reuse of exporter/kernel connectivity keeps Phase 6 incomplete.

