//! The resolver: identifier → canonical publisher URL.
//!
//! A data-driven publisher-URL mapping (the versioned
//! `data/resolver.json` table, embedded and shipped with the crate)
//! plus the tiny render layer that turns a parsed identifier's
//! canonical hash into the attested landing-page URLs. Every entry in
//! the table cites its source and carries an example whose rendered
//! canonical URL the resolver tests re-assert (crates/pubid-core/
//! tests/resolver.rs); a URL pattern that cannot be attested from the
//! publisher's own site or a documented deep-link scheme stays out of
//! the table.
//!
//! Slot rendering: a template's `{slot}` names come from the
//! identifier's canonical hash (`_type` excluded), with a small set of
//! documented derived slots computed here —
//!
//! - `{arxiv_id}` / `{arxiv_doi_id}` — the arXiv abs id (`0704.0001`,
//!   `math.GT/0309136`) and its DOI-side form (the subject class is
//!   dropped from the DOI id: `math/0309136`, per arXiv's own DOI
//!   line on the abs page)
//! - `{eli_tag}` / `{celex}` — the EUR-Lex ELI act token (`reg`,
//!   `dir`, `dec`) and the CELEX number (`3{year}{R|L|D}{number}`
//!   zero-padded to four digits)
//! - `{iho_page}` — the IHO series designator (`s-411`, `b-12`)
//! - `{un_symbol}` — the full UN symbol (`A/RES/78/1`)
//! - `{w3c_dated}` — the dated TR companion path
//!   (`2009/CR-exi-20091208`); absent when the identifier carries no
//!   date or its kind prints no maturity token
//! - `{jis_bunsyo_id}` — the JSA Webdesk `bunsyo_id` query token, the
//!   printed designation with its spaces query-encoded
//!   (`JIS%20X%200208:1997`)
//! - `{etsi_dir}` / `{etsi_bucket}` / `{etsi_leaf}` — the ETSI
//!   deliver directory path of the number
//!   (`ts`, `102100_102199`, `10211201`)
//! - `{iala_slug}` — the IALA product-page key, the kind letter and
//!   number lowercased (`g1004`, `c0103-1`; a publication's slug)
//! - `{itu_code}` — the ITU recommendation's series-qualified code
//!   (`G.711`, `G.722.2`, `BT.2020`)
//! - `{itu_revision}` — the ITU-R resolution's revision chain: its
//!   parts and its year joined with dashes (`1-9-2023`, `2-8-2019`;
//!   the year alone when the resolution prints no parts, `75-2023`);
//!   absent when the identifier carries no year
//! - `{nist_doi}` — the NIST DOI document id (the `10.6028/` prefix
//!   is the publisher's DOI prefix): `NIST.{series}.{number}` plus
//!   the part (`pt1`, the bare letter), the edition (`r5`, `r1A`) and
//!   the volume (`v1`); a year-form `e` edition (`e1993`) is the
//!   publication date and is not part of the DOI id
//! - `{ieee_key}` — the standards.ieee.org legacy deep-link key of a
//!   published standard: the number and its dot parts joined with
//!   underscores and the year (`802_3-2022`, `C95_1-2019`,
//!   `C37_06_1-2000`)
//! - `{astm_key}` — the store.astm.org product key of the document
//!   (`d1234-13`, `a0204_a0204m-17r22`, `e2701-13r20e01`,
//!   `mnl1-9th-eb`, `ds11-s1-eb`, `rr-a01-1001`, `adjd2148`)
//! - `{sae_doi_id}` — the SAE DOI document id (the `10.4271/` prefix
//!   is SAE's DOI prefix): the kind abbreviation without hyphens, the
//!   number, the slash part, the revision and the `_YYYYMM` date
//!   stamp (`AMS4121J`, `AMSQQA250/4B`, `J3016_202104`,
//!   `J3117/2_202209`)
//!
//! An alternate (and the DOI name) renders only when every slot it
//! names is available; the canonical URL must render completely or
//! the resolution fails.
//!
//! An entry may also carry `when` conditions: hash slot values the
//! parsed identifier must carry for the entry to match (a key may be
//! a dotted path into a nested value, `base._type` naming an annex's
//! base kind). The ETSI kinds share one `_type`, so the kinds that
//! have a deliver directory are named by `when`
//! (`{"type": ["EN", "TS", …]}`) — a kind outside the list stays
//! `Unmapped` rather than rendering a URL the publisher does not
//! serve.
//!
//! `when_present` and `when_absent` complete the match predicates: the
//! dotted hash slots that must be present (the ITU recommendation
//! `series`, the IEEE standard `year`, the ASTM standard `letter`) or
//! absent (the ITU edition-word and qualifier faces, the IEEE draft
//! and P-prefix decorations, the NIST update and draft stages). A
//! null value counts as absent. An identifier no entry matches stays
//! `Unmapped` — a variant with no attested page never surfaces as a
//! render failure.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::conformance::{flavor_impl, implemented_flavors, Identifier};
use crate::error::Error;

/// The embedded, versioned publisher-URL table.
const RESOLVER_JSON: &str = include_str!("../data/resolver.json");

// ---------------------------------------------------------------------------
// The table (the data file's shape, decoded once)
// ---------------------------------------------------------------------------

/// The versioned resolver table (the decoded `data/resolver.json`).
#[derive(Debug, Deserialize)]
pub struct ResolverTable {
    /// The table's own version (bumped with every mapping change).
    pub version: String,
    /// The table's editorial notes (the citation bar and the DOI
    /// coverage note).
    #[serde(default)]
    pub notes: Vec<String>,
    /// The mapping entries.
    pub entries: Vec<ResolverEntry>,
}

/// One publisher-URL mapping entry.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolverEntry {
    /// The flavor the entry maps.
    pub flavor: String,
    /// The exact `_type` the entry matches (absent when
    /// `type_prefix` is set).
    #[serde(default, rename = "type")]
    pub type_tag: Option<String>,
    /// The `_type` prefix the entry matches (e.g. the kind-tagged
    /// flavors `pubid:w3c:`, `pubid:eu:`, `pubid:iho:`).
    #[serde(default, rename = "type_prefix")]
    pub type_prefix: Option<String>,
    /// The hash slot values the identifier must carry for the entry
    /// to match (every named slot must hold one of the listed values;
    /// a key may be a dotted path into a nested hash value —
    /// `base._type` names an annex's base kind). Absent = the
    /// flavor/type alone decides. The ETSI kinds share a `_type`, so
    /// `when` names the kinds that have a deliver directory.
    #[serde(default)]
    pub when: BTreeMap<String, Vec<String>>,
    /// The hash slots (dotted paths allowed) that must be present for
    /// the entry to match: the ITU recommendation `series`, the IEEE
    /// standard `year`, the radio regulations `year` (the entries
    /// that map only one of the two dated/undated landing forms).
    /// A null value counts as absent.
    #[serde(default)]
    pub when_present: Vec<String>,
    /// The hash slots (dotted paths allowed) that must be absent for
    /// the entry to match: the variant facets with no attested page
    /// (the ITU edition-word/qualifier faces, the IEEE draft and
    /// P-prefix decorations, the NIST update/draft stages).
    #[serde(default)]
    pub when_absent: Vec<String>,
    /// The canonical URL template.
    pub canonical: String,
    /// The alternate URL templates (rendered only when every slot is
    /// available).
    #[serde(default)]
    pub alternates: Vec<String>,
    /// The DOI name template (the DOI itself, not its URL); absent
    /// when the publisher's DOI pattern is not attested.
    #[serde(default)]
    pub doi: Option<String>,
    /// The attested example: parsed, rendered and asserted by the
    /// tests.
    pub example: ResolverExample,
    /// The entry's citation: the publisher source and the probe
    /// receipt.
    pub source: String,
}

