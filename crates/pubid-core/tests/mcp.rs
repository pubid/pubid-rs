//! The MCP tool tests: every tool through the real protocol layer —
//! a client and the pubid server over in-memory duplex transports —
//! asserting the CLI `--json` contract shapes, the #804 position
//! retention, and the tool inventory. The identifiers are real corpus
//! rows (the vendored testsuite slices and the resolver table's
//! attested examples); the negatives are the corpus reject rows.

#![cfg(feature = "mcp")]

use pubid::mcp::PubidMcpServer;
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, ProtocolVersion, Tool};
use rmcp::service::{ClientLifecycleMode, ClientServiceExt, RunningService};
use rmcp::{RoleClient, ServiceExt};
use serde_json::{json, Value};

/// The pipe capacity: comfortably above any tool payload.
const PIPE: usize = 64 * 1024;

/// A connected client over the pubid MCP server (the server task runs
/// over in-memory duplex pipes; both sides speak the real protocol,
/// negotiated at the current spec revision so `structuredContent`
/// carries arrays too — SEP-2106).
async fn connected() -> RunningService<RoleClient, ()> {
    // client → server: the client write half feeds the server read half
    let (c2s_client, c2s_server) = tokio::io::duplex(PIPE);
    // server → client: the server write half feeds the client read half
    let (s2c_server, s2c_client) = tokio::io::duplex(PIPE);

    // The server side runs concurrently: the RunningService is the
    // running server — hold it and wait (the same lifecycle as the
    // stdio main).
    tokio::spawn(async move {
        match PubidMcpServer.serve((c2s_server, s2c_server)).await {
            Ok(service) => {
                let _ = service.waiting().await;
            }
            Err(err) => eprintln!("the pubid MCP server failed to serve: {err:?}"),
        }
    });
    ().serve_with_lifecycle(
        (s2c_client, c2s_client),
        ClientLifecycleMode::Discover {
            preferred_versions: vec![ProtocolVersion::V_2026_07_28],
        },
    )
    .await
    .expect("the client initializes")
}

/// Call one tool with a JSON argument object.
async fn call(
    client: &RunningService<RoleClient, ()>,
    tool: &str,
    arguments: Value,
) -> CallToolResult {
    client
        .call_tool(
            CallToolRequestParams::new(tool.to_string()).with_arguments(
                arguments
                    .as_object()
                    .expect("arguments are an object")
                    .clone(),
            ),
        )
        .await
        .expect("the tool call answers")
}

/// The structured payload of a successful tool result: the
/// `structuredContent` and the first text block must agree.
fn payload(result: &CallToolResult) -> Value {
    assert_eq!(result.is_error, Some(false), "expected success: {result:?}");
    payload_of(result)
}

/// The structured payload of a tool-level error result.
fn error_payload(result: &CallToolResult) -> Value {
    assert_eq!(
        result.is_error,
        Some(true),
        "expected tool error: {result:?}"
    );
    payload_of(result)
}

/// Both carriers of one payload (structuredContent + the text block).
fn payload_of(result: &CallToolResult) -> Value {
    let text = match result.content.first() {
        Some(ContentBlock::Text(text)) => text.text.clone(),
        other => panic!("the first content block is text, got {other:?}"),
    };
    let from_text: Value =
        serde_json::from_str(&text).expect("the text block is one JSON document");
    match &result.structured_content {
        Some(structured) => assert_eq!(&from_text, structured, "both carriers agree"),
        None => panic!("structuredContent is present"),
    }
    from_text
}

/// The tool inventory (the list_tools receipt).
async fn list_tools(client: &RunningService<RoleClient, ()>) -> Vec<Tool> {
    client.list_all_tools().await.expect("tools listed")
}

// ---------------------------------------------------------------------------
// The inventory
// ---------------------------------------------------------------------------

