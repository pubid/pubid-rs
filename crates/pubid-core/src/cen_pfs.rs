//! The `cen_pfs` flavor: the PFS-compiled twin of [`crate::cen_cenelec`].
//!
//! This is a **compiled** flavor: its grammar is pubid-grammar's
//! `definitions/cen.pfs` compiled into the vendored
//! `artifacts/cen_pfs.json` envelope, and the definition declares the
//! CEN/CENELEC scheme's canonical wire tags (`pubid:cencenelec:…`) and
//! URN namespace (`cen`). The twin therefore registers beside the coded
//! flavor as a parity alias — one scheme, one `_type`, one global
//! resolution — and adds no identity of its own: it builds the coded
//! [`CenIdentifier`] and returns it through the fleet [`Identifier`], so
//! `to_hash`, the human and the URN are the coded flavor's own bytes.
//!
//! # What the compiled definition changes
//!
//! Only the bound wire map and the builder that reads it. Where the coded
//! artifact binds a `parts[]` run, a `type_with_stage` token and an
//! `amd_*` / `cor_*` supplement capture set, the compiled envelope binds
//! the definition's flat columns and its declared token/stage/supplement
//! features:
//!
//! - the **type-position token** (`CEN/TR`, `CLC/TS`) and the
//!   **publisher-position token** (`CR`, `CWA`, `ES`, `ENV`, `HD`, and the
//!   `Guide` word) both select the concrete class;
//! - the **declared draft stages** bind as their printed abbreviation
//!   (`prEN`, `FprEN`) and serialize as the typed-stage wire code;
//! - `part` / `part_separator` bind flat (the coded grammar joins a
//!   `parts[]` run), and the printed default `-` serializes nothing;
//! - the **supplement run** binds `supplement_kind` (`A` / `AC`) with its
//!   ordinal, year and month per item: a `+`-joined run is a consolidated
//!   bundle over its members (stating its `consolidates` edge, pubid#806),
//!   a single `/`-joined item wraps its base as the amendment or
//!   corrigendum;
//! - the **adopted-base dispatch** is the definition's coded escape hatch:
//!   the captured adopted run parses with the owning scheme's flavor (the
//!   crate's ISO/IEC adopted-string cast), an `ENV`-published adoption is
//!   the prestandard, and an `EN` with a bare number in the IEC range
//!   60000–79999 adopts the corresponding IEC standard implicitly
//!   (pubid#874, the `implicit_adoption` facet). The wrapper's own glued
//!   edition face (`HD IEC 60364-8-81 ED1`) lifts out of the run onto the
//!   wrapper's `edition` column before the delegation — the owning flavor
//!   drops it.
//!
//! # Routing
//!
//! The twin claims the coded flavor's prefixes, so detection keeps
//! resolving `EN …` / `CEN …` / `CLC …` to `cen_cenelec` (the crate's
//! leading-token vote names that flavor the owner and this module carries
//! no arm). The twin is reached through its own flavor name.

use serde_json::Value;

use crate::artifact::cen_pfs_artifact;
use crate::bound::{capture_in, optional_at};
use crate::cen_cenelec::{parse_adopted_string, CenAdopted, CenIdentifier, CenKind, TYPED_STAGES};
use crate::conformance::Identifier;
use crate::error::{Error, Result};
use crate::relation::EqualityIgnored;

use CenKind::*;

/// The `cen_pfs` flavor's parse entry: the compiled envelope's bound hash
/// through the twin's builder cast, returning the coded CEN/CENELEC
/// identifier (the scheme's single identity).
pub fn parse_entry(input: &str) -> Result<Identifier> {
    let artifact = cen_pfs_artifact()?;
    let bound = artifact.parse_and_bind(CenIdentifier::ENTRY, input)?;
    Ok(Identifier::CenCenelec(build(&bound)?))
}

/// The builder cast: the base document, its supplement run, then the
/// fragment wrapper (the reference's own order).
fn build(bound: &Value) -> Result<CenIdentifier> {
    let base = build_base_document(bound)?;
    let wrapped = apply_supplements(base, bound)?;
    wrap_fragment(wrapped, bound)
}