/// The attested example row of one entry.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolverExample {
    /// The input spelling (parses under the entry's flavor).
    pub input: String,
    /// The canonical URL the example must render.
    pub url: String,
}

impl ResolverEntry {
    /// Whether the entry matches a parsed identifier's canonical hash:
    /// the `_type` tag (exact or prefix), every `when` condition, the
    /// `when_present` slots and the `when_absent` slots.
    pub fn matches(&self, hash: &Value) -> bool {
        let type_tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let type_matches = match (&self.type_tag, &self.type_prefix) {
            (Some(exact), _) => exact == type_tag,
            (None, Some(prefix)) => type_tag.starts_with(prefix.as_str()),
            (None, None) => false,
        };
        type_matches
            && self.when.iter().all(|(slot, allowed)| {
                nested(hash, slot)
                    .and_then(Value::as_str)
                    .is_some_and(|value| allowed.iter().any(|candidate| candidate == value))
            })
            && self
                .when_present
                .iter()
                .all(|slot| nested(hash, slot).is_some_and(|value| !value.is_null()))
            && self
                .when_absent
                .iter()
                .all(|slot| nested(hash, slot).is_none_or(Value::is_null))
    }
}

/// A hash field, or a dotted path into a nested hash value
/// (`base._type` on an annex).
fn nested<'a>(hash: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(hash, |value, key| value.get(key))
}

/// The embedded table, decoded once.
pub fn resolver_table() -> &'static ResolverTable {
    static TABLE: OnceLock<ResolverTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(RESOLVER_JSON).expect("the embedded resolver.json data file is valid")
    })
}

/// The embedded table's version.
pub fn resolver_version() -> &'static str {
    &resolver_table().version
}

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

/// A resolved identifier: the canonical URL, the rendered alternates
/// and the attested DOI mapping.
#[derive(Debug, Clone, Serialize)]
pub struct Resolved {
    /// The flavor that parsed the input.
    pub flavor: String,
    /// The parsed identifier's `_type` tag.
    pub type_tag: String,
    /// The canonical publisher URL.
    pub url: String,
    /// The rendered alternate URLs.
    pub alternates: Vec<String>,
    /// The attested DOI name (e.g. `10.17487/RFC9110`), when the
    /// publisher's pattern is attested.
    pub doi: Option<String>,
    /// The DOI's `https://doi.org/` URL, when a DOI name rendered.
    pub doi_url: Option<String>,
    /// The entry's citation.
    pub source: String,
}

/// A failed resolution: the input parsed under no flavor, or no
/// attested mapping covers it.
#[derive(Debug)]
pub enum ResolveError {
    /// The named flavor is not ported.
    UnknownFlavor {
        /// The flavor name that has no ported implementation.
        name: String,
    },
    /// No ported flavor accepts the input (or the `--flavor`-chosen
    /// flavor rejected it); carries the underlying error and, when
    /// detection picked a flavor, its name.
    Rejected {
        /// The flavor whose parse rejected the input, when known.
        flavor: Option<String>,
        /// The rejection.
        error: Error,
    },
    /// More than one ported flavor accepts the input; the caller must
    /// name the flavor.
    Ambiguous {
        /// The flavors that accept the input, in canonical order.
        flavors: Vec<String>,
    },
    /// The input parsed but the table has no attested mapping for its
    /// flavor/kind.
    Unmapped {
        /// The flavor that parsed the input.
        flavor: String,
        /// The parsed identifier's `_type` tag.
        type_tag: String,
    },
    /// A mapping matched but its canonical template did not render
    /// completely (a required slot was absent from the hash).
    Render {
        /// What failed to render.
        detail: String,
    },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::UnknownFlavor { name } => write!(f, "unimplemented flavor {name:?}"),
            ResolveError::Rejected { flavor: Some(flavor), error } => {
                write!(f, "flavor {flavor} rejected the input: {error}")
            }
            ResolveError::Rejected { flavor: None, error } => {
                write!(f, "no ported flavor parses the input ({error})")
            }
            ResolveError::Ambiguous { flavors } => {
                write!(f, "ambiguous input ({}); pass a flavor", flavors.join(", "))
            }
            ResolveError::Unmapped { flavor, type_tag } => write!(
                f,
                "no attested publisher URL for flavor {flavor} ({type_tag}); the table only maps attested patterns"
            ),
            ResolveError::Render { detail } => write!(f, "url render failed: {detail}"),
        }
    }
}

/// The flavors that accept the input, in the canonical flavor order.
pub fn accepting_flavors(input: &str) -> Vec<&'static str> {
    implemented_flavors()
        .into_iter()
        .filter(|name| {
            flavor_impl(name)
                .map(|impl_| impl_.parse(input).is_ok())
                .unwrap_or(false)
        })
        .collect()
}

/// Detect the flavor for an input: the ported flavors that accept it,
/// resolved by the leading-token rule. The grammars decide acceptance;
/// this only orders the hits — a flavor whose grammar anchors on the
/// input's leading designator (`RFC 9110` → ietf, `XEP 0004` → xsf,
/// `ISBN …` → isbn) outranks the incidental generic parses (the gb
/// artifact, for instance, accepts any `<publisher> <number>` shape,
/// so bare detection alone would collide with nearly every anchored
/// input). Exactly one owner wins; several owners (or none, with
/// several hits) stay ambiguous.
pub fn detect_identifier(input: &str) -> Result<(String, Identifier), ResolveError> {
    if crate::pubid_urn::is_pubid_urn(input) {
        return crate::pubid_urn::parse_pubid_urn_named(input).map_err(|error| {
            ResolveError::Rejected {
                flavor: None,
                error,
            }
        });
    }
    let hits = accepting_flavors(input);
    let owner = match hits.len() {
        0 => {
            return Err(ResolveError::Rejected {
                flavor: None,
                error: Error::InvalidHash {
                    detail: "no ported flavor parses the input".to_string(),
                },
            });
        }
        1 => Some(hits[0]),
        _ => {
            let owners: Vec<&'static str> = hits
                .iter()
                .copied()
                .filter(|name| owns_leading_token(name, input))
                .collect();
            match owners.len() {
                1 => Some(owners[0]),
                _ => None,
            }
        }
    };
    let Some(flavor) = owner else {
        return Err(ResolveError::Ambiguous {
            flavors: hits.into_iter().map(str::to_string).collect(),
        });
    };
    let identifier = flavor_impl(flavor)
        .expect("a flavor from the implemented set")
        .parse(input)
        .expect("an accepting flavor re-parses");
    Ok((flavor.to_string(), identifier))
}

