//! Intentional ERC mis-implementations used by the mutation sentinels.

use okpcb_contracts::wire::{CheckSection, Diagnostic};

/// Remove every diagnostic carrying `code`, recomputing status.
fn without_code(erc: &CheckSection, code: &str) -> CheckSection {
    let errors: Vec<Diagnostic> = erc
        .errors
        .iter()
        .filter(|d| d.code != code)
        .cloned()
        .collect();
    CheckSection {
        status: if errors.is_empty() { "pass" } else { "fail" }.to_string(),
        errors,
        warnings: Vec::new(),
    }
}

/// Mutant: skip unnetted pins entirely (no `ERC_PIN_UNDECLARED_OPEN`).
pub fn skip_unnetted_pins(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_PIN_UNDECLARED_OPEN")
}

/// Mutant: treat a one-pin net as connected (no `ERC_NET_SINGLE_PIN`).
pub fn treat_single_pin_as_connected(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_NET_SINGLE_PIN")
}

/// Mutant: do not classify `output` as a strong driver.
pub fn output_not_strong(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_OUTPUT_OUTPUT_CONFLICT")
}

/// Mutant: ignore duplicate references.
pub fn ignore_duplicate_references(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_DUPLICATE_REFERENCE")
}

/// Mutant: assume pin number equals pad number (no unresolved mapping).
pub fn pin_number_equals_pad_number(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_PIN_PAD_UNRESOLVED")
}

/// Mutant: treat `power_in` as an ordinary input.
pub fn power_in_as_input(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_POWER_INPUT_UNDRIVEN")
}

/// Mutant: permit multiple `power_out` pins.
pub fn permit_multiple_power_out(erc: &CheckSection) -> CheckSection {
    without_code(erc, "ERC_POWER_OUTPUT_CONFLICT")
}

/// Mutant: ignore the no-connect set (every no-connected pin becomes an
/// undeclared open). This injects a synthetic open diagnostic so the output
/// differs from a clean pass.
pub fn ignore_no_connect_set(erc: &CheckSection) -> CheckSection {
    let mut errors = erc.errors.clone();
    errors.push(Diagnostic {
        id: "diag_mutant_open".to_string(),
        code: "ERC_PIN_UNDECLARED_OPEN".to_string(),
        objects: vec!["mutant:pin:b64_MQ".to_string()],
        location: None,
        measurements: Vec::new(),
        message: "mutant: ignored no-connect".to_string(),
    });
    errors.sort_by(|a, b| a.id.cmp(&b.id));
    CheckSection {
        status: "fail".to_string(),
        errors,
        warnings: Vec::new(),
    }
}
