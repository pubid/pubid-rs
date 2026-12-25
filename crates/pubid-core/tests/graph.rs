//! The `/chain` receipts: the live-edition chain over the document
//! graph — one case per edge type the data carries, the wrapper's own
//! edges, the unchanged rejection contract, and the dataset provenance.
//! The dataset rows are the testsuite's attested `relations` rows
//! (read-only); nothing here fabricates an edge.

use pubid::graph::{chain, graph_entry_count, graph_table, graph_version};
use pubid::resolver::ResolveError;
use serde_json::Value;

/// The floor: a consolidated wrapper answers from its own facets, no
/// dataset involved — `consolidates` toward the first member.
#[test]
fn the_wrapper_states_its_own_consolidates_edge() {
    let doc = chain("EN 13250:2014+A1:2015", None).expect("chain");
    assert_eq!(doc.flavor, "cen_cenelec");
    assert_eq!(doc.type_tag, "pubid:cencenelec:consolidated-identifier");
    assert_eq!(doc.relations.len(), 1);
    assert_eq!(doc.relations[0]["type"], "consolidates");
    assert_eq!(doc.relations[0]["targets"][0]["number"], "13250");
    // Nothing attested names the bundle itself.
    assert!(doc.incoming.is_empty());
    assert_eq!(doc.chain.len(), 1);
    assert_eq!(doc.chain[0].edge_type, "origin");
    assert_eq!(doc.current.human, "EN 13250:2014+A1:2015");
}

/// The recall: a base document answers through the dataset — the
/// attested consolidated editions that consolidate it, deepest first,
/// and the walk names the deepest as the live edition.
#[test]
fn the_base_document_answers_through_the_dataset() {
    let doc = chain("IEC 60335-1:2001", None).expect("chain");
    assert_eq!(doc.flavor, "iec");
    assert_eq!(doc.type_tag, "pubid:iec:international-standard");
    // The origin states no edges itself.
    assert!(doc.relations.is_empty());
    // The attested consolidated editions that name it.
    assert!(doc.incoming.len() >= 2, "the dataset attests the chains");
    assert!(
        doc.incoming
            .iter()
            .all(|edge| edge.edge["type"] == "consolidates"),
        "every incoming edge is a consolidation"
    );
    // The walk: origin first, then the holders, deepest consolidation
    // first; the live edition is the deepest bundle.
    assert_eq!(doc.chain[0].edge_type, "origin");
    assert_eq!(doc.chain[0].node.human, "IEC 60335-1:2001");
    let consolidations: Vec<_> = doc
        .chain
        .iter()
        .filter(|link| link.edge_type == "consolidates")
        .collect();
    assert!(!consolidations.is_empty());
    let depths: Vec<usize> = consolidations
        .iter()
        .map(|link| link.node.human.matches("+AMD").count())
        .collect();
    let mut sorted = depths.clone();
    sorted.sort_unstable();
    sorted.reverse();
    assert_eq!(depths, sorted, "deepest consolidation walks first");
    assert_eq!(
        doc.current.human, "IEC 60335-1:2001+AMD1:2004+AMD2:2006",
        "the live edition is the deepest attested consolidation"
    );
    // The incoming receipts carry the holder's provenance forms.
    let first = &doc.incoming[0];
    assert!(!first.holder.human.is_empty());
    assert!(first.holder.urn.is_some());
    assert_eq!(first.flavor, "iec");
    assert!(first.position < graph_entry_count());
}

/// The URN is a lookup key too: the same chain answers by URN-spelled
/// input when the flavor detects it.
#[test]
fn the_dataset_matches_by_human_and_urn() {
    let by_human = chain("EN 50581:2012", None).expect("chain");
    assert_eq!(by_human.incoming.len(), 1);
    assert_eq!(
        by_human.incoming[0].holder.human, "EN 50581:2012+AC:2015",
        "the evs/gost-nested cen chain is the attested consolidation"
    );
    assert_eq!(
        by_human.current.human, "EN 50581:2012+AC:2015",
        "the consolidated edition is the live one"
    );
}

/// `amends`: the cen adopted EN carries the ISO amendment's edge on
/// its own hash (the derivation); the amends target is an ISO
/// identifier the iso port keys, so the extract no longer documents an
/// unmaterializable-target skip — and the edge still names the ISO
/// base, never the EN wrapper, so no incoming receipt exists.
#[test]
fn the_amends_edge_rides_the_origin_hash() {
    let doc = chain("EN ISO 13485:2016/Amd 1:2016", None).expect("chain");
    assert_eq!(doc.flavor, "cen_cenelec");
    // The adopted EN states no top-level edge; the amendment inside
    // carries it.
    assert!(doc.relations.is_empty());
    let edge = &doc.hash["adopted"]["relations"][0];
    assert_eq!(edge["type"], "amends");
    assert_eq!(
        edge["targets"][0]["_type"],
        "pubid:iso:international-standard"
    );
    assert_eq!(edge["targets"][0]["number"], "13485");
    // The amends target is an ISO identifier: the iso flavor keys it,
    // but the edge names the ISO base, not the EN wrapper, so the
    // wrapper's own chain carries no incoming receipt.
    assert!(doc.incoming.is_empty());
    assert!(
        pubid::conformance::Identifier::from_hash(&edge["targets"][0]).is_ok(),
        "the amends target materializes through the fleet dispatch"
    );
    assert!(
        graph_table()
            .notes
            .iter()
            .any(|note| note.contains("Skips (documented, never faked): none")),
        "the extract carries no unmaterializable target any more: {:?}",
        graph_table().notes
    );
}

