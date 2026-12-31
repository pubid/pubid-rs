//! The pubid resolution service: identifier → parse + canonical
//! publisher URL over HTTP, deployable to Cloudflare Workers
//! (pubid-rs#31, the relaton-api-js deployment pattern: any org can
//! self-deploy the worker, no central service to depend on).
//!
//! A thin HTTP layer over `pubid` — every parse runs through the
//! same checksum-verified PARG artifacts and the same flavor layer the
//! CLI, the MCP server, the wasm target and the conformance runner
//! use. No grammar logic lives here: the artifact is the contract
//! (the embedded, checksum-verified envelopes `pubid` vendors, see
//! `/pins.yaml`), the resolver mappings are `pubid`'s embedded
//! `data/resolver.json` table, and the JSON shapes are the MCP tool
//! shapes verbatim (one contract, four surfaces: CLI `--json` / MCP /
//! wasm / HTTP).
//!
//! # The architecture (why the core is worker-free)
//!
//! The entire HTTP contract lives in [`handle`] — a pure function from
//! `(method, path, query, now)` to a [`Reply`] (status, JSON body,
//! telemetry events) that touches no runtime type. The Workers glue
//! ([`worker_glue`]) is a thin `#[worker::event(fetch)]` wrapper that
//! converts the runtime `Request` into those four arguments and the
//! [`Reply`] back into a `Response`. The split is forced by the
//! platform: the `worker` crate's `Request`/`Response` types are
//! wasm-bindgen backed and *panic* when driven off wasm, so the
//! endpoint suite runs against the pure core (`cargo test`, native)
//! and the glue stays small enough to review by eye.
//!
//! # The endpoints
//!
//! - `GET /{identifier}` — the full document: the typed parse
//!   (`hash`, `human`), the URN/MRN forms, the `parse_ok` verdict and
//!   the resolver mapping (canonical publisher URL + attested DOI)
//!   under `resolve`
//! - `GET /parse/{identifier}` — parse-only (no resolver data)
//! - `GET /urn/{identifier}` — the URN/MRN form; `?scheme=urn|mrn`
//!   demands a namespace class
//! - `GET /detect/{identifier}` — every ported flavor that accepts
//!   the input (an empty array is an answer, not a failure)
//! - `GET /validate/{identifier}` — the `parse_ok` verdict document
//!   (always 200; the verdict is the answer)
//! - `GET /resolve/{identifier}` — the resolver document
//! - `GET /flavors` — the flavor inventory
//! - `GET /openapi.json` — this service's OpenAPI 3.1 document
//! - `GET /health` (and `GET /`) — service metadata: the crate
//!   version, the commit it was built from, the resolver table
//!   version, the flavor inventory and the vendored-artifact receipts
//!   (the corpus provenance)
//! - `GET /chain/{identifier}` — the **v2 contract, live**: the
//!   live-edition chain over the document graph (pubid#806) — the
//!   edges the identifier states itself (the parse-time derivation)
//!   plus the attested edges the embedded dataset (the testsuite
//!   relations rows) recalls, ordered into the walk whose last
//!   replacement/consolidation is the current edition; an input with
//!   no attested edges answers an empty chain (an answer, not a
//!   failure)
//!
//! The identifier is everything after the endpoint segment, raw
//! slashes included: `GET /doi:10.1000/182` and
//! `GET /doi:10.1000%2F182` are the same request. The first path
//! segment is reserved when it names an endpoint (`parse`, `urn`,
//! `detect`, `validate`, `resolve`, `flavors`, `openapi.json`,
//! `health`, `chain`); no ported flavor owns an identifier spelling
//! with those leading segments.
//!
//! # The status codes
//!
//! | code | when |
//! | ---- | ---- |
//! | 200 | the endpoint answered (including `validate` negatives, an empty `detect` and an edge-less `chain`) |
//! | 400 | the request or the identifier cannot be served: unparseable input (`parse`/`invalid` classes, with the Integer `position` when the grammar names one), `unknown_flavor`, `ambiguous`, `scheme_mismatch`, malformed percent-encoding (`bad_request`) |
//! | 404 | the representation does not exist: `unknown_route`, `unmapped` (parsed, but the resolver table carries no attested mapping), `not_urn` (the flavor emits no URN) |
//! | 405 | not a GET/HEAD request |
//! | 500 | internal (a contract bug; every payload is still structured JSON) |
//!
//! Every body is `application/json`; every error carries a stable
//! `error_class` and a human `error`, mirroring the MCP error
//! contract (`parse`, `invalid`, `unknown_flavor`, `ambiguous`,
//! `artifact`, `unmapped`, `not_urn`, `scheme_mismatch`, plus the
//! HTTP-level `unknown_route`, `method_not_allowed`, `bad_request`).
//!
//! # The telemetry (the grammar-miss consumer loop)
//!
//! On every identifier-level rejection (the `parse_ok: false` verdict
//! of `/validate`, and the `parse`/`invalid` error classes of the
//! other identifier endpoints), the handler appends one
//! `pubid-grammar-miss/v1` event (pubid-grammar `docs/
//! TELEMETRY-INTAKE.md`) to [`Reply::log_events`]: `{input, consumer,
//! context, timestamp}`, the input carried exactly as received. The
//! Workers glue logs each event with `console.log` — Workers Logpush
//! captures the JSONL lines and the intake pipeline
//! (`rake telemetry:triage`) consumes them — and, best-effort, never
//! lets a telemetry failure affect the response. `/detect` emits no
//! miss: an empty hit list is its documented answer, not a resolution
//! failure.

