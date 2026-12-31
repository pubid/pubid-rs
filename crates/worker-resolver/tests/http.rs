//! The resolution service's HTTP contract suite: every endpoint
//! against the pure core ([`pubid_resolver::handle`]), asserting the
//! MCP tool shapes verbatim (one contract, four surfaces), the #804
//! Integer positions, the structured errors (a rejection is never a
//! 500), the miss telemetry, and the OpenAPI document's lockstep with
//! the router. The identifiers are real corpus rows; the sweep walks
//! every vendored slice.

use pubid_resolver::{handle, Reply};
use serde_json::Value;

/// The request time the tests carry into the miss records.
const NOW: &str = "2026-11-30T00:00:00Z";

/// The vendored-corpus sweep cap per flavor (the suite stays seconds
/// fast while walking every flavor).
const SWEEP_CAP: usize = 120;

/// Run one GET through the router and decode the JSON body.
fn get(path: &str) -> (Reply, Value) {
    let reply = handle("GET", path, "", NOW);
    let body: Value = serde_json::from_str(&reply.body).expect("every body is one JSON document");
    (reply, body)
}

/// Run one GET with a query string and decode the JSON body.
fn get_query(path: &str, query: &str) -> (Reply, Value) {
    let reply = handle("GET", path, query, NOW);
    let body: Value = serde_json::from_str(&reply.body).expect("every body is one JSON document");
    (reply, body)
}

/// Percent-encode an identifier for the path (everything outside the
/// RFC 3986 unreserved set).
fn encode(identifier: &str) -> String {
    let mut out = String::with_capacity(identifier.len());
    for byte in identifier.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Assert the miss record: the intake contract fields, the input
/// exactly as received.
fn assert_miss(reply: &Reply, input: &str, context: &str) {
    assert_eq!(reply.log_events.len(), 1, "one miss event: {reply:?}");
    let event = &reply.log_events[0];
    assert_eq!(event["input"], input, "the input, untouched");
    assert_eq!(event["consumer"], "pubid-resolver");
    assert_eq!(event["context"], context);
    assert_eq!(event["timestamp"], NOW);
    // The `pubid-grammar-miss/v1` intake tolerates extra keys; the
    // four contract fields are all it classifies on.
    let object = event.as_object().expect("the event is an object");
    assert!(
        object.keys().all(|key| key != "expect"),
        "no accidental fields"
    );
}

// ---------------------------------------------------------------------------
// parse
// ---------------------------------------------------------------------------

/// The parse endpoint answers the CLI `parse --json` shape (the MCP
/// `pubid_parse` payload) over the doi corpus row.
#[test]
fn parse_endpoint_returns_the_cli_json_shape() {
    let (reply, report) = get("/parse/doi:10.1000/182");
    assert_eq!(reply.status, 200);
    assert!(reply.log_events.is_empty(), "a hit emits no miss");
    assert_eq!(report["input"], "doi:10.1000/182");
    assert_eq!(report["flavor"], "doi");
    assert_eq!(report["type"], "pubid:doi:resource");
    assert_eq!(report["hash"]["prefix"], "10.1000");
    assert_eq!(report["hash"]["suffix"], "182");
    assert_eq!(report["human"], "doi:10.1000/182");
    assert_eq!(report["urn"], "urn:doi");
    assert_eq!(report["urn_scheme"], "urn");
}

/// Raw slashes in the tail are identifier syntax: the encoded and the
/// raw spelling are the same request; a named flavor skips detection.
#[test]
fn parse_endpoint_accepts_raw_and_encoded_spellings() {
    for path in ["/parse/doi:10.1000/182", "/parse/doi:10.1000%2F182"] {
        let (reply, report) = get(path);
        assert_eq!(reply.status, 200, "{path}");
        assert_eq!(report["input"], "doi:10.1000/182", "{path}");
    }
    let (_, report) = get_query("/parse/10.1000/182", "flavor=doi");
    assert_eq!(report["flavor"], "doi");
    assert_eq!(report["human"], "doi:10.1000/182");
}

/// A rejected input is a structured 400 with the stable class and —
/// when the grammar names one — the Integer position (#804), plus
/// the miss event. Without a named flavor, detection answers its own
/// class (no position: no flavor was attempted); the named-flavor
/// rejection carries the grammar's position.
#[test]
fn parse_endpoint_rejection_carries_the_position_and_the_miss() {
    let (reply, failure) = get("/parse/XEP%20abc");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "invalid");
    assert!(failure["position"].is_null(), "no flavor was attempted");
    assert_miss(&reply, "XEP abc", "parse");

    let (reply, failure) = get_query("/parse/XEP%20abc", "flavor=xsf");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "parse");
    assert_eq!(failure["flavor"], "xsf");
    let position = failure["position"]
        .as_object()
        .expect("the grammar names a position");
    assert_eq!(position["offset"], 4);
    assert_eq!(position["line"], 1);
    assert_eq!(position["column"], 5);
    for key in ["offset", "line", "column"] {
        assert!(
            position[key].is_i64() || position[key].is_u64(),
            "{key} is an Integer: {}",
            position[key]
        );
    }
    assert!(!position["expected"]
        .as_array()
        .expect("the expected labels")
        .is_empty());
    assert_miss(&reply, "XEP abc", "parse?flavor=xsf");
}