/// The AIA leading tokens (the gem's `Pubid::Aia::PREFIXES`): the
/// association mark and the NAS program's series tokens.
const AIA_PREFIXES: [&str; 7] = ["AIA", "NAS", "NASM", "NAM", "NA", "MS", "SGC"];

/// Whether `flavor` owns the input's leading designator. The table
/// carries the flavors with a clean anchor token; it exists to order
/// detection hits, never to define membership (the grammars decide
/// acceptance).
fn owns_leading_token(flavor: &str, input: &str) -> bool {
    let upper = input.to_uppercase();
    let word = upper
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_end_matches(|c: char| !c.is_alphanumeric() && c != '/');
    let word = word.trim_end_matches('/');
    // The publisher token before a slash-joined type head (`IEC/TS …`,
    // `CISPR/TR …`).
    let head = word.split('/').next().unwrap_or(word);
    match flavor {
        "ietf" => matches!(word, "RFC" | "BCP" | "STD" | "FYI") || upper.starts_with("DRAFT-"),
        "doi" => upper.starts_with("DOI:"),
        "arxiv" => upper.starts_with("ARXIV:"),
        "isbn" => word == "ISBN",
        "xsf" => word == "XEP",
        "oasis" => word == "OASIS",
        "iana" => word == "IANA",
        "w3c" => word == "W3C",
        "ecma" => word == "ECMA",
        "eu" => word == "EU",
        "iho" => word == "IHO",
        "iala" => word == "IALA",
        // The iec flavor keeps the IEC-printed heads; an ISO-printed
        // one belongs to the iso flavor (which parses the joint
        // ISO/IEC faces as copublished ISO documents), so `ISO/IEC`
        // moved with the iso port. The gem's `Pubid::Iec::PREFIXES`
        // (its publisher tokens): `IEC` and the CISPR / IECEE / IECEx /
        // IECQ system heads (a bare `CISPR …` is also a bsi adopted
        // string; the iec token owns it). The head token carries the
        // slash-joined type forms (`IEC/TS …`, `CISPR/TR …`).
        "iec" => matches!(head, "IEC" | "CISPR" | "IECEE" | "IECEX" | "IECQ"),
        // The ISO heads: the bare publisher, every `ISO/…` type or
        // copublisher head (`ISO/IEC`, `ISO/TS`, `ISO/R`), and the
        // workshop agreement's publisher-less head. The GLUED
        // `ISO/ASTMTR…` Technical Report face is ASTM's own spelling — its
        // type token welded onto the co-publisher — so that one is the
        // astm head's; the spaced copublisher form (`ISO/ASTM 52303:2024`)
        // stays here.
        "iso" => {
            word == "ISO"
                || word == "IWA"
                || (word.starts_with("ISO/") && !word.starts_with("ISO/ASTMTR"))
        }
        // The IEEE heads: the publisher and its joint forms
        // (`IEEE/ISO/IEC`, `IEEE/IEC`, `IEEE/CSA`, ...). A line without an
        // IEEE leading token (the AIEE / IRE / NESC historical series)
        // keeps its own flavor's parse: the leading-token vote names no
        // owner there.
        "ieee" => word == "IEEE" || word.starts_with("IEEE/"),
        // The ITU heads: the publisher and its sector-welded forms
        // (`ITU-T G.711`, `ITU-R RR`, `ITU OB No. 1096`), plus the
        // leading-word faces of the independently numbered series
        // (`Report ITU-R BT.2020-1`, `Resolution ITU-R 1-9`) and the
        // label-less annex (`Annex to ITU OB No. 1000`).
        "itu" => {
            word == "ITU"
                || word.starts_with("ITU-")
                || matches!(word, "REPORT" | "RESOLUTION" | "ANNEX") && upper.contains("ITU")
        }
        // The IRE prints the year first ("52 IRE 7.S2"): the IRE token is
        // the anchor, not the leading year.
        "ire" => word == "IRE" || upper.split_whitespace().nth(1) == Some("IRE"),
        // The NESC code/name heads ("C2-2012 National …", "2012 NESC
        // Redline"): the IEEE-led rows stay with ieee.
        "nesc" => {
            word == "NESC"
                || word.starts_with("C2-")
                || word.starts_with("C2.")
                || upper.split_whitespace().nth(1) == Some("NESC")
        }
        "wmo" => word == "WMO" || upper.starts_with("WMO-"),
        "gb" => word == "GB" || word == "GB/T" || word == "GB/Z",
        "ansi" => word == "ANSI",
        "api" => word == "API",
        "amca" => word == "AMCA",
        "ccsds" => word == "CCSDS",
        "etsi" => word == "ETSI",
        "evs" => word == "EVS",
        "gost" => word == "GOST",
        "jis" => word == "JIS" || word == "WES",
        "plateau" => word == "PLATEAU",
        // The NIST heads: the publisher tokens and the simple-series
        // tokens that can begin a reference on their own (the gem's
        // `Pubid::Nist::PREFIXES`; compound series that only appear
        // glued to a publisher are excluded).
        "nist" => matches!(
            word,
            "NIST"
                | "NBS"
                | "AMS"
                | "VTS"
                | "BSS"
                | "BMS"
                | "BH"
                | "FIPS"
                | "GCR"
                | "HB"
                | "MONO"
                | "MP"
                | "NCSTAR"
                | "NSRDS"
                | "IR"
                | "SP"
                | "TN"
                | "CSWP"
                | "AI"
                | "CIRC"
                | "CS"
                | "CSM"
                | "CRPL"
                | "LCIRC"
                | "OWMWP"
                | "PC"
                | "RPT"
                | "SIBS"
                | "TIBM"
                | "TTB"
                | "EAB"
                | "JPCRD"
                | "JRES"
                | "CHIPS"
                | "NWIRP"
                | "RB"
        ),
        // The CEN/CENELEC heads (the gem's `Pubid::CenCenelec::PREFIXES`):
        // the European Norm and the CEN publishers and forms, with their
        // slash-joined type heads (`CEN/TS …`, `CLC/TR …`). A bare `EN …`
        // is also a bsi adopted string (the bsi grammar accepts the
        // adopted body on its own), so the CEN token owns it.
        "cen_cenelec" => {
            matches!(
                head,
                "EN" | "CEN" | "CLC" | "CENELEC" | "CWA" | "HD" | "ES" | "CR" | "ENV"
            )
        }
        // The BSI heads (the gem's `Pubid::Bsi::PREFIXES`): the publisher
        // tokens, the native series/type tokens that begin a reference
        // and the national-annex (`NA to BS EN …`, `NA+A1:2015 to …`),
        // standalone amendment (`AMD 11015`) and `DISC PD …` heads. The
        // aerospace single-letter prefixes stay out (ambiguous); the bare
        // adopted forms (`ISO…`, `EN…`) route to their own SDOs. The
        // national-annex vote is the annex FACE, not the bare `NA` token:
        // that token is also the AIA metric series (`NA 0132`, `NA0001`,
        // `NA0001-NA0006`), which prints a number where the annex prints
        // `to`, so a bare-token vote here would leave every `NA <number>`
        // designation with two owners.
        "bsi" => {
            matches!(
                word,
                "BS" | "BSI"
                    | "DD"
                    | "PD"
                    | "PAS"
                    | "TS"
                    | "HB"
                    | "PP"
                    | "BIP"
                    | "EP"
                    | "AMD"
                    | "DISC"
            ) || word.starts_with("NA+")
                || upper.starts_with("NA TO ")
        }
        // The ASME head (the gem's `Pubid::Asme::PREFIXES`, the sole
        // publisher token) plus its `ASME/ANS` joint face. The other
        // joint shapes the asme grammar accepts print another
        // publisher's token first (`CSA …/ASME …`, `API …/ASME …`,
        // `ISO/ASME …`); those stay unowned here, so an input only the
        // asme grammar parses resolves to asme by its single hit.
        "asme" => word == "ASME" || word.starts_with("ASME/"),
        // The JCGM head (the gem's `Pubid::Jcgm::PREFIXES`, the sole
        // publisher token; every JCGM face — the guides, the GUM series,
        // the meetings and the supplements — prints it first).
        "jcgm" => word == "JCGM",
        // The OMG head (the gem's `Pubid::Omg::PREFIXES`, the sole
        // publisher token; the parser also accepts no other leading word).
        "omg" => word == "OMG",
        // The SAE head (the gem's `Pubid::Sae::PREFIXES`, the sole
        // publisher token; the document families — AMS / AIR / ARP / AS /
        // J / MA — follow it and are excluded).
        "sae" => word == "SAE",
        // The ASTM head (the gem's `Pubid::Astm::PREFIXES`, the sole
        // publisher token) plus the glued `ISO/ASTMTR…` Technical Report
        // face, whose ASTM token sits welded to the type token after the
        // slash — the gem's `prefix_token_occurs?` accepts a prefix with no
        // trailing boundary for exactly this spelling, and its dispatch
        // resolves the input to astm rather than to the co-publisher. The
        // publisher-less faces the corpus normalizes to (`TR1-EB`,
        // `ADJD2148`, `MNL15-EB`) carry no ASTM token at all, so the vote
        // names no owner there — they stay ambiguous, exactly as before the
        // port, rather than this table claiming a bare series token
        // (`TR`, `MONO`, `DS`) that other flavors print too.
        "astm" => word == "ASTM" || word.starts_with("ISO/ASTMTR"),
        // The 3GPP head (the gem's `Pubid::Tgpp::PREFIXES`, the printed
        // `3GPP TS …` form; the bare document types TR / TS are
        // ambiguous — JIS uses them too — and are excluded).
        "tgpp" => word == "3GPP",
        // The IDF head (the gem's `Pubid::Idf::PREFIXES`, the sole
        // publisher token; the draft stages and the Reviewed Methods
        // follow the `IDF/` slash and are excluded).
        "idf" => word == "IDF",
        // The CalConnect head (the gem's `Pubid::Calconnect::PREFIXES`, the
        // sole publisher token; the series follows the `CC/` slash, so the
        // head token carries the vote on the series faces too).
        "calconnect_pfs" => head == "CC",
        // The CSA head (the gem's `Pubid::Csa::PREFIXES`: `CAN/CSA`,
        // `CAN3`, `CSA`). The national wrappers print a dash-glued code
        // after the prefix (`CAN/CSA-Z662:23`, `CAN3-Z299.0-86`), so the
        // dash-joined spelling counts too; the code-only faces the corpus
        // normalizes to (`B651HB-18`) carry no publisher token at all and
        // stay unowned.
        "csa" => {
            word == "CSA"
                || word == "CAN/CSA"
                || word.starts_with("CAN/CSA-")
                || word.starts_with("CAN3-")
        }
        // The CIE head (the gem's `Pubid::Cie::PREFIXES`, the sole
        // publisher token; every CIE class prints it first).
        "cie" => word == "CIE",
        // The BIPM heads (the gem's `Pubid::Bipm::PREFIXES`): the publisher
        // token, the journal, the two SI-family series tokens that lead a
        // reference on their own (`SI Brochure …`, `SI MEP …`) and the 13
        // committee acronyms.
        "bipm" => {
            matches!(
                word,
                "BIPM"
                    | "METROLOGIA"
                    | "CIPM"
                    | "CGPM"
                    | "JCRB"
                    | "CCTF"
                    | "CCQM"
                    | "CCT"
                    | "CCL"
                    | "CCAUV"
                    | "CCU"
                    | "CCM"
                    | "CCEM"
                    | "CCPR"
                    | "CCRI"
            ) || upper.starts_with("SI BROCHURE")
                || upper.starts_with("SI MEP")
        }
        // The EASC heads (the gem's `Pubid::Easc::PREFIXES`): the Cyrillic
        // canonical series and their Latin transliterations.
        "easc" => matches!(
            word,
            "\u{41f}\u{41c}\u{413}" | "\u{420}\u{41c}\u{413}" | "PMG" | "RMG"
        ),
        // The ASD-STAN heads (the gem's `Pubid::AsdStan::PREFIXES`): the
        // organization prefix, the STE token, the SMS series and the
        // attested S-Series member codes — never a bare `S` (a one-letter
        // head would claim the `S-…` designations other flavors own).
        "asd_stan" => matches!(
            word,
            "ASD-STAN"
                | "ASD-STE100"
                | "SM-0001"
                | "S1000D"
                | "S2000M"
                | "S3000L"
                | "S4000P"
                | "S5000F"
                | "S6000T"
                | "SX000I"
                | "SX001G"
                | "SX005G"
        ),
        // The AIA heads (the gem's `Pubid::Aia::PREFIXES`): the
        // association mark and the NAS program's series tokens. The glued
        // catalogue faces (`NAS488`, `NA0132`, `NA0001-NA0006`) and the
        // dash-joined specification faces (`AIA-07500-001`, `SGC-1`) print
        // no space after the token, so a digit / dash / slash continuation
        // counts as the same head — without it `NAS488` and `MS 24665`
        // would stay unowned against the gb artifact's generic
        // `<publisher> <number>` parse. The head token carries the
        // `AIA/NAS` joint face (`AIA/NAS 979`). BSI's national annex
        // (`NA to BS EN …`) prints the shared `NA` token with no number
        // behind it; the AIA grammar rejects that string, so it never
        // reaches this vote and stays with bsi.
        "aia" => AIA_PREFIXES.iter().any(|prefix| {
            head == *prefix
                || head.strip_prefix(prefix).is_some_and(|rest| {
                    rest.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '/')
                })
        }),
        // The ASHRAE head (the gem's `Pubid::Ashrae::PREFIXES`): the
        // association token alone. The grammar also accepts the
        // `Ashrae`-free `N`-less faces (`Interpretations for Standard
        // 15.2-2022` names no publisher token), which carry no leading
        // designator to vote with.
        "ashrae" => word == "ASHRAE",
        // The OIML head (the gem's `Pubid::Oiml::PREFIXES`): the
        // organization token, including the `OIML-CS` certification
        // series and the glued `OIML-CS` face.
        "oiml" => head == "OIML" || head.starts_with("OIML-"),
        _ => false,
    }
}

