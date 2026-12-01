//! The relations mirror: `Pubid::Components::Relation` (the document
//! graph, pubid#806; the engine-mirror precedent is pubid-ts
//! `src/model/relation.ts`).
//!
//! One typed edge of the document graph, carried on the additive wire
//! key `relations`: the consolidated bundles (iec, cen_cenelec and the
//! adoptions that nest them) state `consolidates` toward their first
//! member and the ISO amendment shape states `amends` toward its base
//! — the derivation rules the gem derives, for the flavors this crate
//! ports. The canonical verbs (`supersedes`, `revises`, `amends`,
//! `consolidates`) plus every attested `Relationship` type make up the
//! edge vocabulary; the attested faces rename only
//! `supersedes`→`supersedes`, `revision_of`→`revises`,
//! `amendment_to`→`amends`, everything else rides verbatim.
//!
//! The laws the mirror carries (each verified against pubid 2.0.60):
//!
//! - **derived at parse, restored verbatim off the wire**
//!   (`from_hash` never re-derives: a stored row without the key
//!   serializes without it again; a row with the key rides it
//!   unchanged);
//! - **equality-ignored** (`Pubid::EqualityIgnored`): spelling,
//!   presence and shape of the edges never change `==` of the
//!   identifier — a parsed face and a stored row that keeps no edges
//!   stay one document to a search;
//! - **a target-less edge is not a graph statement**: every edge
//!   carries at least one target, and a target is a `_type`-tagged
//!   wire hash (the shape every pubid collection of identifiers
//!   serializes).

use serde_json::{Map, Value};

use crate::error::{Error, Result};

/// The canonical verbs of the document graph.
pub const SUPERSEDES: &str = "supersedes";
/// The canonical verb of the "Amendment to X" face.
pub const AMENDS: &str = "amends";
/// The canonical verb of the consolidated bundles.
pub const CONSOLIDATES: &str = "consolidates";
/// The canonical verb of the "Revision of X" face.
pub const REVISES: &str = "revises";

/// The attested face types that ride verbatim (every `Relationship`
/// type the gem attests except the three FACE_TYPES renames). The
/// vocabulary is exactly the canonical verbs plus these — nothing
/// outside the two sources is a valid edge type.
const VERBATIM_TYPES: [&str; 13] = [
    "revision_of",
    "amendment_to",
    "corrigendum_to",
    "incorporates",
    "incorporating",
    "adoption_of",
    "supplement_to",
    "draft_amendment_to",
    "draft_revision_of",
    "reaffirmation_of",
    "redesignation_of",
    "previously_designated_as",
    "includes",
];

/// The full edge vocabulary, in the gem's `VALID_TYPES` order: the
/// canonical verbs first, then every attested verbatim face type.
pub fn valid_types() -> Vec<&'static str> {
    let mut types = vec![CONSOLIDATES, SUPERSEDES, REVISES, AMENDS];
    types.extend(VERBATIM_TYPES);
    types
}

/// Whether `edge_type` names an edge of the vocabulary.
pub fn valid_type(edge_type: &str) -> bool {
    valid_types().contains(&edge_type)
}

// ---------------------------------------------------------------------------
// The edge
// ---------------------------------------------------------------------------

/// One typed edge of the document graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    /// The edge type (the wire key `type`; the canonical verb or the
    /// attested verbatim face type).
    pub edge_type: String,
    /// The related identifiers, as `_type`-tagged wire hashes.
    pub targets: Vec<Value>,
    /// The "as amended by" clause of an amendment face (may be empty).
    pub intermediate_amendments: Vec<Value>,
    /// The "and its approved amendments" clause, carried only when the
    /// face states it (`None` — never `false` — otherwise).
    pub approved_amendments_flag: Option<bool>,
}

impl Relation {
    /// The `consolidates` edge of a consolidated bundle (the
    /// `ConsolidatedEdge` module): the chain folds its supplements
    /// into `member`, so the bundle consolidates that document.
    pub fn consolidated(member: Value) -> Self {
        Self {
            edge_type: CONSOLIDATES.to_string(),
            targets: vec![member],
            intermediate_amendments: Vec::new(),
            approved_amendments_flag: None,
        }
    }

    /// The `amends` edge of an amendment shape toward its `base`.
    pub fn amends(base: Value) -> Self {
        Self {
            edge_type: AMENDS.to_string(),
            targets: vec![base],
            intermediate_amendments: Vec::new(),
            approved_amendments_flag: None,
        }
    }