/// A semantic rejection (the isbn checksum rows) is a structured 400
/// with no position, and still a miss (the fleet could not resolve).
#[test]
fn parse_endpoint_semantic_rejection_misses() {
    let (reply, failure) = get_query("/parse/ISBN%20978-3-16-148410-1", "flavor=isbn");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "invalid");
    assert!(failure["position"].is_null(), "no engine position");
    assert_miss(&reply, "ISBN 978-3-16-148410-1", "parse?flavor=isbn");
}

/// An unknown flavor name is a structured 400 carrying the ported
/// inventory; it is a client bug, not a grammar miss.
#[test]
fn parse_endpoint_unknown_flavor_is_a_structured_400() {
    let (reply, failure) = get_query("/parse/RFC%209110", "flavor=nosuchflavor");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "unknown_flavor");
    assert!(reply.log_events.is_empty(), "no grammar miss");
    let ported = failure["ported"].as_array().expect("the ported set");
    assert!(ported.contains(&Value::String("ietf".into())));
}

/// An input several flavors genuinely own (the IHO/WMO shared
/// S-numbers) is a structured 400 naming the candidates; a named
/// flavor resolves it.
#[test]
fn parse_endpoint_ambiguous_names_the_candidates() {
    let (reply, failure) = get("/parse/S-411%201.2.1");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "ambiguous");
    let candidates = failure["flavors"].as_array().expect("the candidates");
    assert!(
        candidates.len() >= 2,
        "several flavors own it: {candidates:?}"
    );
    assert!(reply.log_events.is_empty(), "the input parses; no miss");
    let (_, report) = get_query("/parse/S-411%201.2.1", "flavor=iho");
    assert_eq!(reply.status, 400);
    assert_eq!(report["flavor"], "iho");
}

// ---------------------------------------------------------------------------
// urn
// ---------------------------------------------------------------------------

/// The urn endpoint emits both namespace classes (the MCP
/// `pubid_urn` payloads).
#[test]
fn urn_endpoint_emits_urn_and_mrn_forms() {
    let (_, report) = get("/urn/XEP%200004");
    assert_eq!(report["urn"], "urn:xsf:xep:0004");
    assert_eq!(report["urn_scheme"], "urn");
    assert_eq!(report["flavor"], "xsf");

    let (_, report) = get("/urn/IHO%20C-13%201.0.0");
    assert_eq!(report["urn"], "urn:mrn:iho:pub:cb:c13:1.0.0");
    assert_eq!(report["urn_scheme"], "mrn");
    assert_eq!(report["type"], "pubid:iho:capacity_building");
}

/// The `scheme` demand: a mismatch is a structured 400; the matching
/// demand still answers.
#[test]
fn urn_endpoint_scheme_demand() {
    let (reply, failure) = get_query("/urn/XEP%200004", "scheme=mrn");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "scheme_mismatch");
    assert_eq!(failure["requested_scheme"], "mrn");
    assert_eq!(failure["actual_scheme"], "urn");

    let (reply, report) = get_query("/urn/IHO%20C-13%201.0.0", "scheme=mrn");
    assert_eq!(reply.status, 200);
    assert_eq!(report["urn_scheme"], "mrn");
}

