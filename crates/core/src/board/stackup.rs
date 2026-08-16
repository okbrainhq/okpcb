//! Board stackup validation.

use okpcb_contracts::wire::Stackup;

use crate::circuit::operations::OpFailure;
use crate::layer::is_valid_stackup;

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

/// Validate a non-empty stackup sequence and thickness.
pub fn validate_stackup(stackup: &Stackup) -> Result<(), OpFailure> {
    if stackup.layers.is_empty() {
        return Err(fail("/stackup/layers", "stackup must not be empty"));
    }
    let names: Vec<String> = stackup.layer_names();
    if !is_valid_stackup(&names) {
        return Err(fail(
            "/stackup/layers",
            "stackup must be F.Cu,B.Cu | F.Cu,In1.Cu,B.Cu | F.Cu,In1.Cu,In2.Cu,B.Cu",
        ));
    }
    // No duplicate or gapped layers (is_valid_stackup already guarantees this).
    let total_copper: i64 = stackup.layers.iter().map(|l| l.thickness_um).sum();
    if stackup.board_thickness_um < total_copper {
        return Err(fail(
            "/stackup/board_thickness_um",
            "board thickness must be at least the total copper thickness",
        ));
    }
    Ok(())
}
