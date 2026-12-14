//! Keep the development coverage manifest easy to review.
use std::{fs, path::Path};

#[test]
fn coverage_entries_are_sorted_by_path_and_have_consistent_fields() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let contents = fs::read_to_string(root.join("openapi/coverage.json")).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&contents).unwrap();
    let entries = manifest["operations"].as_object().unwrap();
    let mut keys = Vec::new();
    let mut fields = Vec::new();
    for line in contents.lines() {
        if line.starts_with("    \"") && !line.starts_with("      ") {
            let key = line.trim().strip_suffix(": {").unwrap();
            keys.push(serde_json::from_str::<String>(key).unwrap());
            fields.push(Vec::new());
        } else if line.starts_with("      \"") {
            let key = line.trim().split_once(':').unwrap().0;
            fields
                .last_mut()
                .unwrap()
                .push(serde_json::from_str::<String>(key).unwrap());
        }
    }
    assert_eq!(keys.len(), entries.len());
    let mut sorted = keys.clone();
    sorted.sort_by(|a, b| {
        let (am, ap) = a.split_once(' ').unwrap();
        let (bm, bp) = b.split_once(' ').unwrap();
        (ap, am).cmp(&(bp, bm))
    });
    assert_eq!(keys, sorted, "sort operations by URL, then method");
    for (key, actual) in keys.iter().zip(fields) {
        let status = entries[key]["status"].as_str().unwrap();
        let expected = match status {
            "supported" => vec!["status", "sdk", "cli", "syncedVersion", "contractSha256"],
            "review" | "blocked" => vec!["status", "note"],
            "planned" => vec!["status"],
            _ => panic!("unknown status for {key}: {status}"),
        };
        assert_eq!(
            actual, expected,
            "unexpected fields or field order for {key}"
        );
    }
}