/// Resolve one input to its canonical publisher URL: parse (detection
/// picks the flavor when `flavor` is `None`), match the table, render.
pub fn resolve(input: &str, flavor: Option<&str>) -> Result<Resolved, ResolveError> {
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
            None => detect_identifier(input)?,
        }
    };

    let hash = identifier.to_hash();
    let type_tag = hash
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let Some(entry) = resolver_table()
        .entries
        .iter()
        .find(|entry| entry.flavor == flavor_name && entry.matches(&hash))
    else {
        return Err(ResolveError::Unmapped {
            flavor: flavor_name,
            type_tag,
        });
    };

    let slots = slot_map(&type_tag, &hash);
    let url = render(&entry.canonical, &slots).ok_or_else(|| ResolveError::Render {
        detail: format!(
            "canonical template {:?} has a slot the hash does not carry",
            entry.canonical
        ),
    })?;
    let alternates = entry
        .alternates
        .iter()
        .filter_map(|template| render(template, &slots))
        .collect();
    let doi = entry
        .doi
        .as_ref()
        .and_then(|template| render(template, &slots));
    let doi_url = doi.as_ref().map(|name| format!("https://doi.org/{name}"));

    Ok(Resolved {
        flavor: flavor_name,
        type_tag,
        url,
        alternates,
        doi,
        doi_url,
        source: entry.source.clone(),
    })
}

