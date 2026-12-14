//! Development-only inventory of the published `OpenAPI` contract.
use ring::digest::{SHA256, digest};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const INDEX: &str = "https://assets.carbonaltdelete.eu/api-changelog.html";
const PREFIX: &str = "https://assets.carbonaltdelete.eu/openapi/openapi-v";
const METHODS: [&str; 9] = [
    "get", "put", "post", "delete", "patch", "head", "options", "trace", "query",
];

#[derive(Deserialize)]
struct Baseline {
    version: String,
    url: String,
    sha256: String,
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn hash(data: &[u8]) -> String {
    use std::fmt::Write as _;
    digest(&SHA256, data)
        .as_ref()
        .iter()
        .fold(String::new(), |mut out, b| {
            write!(out, "{b:02x}").expect("writing to String cannot fail");
            out
        })
}
async fn fetch(url: &str) -> Result<Vec<u8>> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("cad-client-openapi-sync/0.1")
        .build()?
        .get(url)
        .send()
        .await?
        .error_for_status()?;
    Ok(response.bytes().await?.to_vec())
}
fn latest(index: &str) -> Result<(String, String)> {
    let mut versions = Vec::new();
    for link in index
        .split("href=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
    {
        let Some(v) = link
            .strip_prefix(PREFIX)
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        let parts: Vec<_> = v.split('.').collect();
        if parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        if let (Ok(a), Ok(b), Ok(c)) = (
            parts[0].parse::<u64>(),
            parts[1].parse::<u64>(),
            parts[2].parse::<u64>(),
        ) {
            versions.push(((a, b, c), format!("v{v}"), link.to_owned()));
        }
    }
    let (_, version, url) = versions
        .into_iter()
        .max()
        .ok_or("no versioned OpenAPI links found in changelog index")?;
    Ok((version, url))
}
fn parse(data: &[u8], version: &str) -> Result<Value> {
    let doc: Value = serde_json::from_slice(data)?;
    if !doc["openapi"].as_str().is_some_and(|s| s.starts_with("3.")) || !doc["paths"].is_object() {
        return Err("expected an OpenAPI 3 document with paths".into());
    }
    if doc["info"]["version"] != version {
        return Err("document version does not match the selected release".into());
    }
    Ok(doc)
}
#[derive(PartialEq)]
struct Operation {
    eligible: bool,
    value: Value,
    context: Value,
}
fn operations(doc: &Value) -> Result<BTreeMap<String, Operation>> {
    let mut result = BTreeMap::new();
    for (path, item) in doc["paths"].as_object().ok_or("missing paths")? {
        let item = item.as_object().ok_or("invalid path item")?;
        // Silently ignoring a referenced Path Item would hide its operations.
        if item.contains_key("$ref") {
            return Err(
                format!("path item reference at {path} is unsupported; review manually").into(),
            );
        }
        let normalized = format!(
            "/api/{}",
            path.strip_prefix("/api/")
                .unwrap_or(path)
                .trim_start_matches('/')
        );
        for (method, op) in item {
            if !METHODS.contains(&method.to_ascii_lowercase().as_str()) {
                continue;
            }
            if !op.is_object() {
                return Err("invalid operation".into());
            }
            let key = format!("{} {normalized}", method.to_ascii_uppercase());
            let security = op.get("security").or_else(|| doc.get("security"));
            let eligible = op["deprecated"] != true
                && security.and_then(Value::as_array).is_some_and(|s| {
                    s.iter().any(|r| {
                        r.as_object()
                            .is_some_and(|r| r.len() == 1 && r.contains_key("ApiKey"))
                    })
                });
            if result
                .insert(
                    key.clone(),
                    Operation {
                        eligible,
                        value: op.clone(),
                        context: json!({
                            "openapi": doc.get("openapi"),
                            "jsonSchemaDialect": doc.get("jsonSchemaDialect"),
                            "pathParameters": item.get("parameters"),
                            "pathServers": item.get("servers"),
                            "servers": doc.get("servers"),
                            "effectiveSecurity": security,
                            // Include all schemes conservatively: a change may affect
                            // authentication even when the operation text is unchanged.
                            "securitySchemes": doc.pointer("/components/securitySchemes"),
                        }),
                    },
                )
                .is_some()
            {
                return Err(format!("duplicate normalized operation: {key}").into());
            }
        }
    }
    Ok(result)
}
// Follow local references transitively, keeping each target once to handle cycles.
fn collect_refs(doc: &Value, value: &Value, refs: &mut BTreeMap<String, Value>) -> Result<()> {
    match value {
        Value::Object(object) => {
            if let Some(reference) = object.get("$ref") {
                let reference = reference.as_str().ok_or("invalid $ref")?;
                let pointer = reference
                    .strip_prefix('#')
                    .filter(|p| p.starts_with('/'))
                    .ok_or("external or unsupported $ref; review manually")?;
                if !refs.contains_key(reference) {
                    let target = doc
                        .pointer(pointer)
                        .ok_or_else(|| format!("unresolved reference: {reference}"))?;
                    refs.insert(reference.to_owned(), target.clone());
                    collect_refs(doc, target, refs)?;
                }
            }
            for child in object.values() {
                collect_refs(doc, child, refs)?;
            }
        }
        Value::Array(values) => {
            for child in values {
                collect_refs(doc, child, refs)?;
            }
        }
        _ => (),
    }
    Ok(())
}

// Object key order is immaterial; preserve array order because it may carry meaning.
fn canonical(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort_unstable();
            Value::Object(
                keys.into_iter()
                    .map(|key| (key.clone(), canonical(&map[key])))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(canonical).collect()),
        other => other.clone(),
    }
}

