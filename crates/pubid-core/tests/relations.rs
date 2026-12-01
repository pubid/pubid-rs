//! The relations mirror against the gem's attested rows (pubid#806,
//! gem 2.0.60 is the oracle): the wire key, the derivation rules, the
//! equality law and the verbatim restore. Every expected hash below
//! was produced by the reference (`Pubid::<flavor>::Identifier::parse
//! ... to_hash`) and cross-checked against the pubid-testsuite rows
//! that attest it.

use pubid_core::cen_cenelec::CenIdentifier;
use pubid_core::gost::GostIdentifier;
use pubid_core::iec::IecIdentifier;
use pubid_core::relation::{
    equality_form, relations_attested_match, valid_type, valid_types, Relation, AMENDS,
    CONSOLIDATES, REVISES, SUPERSEDES,
};
use serde_json::{json, Value};

/// The iec consolidated chain states `consolidates` toward its first
/// member (the oracle hash of `IEC 60335-1:2001+AMD1:2004`).
#[test]
fn the_iec_chain_consolidates_its_first_member() {
    let id = IecIdentifier::parse("IEC 60335-1:2001+AMD1:2004").expect("parse");
    assert_eq!(
        id.to_hash(),
        json!({
            "_type": "pubid:iec:consolidated-identifier",
            "relations": [
                {
                    "type": "consolidates",
                    "targets": [
                        {
                            "_type": "pubid:iec:international-standard",
                            "number": "60335",
                            "part": "1",
                            "year": "2001",
                        }
                    ],
                }
            ],
            "identifiers": [
                {
                    "_type": "pubid:iec:international-standard",
                    "number": "60335",
                    "part": "1",
                    "year": "2001",
                },
                {
                    "_type": "pubid:iec:amendment",
                    "number": "1",
                    "year": "2004",
                },
            ],
        })
    );
}

/// The VAP wrapper nests the chain's edge under `base` (the oracle
/// hash of `IEC 60287-1-1:1994+AMD1:1995+AMD2:2001 CSV`, the shape the
/// iec VAP corpus rows attest).
#[test]
fn the_vap_wrapper_nests_the_chain_edge() {
    let id = IecIdentifier::parse("IEC 60287-1-1:1994+AMD1:1995+AMD2:2001 CSV").expect("parse");
    let hash = id.to_hash();
    assert_eq!(hash["_type"], "pubid:iec:vap-identifier");
    let base = &hash["base"];
    assert_eq!(base["_type"], "pubid:iec:consolidated-identifier");
    assert_eq!(
        base["relations"],
        json!([
            {
                "type": "consolidates",
                "targets": [
                    {
                        "_type": "pubid:iec:international-standard",
                        "number": "60287",
                        "part": "1",
                        "subpart": "1",
                        "year": "1994",
                    }
                ],
            }
        ])
    );
}

/// The cen consolidated bundle states the edge toward its first
/// member (the oracle hash of `EN 13250:2014+A1:2015`).
#[test]
fn the_cen_bundle_consolidates_its_first_member() {
    let id = CenIdentifier::parse("EN 13250:2014+A1:2015").expect("parse");
    assert_eq!(
        id.to_hash(),
        json!({
            "_type": "pubid:cencenelec:consolidated-identifier",
            "relations": [
                {
                    "type": "consolidates",
                    "targets": [
                        {
                            "_type": "pubid:cencenelec:european-norm",
                            "number": "13250",
                            "year": "2014",
                        }
                    ],
                }
            ],
            "identifiers": [
                {
                    "_type": "pubid:cencenelec:european-norm",
                    "number": "13250",
                    "year": "2014",
                },
                {
                    "_type": "pubid:cencenelec:amendment",
                    "number": "1",
                    "year": "2015",
                },
            ],
        })
    );
}

