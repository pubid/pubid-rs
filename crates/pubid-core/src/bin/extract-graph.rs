//! The graph-dataset extractor: walk a pubid-testsuite checkout and
//! emit the embedded `data/graph.json` the chain serves from.
//!
//! Usage:
//!
//! ```text
//! cargo run -p pubid --features internal --bin extract-graph -- <testsuite-root> <output.json>
//! ```
//!
//! The walk: every `tests/<flavor>/*.yaml` corpus file of the flavors
//! this crate ports (the directories with a vendored slice), every
//! identifier subtree node carrying a `relations` key becomes one
//! entry — the holder (the node's hash) plus its edges verbatim. The
//! holder materializes through the flavor's `from_hash` (its canonical
//! human and URN become the lookup keys); a holder that does not
//! materialize is skipped and documented, a target that does not
//! materialize contributes no lookup key and is counted in the notes.
//! Entries dedup on the equality form of (holder, relations) — the
//! same consolidated chain attested by two rows (a VAP row and an
//! attached-supplement row) joins once, first occurrence wins, so the
//! attested order stays the corpus order.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use yaml_rust2::{Yaml, YamlLoader};

/// The flavors whose corpus rows feed the dataset: the ported flavors
/// whose testsuite rows attest the `relations` wire key (the
/// document-graph round freezes — every flavor attesting rows is in
/// scope now). `iso` joined the scope with its port: its amendments
/// state `amends` toward their base. `bsi` joined with its port too:
/// its consolidated bundles state `consolidates` toward their first
/// member. `csa` joined with its port: its `canadian-adopted` and
/// `csa-adopted` rows attest the wire key too.
const FLAVORS: [&str; 7] = ["cen_cenelec", "evs", "gost", "iec", "iso", "bsi", "csa"];

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(
        args.next()
            .expect("usage: extract-graph <testsuite-root> <output>"),
    );
    let output = PathBuf::from(
        args.next()
            .expect("usage: extract-graph <testsuite-root> <output>"),
    );
    let (table, report) = extract(&root);
    let rendered = serde_json::to_string_pretty(&table).expect("serialize") + "\n";
    std::fs::write(&output, rendered).expect("write output");
    println!("{report}");
}

/// The extract result: the table plus the human report (the counts
/// and the skip ledger).
fn extract(root: &Path) -> (Value, String) {
    let mut entries: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut rows_read = 0usize;
    let mut skips: Vec<String> = Vec::new();
    let mut unmaterializable_targets = 0usize;

    for flavor in FLAVORS {
        let dir = root.join("tests").join(flavor);
        let Ok(read) = std::fs::read_dir(&dir) else {
            skips.push(format!(
                "{flavor}: no tests/{flavor}/ corpus at the extraction ref"
            ));
            continue;
        };
        let mut files: Vec<PathBuf> = read
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "yaml")
                    && !path
                        .file_name()
                        .is_some_and(|name| name.to_string_lossy().starts_with('_'))
            })
            .collect();
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("read corpus file");
            let Ok(docs) = YamlLoader::load_from_str(&text) else {
                skips.push(format!("{}: unparseable YAML", file.display()));
                continue;
            };
            for doc in docs {
                let Some(rows) = doc.as_vec() else {
                    continue;
                };
                for row in rows {
                    let Some(id) = row["id"].as_str() else {
                        continue;
                    };
                    let Some(identifier) = row["identifier"].as_hash() else {
                        continue;
                    };
                    rows_read += 1;
                    let wire = yaml_to_json(&Yaml::Hash(identifier.clone()));
                    let mut stack = vec![wire.clone()];
                    while let Some(node) = stack.pop() {
                        let Some(object) = node.as_object() else {
                            continue;
                        };
                        if let Some(relations) = object.get("relations").and_then(Value::as_array) {
                            if relations.is_empty() {
                                continue;
                            }
                            for target in relations.iter().flat_map(|edge| {
                                edge.get("targets")
                                    .and_then(Value::as_array)
                                    .cloned()
                                    .unwrap_or_default()
                            }) {
                                if pubid::conformance::Identifier::from_hash(&target).is_err() {
                                    unmaterializable_targets += 1;
                                    skips.push(format!(
                                        "{id}: target renders no keys ({})",
                                        target.get("_type").and_then(Value::as_str).unwrap_or("?")
                                    ));
                                }
                            }
                            let holder_type = object
                                .get("_type")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            match pubid::conformance::Identifier::from_hash(&node) {
                                Ok(holder) => {
                                    let entry = json!({
                                        "flavor": flavor,
                                        "holder": node,
                                        "human": holder.to_human(),
                                        "urn": holder.to_urn(),
                                        "relations": relations,
                                    });
                                    let key = format!(
                                        "{}|{}",
                                        serde_json::to_string(&pubid::equality_form(
                                            &entry["holder"]
                                        ))
                                        .unwrap_or_default(),
                                        serde_json::to_string(&pubid::equality_form(
                                            &entry["relations"]
                                        ))
                                        .unwrap_or_default(),
                                    );
                                    if !seen.contains(&key) {
                                        seen.push(key);
                                        entries.push(entry);
                                    }
                                }
                                Err(err) => skips.push(format!(
                                    "{id}: holder renders no keys ({holder_type}: {err})"
                                )),
                            }
                        }
                        for child in object.values() {
                            if child.is_object() {
                                stack.push(child.clone());
                            } else if let Some(items) = child.as_array() {
                                for item in items {
                                    if item.is_object() {
                                        stack.push(item.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let table = json!({
        "version": "1.0.0",
        "notes": [
            "Extracted from pubid/pubid-testsuite (see /pins.yaml, testsuite_ref_relations): the rows that attest the relations wire key (the document-graph round, pubid#806).",
            "Extraction: every identifier subtree node carrying a relations key becomes one entry; the holder materializes through the flavor's from_hash (the canonical human and URN are the chain lookup keys); entries dedup on the equality form of (holder, relations), first attested occurrence wins.",
            &format!("Scope: the ported flavors with a vendored slice ({}); rows read: {rows_read}; entries emitted: {}", FLAVORS.join(", "), entries.len()),
            &format!("Skips (documented, never faked): {}", if skips.is_empty() { "none".to_string() } else { skips.join("; ") }),
        ],
        "entries": entries,
    });
    let report = format!(
        "rows read: {rows_read}; entries: {}; unmaterializable targets: {}; skips: {}",
        entries.len(),
        unmaterializable_targets,
        skips.len()
    );
    (table, report)
}

/// Convert a parsed YAML mapping into its JSON wire form (scalars as
/// strings, sequences as arrays, deep).
fn yaml_to_json(value: &Yaml) -> Value {
    match value {
        Yaml::Hash(map) => {
            let mut object = BTreeMap::new();
            for (key, item) in map {
                if let Some(key) = key.as_str() {
                    object.insert(key.to_string(), yaml_to_json(item));
                }
            }
            let mut result = serde_json::Map::new();
            for (key, item) in object {
                result.insert(key, item);
            }
            Value::Object(result)
        }
        Yaml::Array(items) => Value::Array(items.iter().map(yaml_to_json).collect()),
        Yaml::String(text) => Value::String(text.clone()),
        Yaml::Real(text) => Value::String(text.clone()),
        Yaml::Integer(number) => json!(number),
        Yaml::Boolean(flag) => json!(flag),
        _ => Value::Null,
    }
}