/// `list_tools` exposes the seven tools, each read-only with an
/// `input`-schema'd first argument (pubid_parse shown; the rest carry
/// their documented parameters).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_tools_exposes_the_seven_read_only_tools() {
    let client = connected().await;
    let tools = list_tools(&client).await;
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    // The router lists the seven tools in canonical (sorted) order.
    assert_eq!(
        names,
        [
            "pubid_chain",
            "pubid_detect",
            "pubid_flavors",
            "pubid_parse",
            "pubid_resolve",
            "pubid_urn",
            "pubid_validate",
        ]
    );
    for tool in &tools {
        assert_eq!(
            tool.annotations.as_ref().and_then(|a| a.read_only_hint),
            Some(true),
            "{} is read-only",
            tool.name
        );
        assert!(tool.description.is_some(), "{} describes itself", tool.name);
    }
    let parse_schema = &tools
        .iter()
        .find(|tool| tool.name == "pubid_parse")
        .expect("pubid_parse listed")
        .input_schema;
    let properties = parse_schema
        .get("properties")
        .expect("the schema has properties");
    assert!(properties.get("input").is_some(), "input documented");
    assert!(properties.get("flavor").is_some(), "flavor documented");
}

/// `pubid_flavors` returns the ported flavor inventory (the canonical
/// sorted order, every name a valid `flavor` argument).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flavors_lists_the_ported_inventory() {
    let client = connected().await;
    let flavors = payload(&call(&client, "pubid_flavors", json!({})).await);
    assert!(flavors.is_array(), "an array: {flavors}");
    let names: Vec<&str> = flavors
        .as_array()
        .unwrap()
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()
        .expect("all names are strings");
    // The canonical order (sorted), the core corpus flavors present,
    // the later rounds too.
    assert_eq!(names, {
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted
    });
    for expected in ["doi", "ietf", "isbn", "iho", "iala", "xsf", "wmo"] {
        assert!(names.contains(&expected), "{expected} is ported: {names:?}");
    }
}

// ---------------------------------------------------------------------------
// pubid_parse
// ---------------------------------------------------------------------------

/// `pubid_parse` returns the CLI `parse --json` shape over a real
/// corpus row (doi.resource.0001).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parse_returns_the_cli_json_shape() {
    let client = connected().await;
    let report = payload(
        &call(
            &client,
            "pubid_parse",
            json!({ "input": "doi:10.1000/182" }),
        )
        .await,
    );
    assert_eq!(report["input"], "doi:10.1000/182");
    assert_eq!(report["flavor"], "doi");
    assert_eq!(report["type"], "pubid:doi:resource");
    assert_eq!(report["hash"]["prefix"], "10.1000");
    assert_eq!(report["hash"]["suffix"], "182");
    assert_eq!(report["human"], "doi:10.1000/182");
    assert_eq!(report["urn"], "urn:doi");
    assert_eq!(report["urn_scheme"], "urn");
}