    /// Build one edge off its wire hash. Mirrors the gem
    /// `validate!`: the type must name an edge of the vocabulary and
    /// the targets must be present (a target-less edge is not a graph
    /// statement).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let edge_type =
            hash.get("type")
                .and_then(Value::as_str)
                .ok_or_else(|| Error::InvalidHash {
                    detail: format!("a relation edge carries no type: {hash}"),
                })?;
        if !valid_type(edge_type) {
            return Err(Error::InvalidHash {
                detail: format!(
                    "invalid relation type {edge_type:?}. Valid types: {}",
                    valid_types().join(", ")
                ),
            });
        }
        let targets = hash
            .get("targets")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("a relation edge needs targets: {edge_type} states none"),
            })?;
        if targets.is_empty() {
            return Err(Error::InvalidHash {
                detail: format!("a relation edge needs targets: {edge_type} states none"),
            });
        }
        Ok(Self {
            edge_type: edge_type.to_string(),
            targets: targets.to_vec(),
            intermediate_amendments: hash
                .get("intermediate_amendments")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
            approved_amendments_flag: hash
                .get("approved_amendments_flag")
                .and_then(Value::as_bool),
        })
    }

    /// The wire hash: `{type, targets}`, then the face clauses an
    /// "as amended by" edge carries (the key order the reference
    /// serializes).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("type".into(), self.edge_type.clone().into());
        object.insert("targets".into(), Value::Array(self.targets.clone()));
        if !self.intermediate_amendments.is_empty() {
            object.insert(
                "intermediate_amendments".into(),
                Value::Array(self.intermediate_amendments.clone()),
            );
        }
        if self.approved_amendments_flag == Some(true) {
            object.insert("approved_amendments_flag".into(), true.into());
        }
        Value::Object(object)
    }
}

// ---------------------------------------------------------------------------
// The equality law
// ---------------------------------------------------------------------------

/// The equality-ignored carrier (the mirror of `Pubid::
/// EqualityIgnored`): the wrapped value never participates in `==`,
/// so a derived struct holding one compares on the identity alone —
/// the parsed face and the stored row without the edges stay one
/// document to a search.
#[derive(Debug, Clone, Default)]
pub struct EqualityIgnored<T>(pub T);

impl<T> PartialEq for EqualityIgnored<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for EqualityIgnored<T> {}

/// Whether any node of the wire hash carries a `relations` key (the
/// cheap scan that skips the equality-form strip when neither side
/// attests the graph).
pub fn has_relations(hash: &Value) -> bool {
    match hash {
        Value::Object(object) => {
            if object.contains_key("relations") {
                return true;
            }
            object.values().any(has_relations)
        }
        Value::Array(items) => items.iter().any(has_relations),
        _ => false,
    }
}

/// The equality form of a wire hash: `relations` keys removed at
/// every nesting level (the deep mirror of the equality-ignored
/// attribute). Two hashes with equal equality forms name the same
/// document to a search, exactly when the identifiers compare equal.
pub fn equality_form(hash: &Value) -> Value {
    match hash {
        Value::Object(object) => {
            let mut stripped = Map::new();
            for (key, value) in object {
                if key == "relations" {
                    continue;
                }
                stripped.insert(key.clone(), equality_form(value));
            }
            Value::Object(stripped)
        }
        Value::Array(items) => Value::Array(items.iter().map(equality_form).collect()),
        other => other.clone(),
    }
}