// ---------------------------------------------------------------------------
// Slot derivation
// ---------------------------------------------------------------------------

/// The render slots: the hash's scalar attributes plus the derived
/// slots. `BTreeMap` keeps the derived-slot computation deterministic
/// and the test receipts stable.
fn slot_map(type_tag: &str, hash: &Value) -> BTreeMap<String, String> {
    let mut slots = BTreeMap::new();
    if let Some(object) = hash.as_object() {
        for (name, value) in object {
            if name == "_type" {
                continue;
            }
            match value {
                Value::String(text) => {
                    slots.insert(name.clone(), text.clone());
                }
                Value::Number(number) => {
                    slots.insert(name.clone(), number.to_string());
                }
                Value::Bool(flag) => {
                    slots.insert(name.clone(), flag.to_string());
                }
                // Arrays and objects never slot directly: the derived
                // slots below render them (the UN path array, for
                // instance).
                _ => {}
            }
        }
    }

    let suffix = type_tag.rsplit(':').next().unwrap_or_default();
    match hash.get("_type").and_then(Value::as_str) {
        Some("pubid:arxiv:eprint") => {
            derive_arxiv(&mut slots, hash);
        }
        Some(t) if t.starts_with("pubid:eu:") => {
            derive_eu(&mut slots, suffix, hash);
        }
        Some("pubid:un:document") => {
            derive_un(&mut slots, hash);
        }
        Some(t) if t.starts_with("pubid:w3c:") => {
            derive_w3c_dated(&mut slots, suffix, hash);
        }
        Some(t) if t.starts_with("pubid:iho:") => {
            derive_iho(&mut slots, suffix, hash);
        }
        Some(t) if t.starts_with("pubid:jis:") => {
            derive_jis(&mut slots, hash);
        }
        Some(t) if t.starts_with("pubid:etsi:") => {
            derive_etsi(&mut slots, hash);
        }
        Some(t) if t.starts_with("pubid:iala:") => {
            derive_iala(&mut slots, suffix, hash);
        }
        Some(t) if t.starts_with("pubid:itu:") => {
            derive_itu(&mut slots, suffix, hash);
        }
        Some(t) if t.starts_with("pubid:nist:") => {
            derive_nist(&mut slots, hash);
        }
        Some("pubid:ieee:standard") => {
            derive_ieee(&mut slots, hash);
        }
        Some(t) if t.starts_with("pubid:astm:") => {
            derive_astm(&mut slots, suffix, hash);
        }
        Some("pubid:sae:identifier") => {
            derive_sae(&mut slots, hash);
        }
        _ => {}
    }
    slots
}

/// `{arxiv_id}` and `{arxiv_doi_id}`: the abs id keeps the subject
/// class (`math.GT/0309136`); the DOI id drops it (`math/0309136`),
/// per the DOI line arXiv prints on the abs page.
fn derive_arxiv(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let Some(year) = hash.get("year").and_then(Value::as_u64) else {
        return;
    };
    let Some(month) = hash.get("month").and_then(Value::as_u64) else {
        return;
    };
    let Some(number) = hash.get("number").and_then(Value::as_str) else {
        return;
    };
    let stamp = format!("{:02}{:02}", year % 100, month);
    let abs_id = match (hash.get("archive"), hash.get("subject_class")) {
        (Some(Value::String(archive)), Some(Value::String(class))) => {
            format!("{archive}.{class}/{stamp}{number}")
        }
        (Some(Value::String(archive)), _) => format!("{archive}/{stamp}{number}"),
        _ => format!("{stamp}.{number}"),
    };
    let doi_id = match hash.get("archive") {
        Some(Value::String(archive)) => format!("{archive}/{stamp}{number}"),
        _ => format!("{stamp}.{number}"),
    };
    slots.insert("arxiv_id".to_string(), abs_id);
    slots.insert("arxiv_doi_id".to_string(), doi_id);
}

/// `{eli_tag}` and `{celex}`: the ELI act token (`reg`/`dir`/`dec`)
/// and the CELEX number `3{year}{R|L|D}{number}`, the number
/// zero-padded to four digits (Reg 2016/679 → `32016R0679`).
fn derive_eu(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    let (eli, letter) = match suffix {
        "regulation" => ("reg", 'R'),
        "directive" => ("dir", 'L'),
        "decision" => ("dec", 'D'),
        _ => return,
    };
    slots.insert("eli_tag".to_string(), eli.to_string());
    let (Some(year), Some(number)) = (
        hash.get("year").and_then(Value::as_str),
        hash.get("number").and_then(Value::as_str),
    ) else {
        return;
    };
    slots.insert("celex".to_string(), format!("3{year}{letter}{number:0>4}"));
}

