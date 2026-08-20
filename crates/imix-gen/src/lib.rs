//! OKPCB Phase 7 dev-time generator library.
//!
//! Deterministically authors the independent IMIX de novo design using only
//! `okpcb-core`/`okpcb-contracts`, and shares the building blocks between the
//! fixture-emitting setup binary and the human-routing finalize binary.
//!
//! Routing is intentionally absent: it is a human-owned task (see
//! `docs/phase7-wp4-status.md`). This crate builds only the non-routing design —
//! assets, circuit, placement — plus the inner-plane closure logic that is
//! applied after a human has routed the board.
//!
//! This crate reads NO golden/KiCad geometry and is never invoked by the replay
//! harness or the product kernel.

pub mod assets;
pub mod circuit;
pub mod design;
pub mod placement;
pub mod planes;