/// The document the supplements apply to: the adopted-base dispatch, its
/// implicit-adoption probe, else the plain document cast.
fn build_base_document(bound: &Value) -> Result<CenIdentifier> {
    if let Some(adopted) = optional_at(bound, "adopted") {
        return build_adopted(bound, adopted);
    }
    if let Some(implicit) = implicit_adoption(bound)? {
        return Ok(implicit);
    }
    let kind = document_kind(bound);
    let mut identifier = plain_fields(bound, kind);
    identifier.kind = kind;
    Ok(identifier)
}

// ---------------------------------------------------------------------------
// The adopted-base dispatch (the definition's coded escape hatch)
// ---------------------------------------------------------------------------

/// The captured adopted run: the wrapper's glued edition face lifts out
/// first, the run parses with the owning scheme's flavor, and the
/// publisher decides the wrapper class (an `ENV` adoption is the
/// prestandard, everything else the adopted European norm).
fn build_adopted(bound: &Value, adopted: &str) -> Result<CenIdentifier> {
    let (run, edition) = split_edition(adopted.trim());
    let adopted = parse_adopted_run(&run)?;
    let publisher = optional_at(bound, "publisher").map(str::to_string);
    let copublishers = copublishers(bound);
    let stage = typed_stage(bound);
    if publisher.as_deref() == Some("ENV") {
        return Ok(CenIdentifier {
            adopted: Some(adopted),
            publisher,
            ..empty(EuropeanPrestandard)
        });
    }
    Ok(CenIdentifier {
        adopted: Some(adopted),
        publisher,
        copublishers,
        stage,
        edition,
        ..empty(AdoptedEuropeanNorm)
    })
}

/// The adopted run parses with the owning scheme's flavor: an `IEC` lead
/// through IEC, an `ISO` lead through ISO. A run naming no known flavor is
/// a parse error (the reference's boundary — the coded flavor's foreign
/// reference is not reached here, because the twin's grammar only binds an
/// adopted run behind those leads).
fn parse_adopted_run(run: &str) -> Result<CenAdopted> {
    if run.starts_with("IEC") || run.starts_with("ISO") {
        return parse_adopted_string(run);
    }
    Err(Error::InvalidHash {
        detail: format!("adopted run {run:?} names no known flavor"),
    })
}

/// The declared glued edition face, lifted off the run's tail
/// (`HD IEC 60364-8-81 ED1` — the ordinal glues to the face). Returns the
/// cleaned run and the ordinal; a run with no face passes through
/// untouched.
fn split_edition(adopted: &str) -> (String, Option<String>) {
    if let Some(index) = adopted.rfind("ED") {
        let ordinal = &adopted[index + 2..];
        let before = &adopted[..index];
        if !ordinal.is_empty()
            && ordinal.bytes().all(|byte| byte.is_ascii_digit())
            && before.ends_with(char::is_whitespace)
        {
            return (before.trim_end().to_string(), Some(ordinal.to_string()));
        }
    }
    (adopted.to_string(), None)
}

/// The implicit IEC adoption (pubid#874): the `EN` publisher alone — no
/// copublishers, no part, no supplements — with a bare number in the IEC
/// range 60000–79999 adopts the corresponding IEC standard. The
/// ISO-only range is deliberately not mapped (too many real CEN
/// publications would change type).
fn implicit_adoption(bound: &Value) -> Result<Option<CenIdentifier>> {
    if optional_at(bound, "publisher") != Some("EN")
        || !copublishers(bound).is_empty()
        || optional_at(bound, "part").is_some()
        || !supplement_items(bound).is_empty()
    {
        return Ok(None);
    }
    let Some(number) = optional_at(bound, "number") else {
        return Ok(None);
    };
    let Ok(value) = number.parse::<u32>() else {
        return Ok(None);
    };
    if !(60_000..=79_999).contains(&value) {
        return Ok(None);
    }
    let year = optional_at(bound, "year").map(str::trim).unwrap_or("");
    let reference = if year.is_empty() {
        format!("IEC {number}")
    } else {
        format!("IEC {number}:{year}")
    };
    Ok(Some(CenIdentifier {
        adopted: Some(parse_adopted_string(&reference)?),
        implicit_adoption: EqualityIgnored(true),
        ..empty(AdoptedEuropeanNorm)
    }))
}

