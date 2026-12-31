//! The live-edition chain: the document graph answers "what is the
//! current edition of X" (pubid#806, the v2 `/chain` contract).
//!
//! Two data sources, each documented:
//!
//! 1. **Parse-time derivation (the floor)** — the edges an identifier
//!    states itself: the consolidated bundles derive `consolidates`
//!    toward their first member and the ISO amendment shape derives
//!    `amends` toward its base (`crate::relation`), exactly the gem's
//!    derivation for the flavors this crate ports. Every parsed
//!    wrapper answers from its own facets, no dataset involved.
//! 2. **The embedded graph dataset (the recall)** —
//!    `data/graph.json`, a versioned, build-time extract of the
//!    pubid-testsuite rows that attest the `relations` wire key (the
//!    document-graph round freezes), following the resolver table's
//!    pattern: checked-in data, provenance in the notes,
//!    unmaterializable targets skipped-and-documented at extract
//!    time. The dataset is what lets a *base* document answer — `IEC
//!    60335-1:2001` states no edges itself, but 1,200+ attested
//!    consolidated editions consolidate it.
//!
//! The chain walk: the origin first, then the attested holders whose
//! edge targets name it — breadth-first, replacement tiers before
//! fold-in tiers (`revises`, `supersedes`, then `consolidates`),
//! within a tier the deepest bundle first (the consolidation folding
//! the most members in is the live edition), then the canonical human
//! descending. `current` names the deepest node the
//! replacement/consolidation tiers reach (the origin when nothing
//! attested replaces or consolidates it).
//!
//! An input with no attested edges answers an empty chain — an
//! answer, not a failure (the `/detect` rule). The flavor decides
//! parseability; the graph never vouches for an identifier its
//! flavor cannot parse.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

use crate::conformance::{flavor_impl, Identifier};
use crate::relation::{equality_form, CONSOLIDATES, REVISES, SUPERSEDES};
use crate::resolver::ResolveError;

/// The embedded, versioned graph dataset (the corpus extract).
const GRAPH_JSON: &str = include_str!("../data/graph.json");

// ---------------------------------------------------------------------------
// The dataset
// ---------------------------------------------------------------------------

/// The versioned graph dataset (the decoded `data/graph.json`).
#[derive(Debug, Deserialize)]
pub struct GraphTable {
    /// The dataset's own version (bumped with every re-extract).
    pub version: String,
    /// The editorial notes: the provenance, the extraction rule and
    /// the documented skips.
    #[serde(default)]
    pub notes: Vec<String>,
    /// The attested (holder, relations) entries.
    pub entries: Vec<GraphEntry>,
}

/// One attested entry: the identifier that states the edges (the
/// holder) and the edges themselves, verbatim from the corpus row.
#[derive(Debug, Clone, Deserialize)]
pub struct GraphEntry {
    /// The flavor the holder parses under (the testsuite directory).
    pub flavor: String,
    /// The holder's canonical hash (verbatim).
    pub holder: Value,
    /// The holder's canonical human form (the lookup key).
    pub human: String,
    /// The holder's canonical URN (the second lookup key), when the
    /// flavor emits one.
    #[serde(default)]
    pub urn: Option<String>,
    /// The edges the row attests (the wire form).
    pub relations: Vec<Value>,
}

/// The embedded dataset, decoded once. The lookup index maps every
/// target key (a canonical human or URN some edge names) to the
/// entries whose edges carry it.
pub fn graph_table() -> &'static GraphTable {
    static TABLE: OnceLock<GraphTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(GRAPH_JSON).expect("the embedded graph.json data file is valid")
    })
}

/// The embedded dataset's version.
pub fn graph_version() -> &'static str {
    &graph_table().version
}

/// The dataset entry count (the health receipt).
pub fn graph_entry_count() -> usize {
    graph_table().entries.len()
}

/// The target-key index: every canonical human / URN an attested edge
/// names, pointing at the entries that name it (by position).
fn target_index() -> &'static BTreeMap<String, Vec<usize>> {
    static INDEX: OnceLock<BTreeMap<String, Vec<usize>>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut index = BTreeMap::new();
        for (position, entry) in graph_table().entries.iter().enumerate() {
            for edge in &entry.relations {
                for target in edge
                    .get("targets")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    for key in target_keys(target) {
                        let bucket: &mut Vec<usize> = index.entry(key).or_default();
                        if !bucket.contains(&position) {
                            bucket.push(position);
                        }
                    }
                }
            }
        }
        index
    })
}

/// The lookup keys of one target hash: the canonical human and URN
/// the flavor renders for it. An unmaterializable target contributes
/// no keys (the extract documents every skip).
fn target_keys(target: &Value) -> Vec<String> {
    let Ok(identifier) = Identifier::from_hash(target) else {
        return Vec::new();
    };
    let mut keys = vec![identifier.to_human()];
    if let Some(urn) = identifier.to_urn() {
        keys.push(urn);
    }
    keys
}