/// `{un_symbol}`: the full symbol, the path tokens joined with the
/// trailing number (`A/RES/78/1`).
fn derive_un(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let Some(number) = hash.get("number").and_then(Value::as_str) else {
        return;
    };
    let mut parts: Vec<&str> = hash
        .get("path")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    parts.push(number);
    slots.insert("un_symbol".to_string(), parts.join("/"));
}

/// `{w3c_dated}`: the dated TR companion path
/// (`{yyyy}/{TOKEN}-{slug}-{date}`), present only when the
/// identifier carries a date and its kind prints a maturity token.
fn derive_w3c_dated(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    let Some(token) = w3c_token(suffix) else {
        return;
    };
    let (Some(date), Some(number)) = (
        hash.get("date").and_then(Value::as_str),
        hash.get("number").and_then(Value::as_str),
    ) else {
        return;
    };
    if date.len() < 4 {
        return;
    }
    slots.insert(
        "w3c_dated".to_string(),
        format!("{}/{token}-{number}-{date}", &date[..4]),
    );
}

/// The printed maturity token per `_type` suffix (the mirror of the
/// w3c flavor's kind tokens; the data-file templates reference the
/// derived slot, not the token).
fn w3c_token(suffix: &str) -> Option<&'static str> {
    match suffix {
        "note" => Some("NOTE"),
        "draft-note" => Some("DNOTE"),
        "working-draft" => Some("WD"),
        "candidate-recommendation" => Some("CR"),
        "candidate-recommendation-draft" => Some("CRD"),
        "recommendation" => Some("REC"),
        "proposed-recommendation" => Some("PR"),
        "proposed-edited-recommendation" => Some("PER"),
        "superseded-recommendation" => Some("SPSD"),
        "obsolete-recommendation" => Some("OBSL"),
        _ => None,
    }
}

/// `{iho_page}`: the series designator, lowercase (`s-411`, `b-12`),
/// as the IHO publication pages key on iho.int.
fn derive_iho(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    let letter = match suffix {
        "standard" => "s",
        "publication" => "p",
        "miscellaneous" => "m",
        "bathymetric" => "b",
        "capacity_building" => "c",
        _ => return,
    };
    let Some(number) = hash.get("number").and_then(Value::as_str) else {
        return;
    };
    slots.insert("iho_page".to_string(), format!("{letter}-{number}"));
}

/// `{jis_bunsyo_id}`: the JSA Webdesk `bunsyo_id` query token — the
/// printed designation with its spaces query-encoded
/// (`JIS%20X%200208:1997`); the parts trail hyphen-joined
/// (`JIS%20B%202005-2-1:2019`).
fn derive_jis(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let (Some(series), Some(number), Some(year)) = (
        hash.get("series").and_then(Value::as_str),
        hash.get("number").and_then(Value::as_str),
        scalar(hash, "year"),
    ) else {
        return;
    };
    let mut id = format!("JIS%20{series}%20{number}");
    let parts: Vec<&str> = hash
        .get("parts")
        .and_then(Value::as_array)
        .map(|parts| parts.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if !parts.is_empty() {
        id.push('-');
        id.push_str(&parts.join("-"));
    }
    id.push(':');
    id.push_str(&year);
    slots.insert("jis_bunsyo_id".to_string(), id);
}

/// `{etsi_dir}` / `{etsi_bucket}` / `{etsi_leaf}`: the ETSI deliver
/// directory of the number — the publisher's own file tree
/// (`etsi_ts/102100_102199/10211201/`).
///
/// The directory token is the lowercase kind (`EN` → `en`, `I-ETS` →
/// `i_ets`); the bucket is the number's hundred, padded to the
/// number's digits (`300 451` → `300400_300499`, `059` →
/// `001_099`); the leaf is the number's digits with every part
/// appended zero-padded to two digits (`300 019-1-0` →
/// `3000190100`). GS/GR numbers carry a letter prefix that becomes a
/// path segment (`etsi_gs/AFI/001_099/001/`); GTS numbers are dotted
/// (`03.04` → `etsi_gts/03/0304/`, the `GSM` prefix is not a path
/// segment).
fn derive_etsi(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let Some(kind) = hash.get("type").and_then(Value::as_str) else {
        return;
    };
    let Some(number) = hash.get("number").and_then(Value::as_str) else {
        return;
    };
    let Some(dir) = etsi_dir(kind) else {
        return;
    };
    let derived = match kind {
        "GS" | "GR" => etsi_prefix_bucket(number),
        "GTS" => etsi_gts(number),
        _ => etsi_numeric(dir, number, hash),
    };
    let Some((bucket, leaf)) = derived else {
        return;
    };
    slots.insert("etsi_dir".to_string(), dir.to_string());
    slots.insert("etsi_bucket".to_string(), bucket);
    slots.insert("etsi_leaf".to_string(), leaf);
}

/// The ETSI deliver directory token per kind (the lowercase
/// `etsi_<kind>` segment; `I-ETS` → `i_ets`); `None` for the kinds
/// with no deliver directory (ETS) — and the entry's `when` never
/// matches those.
fn etsi_dir(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "EN" => "en",
        "TS" => "ts",
        "TR" => "tr",
        "EG" => "eg",
        "ES" => "es",
        "ETR" => "etr",
        "I-ETS" => "i_ets",
        "GS" => "gs",
        "GR" => "gr",
        "GTS" => "gts",
        "SR" => "sr",
        "TBR" => "tbr",
        "TCRTR" => "tcrtr",
        "NET" => "net",
        _ => return None,
    })
}

/// The numeric kinds: bucket from the number's hundred, leaf from
/// the digits plus the zero-padded parts.
fn etsi_numeric(dir: &str, number: &str, hash: &Value) -> Option<(String, String)> {
    let digits: String = number.chars().filter(|c| *c != ' ').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let width = digits.len();
    let n: u64 = digits.parse().ok()?;
    let block = n - n % 100;
    let (lo, hi) = etsi_bucket(dir, block);
    let mut leaf = digits;
    if let Some(parts) = hash.get("parts").and_then(Value::as_array) {
        for part in parts {
            let part = part.as_str()?;
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            leaf.push_str(&format!("{part:0>2}"));
        }
    }
    Some((format!("{lo:0width$}_{hi:0width$}"), leaf))
}

