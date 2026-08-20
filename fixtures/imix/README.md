# IMIX non-routing setup fixture

This directory is the frozen **non-routing** Phase 7 deliverable for the IMIX de
novo rebuild. It is generated deterministically by `cargo run -p okpcb-imix-gen`
and must be byte-identical across runs.

## Provenance boundary

- Every value here is authored **independently** from the reference board. The
  only reference-derived geometry is the eight §6.2 mechanical anchors
  (`part_output1`, `part_v_supply1`, `part_input1`, `part_gnd1`, `part_rv1`..`rv4`),
  recorded in `intent.json#/interface_anchors`.
- No `.kicad_*` file is parsed or imported, and no KiCad/golden geometry is
  transformed into operations (`docs/phase7-plan.md` §2).

## Net-count interpretation (`docs/phase7-plan.md` §1.1)

The reference has 33 non-empty net records; one is KiCad's singleton
`unconnected-(INPUT1-Pin_5-Pad5)`. The preferred, internally consistent model is
**32 `Circuit.net` objects plus one explicit no-connect** (`part_input1` pin `5`),
covering all 150 logical pins exactly once and keeping ERC clean.

## Replay

The canonical replay is `api-script.jsonl` (UTF-8 JSON Lines, data only). It is
replayed through the public HTTP API by the integration harness
`crates/api/tests/imix_setup_replay.rs`:

```text
cargo test -p okpcb-api imix_setup_replay
```

For a live server, use `scripts/replay-imix-setup.sh` (a thin curl runner with no
design logic):

```text
OKPCB_DB=/tmp/imix.sqlite OKPCB_BIND=127.0.0.1:8080 cargo run -p okpcb-api &
scripts/replay-imix-setup.sh http://127.0.0.1:8080 fixtures/imix
```

## Routing is intentionally absent

The old auto-router stalled on 4 nets (`docs/phase7-wp4-status.md`); routing is
now a **human-owned task**. This script deliberately emits **no** trace/via/
zone-intent/region operations. The resulting project is a fully placed,
ERC-clean, manufacturing-metadata-complete board with **all 32 nets unrouted**
(`route.status == "incomplete"`, airwires > 0).

After a human routes the board, run `okpcb-imix-finalize` to compute the inner
plane closure from the final copper, then export:

```text
cargo run -p okpcb-imix-gen --bin okpcb-imix-finalize -- \
    --project-id <id> --base-url http://127.0.0.1:8080
```

## Manifest convention

`manifest.json` lists the SHA-256 of every fixture member **except** itself and
`api-script.jsonl`. Those two reference each other (`api-script.jsonl`'s `meta`
line carries `manifest_sha256` = the hash of `manifest.json`), so hashing either
inside the other would be circular.

## Members

- `assets/*.v1.json` — the 7 footprints + 6 part types, exact fixture bytes.
- `requests/*.json` — the 5 reviewable operation batches.
- `api-script.jsonl` — the ordered public-HTTP replay.
- `expected-semantics.json` — normalized final-state assertions.
- `intent.json` — curated inventory, net graph, NC, anchors, tolerances.