use pubid::conformance::{flavor_impl, implemented_flavors, Identifier};
use serde_json::{json, Value};

use parsanol::PargError;

/// The OpenAPI 3.1 document served at `/openapi.json` (kept as a
/// checked-in file so the contract review sees the API diff; the
/// suite asserts it stays in lockstep with the router).
const OPENAPI_JSON: &str = include_str!("openapi.json");

/// The telemetry consumer name this service emits under (the
/// `consumer` field of the miss records).
const CONSUMER: &str = "pubid-resolver";

// ---------------------------------------------------------------------------
// The reply
// ---------------------------------------------------------------------------

/// One HTTP answer: the status, the JSON body and the best-effort
/// telemetry events (the glue logs each one; the suite asserts on
/// them directly).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The HTTP status code.
    pub status: u16,
    /// The JSON body (`application/json` always).
    pub body: String,
    /// The `pubid-grammar-miss/v1` events the glue logs (one JSONL
    /// line per event).
    pub log_events: Vec<Value>,
}

impl Reply {
    /// A JSON reply with no telemetry.
    fn json(status: u16, payload: &Value) -> Self {
        Self {
            status,
            body: serde_json::to_string(payload).unwrap_or_else(|_| {
                // Serialization of a `json!` value cannot fail; the
                // arm keeps the contract (every body is JSON) even
                // then.
                "{\"error_class\":\"internal\",\"error\":\"reply serialization failed\"}".into()
            }),
            log_events: Vec::new(),
        }
    }

    /// Attach the telemetry events.
    fn with_events(mut self, events: Vec<Value>) -> Self {
        self.log_events = events;
        self
    }
}

// ---------------------------------------------------------------------------
// The router
// ---------------------------------------------------------------------------

/// The endpoint keywords reserved as the first path segment. The bare
/// `/{identifier}` route claims everything else.
const ENDPOINTS: [&str; 6] = ["parse", "urn", "detect", "validate", "resolve", "chain"];
/// The metadata routes (no identifier argument).
const META: [&str; 3] = ["flavors", "openapi.json", "health"];

/// Handle one request: the pure HTTP contract. `path` is the
/// percent-encoded path (`/parse/XEP%200004`), `query` the raw query
/// string without the `?`, `now` the request time as an ISO8601
/// string (the miss records carry it verbatim).
#[allow(clippy::too_many_lines)]
pub fn handle(method: &str, path: &str, query: &str, now: &str) -> Reply {
    let method = method.to_ascii_uppercase();
    if method != "GET" && method != "HEAD" {
        return Reply::json(
            405,
            &json!({
                "error_class": "method_not_allowed",
                "error": format!("the service answers GET (and HEAD); {method} is not routable"),
                "method": method,
            }),
        );
    }
    if path == "/" {
        return health();
    }
    let segments: Vec<&str> = path.strip_prefix('/').unwrap_or(path).split('/').collect();
    let head = segments[0];
    let rest_raw = segments[1..].join("/");

    // The identifier endpoints: a reserved first segment plus a
    // non-empty tail.
    if ENDPOINTS.contains(&head) && segments.len() >= 2 && !rest_raw.is_empty() {
        let encoded = match percent_decode(&rest_raw, false) {
            Ok(decoded) => decoded,
            Err(detail) => return bad_request(&detail),
        };
        let flavor = query_string(query, "flavor");
        let scheme = query_string(query, "scheme");
        return match head {
            "parse" => parse_endpoint(&encoded, flavor.as_deref(), "parse", now),
            "urn" => urn_endpoint(&encoded, flavor.as_deref(), scheme.as_deref(), now),
            "detect" => detect_endpoint(&encoded),
            "validate" => validate_endpoint(&encoded, flavor.as_deref(), now),
            "chain" => chain_endpoint(&encoded, flavor.as_deref(), now),
            _ => resolve_endpoint(&encoded, flavor.as_deref(), now),
        };
    }

    // The metadata routes, only without a tail (a tail is an unknown
    // route, never an identifier: the words are reserved).
    if META.contains(&head) {
        if segments.len() == 1 {
            return match head {
                "flavors" => flavors_endpoint(),
                "openapi.json" => Reply {
                    status: 200,
                    body: OPENAPI_JSON.to_string(),
                    log_events: Vec::new(),
                },
                _ => health(),
            };
        }
        return unknown_route(path);
    }

    // The chain route with no identifier is just an unknown route.
    if head == "chain" {
        return unknown_route(path);
    }

    // The bare route: the whole path is the identifier (raw slashes
    // included).
    let encoded = match percent_decode(segments.join("/").as_str(), false) {
        Ok(decoded) => decoded,
        Err(detail) => return bad_request(&detail),
    };
    let flavor = query_string(query, "flavor");
    document_endpoint(&encoded, flavor.as_deref(), now)
}

