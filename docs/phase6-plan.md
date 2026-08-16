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

The exact workspace crate names should follow the existing root workspace naming convention discovered during implementation; the logical additions and ownership boundaries are:

```text
crates/
  okpcb-fab/
    Cargo.toml
    src/
      lib.rs
      error.rs
      profile.rs                 # frozen profile types and jlcpcb constants
      snapshot.rs                # canonical immutable export input projection
      decimal.rs                 # integer-to-fixed-decimal formatting/rounding
      manifest.rs                # deterministic artifact names, hashes, ZIP manifest
      csv/
        mod.rs
        writer.rs                # RFC-4180-style deterministic UTF-8 CSV writer
        bom.rs                    # BOM row projection/grouping/emission
        cpl.rs                    # placement/CPL projection/emission
      gerber/
        mod.rs
        aperture.rs              # canonical aperture descriptors and D-code allocation
        emit.rs                  # RS-274X/X2 serialization only
        layers.rs                # logical-board-layer to X2/file mapping
        path.rs                  # trace/arc/flash/region lowering
      excellon/
        mod.rs
        tool.rs                  # canonical drill/slot tool table
        emit.rs                  # PTH/NPTH Excellon serialization
      archive.rs                 # reproducible manufacturing ZIP assembly
  okpcb-fab-check/
    Cargo.toml
    src/
      lib.rs
      error.rs
      source.rs                  # bounded input/member reader and filename dispatch
      gerber/
        mod.rs
        lexer.rs                 # independent RS-274X tokenization
        parser.rs                # modal-state parser and strict supported-subset checks
        normalize.rs             # flashes/strokes/arcs/regions -> checker geometry
      excellon/
        mod.rs
        lexer.rs
        parser.rs                # independent tools, hits, routes/slots parser
        normalize.rs
      csv/
        mod.rs
        bom.rs                    # independent headers/types/group semantics parser
        cpl.rs                    # independent placement parser
      model.rs                   # normalized CAM primitives/layers/drills/components
      geometry.rs                # checker-owned conservative integer geometry
      connectivity.rs            # checker-owned conductive-component reconstruction
      rules.rs                   # §7.3 manufacturing assertions
      report.rs                  # stable diagnostic IDs and checks-envelope projection
  okpcb-api/
    src/
      routes/
        fab.rs                    # export/check endpoints, if routes are not colocated
      services/
        fab.rs                    # snapshot transaction and artifact/check orchestration
  okpcb-cli/
    src/
      commands/
        fab.rs                    # optional thin CLI used by fixtures/harness
schemas/
  fixtures/
    fab/                          # valid/invalid frozen-contract envelopes
fixtures/
  fab/
    primitives/                  # one round-trip board per supported CAM primitive
    bom-cpl/                     # grouping, DNP, transforms, offsets, ordering
    malformed/                   # bounded strict-parser rejection corpus
    mutations/                   # one semantic defect per sentinel
    golden/                      # reviewed CSV/CAM text and ZIP manifests
scripts/
  phase6-conformance.sh           # exact reproducible local/API acceptance chain
docs/
  phase6-plan.md
```

Prefer two crates rather than a shared `cam` crate: `okpcb-fab` may depend on board/read-model/domain crates, while `okpcb-fab-check` may depend only on frozen contract types plus low-level utility crates. Cargo feature topology and dependency-deny tests will enforce the independence boundary.

