//! pubid-mcp: pubid as [Model Context Protocol](https://modelcontextprotocol.io)
//! tools.
//!
//! A thin protocol layer over pubid-core — every parse runs through the
//! same checksum-verified PARG artifacts and the same flavor layer the
//! CLI, the wasm target and the conformance runner use. No grammar
//! logic lives here: the artifact is the contract, the envelopes are
//! the embedded, checksum-verified ones pubid-core vendors (see
//! `/pins.yaml`), the resolver mappings are pubid-core's embedded
//! `data/resolver.json` table, and each load re-verifies the envelope's
//! canonical sha256 through the parsanol engine.
//!
//! # The tools (one contract, three surfaces: CLI/MCP/wasm)
//!
//! Every tool returns the same JSON shapes as the pubid-cli `--json`
//! output, carried as both the result's `structuredContent` and its
//! first text block:
//!
//! - [`PubidMcpServer::pubid_parse`] — the typed components (the
//!   canonical hash), the canonical human form and the flavor: the CLI
//!   `parse --json` shape `{input, flavor, type, hash, human, urn,
//!   urn_scheme}`
//! - [`PubidMcpServer::pubid_urn`] — the URN/MRN form: the CLI
//!   `urn --json` shape `{input, flavor, type, urn, urn_scheme}`; a
//!   `scheme` argument (`urn`|`mrn`) turns a mismatch into a tool error
//! - [`PubidMcpServer::pubid_detect`] — the ported flavors that accept
//!   the input: the CLI `detect --json` shape (a JSON array; empty
//!   means nothing accepts, which is not a failure)
//! - [`PubidMcpServer::pubid_resolve`] — the canonical publisher URL,
//!   the alternates and the attested DOI (the resolver data): the CLI
//!   `resolve --json` shape `{input, flavor, type, url, alternates,
//!   doi, doi_url, source}`
//! - [`PubidMcpServer::pubid_chain`] — the live-edition chain over the
//!   document graph (pubid#806): the CLI `chain --json` / the HTTP
//!   `/chain` shape `{input, flavor, type, hash, origin, relations,
//!   incoming, chain, current, graph_version}`; an edge-less input is
//!   an answer (200-equivalent), not a failure
//! - [`PubidMcpServer::pubid_flavors`] — the flavor inventory: the
//!   ported flavor names as a JSON array (the `implemented_flavors()`
//!   mirror)
//! - [`PubidMcpServer::pubid_validate`] — the `parse_ok` verdict: a
//!   valid input carries the accepting flavor, an invalid one the
//!   error class plus the engine failure position (the gem #804
//!   retention contract: errors carry Integer positions)
//!
//! # The error contract
//!
//! A rejected input is a **tool-level** error result
//! (`CallToolResult::structured_error`, `is_error: true`) whose JSON
//! payload the caller can read:
//!
//! - `error_class` — the stable failure class: `parse` (the grammar
//!   rejected the input), `invalid` (the flavor semantics rejected the
//!   bound result), `unknown_flavor` (the named flavor is not ported),
//!   `ambiguous` (several flavors accept, none owns the input),
//!   `artifact` (an envelope failed to load or verify), `unmapped`
//!   (parsed, but the resolver table carries no attested mapping),
//!   `not_urn` (the flavor emits no URN for this identifier),
//!   `scheme_mismatch` (the emitted URN is not the requested scheme
//!   class)
//! - `error` — the human message
//! - `position` — present only when the grammar names one (the
//!   `PargError::ParseWire` mirror): `{offset, line, column}` as
//!   Integers plus the `expected` labels at that position
//!
//! The stdio binary lives in `src/main.rs` (`pubid-mcp`); the Workers
//! HTTP transport rides the resolution service (a later round).

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use serde::Deserialize;
use serde_json::{json, Value};

use pubid_core::conformance::{flavor_impl, implemented_flavors, Identifier};
use pubid_core::{detect_identifier, resolve, ResolveError};

// ---------------------------------------------------------------------------
// The tool parameter types (the JSON Schema carries the field docs)
// ---------------------------------------------------------------------------