fn fingerprint(doc: &Value, operation: &Operation) -> Result<String> {
    let mut refs = BTreeMap::new();
    collect_refs(doc, &operation.value, &mut refs)?;
    collect_refs(doc, &operation.context, &mut refs)?;
    let input =
        json!({"operation": operation.value, "context": operation.context, "references": refs});
    Ok(hash(&serde_json::to_vec(&canonical(&input))?))
}

fn sync_state(doc: &Value, op: &Operation, entry: &Value) -> Result<&'static str> {
    let Some(stored) = entry["contractSha256"].as_str() else {
        return Ok("UNPINNED");
    };
    if entry["syncedVersion"].as_str().is_none_or(str::is_empty) {
        return Ok("UNPINNED");
    }
    if !op.eligible {
        return Ok("INELIGIBLE");
    }
    // The reviewed version may be older than the baseline while the relevant
    // operation and its dependencies remain unchanged.
    Ok(if fingerprint(doc, op)? == stored {
        "CURRENT"
    } else {
        "DRIFT"
    })
}

fn sync_report(doc: &Value, manifest: &Value) -> Result<()> {
    let ops = operations(doc)?;
    let entries = manifest["operations"]
        .as_object()
        .ok_or("invalid coverage manifest")?;
    for (key, entry) in entries {
        if entry["status"] != "supported" {
            continue;
        }
        let state = match ops.get(key) {
            Some(op) => sync_state(doc, op, entry)?,
            None => "REMOVED",
        };
        let version = entry["syncedVersion"].as_str().unwrap_or("unknown");
        println!(
            "{state:10} {key} (synced {version}; CLI: {})",
            entry["cli"].as_str().unwrap_or("unknown")
        );
    }
    Ok(())
}
async fn baseline(meta: &Baseline) -> Result<Value> {
    let path = root().join("openapi/openapi_current.json");
    let data = if path.exists() {
        fs::read(path)?
    } else {
        fetch(&meta.url).await?
    };
    if hash(&data) != meta.sha256 {
        return Err("baseline checksum mismatch; remove the cached snapshot or investigate the published artifact".into());
    }
    parse(&data, &meta.version)
}
fn report(doc: &Value, manifest: &Value) -> Result<()> {
    let ops = operations(doc)?;
    let entries = manifest["operations"]
        .as_object()
        .ok_or("invalid coverage manifest")?;
    for (key, entry) in entries {
        if !ops.contains_key(key) {
            return Err(format!("unknown manifest operation: {key}").into());
        }
        let nonempty = |name| entry[name].as_str().is_some_and(|s| !s.is_empty());
        match entry["status"].as_str() {
            Some("supported") if nonempty("sdk") && nonempty("cli") => (),
            Some("review" | "planned") => (),
            Some("blocked") if nonempty("note") => (),
            _ => return Err(format!("invalid manifest entry: {key}").into()),
        }
    }
    let eligible = ops.values().filter(|o| o.eligible).count();
    let supported = ops
        .iter()
        .filter(|(k, o)| o.eligible && entries.get(*k).is_some_and(|e| e["status"] == "supported"))
        .count();
    println!(
        "Contract: {}\nEligible API-key operations: {eligible}\nSupported (manifest): {supported}",
        doc["info"]["version"].as_str().unwrap_or("unknown")
    );
    for (key, op) in &ops {
        let status = entries
            .get(key)
            .and_then(|e| e["status"].as_str())
            .unwrap_or("unmapped");
        if op.eligible {
            println!("{status:10} {key}");
        } else if status == "supported" || status == "review" {
            println!("REVIEW {status} operation not eligible: {key}");
        }
    }
    println!("\nSupported-operation synchronization:");
    sync_report(doc, manifest)?;
    Ok(())
}
fn compare(old: &Value, new: &Value) -> Result<()> {
    let before = operations(old)?;
    let after = operations(new)?;
    for key in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
        match (before.get(key), after.get(key)) {
            (None, Some(_)) => println!("ADDED {key}"),
            (Some(_), None) => println!("REMOVED {key}"),
            (Some(a), Some(b)) if a != b => println!("CHANGED {key}"),
            _ => (),
        }
    }
    let empty = json!({});
    let a = old
        .get("components")
        .unwrap_or(&empty)
        .as_object()
        .ok_or("invalid components")?;
    let b = new
        .get("components")
        .unwrap_or(&empty)
        .as_object()
        .ok_or("invalid components")?;
    for section in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
        let left = a
            .get(section)
            .unwrap_or(&empty)
            .as_object()
            .ok_or("invalid component section")?;
        let right = b
            .get(section)
            .unwrap_or(&empty)
            .as_object()
            .ok_or("invalid component section")?;
        for name in left.keys().chain(right.keys()).collect::<BTreeSet<_>>() {
            if left.get(name) != right.get(name) {
                println!("CHANGED component {section}/{name}");
            }
        }
    }
    Ok(())
}
#[tokio::main]
async fn main() -> Result<()> {
    let command = std::env::args()
        .nth(1)
        .ok_or("usage: openapi-sync <fetch|report|check-latest|fingerprint>")?;
    let meta: Baseline = serde_json::from_slice(&fs::read(root().join("openapi/baseline.json"))?)?;
    match command.as_str() {
        "fetch" => {
            let data = fetch(&meta.url).await?;
            if hash(&data) != meta.sha256 {
                return Err("downloaded baseline checksum mismatch".into());
            }
            parse(&data, &meta.version)?;
            fs::write(root().join("openapi/openapi_current.json"), data)?;
            println!("Fetched {} to openapi/openapi_current.json", meta.version);
        }
        "report" => {
            let doc = baseline(&meta).await?;
            let manifest =
                serde_json::from_slice(&fs::read(root().join("openapi/coverage.json"))?)?;
            report(&doc, &manifest)?;
        }
        "check-latest" => {
            let old = baseline(&meta).await?;
            let (version, url) = latest(&String::from_utf8(fetch(INDEX).await?)?)?;
            let data = fetch(&url).await?;
            let new = parse(&data, &version)?;
            println!(
                "Baseline {} → latest {version} ({url})\nSHA-256: {}",
                meta.version,
                hash(&data)
            );
            compare(&old, &new)?;
            let manifest =
                serde_json::from_slice(&fs::read(root().join("openapi/coverage.json"))?)?;
            println!("\nSupported-operation synchronization against latest:");
            sync_report(&new, &manifest)?;
        }
        "fingerprint" => {
            let key = std::env::args()
                .nth(2)
                .ok_or("usage: openapi-sync fingerprint 'METHOD /api/path'")?;
            let doc = baseline(&meta).await?;
            let ops = operations(&doc)?;
            let op = ops.get(&key).ok_or("operation not found in baseline")?;
            println!("{} {}", meta.version, fingerprint(&doc, op)?);
        }
        _ => return Err("usage: openapi-sync <fetch|report|check-latest|fingerprint>".into()),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_latest_trusted_version() {
        let html = r#"<a href="https://assets.carbonaltdelete.eu/openapi/openapi-v2026.09.9.json"><a href="https://assets.carbonaltdelete.eu/openapi/openapi-v2026.10.1.json"><a href="https://evil.example/openapi/openapi-v9999.1.1.json">"#;
        assert_eq!(latest(html).unwrap().0, "v2026.10.1");
        assert!(latest("<a href=\"https://evil.example/\">").is_err());
    }
    #[test]
    fn security_and_deprecation() {
        let doc = json!({"security": [{"ApiKey": []}], "paths": {"/things": {"get": {}, "post": {"security": []}, "put": {"security": [{"ApiKey": [], "Other": []}]}, "delete": {"security": [{"Other": []}, {"ApiKey": []}]}, "patch": {"deprecated": true}}}});
        let ops = operations(&doc).unwrap();
        assert!(ops["GET /api/things"].eligible);
        assert!(!ops["POST /api/things"].eligible);
        assert!(!ops["PUT /api/things"].eligible);
        assert!(ops["DELETE /api/things"].eligible);
        assert!(!ops["PATCH /api/things"].eligible);
    }
    #[test]
    fn recognizes_published_query_method() {
        let doc = json!({"paths": {"/benchmarks/v2/benchmark-results": {
            "query": {"security": [{"ApiKey": []}]}
        }}});
        assert!(operations(&doc).unwrap()["QUERY /api/benchmarks/v2/benchmark-results"].eligible);
    }
    #[test]
    fn fingerprint_detects_transitive_schema_and_path_parameter_changes() {
        let doc = json!({
            "paths": {"/items": {"parameters": [{"name":"filter", "in":"query"}],
                "get": {"security":[{"ApiKey":[]}], "responses": {"200": {"schema": {"$ref":"#/components/schemas/A"}}}}}},
            "components": {"schemas": {"A": {"properties": {"nested": {"$ref":"#/components/schemas/B"}}},
                "B": {"type":"string", "allOf": [{"$ref":"#/components/schemas/A"}]}}}
        });
        let key = "GET /api/items";
        let original = fingerprint(&doc, &operations(&doc).unwrap()[key]).unwrap();
        let entry = json!({"syncedVersion":"v1", "contractSha256":original});
        assert_eq!(
            sync_state(&doc, &operations(&doc).unwrap()[key], &entry).unwrap(),
            "CURRENT"
        );
        let mut changed = doc.clone();
        changed["components"]["schemas"]["B"]["type"] = json!("integer");
        assert_eq!(
            sync_state(&changed, &operations(&changed).unwrap()[key], &entry).unwrap(),
            "DRIFT"
        );
        let mut changed = doc.clone();
        changed["jsonSchemaDialect"] = json!("https://example.test/other-dialect");
        assert_eq!(
            sync_state(&changed, &operations(&changed).unwrap()[key], &entry).unwrap(),
            "DRIFT"
        );
        let mut changed = doc.clone();
        changed["openapi"] = json!("3.2.0");
        assert_eq!(
            sync_state(&changed, &operations(&changed).unwrap()[key], &entry).unwrap(),
            "DRIFT"
        );
        let mut changed = doc.clone();
        changed["paths"]["/items"]["parameters"][0]["required"] = json!(true);
        assert_eq!(
            sync_state(&changed, &operations(&changed).unwrap()[key], &entry).unwrap(),
            "DRIFT"
        );
        assert_eq!(
            sync_state(&doc, &operations(&doc).unwrap()[key], &json!({})).unwrap(),
            "UNPINNED"
        );
    }

    #[test]
    fn unresolved_and_external_references_are_not_silently_ignored() {
        let doc = json!({"paths":{"/items":{"get":{"security":[{"ApiKey":[]}],"response":{"$ref":"https://example.test/schema"}}}}});
        assert!(fingerprint(&doc, &operations(&doc).unwrap()["GET /api/items"]).is_err());
        let mut doc = doc;
        doc["paths"]["/items"]["get"]["response"]["$ref"] = json!("#/missing");
        assert!(fingerprint(&doc, &operations(&doc).unwrap()["GET /api/items"]).is_err());
    }

    #[test]
    fn path_item_references_are_not_silently_skipped() {
        let doc = json!({"paths": {"/a": {"$ref": "#/paths/~1b"}, "/b": {"get": {}}}});
        let Err(error) = operations(&doc) else {
            panic!("a path item reference must not hide an operation");
        };
        assert!(error.to_string().contains("path item reference at /a"));
    }

    #[test]
    fn duplicate_paths_rejected() {
        assert!(operations(&json!({"paths": {"/a": {"get": {}}, "/api/a": {"get": {}}}})).is_err());
    }
}