/// Detection picks the flavor; a named flavor skips it; an
/// unimplemented flavor name is an `unknown_flavor` tool error
/// carrying the ported set.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parse_detection_named_flavor_and_unknown_flavor() {
    let client = connected().await;

    let report = payload(&call(&client, "pubid_parse", json!({ "input": "XEP 0004" })).await);
    assert_eq!(report["flavor"], "xsf");
    assert_eq!(report["type"], "pubid:xsf:xep");

    let report = payload(
        &call(
            &client,
            "pubid_parse",
            json!({ "input": "10.1000/182", "flavor": "doi" }),
        )
        .await,
    );
    assert_eq!(report["flavor"], "doi");
    assert_eq!(report["human"], "doi:10.1000/182");

    let failure = error_payload(
        &call(
            &client,
            "pubid_parse",
            json!({ "input": "X", "flavor": "nosuchflavor" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "unknown_flavor");
    assert_eq!(failure["flavor"], "nosuchflavor");
    let ported = failure["ported"].as_array().expect("the ported set");
    assert!(ported.contains(&json!("doi")), "doi is ported");
}

/// A rejected input is a tool-level error with the stable class and —
/// when a flavor is named and the grammar names one — the engine
/// failure position (Integers per the #804 retention contract),
/// riding both carriers. Without a flavor, the detection-level error
/// mirrors the CLI's report (no position: no flavor was attempted).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parse_rejection_carries_the_position() {
    let client = connected().await;

    // Detection-level rejection (the CLI's "no ported flavor parses
    // the input").
    let failure =
        error_payload(&call(&client, "pubid_parse", json!({ "input": "?? ?? ??" })).await);
    assert_eq!(failure["error_class"], "invalid");
    assert_eq!(failure["flavor"], Value::Null);
    assert_eq!(
        failure["error"],
        "invalid hash: no ported flavor parses the input"
    );

    // The named-flavor grammar rejection carries the position.
    let failure = error_payload(
        &call(
            &client,
            "pubid_parse",
            json!({ "input": "XEP abc", "flavor": "xsf" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "parse");
    assert_eq!(failure["flavor"], "xsf");
    let position = failure["position"]
        .as_object()
        .expect("the grammar names a position");
    // `XEP abc`: the grammar wants a digit at offset 4.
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
}

// ---------------------------------------------------------------------------
// pubid_urn
// ---------------------------------------------------------------------------

/// `pubid_urn` emits the RFC 8141 URN (xsf) and the `urn:mrn:` member
/// (iho C-13, the corpus capacity_building row).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn urn_emits_urn_and_mrn_forms() {
    let client = connected().await;

    let report = payload(&call(&client, "pubid_urn", json!({ "input": "XEP 0004" })).await);
    assert_eq!(report["urn"], "urn:xsf:xep:0004");
    assert_eq!(report["urn_scheme"], "urn");
    assert_eq!(report["flavor"], "xsf");

    let report = payload(&call(&client, "pubid_urn", json!({ "input": "IHO C-13 1.0.0" })).await);
    assert_eq!(report["urn"], "urn:mrn:iho:pub:cb:c13:1.0.0");
    assert_eq!(report["urn_scheme"], "mrn");
}

/// The `scheme` demand: a parsed identifier whose emission is the
/// other class is a `scheme_mismatch` tool error; a flavor that emits
/// no URN at all is `not_urn` (the ccsds language-face row).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn urn_scheme_demands_the_namespace_class() {
    let client = connected().await;

    let failure = error_payload(
        &call(
            &client,
            "pubid_urn",
            json!({ "input": "XEP 0004", "scheme": "mrn" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "scheme_mismatch");
    assert_eq!(failure["requested_scheme"], "mrn");
    assert_eq!(failure["actual_scheme"], "urn");

    let failure = error_payload(
        &call(
            &client,
            "pubid_urn",
            json!({ "input": "IHO C-13 1.0.0", "scheme": "urn" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "scheme_mismatch");
    assert_eq!(failure["requested_scheme"], "urn");
    assert_eq!(failure["actual_scheme"], "mrn");

    // The matching demand still answers.
    let report = payload(
        &call(
            &client,
            "pubid_urn",
            json!({ "input": "IHO C-13 1.0.0", "scheme": "mrn" }),
        )
        .await,
    );
    assert_eq!(report["urn_scheme"], "mrn");

    // The ccsds language face emits no URN (the reference raises;
    // mirrored, not papered over).
    let failure = error_payload(
        &call(
            &client,
            "pubid_urn",
            json!({
                "input": "CCSDS 551.1-O-2 - Russian Translated",
                "flavor": "ccsds",
            }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "not_urn");
    assert_eq!(failure["flavor"], "ccsds");
}

// ---------------------------------------------------------------------------
// pubid_detect
// ---------------------------------------------------------------------------

/// `pubid_detect` lists the accepting flavors honestly (the anchored
/// owner); an input nothing accepts is an empty array, not a failure. The
/// gb grammar reads only its own publisher codes since pubid#938, so the
/// permissive parse that used to be listed here is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn detect_lists_the_accepting_flavors() {
    let client = connected().await;

    let hits = payload(&call(&client, "pubid_detect", json!({ "input": "RFC 9110" })).await);
    let hits = hits.as_array().expect("an array");
    assert!(hits.contains(&json!("ietf")), "ietf accepts: {hits:?}");
    assert!(
        !hits.contains(&json!("gb")),
        "gb reads only its own publisher codes: {hits:?}"
    );

    let hits = payload(
        &call(
            &client,
            "pubid_detect",
            json!({ "input": "nothing accepts this ??" }),
        )
        .await,
    );
    assert_eq!(hits, json!([]), "empty detection is not a failure");
}

// ---------------------------------------------------------------------------
// pubid_resolve
// ---------------------------------------------------------------------------

/// `pubid_resolve` returns the CLI `resolve --json` shape with the
/// canonical URL, the DOI and the citation (the resolver table's
/// attested ietf RFC example).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resolve_returns_the_cli_json_shape() {
    let client = connected().await;
    let resolved = payload(&call(&client, "pubid_resolve", json!({ "input": "RFC 9110" })).await);
    assert_eq!(resolved["flavor"], "ietf");
    assert_eq!(resolved["type"], "pubid:ietf:rfc");
    assert_eq!(
        resolved["url"],
        "https://www.rfc-editor.org/rfc/rfc9110.html"
    );
    assert_eq!(resolved["doi"], "10.17487/RFC9110");
    assert_eq!(resolved["doi_url"], "https://doi.org/10.17487/RFC9110");
    assert_eq!(resolved["input"], "RFC 9110");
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

/// A parsed input the resolver table does not map is an `unmapped`
/// tool error naming the flavor and the `_type` (the ansi case: no
/// attested landing page).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resolve_unmapped_is_a_tool_error() {
    let client = connected().await;
    let failure = error_payload(
        &call(
            &client,
            "pubid_resolve",
            json!({ "input": "ANSI 802.3-2012", "flavor": "ansi" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "unmapped");
    assert_eq!(failure["flavor"], "ansi");
    assert_eq!(failure["type"], "pubid:ansi:standard");
}

// ---------------------------------------------------------------------------
// pubid_chain
// ---------------------------------------------------------------------------

/// `pubid_chain` returns the CLI `chain --json` / HTTP `/chain`
/// shape: the consolidations the dataset recalls for a base document
/// and the edition the walk names current.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chain_walks_the_live_edition_chain() {
    let client = connected().await;
    let chain = payload(
        &call(
            &client,
            "pubid_chain",
            json!({ "input": "IEC 60335-1:2001" }),
        )
        .await,
    );
    assert_eq!(chain["input"], "IEC 60335-1:2001");
    assert_eq!(chain["flavor"], "iec");
    assert_eq!(chain["origin"]["human"], "IEC 60335-1:2001");
    assert!(
        chain["incoming"].as_array().expect("incoming").len() >= 2,
        "the attested consolidated editions name the base"
    );
    assert_eq!(chain["chain"][0]["edge_type"], "origin");
    assert_eq!(
        chain["current"]["human"], "IEC 60335-1:2001+AMD1:2004+AMD2:2006",
        "the live edition is the deepest attested consolidation"
    );
    assert_eq!(chain["graph_version"], pubid::graph_version());

    // The wrapper states its own edge (the parse-time derivation).
    let wrapper = payload(
        &call(
            &client,
            "pubid_chain",
            json!({ "input": "EN 13250:2014+A1:2015" }),
        )
        .await,
    );
    assert_eq!(wrapper["relations"][0]["type"], "consolidates");
    assert_eq!(wrapper["current"]["human"], "EN 13250:2014+A1:2015");

    // An edge-less input answers an empty chain — an answer, not a
    // failure.
    let empty = payload(&call(&client, "pubid_chain", json!({ "input": "RFC 9110" })).await);
    assert_eq!(empty["chain"].as_array().expect("chain").len(), 1);
    assert_eq!(empty["current"]["human"], "RFC 9110");
}

/// The chain rejection arms keep the v1 tool contract.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chain_rejections_are_tool_errors() {
    let client = connected().await;
    let failure = error_payload(
        &call(
            &client,
            "pubid_chain",
            json!({ "input": "IEC 60335-1:2001", "flavor": "nosuchflavor" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "unknown_flavor");
    assert_eq!(failure["flavor"], "nosuchflavor");

    let failure = error_payload(&call(&client, "pubid_chain", json!({ "input": "???" })).await);
    assert_eq!(failure["error_class"], "invalid");
}

// ---------------------------------------------------------------------------
// pubid_validate
// ---------------------------------------------------------------------------

/// The `parse_ok` verdict: a corpus row validates with its flavor; a
/// corpus reject row fails with the error class and the Integer
/// position.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validate_positive_and_negative_verdicts() {
    let client = connected().await;

    let verdict = payload(
        &call(
            &client,
            "pubid_validate",
            json!({ "input": "doi:10.1000/182" }),
        )
        .await,
    );
    assert_eq!(verdict["parse_ok"], true);
    assert_eq!(verdict["flavor"], "doi");

    // The doi reject row doi.neg.malformed.0004 (`doi:10.1000/`).
    let verdict = payload(
        &call(
            &client,
            "pubid_validate",
            json!({ "input": "doi:10.1000/" }),
        )
        .await,
    );
    assert_eq!(verdict["parse_ok"], false);
    assert!(
        verdict["error_class"] == "parse" || verdict["error_class"] == "invalid",
        "a stable class: {}",
        verdict["error_class"]
    );
    if let Some(position) = verdict["position"].as_object() {
        for key in ["offset", "line", "column"] {
            assert!(
                position[key].is_i64() || position[key].is_u64(),
                "{key} is an Integer: {}",
                position[key]
            );
        }
    }

    // A named flavor pins the attempt: the grammar rejection at the
    // digit position.
    let verdict = payload(
        &call(
            &client,
            "pubid_validate",
            json!({ "input": "doi:10.1000/", "flavor": "doi" }),
        )
        .await,
    );
    assert_eq!(verdict["parse_ok"], false);
    assert_eq!(verdict["flavor"], "doi");
    assert_eq!(verdict["error_class"], "parse");
    let position = verdict["position"]
        .as_object()
        .expect("the grammar names a position");
    assert!(position["offset"].is_u64() || position["offset"].is_i64());
    assert!(position["column"].is_u64() || position["column"].is_i64());
}

/// A semantic rejection (the isbn checksum/length rows) validates as
/// `invalid` with no position — the grammar parsed, the flavor
/// semantics rejected.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validate_semantic_rejection_has_no_position() {
    let client = connected().await;
    let verdict = payload(
        &call(
            &client,
            "pubid_validate",
            json!({ "input": "ISBN 12345", "flavor": "isbn" }),
        )
        .await,
    );
    assert_eq!(verdict["parse_ok"], false);
    assert_eq!(verdict["flavor"], "isbn");
    assert_eq!(verdict["error_class"], "invalid");
    assert!(verdict["position"].is_null(), "no engine position");
}

/// An unimplemented flavor name is an `unknown_flavor` tool error,
/// never a parse_ok verdict.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validate_unknown_flavor_is_a_tool_error() {
    let client = connected().await;
    let failure = error_payload(
        &call(
            &client,
            "pubid_validate",
            json!({ "input": "RFC 9110", "flavor": "nosuchflavor" }),
        )
        .await,
    );
    assert_eq!(failure["error_class"], "unknown_flavor");
    let ported = failure["ported"].as_array().expect("the ported set");
    assert!(ported.contains(&json!("ietf")));
}
