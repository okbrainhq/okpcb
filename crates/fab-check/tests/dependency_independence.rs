//! Dependency independence: the checker's production source must never import
//! `okpcb-fab` or `okpcb-core`.

use std::path::Path;

fn src_files() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(d).expect("read src") {
            let entry = entry.expect("entry");
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(std::fs::read_to_string(&path).expect("read file"));
            }
        }
    }
    out
}

#[test]
fn checker_source_never_imports_fab_or_core() {
    for (i, src) in src_files().iter().enumerate() {
        assert!(!src.contains("okpcb_fab::"), "file {i} imports okpcb_fab");
        assert!(!src.contains("okpcb_core::"), "file {i} imports okpcb_core");
    }
}