/// The `etsi_bucket` `(lo, hi)`: the number's hundred plus 99, with
/// the probed first-block labels that start one above the hundred
/// (`etsi_en/300001_300099`, not `300000_300099`).
fn etsi_bucket(dir: &str, block: u64) -> (u64, u64) {
    let first = matches!(
        (dir, block),
        ("en", 300_000)
            | ("eg", 200_000)
            | ("tr", 100_000)
            | ("i_ets", 300_000)
            | ("etr", 0)
            | ("net", 0)
            | ("tbr", 0)
            | ("tcrtr", 0)
            | ("sr", 2_000)
            | ("sr", 3_000)
            | ("sr", 80_000)
    );
    (block + u64::from(first), block + 99)
}

/// The letter-prefixed kinds (GS/GR): `<prefix>/<bucket>/<number>`
/// (`AFI 001` → `AFI/001_099/001`).
fn etsi_prefix_bucket(number: &str) -> Option<(String, String)> {
    let mut words = number.split_whitespace();
    let (Some(prefix), Some(num)) = (words.next(), words.next()) else {
        return None;
    };
    if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let width = num.len();
    let n: u64 = num.parse().ok()?;
    let block = n - n % 100;
    let lo = if block == 0 { 1 } else { block };
    Some((
        format!("{prefix}/{lo:0width$}_{:0width$}", block + 99),
        num.to_string(),
    ))
}

/// The dotted GTS numbers: the prefix is the bucket segment, the
/// leaf the dotted digits joined (`03.04` → `03/0304`).
fn etsi_gts(number: &str) -> Option<(String, String)> {
    let dotted = number.split_whitespace().last().unwrap_or(number);
    let (a, b) = dotted.split_once('.')?;
    if a.is_empty()
        || b.is_empty()
        || !a.chars().all(|c| c.is_ascii_digit())
        || !b.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    Some((a.to_string(), format!("{a:0>2}{b:0>2}")))
}

/// `{iala_slug}`: the IALA product-page key — the kind letter and
/// number lowercased (`G1004` → `g1004`, `C0103-1` → `c0103-1`), a
/// publication's slug, and an annex its base document (`G1045 Annex`
/// → `g1045`).
fn derive_iala(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    match suffix {
        "publication" => {
            if let Some(number) = hash.get("number").and_then(Value::as_str) {
                slots.insert("iala_slug".to_string(), number.to_lowercase());
            }
        }
        "annex" => {
            let Some(base) = hash.get("base") else {
                return;
            };
            let Some(base_type) = base.get("_type").and_then(Value::as_str) else {
                return;
            };
            let Some(number) = base.get("number").and_then(Value::as_str) else {
                return;
            };
            let base_suffix = base_type.rsplit(':').next().unwrap_or_default();
            if let Some(letter) = iala_letter(base_suffix) {
                slots.insert(
                    "iala_slug".to_string(),
                    format!("{letter}{}", number.to_lowercase()),
                );
            }
        }
        _ => {
            let Some(letter) = iala_letter(suffix) else {
                return;
            };
            let Some(number) = hash.get("number").and_then(Value::as_str) else {
                return;
            };
            slots.insert(
                "iala_slug".to_string(),
                format!("{letter}{}", number.to_lowercase()),
            );
        }
    }
}

/// The IALA kind letter (the product-page key prefix); `None` for
/// the kinds with no product page (letter, general-assembly,
/// product-specification).
fn iala_letter(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "guideline" => "g",
        "recommendation" => "r",
        "standard" => "s",
        "manual" => "m",
        "model-course" => "c",
        _ => return None,
    })
}

/// `{itu_code}` and `{itu_revision}`: the ITU recommendation's
/// series-qualified code (`G.711`, `G.722.2`, `BT.2020`) and the
/// ITU-R resolution's revision chain (`1-9-2023`, `75-2023`).
///
/// The recommendation code renders only for the clean single-document
/// face (sector T/R, series and number, none of the edition-word,
/// qualifier, range, attachment or implementers'-guide facets — those
/// have no attested page). The revision chain is the parts plus the
/// year; absent when the resolution carries no year (the undated entry
/// canonical is the series landing page).
fn derive_itu(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    match suffix {
        "recommendation" => {
            if !matches!(hash.get("sector").and_then(Value::as_str), Some("T" | "R")) {
                return;
            }
            if [
                "series_suffix",
                "qualifier",
                "range_end",
                "series_dash",
                "attachment",
                "imp_marker",
            ]
            .iter()
            .any(|key| hash.get(key).is_some())
            {
                return;
            }
            let (Some(series), Some(number)) = (
                hash.get("series").and_then(Value::as_str),
                hash.get("number").and_then(Value::as_str),
            ) else {
                return;
            };
            let mut code = format!("{series}.{number}");
            if let Some(subseries) = hash.get("subseries").and_then(Value::as_str) {
                code.push('.');
                code.push_str(subseries);
            }
            slots.insert("itu_code".to_string(), code);
        }
        "resolution" => {
            let Some(year) = scalar(hash, "year") else {
                return;
            };
            let mut revision: Vec<String> = hash
                .get("parts")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            revision.push(year);
            slots.insert("itu_revision".to_string(), revision.join("-"));
        }
        _ => {}
    }
}

/// `{nist_doi}`: the NIST DOI document id (the `10.6028/` prefix is
/// NIST's DOI prefix) — `NIST.{series}.{number}{part}{edition}{volume}`:
/// the part token (`pt1` for the `pt` part type, the bare value for a
/// letter), the edition (`r5`, `r1A`), the volume (`v1`). A year-form
/// `e` edition (`e1993`, the publication date the flavor models as an
/// edition) is not part of the DOI id; a handbook-style dash year
/// (`additional_text`) has no attested DOI and emits no slot.
fn derive_nist(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let (Some(series), Some(number)) = (
        hash.get("series").and_then(Value::as_str),
        hash.get("number").and_then(Value::as_str),
    ) else {
        return;
    };
    let mut id = format!("NIST.{series}.{number}");
    if let Some(part) = hash.get("part") {
        let Some(value) = part.get("value").and_then(Value::as_str) else {
            return;
        };
        if part.get("type").and_then(Value::as_str) == Some("pt") {
            id.push_str("pt");
        }
        id.push_str(value);
    }
    if let Some(edition) = hash.get("edition") {
        if edition.get("additional_text").is_some() {
            return;
        }
        let (Some(kind), Some(value)) = (
            edition.get("type").and_then(Value::as_str),
            scalar(edition, "id"),
        ) else {
            return;
        };
        let year_form =
            kind == "e" && value.len() == 4 && value.chars().all(|c| c.is_ascii_digit());
        if !year_form {
            id.push_str(kind);
            id.push_str(&value);
        }
    }
    if let Some(volume) = scalar(hash, "volume") {
        id.push_str(&format!("v{volume}"));
    }
    slots.insert("nist_doi".to_string(), id);
}