// ---------------------------------------------------------------------------
// The endpoints
// ---------------------------------------------------------------------------

/// `GET /parse/{identifier}`: the CLI `parse --json` shape, no
/// resolver data.
fn parse_endpoint(input: &str, flavor: Option<&str>, context: &str, now: &str) -> Reply {
    match parse_input(input, flavor) {
        Ok((flavor, identifier)) => Reply::json(200, &parse_report(input, flavor, identifier)),
        Err(payload) => rejected(input, flavor, payload, context, now),
    }
}

/// `GET /urn/{identifier}`: the CLI `urn --json` shape; the
/// `?scheme=` demand turns a mismatch into a 400.
fn urn_endpoint(input: &str, flavor: Option<&str>, scheme: Option<&str>, now: &str) -> Reply {
    let (flavor, identifier) = match parse_input(input, flavor) {
        Ok(parsed) => parsed,
        Err(payload) => return rejected(input, flavor, payload, "urn", now),
    };
    let type_tag = type_tag(&identifier);
    let Some(urn) = identifier.to_urn() else {
        return Reply::json(
            404,
            &json!({
                "input": input,
                "flavor": flavor,
                "type": type_tag,
                "error_class": "not_urn",
                "error": format!("flavor {flavor} emits no URN for this identifier ({type_tag})"),
            }),
        );
    };
    let actual = urn_scheme(&urn);
    if let Some(requested) = scheme {
        if requested != actual {
            return Reply::json(
                400,
                &json!({
                    "input": input,
                    "flavor": flavor,
                    "type": type_tag,
                    "requested_scheme": requested,
                    "actual_scheme": actual,
                    "urn": urn,
                    "error_class": "scheme_mismatch",
                    "error": format!(
                        "flavor {flavor} emits a {actual} identifier; {requested} was requested"
                    ),
                }),
            );
        }
    }
    Reply::json(
        200,
        &json!({
            "input": input,
            "flavor": flavor,
            "type": type_tag,
            "urn": urn,
            "urn_scheme": actual,
        }),
    )
}

/// `GET /detect/{identifier}`: every ported flavor that accepts the
/// input (empty is an answer; no telemetry — nothing was unresolved,
/// the caller asked for the hit list).
fn detect_endpoint(input: &str) -> Reply {
    let hits: Vec<String> = pubid::accepting_flavors(input)
        .into_iter()
        .map(str::to_string)
        .collect();
    Reply::json(
        200,
        &Value::Array(hits.into_iter().map(Value::String).collect()),
    )
}

/// `GET /validate/{identifier}`: the `parse_ok` verdict document,
/// always 200. A negative verdict emits the miss event.
fn validate_endpoint(input: &str, flavor: Option<&str>, now: &str) -> Reply {
    let (payload, miss) = verdict(input, flavor, now);
    Reply::json(200, &payload).with_events(miss)
}

