//! Construction of the empty (revision-0) project snapshot.
//!
//! This reproduces the frozen `spec/v1/examples/valid/project-empty.json`
//! exactly, substituting only `id`, `name`, and `revision: 0`.

use okpcb_contracts::wire::{Board, Circuit, CoordinateSystem, Fab, ProjectSnapshot};

pub fn new(project_id: &str, name: &str) -> ProjectSnapshot {
    ProjectSnapshot {
        id: project_id.to_string(),
        schema_version: 2,
        revision: 0,
        name: name.to_string(),
        coordinate_system: CoordinateSystem::default(),
        circuit: Circuit::default(),
        board: Board::default(),
        fab: Fab::default(),
    }
}