/// A flavor that emits no URN at all (the ccsds language face) is a
/// structured 404 (`not_urn`).
#[test]
fn urn_endpoint_not_urn_is_a_structured_404() {
    let (reply, failure) = get_query(
        "/urn/CCSDS%20551.1-O-2%20-%20Russian%20Translated",
        "flavor=ccsds",
    );
    assert_eq!(reply.status, 404);
    assert_eq!(failure["error_class"], "not_urn");
    assert_eq!(failure["flavor"], "ccsds");
}

// ---------------------------------------------------------------------------
// detect
// ---------------------------------------------------------------------------

/// The detect endpoint lists the accepting flavors honestly; an
/// unparseable input is an empty array (200, no miss).
#[test]
fn detect_endpoint_lists_the_accepting_flavors() {
    let (reply, hits) = get("/detect/RFC%209110");
    assert_eq!(reply.status, 200);
    assert!(reply.log_events.is_empty(), "detect never misses");
    let hits = hits.as_array().expect("an array");
    assert!(hits.contains(&Value::String("ietf".into())), "{hits:?}");
    // gb reads only its own publisher codes since pubid#938, so it no longer
    // accepts an arbitrary three-letter token.
    assert!(!hits.contains(&Value::String("gb".into())), "{hits:?}");

    let (reply, hits) = get("/detect/nothing%20accepts%20this%20%3F%3F");
    assert_eq!(reply.status, 200);
    assert_eq!(hits, Value::Array(Vec::new()));
    assert!(reply.log_events.is_empty(), "the documented answer");
}

// ---------------------------------------------------------------------------
// validate
// ---------------------------------------------------------------------------

/// The validate endpoint answers the verdict document, always 200
/// (the MCP `pubid_validate` payloads).
#[test]
fn validate_endpoint_verdicts() {
    let (reply, verdict) = get("/validate/doi:10.1000%2F182");
    assert_eq!(reply.status, 200);
    assert_eq!(verdict["parse_ok"], true);
    assert_eq!(verdict["flavor"], "doi");
    assert!(reply.log_events.is_empty());

    let (reply, verdict) = get("/validate/doi:10.1000%2F");
    assert_eq!(reply.status, 200, "the verdict is the answer");
    assert_eq!(verdict["parse_ok"], false);
    let position = verdict["position"]
        .as_object()
        .expect("the grammar names a position");
    assert!(
        position["offset"].is_u64() || position["offset"].is_i64(),
        "the #804 Integer position"
    );
    assert_miss(&reply, "doi:10.1000/", "validate");

    // A named flavor pins the attempt.
    let (_, verdict) = get_query("/validate/doi:10.1000%2F", "flavor=doi");
    assert_eq!(verdict["parse_ok"], false);
    assert_eq!(verdict["flavor"], "doi");
    assert_eq!(verdict["error_class"], "parse");
}

/// A semantic rejection validates as `invalid` with no position —
/// the grammar parsed, the flavor semantics rejected.
#[test]
fn validate_endpoint_semantic_rejection_has_no_position() {
    let (reply, verdict) = get_query("/validate/ISBN%2012345", "flavor=isbn");
    assert_eq!(reply.status, 200);
    assert_eq!(verdict["parse_ok"], false);
    assert_eq!(verdict["flavor"], "isbn");
    assert_eq!(verdict["error_class"], "invalid");
    assert!(verdict["position"].is_null());
    assert_miss(&reply, "ISBN 12345", "validate?flavor=isbn");
}

/// An input nothing accepts carries a stable class; without a named
/// flavor the closest grammar attempt (the deepest failure) surfaces,
/// the mirror of the MCP validate semantics.
#[test]
fn validate_endpoint_no_flavor_parses() {
    let (reply, verdict) = get("/validate/%3F%3F%20%3F%3F%20%3F%3F");
    assert_eq!(reply.status, 200);
    assert_eq!(verdict["parse_ok"], false);
    assert!(
        verdict["error_class"] == "parse" || verdict["error_class"] == "invalid",
        "a stable class: {}",
        verdict["error_class"]
    );
    assert_miss(&reply, "?? ?? ??", "validate");
}