/// `{ieee_key}`: the standards.ieee.org legacy deep-link key of a
/// published IEEE standard — the number and its dot parts joined with
/// underscores plus the year (`802_3-2022`, `C95_1-2019`,
/// `C37_06_1-2000`). Non-numeric parts (the corrigendum-style parts)
/// emit no slot.
fn derive_ieee(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let (Some(number), Some(year)) = (
        hash.get("number").and_then(Value::as_str),
        hash.get("year").and_then(Value::as_str),
    ) else {
        return;
    };
    let parts: Vec<&str> = hash
        .get("parts")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if parts
        .iter()
        .any(|part| part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()))
    {
        return;
    }
    let mut key = String::new();
    if let Some(prefix) = hash.get("prefix").and_then(Value::as_str) {
        key.push_str(prefix);
    }
    key.push_str(number);
    for part in parts {
        key.push('_');
        key.push_str(part);
    }
    key.push('-');
    key.push_str(year);
    slots.insert("ieee_key".to_string(), key);
}

/// `{astm_key}`: the store.astm.org product key (`d1234-13`,
/// `a0204_a0204m-17r22`, `e2701-13r20e01`, `mnl1-9th-eb`,
/// `ds11-s1-eb`, `rr-a01-1001`, `adjd2148`, `tr1-eb`). Each kind's
/// key shape is the one the publisher's own catalogue links carry; a
/// document without the fields the key needs emits no slot.
fn derive_astm(slots: &mut BTreeMap<String, String>, suffix: &str, hash: &Value) {
    let Some(number) = hash.get("number").and_then(Value::as_str) else {
        return;
    };
    let format_suffix = scalar(hash, "format_suffix")
        .map(|text| text.to_lowercase())
        .unwrap_or_default();
    let key = match suffix {
        "standard" => {
            let (Some(letter), Some(year)) = (
                hash.get("letter").and_then(Value::as_str),
                hash.get("year").and_then(Value::as_str),
            ) else {
                return;
            };
            if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                return;
            }
            let Some(yy) = two_digit(year) else {
                return;
            };
            let code = format!("{}{number:0>4}", letter.to_lowercase());
            let mut key = code.clone();
            if hash.get("dual_m") == Some(&Value::Bool(true)) {
                key.push('_');
                key.push_str(&code);
                key.push('m');
            }
            key.push('-');
            key.push_str(&yy);
            if let Some(sub_year) = hash.get("sub_year").and_then(Value::as_str) {
                key.push_str(&sub_year.to_lowercase());
            }
            if let Some(reapproval) = scalar(hash, "reapproval") {
                let Some(rr) = two_digit(&reapproval) else {
                    return;
                };
                key.push('r');
                key.push_str(&rr);
            }
            if let Some(edition) = scalar(hash, "edition") {
                let Ok(edition) = edition.parse::<u32>() else {
                    return;
                };
                key.push_str(&format!("e{edition:02}"));
            }
            key
        }
        "manual" | "monograph" => {
            if format_suffix.is_empty() {
                return;
            }
            let prefix = if suffix == "manual" { "mnl" } else { "mono" };
            let mut key = format!("{prefix}{}", number.to_lowercase());
            if let Some(edition) = scalar(hash, "edition") {
                key.push('-');
                key.push_str(&edition.to_lowercase());
            }
            key.push_str(&format_suffix);
            key
        }
        "data-series" => {
            if format_suffix.is_empty() {
                return;
            }
            let mut key = format!("ds{}", number.to_lowercase());
            let suffix_letter = hash.get("suffix").and_then(Value::as_str);
            if let Some(letter) = suffix_letter {
                key.push_str(&letter.to_lowercase());
            }
            if let Some(subseries) = scalar(hash, "subseries") {
                if suffix_letter.is_none() {
                    key.push_str("-s");
                }
                key.push_str(&subseries.to_lowercase());
            }
            if hash.get("hol_suffix") == Some(&Value::Bool(true)) {
                key.push_str("hol");
            }
            key.push_str(&format_suffix);
            key
        }
        "research-report" => {
            let Some(committee) = hash.get("committee").and_then(Value::as_str) else {
                return;
            };
            format!("rr-{}-{}", committee.to_lowercase(), number.to_lowercase())
        }
        "adjunct" => {
            let mut key = format!("adj{}", number.to_lowercase());
            if hash.get("ea_suffix") == Some(&Value::Bool(true)) {
                key.push_str("-ea");
            }
            if hash.get("dvd_suffix") == Some(&Value::Bool(true)) {
                key.push_str("dvd");
            }
            key
        }
        "technical-report" => {
            if format_suffix.is_empty() {
                return;
            }
            format!("tr{}{format_suffix}", number.to_lowercase())
        }
        _ => return,
    };
    slots.insert("astm_key".to_string(), key);
}

/// `{sae_doi_id}`: the SAE DOI document id (the `10.4271/` prefix is
/// SAE's DOI prefix) — the kind abbreviation without hyphens, the
/// number, the slash part, the revision and the `_YYYYMM` date stamp
/// (`AMS4121J`, `AMSQQA250/4B`, `J3016_202104`, `J3117/2_202209`).
/// The plain year, reaffirmation, supersession and amendment are not
/// part of the DOI id.
fn derive_sae(slots: &mut BTreeMap<String, String>, hash: &Value) {
    let (Some(abbr), Some(number)) = (
        hash.get("type")
            .and_then(|kind| kind.get("abbr"))
            .and_then(Value::as_str),
        hash.get("number").and_then(Value::as_str),
    ) else {
        return;
    };
    let mut id = format!("{}{number}", abbr.replace('-', ""));
    if let Some(part) = hash.get("part").and_then(Value::as_str) {
        id.push('/');
        id.push_str(part);
    }
    if let Some(revision) = hash.get("revision").and_then(Value::as_str) {
        id.push_str(revision);
    }
    if let Some(date) = hash.get("date") {
        let (Some(year), Some(month)) = (
            date.get("year").and_then(Value::as_u64),
            date.get("month").and_then(Value::as_u64),
        ) else {
            return;
        };
        id.push_str(&format!("_{year:04}{month:02}"));
    }
    slots.insert("sae_doi_id".to_string(), id);
}

/// The last two digits of a year-like value (`2013` → `13`, `R07` →
/// `07`, `R2023` → `23`).
fn two_digit(value: &str) -> Option<String> {
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 2 {
        return None;
    }
    Some(digits[digits.len() - 2..].to_string())
}

/// A scalar hash field as its slot string (a number renders as its
/// digits, as in the slot map).
fn scalar(hash: &Value, name: &str) -> Option<String> {
    match hash.get(name)? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Template rendering
// ---------------------------------------------------------------------------

/// Render a template: every `{slot}` is looked up in the slot map; a
/// missing slot leaves the template unrendered (`None` — alternates
/// skip, the canonical surfaces a [`ResolveError::Render`]).
fn render(template: &str, slots: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let end = rest[start..].find('}')? + start;
        out.push_str(&rest[..start]);
        let slot = &rest[start + 1..end];
        out.push_str(slots.get(slot)?);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}