/// `GET /resolve/{identifier}`: the CLI `resolve --json` shape. A
/// parsed input the table does not map is a 404 (`unmapped`).
fn resolve_endpoint(input: &str, flavor: Option<&str>, now: &str) -> Reply {
    match pubid::resolve(input, flavor) {
        Ok(resolved) => Reply::json(
            200,
            &json!({
                "input": input,
                "flavor": resolved.flavor,
                "type": resolved.type_tag,
                "url": resolved.url,
                "alternates": resolved.alternates,
                "doi": resolved.doi,
                "doi_url": resolved.doi_url,
                "source": resolved.source,
            }),
        ),
        Err(pubid::ResolveError::UnknownFlavor { name }) => Reply::json(
            400,
            &json!({
                "input": input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!(
                    "unimplemented flavor {name:?} (ported: {})",
                    ported_flavors()
                ),
                "ported": implemented_flavors()
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            }),
        ),
        Err(pubid::ResolveError::Rejected { error, .. }) => rejected(
            input,
            None,
            parse_failure(input, None, &error),
            "resolve",
            now,
        ),
        Err(pubid::ResolveError::Ambiguous { flavors }) => Reply::json(
            400,
            &json!({
                "input": input,
                "error_class": "ambiguous",
                "error": format!(
                    "ambiguous input ({}); name a flavor",
                    flavors.join(", ")
                ),
                "flavors": flavors,
            }),
        ),
        Err(err @ pubid::ResolveError::Unmapped { .. }) => {
            let message = err.to_string();
            let pubid::ResolveError::Unmapped { flavor, type_tag } = err else {
                unreachable!("the pattern bound the Unmapped variant")
            };
            Reply::json(
                404,
                &json!({
                    "input": input,
                    "flavor": flavor,
                    "type": type_tag,
                    "error_class": "unmapped",
                    "error": message,
                }),
            )
        }
        Err(err) => Reply::json(
            500,
            &json!({
                "input": input,
                "error_class": "render",
                "error": err.to_string(),
            }),
        ),
    }
}

/// `GET /{identifier}`: the full document — the typed parse, the
/// URN/MRN forms, the `parse_ok` verdict and the resolver mapping
/// (or its structured absence) under `resolve`.
fn document_endpoint(input: &str, flavor: Option<&str>, now: &str) -> Reply {
    let (flavor, identifier) = match parse_input(input, flavor) {
        Ok(parsed) => parsed,
        Err(payload) => return rejected(input, flavor, payload, "/{identifier}", now),
    };
    let resolve_input = if pubid::is_pubid_urn(input) {
        identifier.to_human()
    } else {
        input.to_string()
    };
    let mut document = parse_report(input, flavor.clone(), identifier);
    document["parse_ok"] = json!(true);
    match pubid::resolve(&resolve_input, Some(&flavor)) {
        Ok(resolved) => {
            document["resolve"] = json!({
                "url": resolved.url,
                "alternates": resolved.alternates,
                "doi": resolved.doi,
                "doi_url": resolved.doi_url,
                "source": resolved.source,
            });
            document["resolve_error"] = json!(null);
        }
        Err(err @ pubid::ResolveError::Unmapped { .. }) => {
            let message = err.to_string();
            let pubid::ResolveError::Unmapped { flavor, type_tag } = err else {
                unreachable!("the pattern bound the Unmapped variant")
            };
            document["resolve"] = json!(null);
            document["resolve_error"] = json!({
                "flavor": flavor,
                "type": type_tag,
                "error_class": "unmapped",
                "error": message,
            });
        }
        Err(err) => {
            document["resolve"] = json!(null);
            document["resolve_error"] = json!({
                "error_class": "render",
                "error": err.to_string(),
            });
        }
    }
    Reply::json(200, &document)
}

/// `GET /chain/{identifier}`: the live-edition chain (the v2
/// contract, pubid#806). The document carries the parse (the same
/// `hash`/`origin` forms the other endpoints emit), the edges the
/// identifier states itself (`relations`, the parse-time derivation),
/// the attested edges the embedded dataset recalls (`incoming`, each
/// with its holder and dataset position), the ordered walk (`chain`)
/// and the edition the walk names live (`current`). The shapes are
/// the CLI `chain --json` / the MCP `pubid_chain` / the wasm
/// `pubid_chain` shapes verbatim (one contract, four surfaces). The
/// rejection arms mirror `/resolve` — a structured 400 with the
/// grammar-miss telemetry, never a silent empty answer for an
/// unparseable input.
fn chain_endpoint(input: &str, flavor: Option<&str>, now: &str) -> Reply {
    match pubid::graph::chain(input, flavor) {
        Ok(doc) => Reply::json(
            200,
            &json!({
                "input": input,
                "flavor": doc.flavor,
                "type": doc.type_tag,
                "hash": doc.hash,
                "origin": {
                    "human": doc.origin.human,
                    "urn": doc.origin.urn,
                },
                "relations": doc.relations,
                "incoming": doc
                    .incoming
                    .iter()
                    .map(|edge| {
                        json!({
                            "holder": {
                                "human": edge.holder.human,
                                "urn": edge.holder.urn,
                            },
                            "flavor": edge.flavor,
                            "edge": edge.edge,
                            "position": edge.position,
                        })
                    })
                    .collect::<Vec<_>>(),
                "chain": doc
                    .chain
                    .iter()
                    .map(|link| {
                        json!({
                            "node": {
                                "human": link.node.human,
                                "urn": link.node.urn,
                            },
                            "flavor": link.flavor,
                            "edge_type": link.edge_type,
                        })
                    })
                    .collect::<Vec<_>>(),
                "current": {
                    "human": doc.current.human,
                    "urn": doc.current.urn,
                },
                "graph_version": pubid::graph_version(),
            }),
        ),
        Err(pubid::ResolveError::UnknownFlavor { name }) => Reply::json(
            400,
            &json!({
                "input": input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!(
                    "unimplemented flavor {name:?} (ported: {})",
                    ported_flavors()
                ),
                "ported": implemented_flavors()
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            }),
        ),
        Err(pubid::ResolveError::Rejected { error, .. }) => rejected(
            input,
            flavor,
            parse_failure(input, flavor.map(str::to_string), &error),
            "chain",
            now,
        ),
        Err(pubid::ResolveError::Ambiguous { flavors }) => Reply::json(
            400,
            &json!({
                "input": input,
                "error_class": "ambiguous",
                "error": format!(
                    "ambiguous input ({}); name a flavor",
                    flavors.join(", ")
                ),
                "flavors": flavors,
            }),
        ),
        Err(err) => Reply::json(
            500,
            &json!({
                "input": input,
                "error_class": "render",
                "error": err.to_string(),
            }),
        ),
    }
}