// ---------------------------------------------------------------------------
// The plain document cast
// ---------------------------------------------------------------------------

/// The class a reference selects: the type-position token (`guide`, then
/// `type`), then the publisher-position token (the publisher-type faces
/// `CR`/`CWA`/`ES`/`ENV`/`HD`), else the token-free default class.
fn document_kind(bound: &Value) -> CenKind {
    let token = optional_at(bound, "guide")
        .or_else(|| optional_at(bound, "type"))
        .or_else(|| optional_at(bound, "publisher").filter(|p| class_for_token(p).is_some()));
    token.and_then(class_for_token).unwrap_or(EuropeanNorm)
}

/// The concrete class each declared token selects.
fn class_for_token(token: &str) -> Option<CenKind> {
    match token {
        "TR" => Some(TechnicalReport),
        "TS" => Some(TechnicalSpecification),
        "Guide" => Some(Guide),
        "CR" => Some(CenReport),
        "CWA" => Some(CenWorkshopAgreement),
        "ES" => Some(EuropeanSpecification),
        "ENV" => Some(EuropeanPrestandard),
        "HD" => Some(HarmonizationDocument),
        _ => None,
    }
}

/// The declared draft stage: the captured abbreviation (`prEN`, `FprEN`)
/// is the typed-stage row whose wire code serializes.
fn typed_stage(bound: &Value) -> Option<&'static crate::cen_cenelec::CenStage> {
    let code = match optional_at(bound, "stage")? {
        "prEN" => "pren",
        "FprEN" => "fpren",
        // The compiled grammar binds a stage only from the declared
        // token set, so an other spelling cannot reach here.
        _ => return None,
    };
    TYPED_STAGES.iter().find(|stage| stage.code == code)
}

/// The document columns off the flat bound map.
fn plain_fields(bound: &Value, kind: CenKind) -> CenIdentifier {
    let read = |key: &'static str| optional_at(bound, key).map(str::to_string);
    CenIdentifier {
        kind,
        number: read("number"),
        part: read("part"),
        year: read("year"),
        range_sep: read("range_sep"),
        range_end: read("range_end"),
        sheet_number: read("sheet_number"),
        month: read("month"),
        version: read("version"),
        sheet: read("sheet"),
        // The printed default separator serializes nothing (absent is the
        // `-` default).
        part_separator: EqualityIgnored(read("part_separator").filter(|sep| sep != "-")),
        edition: read("edition"),
        interpretation_sheet: read("interpretation_sheet"),
        interpretation_sheet_year: read("interpretation_sheet_year"),
        interpretation_sheet_separator: EqualityIgnored(read("interpretation_sheet_separator")),
        interpretation_sheet_year_separator: EqualityIgnored(read(
            "interpretation_sheet_year_separator",
        )),
        draft_amendment_stage: read("draft_amendment_stage"),
        draft_amendment_number: read("draft_amendment_number"),
        draft_amendment_year: read("draft_amendment_year"),
        draft_amendment_separator: EqualityIgnored(read("draft_amendment_separator")),
        draft_amendment_year_separator: EqualityIgnored(read("draft_amendment_year_separator")),
        stage: typed_stage(bound),
        publisher: read("publisher").or_else(|| kind.default_publisher().map(str::to_string)),
        copublishers: copublishers(bound),
        ..empty(kind)
    }
}