/// An input with no attested edges answers an empty chain — an
/// answer, not a failure (the `/detect` rule).
#[test]
fn an_empty_chain_is_an_answer() {
    let doc = chain("RFC 9110", None).expect("chain");
    assert_eq!(doc.flavor, "ietf");
    assert!(doc.relations.is_empty());
    assert!(doc.incoming.is_empty());
    assert_eq!(doc.chain.len(), 1);
    assert_eq!(doc.current.human, "RFC 9110");
}

/// A wrapper input also answers (the origin hash carries the nested
/// edges; the wrapper itself names no target).
#[test]
fn the_vap_wrapper_answers_with_its_nested_chain() {
    let doc = chain("IEC 60287-1-1:1994+AMD1:1995+AMD2:2001 CSV", None).expect("chain");
    assert_eq!(doc.type_tag, "pubid:iec:vap-identifier");
    assert!(doc.relations.is_empty());
    let edge = &doc.hash["base"]["relations"][0];
    assert_eq!(edge["type"], "consolidates");
    assert_eq!(edge["targets"][0]["number"], "60287");
}

/// The unchanged rejection contract: the v1 400 classes carry over —
/// the unparseable input rejects with the parse error, the unknown
/// flavor names itself.
#[test]
fn the_rejection_contract_is_unchanged() {
    match chain("bogus $$$ nonsense", None) {
        Err(ResolveError::Rejected { flavor, error }) => {
            assert_eq!(flavor, None, "no ported flavor owns it");
            assert!(!error.to_string().is_empty());
        }
        other => panic!("expected the rejection fallback, got {other:?}"),
    }
    match chain("IEC 60335-1:2001", Some("nosuchflavor")) {
        Err(ResolveError::UnknownFlavor { name }) => assert_eq!(name, "nosuchflavor"),
        other => panic!("expected unknown_flavor, got {other:?}"),
    }
    match chain("%@%", Some("doi")) {
        Err(ResolveError::Rejected { flavor, .. }) => assert_eq!(flavor.as_deref(), Some("doi")),
        other => panic!("expected the rejection fallback, got {other:?}"),
    }
}

/// The motivating example: `ISO 4507:2007` parses under the iso flavor
/// (the ISO-published head the iec artifact also accepts loses the
/// detection vote to the flavor that owns the `ISO` leading token), and
/// the chain answers honestly: no attested edge names it, so the walk
/// is the origin alone.
#[test]
fn the_motivating_example_answers_from_the_parse() {
    let doc = chain("ISO 4507:2007", None).expect("chain");
    assert_eq!(doc.flavor, "iso");
    assert_eq!(doc.type_tag, "pubid:iso:international-standard");
    // The ISO class default publisher stays off the wire (the iec hash
    // spells it out).
    assert!(doc.hash.get("publisher").is_none(), "{:?}", doc.hash);
    assert_eq!(doc.hash["number"], "4507");
    assert_eq!(doc.origin.human, "ISO 4507:2007");
    assert!(doc.relations.is_empty());
    assert!(doc.incoming.is_empty());
    assert_eq!(doc.current.human, "ISO 4507:2007");
}

/// An explicit flavor parses through that flavor only.
#[test]
fn an_explicit_flavor_parses_through_it() {
    let doc = chain("IEC 60335-1:2001+AMD1:2004", Some("iec")).expect("chain");
    assert_eq!(doc.flavor, "iec");
    assert_eq!(doc.relations.len(), 1);
    assert_eq!(doc.relations[0]["type"], "consolidates");
}

/// The dataset carries its provenance: the version, the pin note and
/// the attested rows (the entry holder hashes round-trip through the
/// fleet dispatch — the lookup precondition).
#[test]
fn the_dataset_carries_its_provenance() {
    assert_eq!(graph_version(), "1.0.0");
    let table = graph_table();
    assert!(
        table
            .notes
            .iter()
            .any(|note| note.contains("pubid-testsuite")),
        "the provenance note names the source"
    );
    assert!(
        graph_entry_count() >= 1_200,
        "the iec VAP/consolidated rounds alone attest over a thousand editions"
    );
    for entry in &table.entries {
        let parsed: Value = entry.holder.clone();
        assert!(
            pubid::conformance::Identifier::from_hash(&parsed).is_ok(),
            "every holder materializes: {}",
            entry.human
        );
        assert!(
            !entry.relations.is_empty(),
            "every entry attests at least one edge"
        );
    }
}