// ---------------------------------------------------------------------------
// resolve
// ---------------------------------------------------------------------------

/// The resolve endpoint answers the CLI `resolve --json` shape with
/// the canonical URL, the attested DOI and the citation (the
/// resolver table's attested ietf example).
#[test]
fn resolve_endpoint_returns_url_and_doi() {
    let (reply, resolved) = get("/resolve/RFC%209110");
    assert_eq!(reply.status, 200);
    assert!(reply.log_events.is_empty(), "a resolution is no miss");
    assert_eq!(resolved["input"], "RFC 9110");
    assert_eq!(resolved["flavor"], "ietf");
    assert_eq!(resolved["type"], "pubid:ietf:rfc");
    assert_eq!(
        resolved["url"],
        "https://www.rfc-editor.org/rfc/rfc9110.html"
    );
    assert_eq!(resolved["doi"], "10.17487/RFC9110");
    assert_eq!(resolved["doi_url"], "https://doi.org/10.17487/RFC9110");
    assert!(resolved["alternates"].is_array());
    assert!(
        resolved["source"]
            .as_str()
            .expect("the citation")
            .contains("rfc-editor"),
        "the citation cites the publisher: {}",
        resolved["source"]
    );
}

/// A parsed input the table does not map is a structured 404
/// (`unmapped`) naming the flavor and the `_type` — never an
/// invented link.
#[test]
fn resolve_endpoint_unmapped_is_a_structured_404() {
    let (reply, failure) = get("/resolve/ANSI%20802.3-2012");
    assert_eq!(reply.status, 404);
    assert_eq!(failure["error_class"], "unmapped");
    assert_eq!(failure["flavor"], "ansi");
    assert_eq!(failure["type"], "pubid:ansi:standard");
    assert!(reply.log_events.is_empty(), "the input parses; no miss");
}

// ---------------------------------------------------------------------------
// the bare document route
// ---------------------------------------------------------------------------

/// The full document: the parse report plus `parse_ok` and the
/// resolver mapping under `resolve`.
#[test]
fn document_route_combines_parse_and_resolve() {
    let (reply, document) = get("/doi:10.1000%2F182");
    assert_eq!(reply.status, 200);
    assert_eq!(document["input"], "doi:10.1000/182");
    assert_eq!(document["flavor"], "doi");
    assert_eq!(document["hash"]["suffix"], "182");
    assert_eq!(document["human"], "doi:10.1000/182");
    assert_eq!(document["urn"], "urn:doi");
    assert_eq!(document["parse_ok"], true);
    assert_eq!(document["resolve"]["url"], "https://doi.org/10.1000/182");
    assert_eq!(document["resolve_error"], Value::Null);

    // The raw-slash spelling is the same request.
    let (_, document) = get("/doi:10.1000/182");
    assert_eq!(document["resolve"]["url"], "https://doi.org/10.1000/182");
}

/// The document route keeps a parsed-but-unmapped input at 200 with
/// the structured absence under `resolve_error`.
#[test]
fn document_route_reports_the_mapping_absence() {
    let (reply, document) = get("/ANSI%20802.3-2012");
    assert_eq!(reply.status, 200);
    assert_eq!(document["parse_ok"], true);
    assert_eq!(document["resolve"], Value::Null);
    assert_eq!(document["resolve_error"]["error_class"], "unmapped");
    assert_eq!(document["resolve_error"]["flavor"], "ansi");
    assert_eq!(document["resolve_error"]["type"], "pubid:ansi:standard");
}

/// An unparseable identifier on the bare route is a structured 400
/// plus the miss (the context names the root route). The
/// detection-level class has no position (no flavor was attempted).
#[test]
fn document_route_rejects_with_the_miss() {
    let (reply, failure) = get("/XEP%20abc");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "invalid");
    assert!(failure["position"].is_null(), "no flavor was attempted");
    assert_miss(&reply, "XEP abc", "/{identifier}");
}

