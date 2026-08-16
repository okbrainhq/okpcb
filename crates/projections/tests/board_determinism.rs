//! Board SVG determinism tests (plan §9.8).

use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_projections::board::render_board_svg;

#[test]
fn empty_board_rendering_is_deterministic() {
    let snap = empty_project::new("proj_empty", "Empty");
    let catalog = AssetCatalog::new();
    let a = render_board_svg(&snap, &catalog).expect("render");
    let b = render_board_svg(&snap, &catalog).expect("render");
    assert_eq!(a, b);
}

#[test]
fn empty_board_svg_is_stable_string() {
    let snap = empty_project::new("proj_empty", "Empty");
    let catalog = AssetCatalog::new();
    let bytes = render_board_svg(&snap, &catalog).expect("render");
    let text = std::str::from_utf8(&bytes).expect("utf8");
    // LF only (no CRLF).
    assert!(!text.contains('\r'));
    // Exactly one trailing newline.
    assert!(text.ends_with('\n'));
    assert!(!text.ends_with("\n\n"));
    // Root attributes in fixed order.
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
    assert!(text.contains("role=\"img\""));
    assert!(text.contains("aria-labelledby=\"board-title board-desc\""));
}