/// `GET /flavors`: the ported flavor inventory, canonical order.
fn flavors_endpoint() -> Reply {
    Reply::json(
        200,
        &Value::Array(
            implemented_flavors()
                .into_iter()
                .map(str::to_string)
                .map(Value::String)
                .collect(),
        ),
    )
}

/// The commit this worker was built from: `build.sh` (the wrangler
/// build command) stamps `PUBID_BUILD_SHA` at compile time, with a
/// `-dirty` suffix when the tree carried changes. `None` when the
/// crate was built without the stamp (the test build, a plain
/// `cargo build`), so a deployed service always names its commit and
/// a local one says so.
fn build_sha() -> Option<&'static str> {
    option_env!("PUBID_BUILD_SHA").filter(|sha| !sha.is_empty())
}

/// `GET /health` (and `GET /`): the service metadata — the version,
/// the commit it was built from, the resolver table version, the
/// flavor inventory and the vendored-artifact receipts (the corpus
/// provenance), plus the v2 seam declaration.
fn health() -> Reply {
    let mut receipts = serde_json::Map::new();
    for flavor in implemented_flavors() {
        let Some(Ok(artifact)) = pubid::artifact::flavor_artifact(flavor) else {
            continue;
        };
        receipts.insert(
            flavor.to_string(),
            json!({
                "checksum": artifact.checksum(),
                "semantics_hash": artifact.semantics_hash(),
                "grammar_name": artifact.grammar_name(),
                "version": artifact.version(),
            }),
        );
    }
    Reply::json(
        200,
        &json!({
            "service": CONSUMER,
            "version": env!("CARGO_PKG_VERSION"),
            "build_sha": build_sha(),
            "resolver_table_version": pubid::resolver_version(),
            "flavors": implemented_flavors()
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>(),
            "artifact_receipts": Value::Object(receipts),
            "live_edition_chain": {
                "status": "live",
                "endpoint": "/chain/{identifier}",
                "graph_version": pubid::graph_version(),
                "graph_entries": pubid::graph_entry_count(),
            },
        }),
    )
}

// ---------------------------------------------------------------------------
// The verdict (the validate semantics, the MCP mirror)
// ---------------------------------------------------------------------------