// ---------------------------------------------------------------------------
// the metadata routes
// ---------------------------------------------------------------------------

/// The flavors endpoint lists the inventory in canonical order; every
/// name is a valid `flavor` argument.
#[test]
fn flavors_endpoint_lists_the_inventory() {
    let (reply, flavors) = get("/flavors");
    assert_eq!(reply.status, 200);
    let names: Vec<&str> = flavors
        .as_array()
        .expect("an array")
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()
        .expect("all names are strings");
    assert_eq!(names, {
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted
    });
    for expected in ["doi", "ietf", "isbn", "iho", "iala", "xsf", "wmo"] {
        assert!(names.contains(&expected), "{expected} is ported");
    }
}

/// The health endpoint carries the service metadata: the versions,
/// the flavor inventory, the artifact receipts (the corpus
/// provenance) and the v2 seam declaration.
#[test]
fn health_endpoint_carries_the_metadata() {
    let (reply, health) = get("/health");
    assert_eq!(reply.status, 200);
    assert_eq!(health["service"], "pubid-resolver");
    assert_eq!(health["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        health["build_sha"].as_str(),
        option_env!("PUBID_BUILD_SHA").filter(|sha| !sha.is_empty()),
        "the commit stamp is carried (null when built without it)"
    );
    assert_eq!(health["resolver_table_version"], "1.2.0");
    assert!(!health["flavors"].as_array().expect("flavors").is_empty());
    let doi = &health["artifact_receipts"]["doi"];
    assert!(
        doi["checksum"].as_str().expect("the sha256").len() >= 64,
        "the doi envelope carries its checksum"
    );
    assert_eq!(health["live_edition_chain"]["status"], "live");
    assert_eq!(
        health["live_edition_chain"]["endpoint"],
        "/chain/{identifier}"
    );
    assert_eq!(health["live_edition_chain"]["graph_version"], "1.0.0");
    assert!(
        health["live_edition_chain"]["graph_entries"]
            .as_u64()
            .expect("entries")
            >= 1_200,
        "the dataset carries the attested editions"
    );
    // `GET /` answers the same document.
    let (reply, root) = get("/");
    assert_eq!(reply.status, 200);
    assert_eq!(root, health);
}

/// The OpenAPI endpoint serves the checked-in document, and the
/// document stays in lockstep with the router: every route is
/// documented, every documented path routes.
#[test]
fn openapi_endpoint_serves_the_spec_in_lockstep_with_the_router() {
    let (reply, spec) = get("/openapi.json");
    assert_eq!(reply.status, 200);
    assert_eq!(spec["openapi"], "3.1.0");
    assert_eq!(
        spec["info"]["version"],
        env!("CARGO_PKG_VERSION"),
        "the spec version tracks the crate"
    );
    let paths = spec["paths"].as_object().expect("the documented paths");
    let mut documented: Vec<&String> = paths.keys().collect();
    documented.sort_unstable();
    let mut routed: Vec<&str> = vec![
        "/{identifier}",
        "/parse/{identifier}",
        "/urn/{identifier}",
        "/detect/{identifier}",
        "/validate/{identifier}",
        "/resolve/{identifier}",
        "/flavors",
        "/openapi.json",
        "/health",
        "/chain/{identifier}",
    ];
    routed.sort_unstable();
    assert_eq!(
        documented
            .into_iter()
            .map(|path| path.as_str())
            .collect::<Vec<_>>(),
        routed,
        "the router and the document agree"
    );
    for (path, item) in paths {
        assert!(
            item.get("get").is_some(),
            "{path} documents its GET operation"
        );
    }
    // The v2 contract is documented live.
    assert!(
        paths["/chain/{identifier}"]["get"]["description"]
            .as_str()
            .expect("the chain description")
            .contains("pubid#806"),
        "the chain names the graph tracking"
    );
}

// ---------------------------------------------------------------------------
// the routing edges
// ---------------------------------------------------------------------------

/// The reserved metadata words 404 with a tail, the bare route is an
/// identifier attempt (any path is one), and non-GET methods are
/// structured errors — never panics or empty bodies.
#[test]
fn unknown_routes_and_methods_are_structured_errors() {
    // A path outside the reserved words IS an identifier attempt
    // (detection decides); garbage is a structured 400, not a 404.
    let (reply, failure) = get("/%3F%3F%3F");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["error_class"], "invalid");

    let (reply, _) = get("/flavors/extra");
    assert_eq!(reply.status, 404);
    let (reply, _) = get("/health/x");
    assert_eq!(reply.status, 404);
    let (reply, _) = get("/chain");
    assert_eq!(reply.status, 404);

    let reply = handle("POST", "/parse/RFC%209110", "", NOW);
    assert_eq!(reply.status, 405);
    let failure: Value = serde_json::from_str(&reply.body).expect("structured");
    assert_eq!(failure["error_class"], "method_not_allowed");

    // HEAD rides the GET contract (health probes).
    let (reply, _) = get_query("/health", "");
    assert_eq!(reply.status, 200);
    let head = handle("HEAD", "/health", "", NOW);
    assert_eq!(head.status, 200);
}