/// Whether the attested relations agree: at every object node where
/// `expected` carries `relations`, `parsed` must carry an equal set
/// there too (the corpus gate for rows that attest the graph). Nodes
/// without an attested set compare through [`equality_form`] at the
/// caller.
pub fn relations_attested_match(parsed: &Value, expected: &Value) -> bool {
    match (parsed, expected) {
        (Value::Object(parsed), Value::Object(expected)) => {
            if let Some(attested) = expected.get("relations") {
                if parsed.get("relations") != Some(attested) {
                    return false;
                }
            }
            for (key, value) in expected {
                if key == "relations" {
                    continue;
                }
                if let Some(counterpart) = parsed.get(key) {
                    if !relations_attested_match(counterpart, value) {
                        return false;
                    }
                }
                // The expected side carrying a subtree the parse does
                // not: nothing attested inside it can disagree (the
                // identity compare owns absence).
            }
            true
        }
        (Value::Array(parsed), Value::Array(expected)) => {
            parsed.len() == expected.len()
                && parsed
                    .iter()
                    .zip(expected.iter())
                    .all(|(a, b)| relations_attested_match(a, b))
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_edge_wire_round_trips() {
        let edge = Relation::consolidated(json!({
            "_type": "pubid:iec:international-standard",
            "number": "60335",
            "part": "1",
            "year": "2001",
        }));
        let wire = edge.to_hash();
        assert_eq!(
            wire,
            json!({
                "type": "consolidates",
                "targets": [
                    {
                        "_type": "pubid:iec:international-standard",
                        "number": "60335",
                        "part": "1",
                        "year": "2001",
                    }
                ],
            })
        );
        assert_eq!(Relation::from_hash(&wire).expect("from_hash"), edge);
    }

    #[test]
    fn a_targetless_edge_is_not_a_graph_statement() {
        let err = Relation::from_hash(&json!({"type": "supersedes", "targets": []}))
            .expect_err("empty targets rejected");
        assert!(err.to_string().contains("needs targets"));
    }

    #[test]
    fn a_type_outside_the_vocabulary_is_rejected() {
        let err = Relation::from_hash(&json!({
            "type": "bogus type!",
            "targets": [{"_type": "pubid:doi:identifier", "number": "1"}],
        }))
        .expect_err("bad type rejected");
        assert!(err
            .to_string()
            .contains("invalid relation type \"bogus type!\""));
        // The canonical verbs and every attested verbatim face type
        // are valid.
        for edge_type in valid_types() {
            let edge = Relation {
                edge_type: edge_type.to_string(),
                targets: vec![json!({"_type": "pubid:doi:identifier", "number": "1"})],
                intermediate_amendments: Vec::new(),
                approved_amendments_flag: None,
            };
            edge.to_hash();
        }
    }

    #[test]
    fn the_as_amended_by_clauses_ride_the_wire() {
        let edge = Relation {
            edge_type: AMENDS.to_string(),
            targets: vec![json!({"_type": "pubid:ieee:standard", "number": "802.1"})],
            intermediate_amendments: vec![json!({
                "_type": "pubid:ieee:amendment",
                "number": "1",
            })],
            approved_amendments_flag: Some(true),
        };
        let wire = edge.to_hash();
        assert_eq!(
            wire["intermediate_amendments"].as_array().map(Vec::len),
            Some(1)
        );
        assert_eq!(wire["approved_amendments_flag"], json!(true));
        assert_eq!(Relation::from_hash(&wire).expect("from_hash"), edge);
        // The flag rides only when the face states it.
        let bare = Relation::amends(json!({"_type": "pubid:iso:international-standard"}));
        assert!(bare.to_hash().get("approved_amendments_flag").is_none());
    }

    #[test]
    fn equality_form_strips_relations_at_every_nesting_level() {
        let hash = json!({
            "_type": "pubid:evs:national-adoption",
            "base": {
                "_type": "pubid:cencenelec:consolidated-identifier",
                "relations": [{"type": "consolidates", "targets": [{"_type": "x"}]}],
                "identifiers": [{"_type": "y"}],
            },
            "relations": [{"type": "amends", "targets": [{"_type": "z"}]}],
        });
        assert_eq!(
            equality_form(&hash),
            json!({
                "_type": "pubid:evs:national-adoption",
                "base": {
                    "_type": "pubid:cencenelec:consolidated-identifier",
                    "identifiers": [{"_type": "y"}],
                },
            })
        );
    }

    #[test]
    fn the_attested_walk_demands_edges_where_the_row_carries_them() {
        let parsed = json!({
            "_type": "a",
            "base": {"_type": "b", "relations": [{"type": "consolidates", "targets": [{"n": "1"}]}]},
        });
        let attested = json!({
            "_type": "a",
            "base": {"_type": "b", "relations": [{"type": "consolidates", "targets": [{"n": "1"}]}]},
        });
        assert!(relations_attested_match(&parsed, &attested));
        let missing = json!({"_type": "a", "base": {"_type": "b"}});
        assert!(!relations_attested_match(&missing, &attested));
        let divergent = json!({
            "_type": "a",
            "base": {"_type": "b", "relations": [{"type": "amends", "targets": [{"n": "1"}]}]},
        });
        assert!(!relations_attested_match(&divergent, &attested));
        // An unattested row matches anything (the walk only demands
        // what the row carries).
        assert!(relations_attested_match(&parsed, &json!({"_type": "a"})));
    }

    #[test]
    fn equality_ignored_compares_always_equal() {
        let a = EqualityIgnored(vec![1, 2, 3]);
        let b = EqualityIgnored(vec![]);
        assert_eq!(a, b);
    }
}