/// The arguments of `pubid_parse` / `pubid_urn` / `pubid_resolve`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ParseParams {
    /// The identifier spelling (e.g. `RFC 9110`, `doi:10.1000/182`,
    /// `IHO C-13 1.0.0`).
    pub input: String,
    /// Parse through this named flavor only (e.g. `ietf`, `doi`).
    /// Without it, detection picks the flavor (ambiguous inputs are a
    /// tool error naming the candidates).
    pub flavor: Option<String>,
}

/// The arguments of `pubid_urn` beyond the shared ones: the requested
/// URN namespace class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum UrnScheme {
    /// The plain RFC 8141 URN forms (`urn:doi`, `urn:xsf:xep:0004`).
    Urn,
    /// The `urn:mrn:` member identifiers (the IHO/IALA/WMO guidance
    /// form).
    Mrn,
}

/// The arguments of `pubid_urn`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UrnParams {
    /// The identifier spelling (e.g. `XEP 0004`, `IHO C-13 1.0.0`).
    pub input: String,
    /// Parse through this named flavor only; without it, detection
    /// picks the flavor.
    pub flavor: Option<String>,
    /// Demand this URN namespace class: a parsed identifier whose
    /// emission is the other class is a `scheme_mismatch` tool error.
    pub scheme: Option<UrnScheme>,
}

/// The arguments of `pubid_detect`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DetectParams {
    /// The identifier spelling.
    pub input: String,
}

/// The arguments of `pubid_validate`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ValidateParams {
    /// The identifier spelling to check.
    pub input: String,
    /// Validate through this named flavor only; without it, the input
    /// is valid when any ported flavor accepts it.
    pub flavor: Option<String>,
}

// ---------------------------------------------------------------------------
// The wire helpers (the CLI's shapes, mirrored)
// ---------------------------------------------------------------------------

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

/// The stable failure class of a pubid-core error (the wasm verdict
/// classes).
fn error_code(err: &pubid_core::Error) -> &'static str {
    match err {
        pubid_core::Error::Artifact(_) | pubid_core::Error::Io(_) => "artifact",
        pubid_core::Error::Parse(_) => "parse",
        pubid_core::Error::MissingAttribute { .. } | pubid_core::Error::InvalidHash { .. } => {
            "invalid"
        }
        pubid_core::Error::Corpus { .. } => "corpus",
        _ => "internal",
    }
}

/// The engine failure position of a rejected parse, when the grammar
/// names one: the `PargError::ParseWire` mirror. Integers per the gem
/// #804 retention contract (`Errors::ParseError` carries an optional
/// Integer position).
fn failure_position(err: &pubid_core::Error) -> Option<Value> {
    let pubid_core::Error::Parse(err) = err else {
        return None;
    };
    match err {
        parsanol::PargError::ParseWire {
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
fn deepest_failure(input: &str) -> Option<(String, pubid_core::Error)> {
    let mut best: Option<(usize, String, pubid_core::Error)> = None;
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

/// The tool-level error result: the request was valid, the identifier
/// is not. The JSON payload rides both `structuredContent` and the
/// text block.
fn tool_error(payload: Value) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::structured_error(payload))
}

/// The successful result for one JSON payload.
fn tool_json(payload: Value) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::structured(payload))
}