// ---------------------------------------------------------------------------
// The chain walk
// ---------------------------------------------------------------------------

/// One node of the chain answer: the canonical forms of the document.
#[derive(Debug, Clone)]
pub struct ChainNode {
    /// The canonical human form.
    pub human: String,
    /// The canonical URN, when the flavor emits one.
    pub urn: Option<String>,
}

/// One attested incoming edge: the dataset entry that states it (the
/// holder) and the edge itself.
#[derive(Debug, Clone)]
pub struct IncomingEdge {
    /// The holder's canonical forms.
    pub holder: ChainNode,
    /// The flavor the holder parses under.
    pub flavor: String,
    /// The edge (the wire form, verbatim from the dataset).
    pub edge: Value,
    /// The dataset position of the holder (the provenance receipt:
    /// `graph_table().entries[position]`).
    pub position: usize,
}

/// One link of the ordered chain.
#[derive(Debug, Clone)]
pub struct ChainLink {
    /// The link's canonical forms.
    pub node: ChainNode,
    /// The flavor the link parses under.
    pub flavor: String,
    /// The edge type that led here (`origin` for the first link).
    pub edge_type: String,
}

/// The chain answer for one identifier.
#[derive(Debug, Clone)]
pub struct Chain {
    /// The flavor that parsed the input.
    pub flavor: String,
    /// The parsed identifier's `_type` tag.
    pub type_tag: String,
    /// The origin's canonical hash (the parse's wire form — its own
    /// `relations` ride inside, nested edges included).
    pub hash: Value,
    /// The origin's canonical forms.
    pub origin: ChainNode,
    /// The edges the origin states itself (the parse-time derivation,
    /// the wire form).
    pub relations: Vec<Value>,
    /// The attested edges that name the origin (the dataset recall),
    /// in dataset order.
    pub incoming: Vec<IncomingEdge>,
    /// The ordered walk: the origin, then every reachable attested
    /// holder, replacement tiers before fold-in tiers.
    pub chain: Vec<ChainLink>,
    /// The live edition the walk names: the deepest node the
    /// replacement/consolidation tiers reach (the origin when nothing
    /// attested replaces or consolidates it).
    pub current: ChainNode,
}