/// The chain endpoint answers the live-edition chain: the v2
/// contract, per edge type — the consolidations from the dataset, the
/// wrapper's own derivation, the empty honest answer — plus the
/// unchanged rejection arms.
#[test]
fn chain_endpoint_answers_the_live_edition_chain() {
    // The recall: a base document answers through the attested
    // dataset (the consolidations), deepest first, the walk naming
    // the live edition.
    let (reply, chain) = get("/chain/IEC%2060335-1%3A2001");
    assert_eq!(reply.status, 200);
    assert_eq!(chain["input"], "IEC 60335-1:2001");
    assert_eq!(chain["flavor"], "iec");
    assert_eq!(chain["type"], "pubid:iec:international-standard");
    assert_eq!(chain["origin"]["human"], "IEC 60335-1:2001");
    assert_eq!(
        chain["graph_version"],
        pubid::graph_version(),
        "the receipt names the dataset version"
    );
    let incoming = chain["incoming"].as_array().expect("incoming");
    assert!(
        incoming.len() >= 2,
        "the attested consolidated editions name the base: {incoming:?}"
    );
    assert!(
        incoming
            .iter()
            .all(|edge| edge["edge"]["type"] == "consolidates"),
        "the carried edge type is consolidates"
    );
    assert!(
        incoming
            .iter()
            .all(|edge| edge["position"].as_u64().is_some()),
        "every receipt carries its dataset provenance"
    );
    let links = chain["chain"].as_array().expect("chain");
    assert_eq!(links[0]["edge_type"], "origin");
    assert_eq!(links[0]["node"]["human"], "IEC 60335-1:2001");
    assert!(links.len() >= 2);
    assert_eq!(
        chain["current"]["human"], "IEC 60335-1:2001+AMD1:2004+AMD2:2006",
        "the live edition is the deepest attested consolidation"
    );

    // The floor: a consolidated wrapper answers from its own facets.
    let (reply, chain) = get("/chain/EN%2013250%3A2014%2BA1%3A2015");
    assert_eq!(reply.status, 200);
    assert_eq!(chain["relations"][0]["type"], "consolidates");
    assert_eq!(chain["relations"][0]["targets"][0]["number"], "13250");
    assert_eq!(chain["incoming"].as_array().expect("incoming").len(), 0);
    assert_eq!(chain["current"]["human"], "EN 13250:2014+A1:2015");

    // The amends edge rides the origin hash (the cen adopted EN's
    // nested ISO amendment), no faked incoming receipt.
    let (reply, chain) = get("/chain/EN%20ISO%2013485%3A2016%2FAmd%201%3A2016");
    assert_eq!(reply.status, 200);
    assert_eq!(chain["hash"]["adopted"]["relations"][0]["type"], "amends");
    assert_eq!(
        chain["hash"]["adopted"]["relations"][0]["targets"][0]["number"],
        "13485"
    );
    assert_eq!(chain["incoming"].as_array().expect("incoming").len(), 0);

    // An input with no attested edges answers an empty chain — an
    // answer, not a failure.
    let (reply, chain) = get("/chain/RFC%209110");
    assert_eq!(reply.status, 200);
    assert_eq!(chain["flavor"], "ietf");
    assert_eq!(chain["chain"].as_array().expect("chain").len(), 1);
    assert_eq!(chain["current"]["human"], "RFC 9110");

    // The explicit flavor parses through that flavor only.
    let (reply, chain) = get_query("/chain/IEC%2060335-1%3A2001%2BAMD1%3A2004", "flavor=iec");
    assert_eq!(reply.status, 200);
    assert_eq!(chain["flavor"], "iec");
    assert_eq!(chain["relations"][0]["type"], "consolidates");
}

