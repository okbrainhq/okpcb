//! OpenAPI 3.1.0 document: parses, declares 3.1.0, and has no unresolved refs.

use std::path::{Path, PathBuf};

use okpcb_contracts::catalog::Catalog;
use serde_json::Value;

fn openapi_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/v1/openapi.yaml")
}

fn load_openapi() -> Value {
    let text = std::fs::read_to_string(openapi_path()).expect("read openapi.yaml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&text).expect("parse YAML");
    serde_json::to_value(yaml).expect("convert YAML to JSON")
}

fn collect_refs(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if k == "$ref"
                    && let Some(s) = v.as_str()
                {
                    out.push(s.to_string());
                }
                collect_refs(v, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_refs(item, out);
            }
        }
        _ => {}
    }
}

#[test]
fn openapi_declares_3_1_0() {
    let doc = load_openapi();
    assert_eq!(doc.get("openapi").and_then(Value::as_str), Some("3.1.0"));
}

#[test]
fn openapi_has_no_unresolved_references() {
    let doc = load_openapi();
    let catalog = Catalog::load().expect("catalog");

    let mut refs = Vec::new();
    collect_refs(&doc, &mut refs);
    assert!(!refs.is_empty(), "openapi.yaml must contain external $refs");

    for r in refs {
        let (base, fragment) = match r.split_once('#') {
            Some((b, f)) => (b, Some(f)),
            None => (r.as_str(), None),
        };
        let schema = catalog
            .schema(base)
            .unwrap_or_else(|| panic!("openapi $ref base not in catalog: {base}"));

        if let Some(fragment) = fragment {
            // Expect a `#/$defs/<Name>` JSON-Pointer fragment.
            let def = fragment
                .strip_prefix("/$defs/")
                .unwrap_or_else(|| panic!("unexpected $ref fragment: {fragment}"));
            assert!(
                schema.get("$defs").and_then(|d| d.get(def)).is_some(),
                "openapi $ref `{r}` points to a missing $def"
            );
        }
    }
}