/// The `parse_ok` verdict payload plus its miss event (empty on a
/// positive verdict): the mirror of the MCP `pubid_validate` arms.
#[allow(clippy::option_if_let_else)]
fn verdict(input: &str, flavor: Option<&str>, now: &str) -> (Value, Vec<Value>) {
    if pubid::is_pubid_urn(input) {
        return match pubid::urn_identifier_for(input, flavor) {
            Ok((name, _)) => (
                json!({
                    "input": input,
                    "flavor": name,
                    "parse_ok": true,
                }),
                Vec::new(),
            ),
            Err(err) => {
                let payload = match flavor {
                    Some(name) => parse_failure_verdict(input, name, &err),
                    None => json!({
                        "input": input,
                        "flavor": Value::Null,
                        "parse_ok": false,
                        "error_class": error_code(&err),
                        "error": err.to_string(),
                    }),
                };
                let miss = verdict_miss(&payload, input, "validate", now);
                (payload, miss)
            }
        };
    }
    match flavor {
        Some(name) => {
            let Some(impl_) = flavor_impl(name) else {
                return (
                    json!({
                        "input": input,
                        "flavor": name,
                        "error_class": "unknown_flavor",
                        "error": format!(
                            "unimplemented flavor {name:?} (ported: {})",
                            ported_flavors()
                        ),
                        "ported": implemented_flavors()
                            .into_iter()
                            .map(str::to_string)
                            .collect::<Vec<_>>(),
                    }),
                    Vec::new(),
                );
            };
            match impl_.parse(input) {
                Ok(_) => (
                    json!({
                        "input": input,
                        "flavor": name,
                        "parse_ok": true,
                    }),
                    Vec::new(),
                ),
                Err(err) => {
                    let payload = parse_failure_verdict(input, name, &err);
                    let miss =
                        verdict_miss(&payload, input, &format!("validate?flavor={name}"), now);
                    (payload, miss)
                }
            }
        }
        None => match pubid::detect_identifier(input) {
            Ok((flavor, _)) => (
                json!({
                    "input": input,
                    "flavor": flavor,
                    "parse_ok": true,
                }),
                Vec::new(),
            ),
            // Detection is ambiguous but the input parses: still
            // valid, the owner is just not unique.
            Err(pubid::ResolveError::Ambiguous { flavors }) => (
                json!({
                    "input": input,
                    "flavor": Value::Null,
                    "parse_ok": true,
                    "ambiguous": flavors,
                }),
                Vec::new(),
            ),
            Err(pubid::ResolveError::Rejected { flavor: None, .. }) => {
                match deepest_failure(input) {
                    Some((flavor, err)) => {
                        let payload = parse_failure_verdict(input, &flavor, &err);
                        let miss = verdict_miss(&payload, input, "validate", now);
                        (payload, miss)
                    }
                    None => {
                        let payload = json!({
                            "input": input,
                            "parse_ok": false,
                            "error_class": "invalid",
                            "error": "no ported flavor parses the input",
                        });
                        let miss = verdict_miss(&payload, input, "validate", now);
                        (payload, miss)
                    }
                }
            }
            Err(pubid::ResolveError::Rejected {
                flavor: Some(flavor),
                error,
            }) => {
                let payload = parse_failure_verdict(input, &flavor, &error);
                let miss = verdict_miss(&payload, input, "validate", now);
                (payload, miss)
            }
            Err(err) => (
                json!({
                    "input": input,
                    "error_class": "internal",
                    "error": err.to_string(),
                }),
                Vec::new(),
            ),
        },
    }
}

/// The miss event of a negative verdict, read straight off the
/// payload (`parse_ok: false` verdicts emit; the context names the
/// endpoint shape).
fn verdict_miss(payload: &Value, input: &str, context: &str, now: &str) -> Vec<Value> {
    if payload["parse_ok"] == json!(false)
        && (payload["error_class"] == json!("parse") || payload["error_class"] == json!("invalid"))
    {
        vec![miss_event(input, context, now)]
    } else {
        Vec::new()
    }
}

/// The invalid verdict payload: the error class plus the position
/// when the grammar names one (Integers per the #804 retention
/// contract).
fn parse_failure_verdict(input: &str, flavor: &str, err: &pubid::Error) -> Value {
    let mut payload = json!({
        "input": input,
        "flavor": flavor,
        "parse_ok": false,
        "error_class": error_code(err),
        "error": err.to_string(),
    });
    if let Some(position) = failure_position(err) {
        payload["position"] = position;
    }
    payload
}

// ---------------------------------------------------------------------------
// The failure shaping (the MCP error contract, mirrored)
// ---------------------------------------------------------------------------

/// The request is served, the identifier is not: the payload becomes
/// the 400 body and (for the grammar-level classes) the miss event.
/// `context` names the endpoint the miss happened at.
fn rejected(input: &str, flavor: Option<&str>, payload: Value, context: &str, now: &str) -> Reply {
    let class = payload["error_class"].clone();
    let mut events = Vec::new();
    if class == json!("parse") || class == json!("invalid") {
        let context = match flavor {
            Some(name) => format!("{context}?flavor={name}"),
            None => context.to_string(),
        };
        events.push(miss_event(input, &context, now));
    }
    Reply::json(400, &payload).with_events(events)
}

/// The failure payload for a parse-path error, with the stable class
/// and the engine position when one exists.
fn parse_failure(input: &str, flavor: Option<String>, err: &pubid::Error) -> Value {
    let mut payload = json!({
        "input": input,
        "flavor": flavor,
        "error_class": error_code(err),
        "error": err.to_string(),
    });
    if let Some(position) = failure_position(err) {
        payload["position"] = position;
    }
    payload
}

/// The stable failure class of a `pubid` error (the wasm verdict
/// classes).
fn error_code(err: &pubid::Error) -> &'static str {
    match err {
        pubid::Error::Artifact(_) | pubid::Error::Io(_) => "artifact",
        pubid::Error::Parse(_) => "parse",
        pubid::Error::Urn(_)
        | pubid::Error::MissingAttribute { .. }
        | pubid::Error::InvalidHash { .. } => "invalid",
        pubid::Error::Corpus { .. } => "corpus",
        _ => "internal",
    }
}