/// The chain rejection arms mirror `/resolve`: the unparseable input
/// is the structured 400 with the grammar-miss telemetry, the unknown
/// flavor names itself.
#[test]
fn chain_rejections_keep_the_v1_contract() {
    let reply = handle("GET", "/chain/%3F%3F%3F", "", NOW);
    assert_eq!(reply.status, 400);
    let failure: Value = serde_json::from_str(&reply.body).expect("structured");
    assert_eq!(failure["error_class"], "invalid");
    assert_eq!(failure["input"], "???");
    assert_eq!(reply.log_events.len(), 1, "the miss is telemetered");
    assert_eq!(reply.log_events[0]["context"], "chain");
    assert_eq!(reply.log_events[0]["input"], "???");

    let reply = handle(
        "GET",
        "/chain/IEC%2060335-1%3A2001",
        "flavor=nosuchflavor",
        NOW,
    );
    assert_eq!(reply.status, 400);
    let failure: Value = serde_json::from_str(&reply.body).expect("structured");
    assert_eq!(failure["error_class"], "unknown_flavor");
    assert_eq!(failure["flavor"], "nosuchflavor");

    let reply = handle("GET", "/chain/IEC%2060335-1%3A2001", "flavor=doi", NOW);
    assert_eq!(reply.status, 400);
    let failure: Value = serde_json::from_str(&reply.body).expect("structured");
    assert_eq!(failure["error_class"], "parse");

    // The reserved word with no identifier stays an unknown route.
    let (reply, _) = get("/chain");
    assert_eq!(reply.status, 404);
}

/// Malformed percent-encoding is a structured 400 (`bad_request`).
#[test]
fn malformed_encoding_is_a_structured_400() {
    for path in ["/parse/%ZZ", "/parse/%0", "/parse/%E2%82"] {
        let (reply, failure) = get(path);
        assert_eq!(reply.status, 400, "{path}");
        assert_eq!(failure["error_class"], "bad_request", "{path}");
        assert!(reply.log_events.is_empty(), "no miss on a bad request");
    }
}

/// Multi-byte UTF-8 identifiers survive the path round trip (the
/// decoder rebuilds the bytes before the UTF-8 check).
#[test]
fn multibyte_identifiers_round_trip() {
    let (_, report) = get("/parse/IHO%20C-13%201.0.0");
    assert_eq!(report["input"], "IHO C-13 1.0.0");
    assert_eq!(report["flavor"], "iho");
    // No flavor parses a CJK spelling; the structured error echoes
    // the decoded identifier exactly.
    let (reply, failure) = get("/parse/%E6%A0%87%E5%87%86%20%3F%3F");
    assert_eq!(reply.status, 400);
    assert_eq!(failure["input"], "标准 ??");
    assert_miss(&reply, "标准 ??", "parse");
}

// ---------------------------------------------------------------------------
// the corpus sweep
// ---------------------------------------------------------------------------