/// Walk the live-edition chain for one input: parse (detection picks
/// the flavor when `flavor` is `None`), derive the origin's own
/// edges, index the dataset, order the walk.
pub fn chain(input: &str, flavor: Option<&str>) -> Result<Chain, ResolveError> {
    let (flavor_name, identifier) = if crate::pubid_urn::is_pubid_urn(input) {
        crate::pubid_urn::urn_identifier_for(input, flavor).map_err(|error| {
            ResolveError::Rejected {
                flavor: flavor.map(str::to_string),
                error,
            }
        })?
    } else {
        match flavor {
            Some(name) => {
                let Some(impl_) = flavor_impl(name) else {
                    return Err(ResolveError::UnknownFlavor {
                        name: name.to_string(),
                    });
                };
                match impl_.parse(input) {
                    Ok(identifier) => (name.to_string(), identifier),
                    Err(error) => {
                        return Err(ResolveError::Rejected {
                            flavor: Some(name.to_string()),
                            error,
                        })
                    }
                }
            }
            None => crate::resolver::detect_identifier(input)?,
        }
    };

    let hash = identifier.to_hash();
    let type_tag = hash
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let origin = ChainNode {
        human: identifier.to_human(),
        urn: identifier.to_urn(),
    };

    // The floor: the edges the origin states itself (its own wire key;
    // the derivation already ran at parse).
    let relations = hash
        .get("relations")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // The recall: every attested entry whose edge targets name the
    // origin (by its canonical human or URN), in dataset order.
    let mut seen_positions: Vec<usize> = Vec::new();
    let mut incoming: Vec<IncomingEdge> = Vec::new();
    let mut keys = vec![origin.human.clone()];
    if let Some(urn) = &origin.urn {
        keys.push(urn.clone());
    }
    for key in &keys {
        if let Some(positions) = target_index().get(key) {
            for position in positions {
                if seen_positions.contains(position) {
                    continue;
                }
                seen_positions.push(*position);
                push_entry_edges(*position, &mut incoming);
            }
        }
    }

    // The walk: breadth-first from the origin through the attested
    // edges. The frontier orders replacement tiers before fold-ins,
    // deepest bundle first within a tier; a holder already visited
    // (by its equality form) never re-enters.
    let mut chain_links = vec![ChainLink {
        node: origin.clone(),
        flavor: flavor_name.clone(),
        edge_type: "origin".to_string(),
    }];
    let mut current = origin.clone();
    let mut current_key: Option<(usize, Reverse<usize>, Reverse<String>)> = None;
    let mut seen: Vec<Value> = vec![equality_form(&hash)];
    let mut frontier: Vec<(String, IncomingEdge)> = incoming
        .iter()
        .map(|edge| {
            (
                edge.edge["type"].as_str().unwrap_or_default().to_string(),
                edge.clone(),
            )
        })
        .collect();

    while let Some((edge_type, edge)) = next_frontier_holder(&mut frontier) {
        let entry = &graph_table().entries[edge.position];
        let form = equality_form(&entry.holder);
        if seen.contains(&form) {
            continue;
        }
        seen.push(form);
        let node = ChainNode {
            human: entry.human.clone(),
            urn: entry.urn.clone(),
        };
        // The live edition is the deepest replacement/consolidation
        // node the walk reaches: keep the minimum walk key among the
        // tier links (the walk itself visits deepest-first, the
        // multi-hop joins can arrive out of order).
        if tier_rank(&edge_type) <= CONSOLIDATES_TIER {
            let candidate = (
                tier_rank(&edge_type),
                Reverse(walk_depth(edge.position)),
                Reverse(node.human.clone()),
            );
            if current_key.as_ref().is_none_or(|known| candidate < *known) {
                current_key = Some(candidate);
                current = node.clone();
            }
        }
        chain_links.push(ChainLink {
            node,
            flavor: entry.flavor.clone(),
            edge_type,
        });
        // Multi-hop: the attested edges that name the holder join the
        // frontier (deduped by holder).
        let mut holder_keys = vec![entry.human.clone()];
        if let Some(urn) = &entry.urn {
            holder_keys.push(urn.clone());
        }
        for key in &holder_keys {
            if let Some(positions) = target_index().get(key) {
                for position in positions {
                    if seen_positions.contains(position) {
                        continue;
                    }
                    seen_positions.push(*position);
                    // The multi-hop edges join the walk only — the
                    // `incoming` receipt names the origin's edges, not
                    // a downstream node's.
                    let mut hop_edges = Vec::new();
                    push_entry_edges(*position, &mut hop_edges);
                    for next in hop_edges {
                        let next_type = next.edge["type"].as_str().unwrap_or_default().to_string();
                        frontier.push((next_type, next));
                    }
                }
            }
        }
    }

    Ok(Chain {
        flavor: flavor_name,
        type_tag,
        hash,
        origin,
        relations,
        incoming,
        chain: chain_links,
        current,
    })
}

/// The replacement tier boundary: edge types at or above this rank
/// replace or fold in the origin (they name the live edition).
const CONSOLIDATES_TIER: usize = 2;

/// The tier rank of an edge type: replacements first (revises,
/// supersedes), fold-ins next (consolidates), amendments and every
/// other face type after (they annotate, never replace).
fn tier_rank(edge_type: &str) -> usize {
    match edge_type {
        REVISES => 0,
        SUPERSEDES => 1,
        CONSOLIDATES => 2,
        _ => 3,
    }
}

/// The walk order key of one frontier item: the tier, then the
/// deepest bundle first (the holder with the most members), then the
/// canonical human descending.
fn walk_key(item: &(String, IncomingEdge)) -> (usize, Reverse<usize>, Reverse<String>) {
    (
        tier_rank(&item.0),
        Reverse(walk_depth(item.1.position)),
        Reverse(item.1.holder.human.clone()),
    )
}

/// The bundle depth of a dataset holder: the member count when the
/// hash carries `identifiers` (the consolidated bundles), one
/// otherwise.
fn walk_depth(position: usize) -> usize {
    graph_table().entries[position]
        .holder
        .get("identifiers")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(1)
}

/// Take the next holder off the frontier: the minimum walk key (the
/// earliest tier, the deepest bundle), removed so the walk
/// terminates. `None` when the frontier is empty.
fn next_frontier_holder(
    frontier: &mut Vec<(String, IncomingEdge)>,
) -> Option<(String, IncomingEdge)> {
    if frontier.is_empty() {
        return None;
    }
    let mut best = 0;
    for index in 1..frontier.len() {
        if walk_key(&frontier[index]) < walk_key(&frontier[best]) {
            best = index;
        }
    }
    Some(frontier.remove(best))
}

/// Push every edge of one dataset entry onto the incoming list
/// (deduped: an entry joins once per walk).
fn push_entry_edges(position: usize, incoming: &mut Vec<IncomingEdge>) {
    let entry = &graph_table().entries[position];
    for edge in &entry.relations {
        incoming.push(IncomingEdge {
            holder: ChainNode {
                human: entry.human.clone(),
                urn: entry.urn.clone(),
            },
            flavor: entry.flavor.clone(),
            edge: edge.clone(),
            position,
        });
    }
}