/// The cen adopted EN nests the ISO amendment's `amends` edge (the
/// oracle hash of `EN ISO 13485:2016/Amd 1:2016`, the
/// cen_cenelec.adopted_european_norm.0157 row).
#[test]
fn the_cen_adopted_en_nests_the_amends_edge() {
    let id = CenIdentifier::parse("EN ISO 13485:2016/Amd 1:2016").expect("parse");
    let hash = id.to_hash();
    assert_eq!(hash["_type"], "pubid:cencenelec:adopted-european-norm");
    assert_eq!(
        hash["adopted"],
        json!({
            "_type": "pubid:iso:amendment",
            "number": "1",
            "year": "2016",
            "relations": [
                {
                    "type": "amends",
                    "targets": [
                        {
                            "_type": "pubid:iso:international-standard",
                            "number": "13485",
                            "year": "2016",
                        }
                    ],
                }
            ],
            "base": {
                "_type": "pubid:iso:international-standard",
                "number": "13485",
                "year": "2016",
            },
        })
    );
}

/// The gost adoption nests the consolidated EN's edge (the
/// gost.harmonized corpus rows attest it).
#[test]
fn the_gost_adopted_en_carries_the_edge() {
    let id = GostIdentifier::parse("GOST 35292-2025 (EN 14988:2017+A1:2020)").expect("parse");
    let adopted = &id.to_hash()["adopted_identifiers"][0];
    assert_eq!(adopted["_type"], "pubid:cencenelec:consolidated-identifier");
    assert_eq!(
        adopted["relations"],
        json!([
            {
                "type": "consolidates",
                "targets": [
                    {
                        "_type": "pubid:cencenelec:european-norm",
                        "number": "14988",
                        "year": "2017",
                    }
                ],
            }
        ])
    );
}

/// A plain document states no edges: the key serializes nothing.
#[test]
fn a_plain_document_carries_no_relations_key() {
    let id = IecIdentifier::parse("IEC 60335-1:2001").expect("parse");
    assert!(id.to_hash().get("relations").is_none());
    let id = CenIdentifier::parse("EN 13250:2014").expect("parse");
    assert!(id.to_hash().get("relations").is_none());
}

/// The equality law: a parsed face and a from_hash restore that keeps
/// no edges stay ONE document to a search (`==` where the flavor's
/// restore is struct-faithful; the equality form of the wire
/// everywhere), while their wire forms differ (the parse emits the
/// derived edges, the bare restore serializes none).
#[test]
fn equality_ignores_the_edges() {
    let parsed = IecIdentifier::parse("IEC 60335-1:2001+AMD1:2004").expect("parse");
    let mut bare = parsed.to_hash();
    bare.as_object_mut().expect("object").remove("relations");
    let restored = IecIdentifier::from_hash(&bare).expect("from_hash");
    assert_eq!(parsed, restored, "the struct comparison ignores the edges");
    assert_ne!(parsed.to_hash(), restored.to_hash());

    // The cen restore is not struct-faithful independent of the graph
    // (the class-default publisher never rides the wire), so the law
    // holds at the search identity: stripping the key changes nothing
    // the search sees.
    let parsed = CenIdentifier::parse("EN 13250:2014+A1:2015").expect("parse");
    let mut bare = parsed.to_hash();
    bare.as_object_mut().expect("object").remove("relations");
    let restored = CenIdentifier::from_hash(&bare).expect("from_hash");
    assert_eq!(
        equality_form(&parsed.to_hash()),
        equality_form(&restored.to_hash()),
        "the search identity ignores the edges"
    );
    assert_ne!(parsed.to_hash(), restored.to_hash());
}

/// The verbatim restore: `from_hash(to_hash)` rides the key
/// unchanged (never re-derives, never renames).
#[test]
fn from_hash_restores_the_wire_verbatim() {
    let parsed = IecIdentifier::parse("IEC 60335-1:2001+AMD1:2004").expect("parse");
    let hash = parsed.to_hash();
    let restored = IecIdentifier::from_hash(&hash).expect("from_hash");
    assert_eq!(restored.to_hash(), hash);

    let parsed = CenIdentifier::parse("EN 13250:2014+A1:2015").expect("parse");
    let hash = parsed.to_hash();
    let restored = CenIdentifier::from_hash(&hash).expect("from_hash");
    assert_eq!(restored.to_hash(), hash);
}