/// Every vendored slice: the accept rows answer 200 and the reject
/// rows answer structured 400s under their own named flavor (never a
/// 500, never a panic), with a miss event per rejection. The rows pin
/// their flavor because detection is cross-flavor — a bare document
/// number may honestly detect under a different flavor, and the row
/// is a statement about ITS flavor.
#[test]
fn the_corpus_sweeps_through_the_endpoint_layer() {
    let mut walked_accepts = 0usize;
    let mut walked_rejects = 0usize;
    for flavor in pubid::conformance::VENDORED_CORPORA {
        let Some(Ok(corpus)) = pubid::conformance::vendored_corpus(flavor) else {
            continue;
        };
        let mut flavor_accepts = 0usize;
        for case in corpus
            .positives
            .iter()
            .filter(|case| !case.expect_error && !case.quarantined && !case.render_unreparseable)
        {
            let Some(input) = case.human.as_deref() else {
                continue;
            };
            if flavor_accepts >= SWEEP_CAP {
                break;
            }
            let (reply, document) =
                get_query(&format!("/{}", encode(input)), &format!("flavor={flavor}"));
            assert_eq!(
                reply.status, 200,
                "{} accept row must answer 200: {} {}",
                flavor, case.id, input
            );
            assert_eq!(document["parse_ok"], true, "{} {} parses", flavor, case.id);
            assert!(
                reply.log_events.is_empty(),
                "{} {} answered; no miss",
                flavor,
                case.id
            );
            walked_accepts += 1;
            flavor_accepts += 1;
        }
        let mut flavor_rejects = 0usize;
        for case in corpus.negatives.iter() {
            let Some(input) = case.input.as_deref() else {
                continue;
            };
            if input.is_empty() {
                continue; // the bare route reads "" as the health root
            }
            if flavor_rejects >= SWEEP_CAP {
                break;
            }
            let (reply, failure) =
                get_query(&format!("/{}", encode(input)), &format!("flavor={flavor}"));
            assert_eq!(
                reply.status, 400,
                "{} reject row must be a structured 400: {} {} ({})",
                flavor, case.id, input, reply.body
            );
            assert!(
                failure["error_class"] == "parse" || failure["error_class"] == "invalid",
                "{} {} a stable class: {} ({})",
                flavor,
                case.id,
                failure["error_class"],
                reply.body
            );
            assert!(
                !reply.log_events.is_empty(),
                "{} {} the rejection emits the miss",
                flavor,
                case.id
            );
            walked_rejects += 1;
            flavor_rejects += 1;
        }
    }
    assert!(
        walked_accepts > 500,
        "the sweep walks the fleet, got {walked_accepts}"
    );
    assert!(
        walked_rejects > 20,
        "the sweep walks the negatives, got {walked_rejects}"
    );
}

/// The pubid-scheme URN (pubid#808): every identifier endpoint decodes a
/// canonical `urn:pubid:` input through the shared codec.
#[test]
fn pubid_urn_inputs_decode_on_every_endpoint() {
    let urn = "urn:pubid:iso:is:9001:year-2015";
    let (reply, body) = get(&format!("/parse/{urn}"));
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["flavor"], "iso");
    assert_eq!(body["human"], "ISO 9001:2015");
    assert_eq!(body["type"], "pubid:iso:international-standard");

    let (reply, body) = get(&format!("/{urn}"));
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["human"], "ISO 9001:2015");
    assert_eq!(body["parse_ok"], true);

    let (reply, body) = get(&format!("/validate/{urn}"));
    assert_eq!(reply.status, 200);
    assert_eq!(body["parse_ok"], true);
    assert_eq!(body["flavor"], "iso");

    // /resolve needs a flavor the attested URL table maps: an IETF RFC
    // decodes and lands on its attested rfc-editor page.
    let (reply, body) = get("/resolve/urn:pubid:ietf:rfc:9110");
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["flavor"], "ietf");
    assert_eq!(body["url"], "https://www.rfc-editor.org/rfc/rfc9110.html");

    let (reply, body) = get(&format!("/urn/{urn}"));
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["flavor"], "iso");

    let (reply, body) = get_query(&format!("/parse/{urn}"), "flavor=iso");
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(body["flavor"], "iso");
    let (reply, body) = get_query(&format!("/parse/{urn}"), "flavor=bsi");
    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(body["error_class"], "invalid");

    let (reply, body) = get("/parse/urn:pubid:iso:is:9001:year-9999:year-2015");
    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(body["error_class"], "invalid");
    let (reply, body) = get("/parse/urn:pubid:nope:is:1");
    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(body["error_class"], "invalid");
}