/// The engine failure position of a rejected parse, when the grammar
/// names one: the `PargError::ParseWire` mirror. Integers per the gem
/// #804 retention contract (`Errors::ParseError` carries an optional
/// Integer position).
fn failure_position(err: &pubid::Error) -> Option<Value> {
    let pubid::Error::Parse(err) = err else {
        return None;
    };
    match err.as_ref() {
        PargError::ParseWire {
            offset,
            line,
            column,
            expected,
            ..
        } => Some(json!({
            "offset": offset,
            "line": line,
            "column": column,
            "expected": expected,
        })),
        _ => None,
    }
}

/// The deepest engine failure across every ported flavor: the closest
/// attempt (the grammar that got furthest into the string), first in
/// canonical flavor order on ties. `None` when no rejection carries a
/// position (all rejections are semantic).
fn deepest_failure(input: &str) -> Option<(String, pubid::Error)> {
    let mut best: Option<(usize, String, pubid::Error)> = None;
    for flavor in implemented_flavors() {
        let Some(impl_) = flavor_impl(flavor) else {
            continue;
        };
        let Err(err) = impl_.parse(input) else {
            continue;
        };
        let depth = match failure_position(&err) {
            Some(position) => position["offset"].as_u64().unwrap_or_default() as usize,
            None => 0,
        };
        let replace = match &best {
            None => true,
            Some((best_depth, _, _)) => depth > *best_depth,
        };
        if replace {
            best = Some((depth, flavor.to_string(), err));
        }
    }
    best.map(|(_, flavor, err)| (flavor, err))
}

/// The shared parse path: the named flavor, or detection. `Err`
/// carries the failure payload (already shaped for the caller).
fn parse_input(input: &str, flavor: Option<&str>) -> Result<(String, Identifier), Value> {
    if pubid::is_pubid_urn(input) {
        return pubid::urn_identifier_for(input, flavor)
            .map_err(|err| parse_failure(input, flavor.map(str::to_string), &err));
    }
    match flavor {
        Some(name) => {
            let Some(impl_) = flavor_impl(name) else {
                return Err(json!({
                    "input": input,
                    "flavor": name,
                    "error_class": "unknown_flavor",
                    "error": format!(
                        "unimplemented flavor {name:?} (ported: {})",
                        ported_flavors()
                    ),
                    "ported": implemented_flavors()
                        .into_iter()
                        .map(str::to_string)
                        .collect::<Vec<_>>(),
                }));
            };
            impl_
                .parse(input)
                .map(|identifier| (name.to_string(), identifier))
                .map_err(|err| parse_failure(input, Some(name.to_string()), &err))
        }
        None => match pubid::detect_identifier(input) {
            Ok((flavor, identifier)) => Ok((flavor, identifier)),
            Err(pubid::ResolveError::Ambiguous { flavors }) => Err(json!({
                "input": input,
                "error_class": "ambiguous",
                "error": format!(
                    "ambiguous input ({}); name a flavor",
                    flavors.join(", ")
                ),
                "flavors": flavors,
            })),
            Err(pubid::ResolveError::Rejected { error, .. }) => {
                Err(parse_failure(input, None, &error))
            }
            Err(pubid::ResolveError::UnknownFlavor { name }) => Err(json!({
                "input": input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!(
                    "unimplemented flavor {name:?} (ported: {})",
                    ported_flavors()
                ),
                "ported": implemented_flavors()
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            })),
            Err(err) => Err(json!({
                "input": input,
                "error_class": "internal",
                "error": err.to_string(),
            })),
        },
    }
}

/// The parse report (the CLI `parse --json` shape).
fn parse_report(input: &str, flavor: String, identifier: Identifier) -> Value {
    let urn = identifier.to_urn();
    let urn_scheme = urn.as_deref().map(urn_scheme);
    json!({
        "input": input,
        "flavor": flavor,
        "type": identifier
            .to_hash()
            .get("_type")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "hash": identifier.to_hash(),
        "human": identifier.to_human(),
        "urn": urn,
        "urn_scheme": urn_scheme,
    })
}

/// The `_type` wire tag of one parsed identifier.
fn type_tag(identifier: &Identifier) -> String {
    identifier
        .to_hash()
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// The ported flavor names, comma-joined (the message suffix every
/// `unknown_flavor` error carries).
fn ported_flavors() -> String {
    implemented_flavors()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ")
}

/// The URN namespace class of one emitted URN: `mrn` for the
/// `urn:mrn:` members, `urn` for the plain RFC 8141 forms (the CLI's
/// classification).
fn urn_scheme(urn: &str) -> &'static str {
    if urn.starts_with("urn:mrn:") {
        "mrn"
    } else {
        "urn"
    }
}