/// The failure payload for a parse-path error, with the stable class
/// and the engine position when one exists.
fn parse_failure(input: &str, flavor: Option<String>, err: &pubid_core::Error) -> Value {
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

/// The shared parse path: the named flavor, or detection. `Err`
/// carries the failure payload (already shaped for the caller).
fn parse_input(input: &str, flavor: Option<&str>) -> Result<(String, Identifier), Value> {
    match flavor {
        Some(name) => {
            let Some(impl_) = flavor_impl(name) else {
                return Err(json!({
                    "input": input,
                    "flavor": name,
                    "error_class": "unknown_flavor",
                    "error": format!("unimplemented flavor {name:?} (ported: {})", ported_flavors()),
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
        None => match detect_identifier(input) {
            Ok((flavor, identifier)) => Ok((flavor, identifier)),
            Err(ResolveError::Ambiguous { flavors }) => Err(json!({
                "input": input,
                "error_class": "ambiguous",
                "error": format!(
                    "ambiguous input ({}); name a flavor",
                    flavors.join(", ")
                ),
                "flavors": flavors,
            })),
            Err(ResolveError::Rejected { error, .. }) => Err(parse_failure(input, None, &error)),
            Err(ResolveError::UnknownFlavor { name }) => Err(json!({
                "input": input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!("unimplemented flavor {name:?} (ported: {})", ported_flavors()),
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

// ---------------------------------------------------------------------------
// The server
// ---------------------------------------------------------------------------

/// The pubid MCP server: the seven read-only tools over pubid-core.
#[derive(Clone)]
pub struct PubidMcpServer;

#[tool_router]
impl PubidMcpServer {
    /// Parse one identifier: the typed components (the canonical
    /// `_type`-tagged hash), the canonical human form, the URN and the
    /// flavor that parsed it.
    #[tool(
        description = "Parse a standards identifier (PubID) into its typed components and canonical forms. Returns the flavor, the _type-tagged canonical hash, the canonical human form and the URN (same shape as `pubid parse --json`). A rejected input is a tool error carrying error_class and the engine failure position.",
        annotations(read_only_hint = true)
    )]
    fn pubid_parse(
        &self,
        Parameters(params): Parameters<ParseParams>,
    ) -> Result<CallToolResult, McpError> {
        let (flavor, identifier) = match parse_input(&params.input, params.flavor.as_deref()) {
            Ok(parsed) => parsed,
            Err(payload) => return tool_error(payload),
        };
        tool_json(parse_report(&params.input, flavor, identifier))
    }

    /// Emit the URN or MRN form of one identifier. A `scheme` argument
    /// (`urn`|`mrn`) demands that namespace class; a parsed identifier
    /// whose emission is the other class (or no emission at all) is a
    /// tool error.
    #[tool(
        description = "Emit the URN (RFC 8141) or MRN (urn:mrn: member) form of a standards identifier. Optional `scheme` (`urn`|`mrn`) demands that namespace class. Returns `{input, flavor, type, urn, urn_scheme}` (same shape as `pubid urn --json`).",
        annotations(read_only_hint = true)
    )]
    fn pubid_urn(
        &self,
        Parameters(params): Parameters<UrnParams>,
    ) -> Result<CallToolResult, McpError> {
        let (flavor, identifier) = match parse_input(&params.input, params.flavor.as_deref()) {
            Ok(parsed) => parsed,
            Err(payload) => return tool_error(payload),
        };
        let type_tag = type_tag(&identifier);
        let Some(urn) = identifier.to_urn() else {
            return tool_error(json!({
                "input": params.input,
                "flavor": flavor,
                "type": type_tag,
                "error_class": "not_urn",
                "error": format!("flavor {flavor} emits no URN for this identifier ({type_tag})"),
            }));
        };
        let scheme = urn_scheme(&urn);
        if let Some(requested) = params.scheme {
            let requested = match requested {
                UrnScheme::Urn => "urn",
                UrnScheme::Mrn => "mrn",
            };
            if requested != scheme {
                return tool_error(json!({
                    "input": params.input,
                    "flavor": flavor,
                    "type": type_tag,
                    "requested_scheme": requested,
                    "actual_scheme": scheme,
                    "urn": urn,
                    "error_class": "scheme_mismatch",
                    "error": format!(
                        "flavor {flavor} emits a {scheme} identifier; {requested} was requested"
                    ),
                }));
            }
        }
        tool_json(json!({
            "input": params.input,
            "flavor": flavor,
            "type": type_tag,
            "urn": urn,
            "urn_scheme": scheme,
        }))
    }

    /// The ported flavors that accept the input (empty: none — which
    /// is not a failure).
    #[tool(
        description = "Detect which ported pubid flavors accept a standards identifier. Returns a JSON array of flavor names (same shape as `pubid detect --json`); empty means no ported flavor parses the input.",
        annotations(read_only_hint = true)
    )]
    fn pubid_detect(
        &self,
        Parameters(params): Parameters<DetectParams>,
    ) -> Result<CallToolResult, McpError> {
        let hits: Vec<String> = pubid_core::accepting_flavors(&params.input)
            .into_iter()
            .map(str::to_string)
            .collect();
        tool_json(Value::Array(hits.into_iter().map(Value::String).collect()))
    }

    /// Resolve one identifier to its canonical publisher URL, the
    /// alternates and the attested DOI (the resolver table).
    #[tool(
        description = "Resolve a standards identifier to its canonical publisher URL, the alternate URLs and the attested DOI name (same shape as `pubid resolve --json`). Every mapping cites its source. `unmapped` tool error: the input parsed but the resolver table carries no attested mapping for the flavor.",
        annotations(read_only_hint = true)
    )]
    fn pubid_resolve(
        &self,
        Parameters(params): Parameters<ParseParams>,
    ) -> Result<CallToolResult, McpError> {
        match resolve(&params.input, params.flavor.as_deref()) {
            Ok(resolved) => tool_json(json!({
                "input": params.input,
                "flavor": resolved.flavor,
                "type": resolved.type_tag,
                "url": resolved.url,
                "alternates": resolved.alternates,
                "doi": resolved.doi,
                "doi_url": resolved.doi_url,
                "source": resolved.source,
            })),
            Err(ResolveError::UnknownFlavor { name }) => tool_error(json!({
                "input": params.input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!("unimplemented flavor {name:?} (ported: {})", ported_flavors()),
                "ported": implemented_flavors()
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            })),
            Err(ResolveError::Rejected { error, .. }) => {
                tool_error(parse_failure(&params.input, None, &error))
            }
            Err(ResolveError::Ambiguous { flavors }) => tool_error(json!({
                "input": params.input,
                "error_class": "ambiguous",
                "error": format!("ambiguous input ({}); name a flavor", flavors.join(", ")),
                "flavors": flavors,
            })),
            Err(err) => {
                let error_class = match &err {
                    ResolveError::Unmapped { .. } => "unmapped",
                    ResolveError::Render { .. } => "render",
                    _ => "internal",
                };
                let mut payload = json!({
                    "input": params.input,
                    "error_class": error_class,
                    "error": err.to_string(),
                });
                if let ResolveError::Unmapped { flavor, type_tag } = &err {
                    payload["flavor"] = json!(flavor);
                    payload["type"] = json!(type_tag);
                }
                tool_error(payload)
            }
        }
    }

    /// Walk the live-edition chain of one identifier over the document
    /// graph (pubid#806).
    #[tool(
        description = "Walk the live-edition chain of a standards identifier over the document graph: the edges the identifier states itself (relations — consolidated bundles consolidate their first member, ISO amendment shapes amend their base), the attested edges the embedded dataset recalls (incoming), the ordered walk (chain — replacement tiers before fold-ins, deepest bundle first) and the edition the walk names current (same shape as `pubid chain --json` and the HTTP /chain endpoint). An input with no attested edges answers an empty chain — an answer, not a failure. A rejected input is a tool error carrying error_class.",
        annotations(read_only_hint = true)
    )]
    fn pubid_chain(
        &self,
        Parameters(params): Parameters<ParseParams>,
    ) -> Result<CallToolResult, McpError> {
        match pubid_core::graph::chain(&params.input, params.flavor.as_deref()) {
            Ok(doc) => tool_json(json!({
                "input": params.input,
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
                "graph_version": pubid_core::graph_version(),
            })),
            Err(ResolveError::UnknownFlavor { name }) => tool_error(json!({
                "input": params.input,
                "flavor": name,
                "error_class": "unknown_flavor",
                "error": format!("unimplemented flavor {name:?} (ported: {})", ported_flavors()),
                "ported": implemented_flavors()
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            })),
            Err(ResolveError::Rejected { error, .. }) => {
                tool_error(parse_failure(&params.input, params.flavor.clone(), &error))
            }
            Err(ResolveError::Ambiguous { flavors }) => tool_error(json!({
                "input": params.input,
                "error_class": "ambiguous",
                "error": format!("ambiguous input ({}); name a flavor", flavors.join(", ")),
                "flavors": flavors,
            })),
            Err(err) => tool_error(json!({
                "input": params.input,
                "error_class": "internal",
                "error": err.to_string(),
            })),
        }
    }

    /// The flavor inventory: the ported flavor names, in canonical
    /// (sorted) order.
    #[tool(
        description = "List the ported pubid flavors (the flavor inventory): a JSON array of flavor names in canonical order. Each name is valid for the `flavor` arguments of the other tools.",
        annotations(read_only_hint = true)
    )]
    fn pubid_flavors(&self) -> Result<CallToolResult, McpError> {
        let flavors: Vec<String> = implemented_flavors()
            .into_iter()
            .map(str::to_string)
            .collect();
        tool_json(Value::Array(
            flavors.into_iter().map(Value::String).collect(),
        ))
    }

    /// The `parse_ok` verdict: valid carries the accepting flavor;
    /// invalid carries the error class and, when the grammar names
    /// one, the failure position (Integers per the gem #804 retention
    /// contract).
    #[tool(
        description = "Validate a standards identifier: the parse_ok verdict. `{input, parse_ok: true, flavor}` when a ported flavor accepts it; `{input, parse_ok: false, error_class, error, position}` when none does — position carries Integer offset/line/column and the expected labels at the deepest failure (closest grammar attempt).",
        annotations(read_only_hint = true)
    )]
    fn pubid_validate(
        &self,
        Parameters(params): Parameters<ValidateParams>,
    ) -> Result<CallToolResult, McpError> {
        match params.flavor.as_deref() {
            Some(name) => {
                let Some(impl_) = flavor_impl(name) else {
                    return tool_error(json!({
                        "input": params.input,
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
                match impl_.parse(&params.input) {
                    Ok(_) => tool_json(json!({
                        "input": params.input,
                        "flavor": name,
                        "parse_ok": true,
                    })),
                    Err(err) => tool_json(parse_failure_verdict(&params.input, name, &err)),
                }
            }
            None => match detect_identifier(&params.input) {
                Ok((flavor, _)) => tool_json(json!({
                    "input": params.input,
                    "flavor": flavor,
                    "parse_ok": true,
                })),
                // Detection is ambiguous but the input parses: still
                // valid, the owner is just not unique.
                Err(ResolveError::Ambiguous { flavors }) => tool_json(json!({
                    "input": params.input,
                    "flavor": Value::Null,
                    "parse_ok": true,
                    "ambiguous": flavors,
                })),
                Err(ResolveError::Rejected { flavor: None, .. }) => {
                    match deepest_failure(&params.input) {
                        Some((flavor, err)) => {
                            tool_json(parse_failure_verdict(&params.input, &flavor, &err))
                        }
                        None => tool_json(json!({
                            "input": params.input,
                            "parse_ok": false,
                            "error_class": "invalid",
                            "error": "no ported flavor parses the input",
                        })),
                    }
                }
                Err(ResolveError::Rejected {
                    flavor: Some(flavor),
                    error,
                }) => tool_json(parse_failure_verdict(&params.input, &flavor, &error)),
                Err(err) => tool_error(json!({
                    "input": params.input,
                    "error_class": "internal",
                    "error": err.to_string(),
                })),
            },
        }
    }
}

/// The invalid verdict payload: the error class plus the position when
/// the grammar names one (Integers per the #804 retention contract).
fn parse_failure_verdict(input: &str, flavor: &str, err: &pubid_core::Error) -> Value {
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

/// The server metadata: name `pubid`, the crate version, the tool
/// inventory as the instructions. (The version is a literal: the
/// `tool_handler` attr takes string literals only, and the workspace
/// version moves with the fleet.)
#[tool_handler(
    name = "pubid",
    version = "0.1.0",
    instructions = "pubid: parse, validate, detect, resolve and render standards identifiers (PubIDs). Tools: pubid_parse, pubid_urn, pubid_detect, pubid_resolve, pubid_flavors, pubid_validate. Every tool returns the same JSON shapes as the pubid CLI's --json output."
)]
impl ServerHandler for PubidMcpServer {}