/// The copublishers (`CLC`, `ETSI`), each bound per run item.
fn copublishers(bound: &Value) -> Vec<String> {
    bound
        .get("copublishers")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| capture_in(item, "copublisher").map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// An identifier with no columns set (the crate's shared empty shape).
fn empty(kind: CenKind) -> CenIdentifier {
    CenIdentifier {
        kind,
        number: None,
        part: None,
        year: None,
        range_sep: None,
        range_end: None,
        sheet_number: None,
        month: None,
        version: None,
        sheet: None,
        part_separator: EqualityIgnored(None),
        edition: None,
        interpretation_sheet: None,
        interpretation_sheet_year: None,
        interpretation_sheet_separator: EqualityIgnored(None),
        interpretation_sheet_year_separator: EqualityIgnored(None),
        draft_amendment_stage: None,
        draft_amendment_number: None,
        draft_amendment_year: None,
        draft_amendment_separator: EqualityIgnored(None),
        draft_amendment_year_separator: EqualityIgnored(None),
        stage: None,
        publisher: None,
        copublishers: Vec::new(),
        base: None,
        adopted: None,
        implicit_adoption: EqualityIgnored(false),
        identifiers: Vec::new(),
        relations: EqualityIgnored(Vec::new()),
    }
}

// ---------------------------------------------------------------------------
// The supplement run and the fragment wrapper
// ---------------------------------------------------------------------------

/// The supplement run's items, each unwrapped out of its `supplement` node
/// (the run's internal captures bind only through the item row).
fn supplement_items(bound: &Value) -> Vec<Value> {
    bound
        .get("supplements")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    row.get("supplement")
                        .cloned()
                        .unwrap_or_else(|| row.clone())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The run's dispatch: a `+`-joined item makes the bundle a consolidated
/// edition over its members (stating its `consolidates` edge toward the
/// first, pubid#806); a single `/`-joined item wraps the base as that
/// amendment or corrigendum.
fn apply_supplements(base: CenIdentifier, bound: &Value) -> Result<CenIdentifier> {
    let items = supplement_items(bound);
    if items.is_empty() {
        return Ok(base);
    }
    if items
        .iter()
        .any(|item| item.get("supplements_plus").is_some())
    {
        let mut identifiers = vec![base];
        for item in &items {
            identifiers.push(supplement_from(item, None)?);
        }
        let relations = identifiers
            .first()
            .map(|member| vec![crate::relation::Relation::consolidated(member.to_hash())])
            .unwrap_or_default();
        return Ok(CenIdentifier {
            identifiers,
            relations: EqualityIgnored(relations),
            ..empty(ConsolidatedIdentifier)
        });
    }
    supplement_from(&items[0], Some(base))
}

/// One supplement: the kind face selects the wrapper class, the ordinal,
/// year and month are its own columns.
fn supplement_from(item: &Value, base: Option<CenIdentifier>) -> Result<CenIdentifier> {
    let kind = match optional_at(item, "supplement_kind") {
        Some("A") => Amendment,
        Some("AC") => Corrigendum,
        Some(other) => {
            return Err(Error::InvalidHash {
                detail: format!("unknown supplement kind {other:?}"),
            })
        }
        None => {
            return Err(Error::InvalidHash {
                detail: "supplement run item carries no kind".to_string(),
            })
        }
    };
    let read = |key: &'static str| optional_at(item, key).map(str::to_string);
    Ok(CenIdentifier {
        number: read("supplement_number"),
        year: read("supplements_year"),
        month: read("supplements_month"),
        base: base.map(Box::new),
        ..empty(kind)
    })
}

/// The fragment wrapper over the document the supplements built.
fn wrap_fragment(identifier: CenIdentifier, bound: &Value) -> Result<CenIdentifier> {
    match optional_at(bound, "fragment_number") {
        Some(number) => Ok(CenIdentifier {
            number: Some(number.to_string()),
            base: Some(Box::new(identifier)),
            ..empty(Fragment)
        }),
        None => Ok(identifier),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::flavor_impl;

    /// The declared token faces: each selects its concrete class.
    #[test]
    fn the_type_and_publisher_tokens_select_the_class() {
        for (input, tag) in [
            ("EN 12464-1:2011", "pubid:cencenelec:european-norm"),
            ("prEN 12464-1:2019", "pubid:cencenelec:european-norm"),
            ("CEN/TR 12101-5:2005", "pubid:cencenelec:technical-report"),
            (
                "CLC/TS 50701:2021",
                "pubid:cencenelec:technical-specification",
            ),
            ("CEN Guide 414:2017", "pubid:cencenelec:guide"),
            ("CR 10313:2000", "pubid:cencenelec:cen-report"),
            (
                "CWA 14050-21:2000",
                "pubid:cencenelec:cen-workshop-agreement",
            ),
            (
                "ES 59008-6-1:1999",
                "pubid:cencenelec:european-specification",
            ),
            ("ENV 1613:1995", "pubid:cencenelec:european-prestandard"),
            ("HD 1215-2:1988", "pubid:cencenelec:harmonization-document"),
        ] {
            let hash = parse_entry(input).unwrap().to_hash();
            assert_eq!(hash["_type"], tag, "{input}");
        }
    }

    /// The declared draft stages serialize as the typed-stage wire code,
    /// and the printed default part separator serializes nothing.
    #[test]
    fn the_draft_stage_and_the_part_separator() {
        assert_eq!(
            parse_entry("prEN 12464-1:2019").unwrap().to_hash(),
            serde_json::json!({
                "_type": "pubid:cencenelec:european-norm",
                "number": "12464",
                "part": "1",
                "year": "2019",
                "stage": "pren",
            })
        );
        assert_eq!(
            parse_entry("HD 384.7.711 S1:2003").unwrap().to_hash(),
            serde_json::json!({
                "_type": "pubid:cencenelec:harmonization-document",
                "number": "384",
                "part": "7.711",
                "year": "2003",
                "part_separator": ".",
                "sheet": "1",
            })
        );
    }

    /// The supplement run: a `/` item wraps its base, a `+` run is the
    /// consolidated bundle stating its `consolidates` edge.
    #[test]
    fn the_supplement_run_dispatch() {
        let wrapped = parse_entry("EN 13250:2000/A1:2005").unwrap();
        assert_eq!(wrapped.to_hash()["base"]["number"], "13250");
        assert_eq!(
            wrapped.to_urn().as_deref(),
            Some("urn:cen:en:13250:2000:amd:1:2005")
        );

        let bundle = parse_entry("EN 285:2015+A1:2021").unwrap().to_hash();
        assert_eq!(bundle["identifiers"].as_array().unwrap().len(), 2);
        assert_eq!(bundle["relations"][0]["type"], "consolidates");
        assert_eq!(
            bundle["relations"][0]["targets"][0]["number"],
            serde_json::json!("285")
        );
    }

    /// The adopted-base dispatch: the owning scheme's parse, the ENV
    /// switch, the glued edition face and the implicit IEC adoption.
    #[test]
    fn the_adopted_base_dispatch() {
        assert_eq!(
            parse_entry("EN ISO 12100:2010").unwrap().to_hash()["adopted"]["_type"],
            "pubid:iso:international-standard"
        );
        assert_eq!(
            parse_entry("ENV ISO 11079:1999").unwrap().to_hash()["_type"],
            "pubid:cencenelec:european-prestandard"
        );
        let edition = parse_entry("HD IEC 60364-8-81 ED1").unwrap().to_hash();
        assert_eq!(edition["edition"], "1");
        assert_eq!(edition["adopted"]["subpart"], "81");

        let implicit = parse_entry("EN 60065:2014").unwrap().to_hash();
        assert_eq!(implicit["implicit_adoption"], true);
        assert_eq!(
            implicit["adopted"]["_type"],
            "pubid:iec:international-standard"
        );
        assert_eq!(
            parse_entry("EN 60065:2014").unwrap().to_human(),
            "EN 60065:2014"
        );
    }

    /// The reference's rejection surface.
    #[test]
    fn rejects_the_reference_negatives() {
        for input in [
            "CECC 16000:1979",
            "HD 60364-8-82 (AS BS 7671)",
            "HD 60364-8-1:2019 - TC",
            "HD 60269-2 AMD2",
            "prEN 13306 rev",
        ] {
            assert!(parse_entry(input).is_err(), "{input} unexpectedly parsed");
        }
    }

    /// The flavor is registered under its own name, and detection keeps
    /// resolving the EN/CEN/CLC faces to the coded flavor.
    #[test]
    fn the_flavor_is_wired_and_detection_stays_with_the_coded_flavor() {
        assert_eq!(flavor_impl("cen_pfs").unwrap().name(), "cen_pfs");
        for input in [
            "EN 12464-1:2011",
            "CEN/TR 12101-5:2005",
            "CLC/TS 50701:2021",
        ] {
            let (flavor, _) = crate::resolver::detect_identifier(input).unwrap();
            assert_eq!(flavor, "cen_cenelec", "{input}");
        }
    }
}