/// The `pubid-grammar-miss/v1` event (pubid-grammar
/// `docs/TELEMETRY-INTAKE.md`): the input exactly as received, the
/// consuming service, where the miss happened and the request time.
fn miss_event(input: &str, context: &str, now: &str) -> Value {
    json!({
        "input": input,
        "consumer": CONSUMER,
        "context": context,
        "timestamp": now,
    })
}

// ---------------------------------------------------------------------------
// The HTTP plumbing
// ---------------------------------------------------------------------------

/// A structured 400 for a malformed request (the percent-encoding
/// does not decode).
fn bad_request(detail: &str) -> Reply {
    Reply::json(
        400,
        &json!({
            "error_class": "bad_request",
            "error": format!("the request path is malformed: {detail}"),
        }),
    )
}

/// A structured 404 for a route the service does not serve.
fn unknown_route(path: &str) -> Reply {
    Reply::json(
        404,
        &json!({
            "error_class": "unknown_route",
            "error": format!(
                "no such route: {path} (the identifier endpoints are /parse, /urn, /detect, \
                 /validate, /resolve, /flavors, /openapi.json, /health, /chain and the bare \
                 /{{identifier}})"
            ),
        }),
    )
}

/// Decode a percent-encoded component; `plus_as_space` applies to
/// query strings only (paths carry literal `+`).
fn percent_decode(raw: &str, plus_as_space: bool) -> Result<String, String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let hex = bytes
                    .get(index + 1..index + 3)
                    .ok_or_else(|| "a truncated % escape".to_string())?;
                let high = hex_digit(hex[0]).ok_or_else(|| "an invalid % escape".to_string())?;
                let low = hex_digit(hex[1]).ok_or_else(|| "an invalid % escape".to_string())?;
                out.push(high * 16 + low);
                index += 3;
            }
            b'+' if plus_as_space => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "the decoded path is not UTF-8".to_string())
}

/// One hex digit (either case).
fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// One query parameter, decoded (`+` is a space in query strings).
/// Unknown parameters are ignored (forward compatibility, the same
/// tolerance the telemetry intake grants).
fn query_string(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .find_map(|pair| {
            let (key, value) = match pair.split_once('=') {
                Some((key, value)) => (key, value),
                None => (pair, ""),
            };
            if key != name {
                return None;
            }
            match percent_decode(value, true) {
                Ok(decoded) => Some(decoded),
                Err(_) => Some(String::new()),
            }
        })
}

// ---------------------------------------------------------------------------
// The Workers glue
// ---------------------------------------------------------------------------

/// The workerd entry: `#[worker::event(fetch)]` over the pure core.
/// The glue converts the runtime `Request` into the four core
/// arguments and the [`Reply`] back into a `Response`, logging the
/// telemetry events through `console.log` (Workers Logpush captures
/// the JSONL lines for the grammar-miss intake).
pub mod worker_glue {
    use super::{handle, Reply};
    use worker::{Request, Response};

    /// The request time as an ISO8601 string (the miss records carry
    /// it verbatim); wasm32 reads the runtime clock, native answers
    /// the epoch (the glue never runs there).
    #[cfg(target_arch = "wasm32")]
    fn iso_now() -> String {
        js_sys::Date::new_0().to_iso_string().into()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn iso_now() -> String {
        "1970-01-01T00:00:00Z".to_string()
    }

    /// Best-effort telemetry: each miss event becomes one
    /// `console.log` JSONL line. A logging failure never affects the
    /// response.
    #[cfg(target_arch = "wasm32")]
    fn emit(events: &[serde_json::Value]) {
        for event in events {
            if let Ok(line) = serde_json::to_string(event) {
                web_sys::console::log_1(&line.into());
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn emit(_events: &[serde_json::Value]) {}

    /// The fetch handler.
    #[worker::event(fetch)]
    async fn fetch(
        req: Request,
        _env: worker::Env,
        _ctx: worker::Context,
    ) -> worker::Result<Response> {
        #[cfg(target_arch = "wasm32")]
        console_error_panic_hook::set_once();
        let method = req.method().to_string();
        let url = req.url()?;
        let path = url.path().to_string();
        let query = url.query().unwrap_or_default().to_string();
        let Reply {
            status,
            body,
            log_events,
        } = handle(&method, &path, &query, &iso_now());
        emit(&log_events);
        let payload: serde_json::Value = serde_json::from_str(&body).unwrap_or_else(|_| {
            serde_json::json!({
                "error_class": "internal",
                "error": "reply serialization failed",
            })
        });
        let mut response = Response::from_json(&payload)?;
        if status != 200 {
            response = response.with_status(status);
        }
        Ok(response)
    }
}