/// A rebuilt (excluded) chain re-derives its edge against the
/// excluded member — the gem derives at every construction (the
/// oracle re-derivation of `IEC 60335-1:2001+AMD1:2004.exclude(:date)`).
#[test]
fn an_excluded_chain_rederives_against_the_excluded_member() {
    let id = IecIdentifier::parse("IEC 60335-1:2001+AMD1:2004").expect("parse");
    let excluded = id.exclude(&[pubid_core::iec::Ignore::Date]);
    let hash = excluded.to_hash();
    assert_eq!(
        hash["relations"],
        json!([
            {
                "type": "consolidates",
                "targets": [
                    {
                        "_type": "pubid:iec:international-standard",
                        "number": "60335",
                        "part": "1",
                    }
                ],
            }
        ])
    );
}

/// The vocabulary: the four canonical verbs plus every attested
/// verbatim face type; nothing else.
#[test]
fn the_edge_vocabulary_is_the_gems_valid_types() {
    assert_eq!(
        valid_types(),
        vec![
            CONSOLIDATES,
            SUPERSEDES,
            REVISES,
            AMENDS,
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
        ]
    );
    for edge_type in valid_types() {
        assert!(valid_type(edge_type));
    }
    assert!(!valid_type("bogus"));
    assert!(!valid_type(""));
    assert!(!valid_type("supersedes "));
}

/// The dataset round-trip through the graph relation decode: an edge
/// carrying the "as amended by" clauses restores all of them.
#[test]
fn an_edge_with_face_clauses_round_trips() {
    let wire = json!({
        "type": "amends",
        "targets": [{"_type": "pubid:ieee:standard", "number": "802.1"}],
        "intermediate_amendments": [{"_type": "pubid:ieee:amendment", "number": "2"}],
        "approved_amendments_flag": true,
    });
    let edge = Relation::from_hash(&wire).expect("from_hash");
    assert_eq!(edge.to_hash(), wire);
}

/// The equality form and the attested walk over a real corpus row
/// shape (the evs national-adoption nesting).
#[test]
fn the_equality_helpers_walk_the_real_nesting() {
    let row = json!({
        "_type": "pubid:evs:national-adoption",
        "base": {
            "_type": "pubid:cencenelec:consolidated-identifier",
            "relations": [
                {"type": "consolidates", "targets": [{"_type": "pubid:cencenelec:european-norm", "number": "50581", "year": "2012"}]}
            ],
            "identifiers": [
                {"_type": "pubid:cencenelec:european-norm", "number": "50581", "year": "2012"},
                {"_type": "pubid:cencenelec:corrigendum", "year": "2015"},
            ],
        },
    });
    // Stripping the nested key yields the pre-graph wire form.
    assert_eq!(
        equality_form(&row)["base"].get("relations"),
        None,
        "the nested edge is equality-ignored"
    );
    // A parse that derives the edge agrees with the attested row.
    assert!(relations_attested_match(&row, &row));
    let mut missing = row.clone();
    missing["base"]
        .as_object_mut()
        .expect("object")
        .remove("relations");
    assert!(
        !relations_attested_match(&missing, &row),
        "a parse that loses an attested edge is a mismatch"
    );
}

/// The identifiers hash round-trip through the fleet dispatch keeps
/// the edges (the `Identifier::from_hash` polymorphic path).
#[test]
fn the_fleet_dispatch_restores_the_edges() {
    let parsed = pubid_core::conformance::Identifier::Iec(
        IecIdentifier::parse("IEC 60335-1:2001+AMD1:2004").expect("parse"),
    );
    let hash = parsed.to_hash();
    let restored = pubid_core::conformance::Identifier::from_hash(&hash).expect("from_hash");
    assert_eq!(restored.to_hash(), hash);
    assert_eq!(restored, parsed);
}

/// Silence the unused-import lint when the constants feed only the
/// vocabulary assertion above.
#[test]
fn the_canonical_verbs_are_the_wire_spellings() {
    let _: &'static str = SUPERSEDES;
    let _: &'static str = AMENDS;
    let _: &'static str = REVISES;
    let _: &'static str = CONSOLIDATES;
    let value: Value = json!({"type": SUPERSEDES});
    assert_eq!(value["type"], "supersedes");
}
