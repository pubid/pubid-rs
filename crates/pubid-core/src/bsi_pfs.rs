//! The `bsi_pfs` flavor: the PFS-compiled twin of [`crate::bsi`].
//!
//! This is a **compiled** flavor: its grammar is pubid-grammar's
//! `definitions/bsi.pfs` compiled into the vendored
//! `artifacts/bsi_pfs.json` envelope. The definition declares the BSI
//! scheme's canonical wire tags (`pubid:bsi:…`) and URN namespace (`bsi`),
//! so the twin registers beside the coded flavor as a parity alias — one
//! scheme, one `_type`, one global resolution — and builds the coded
//! [`BsiIdentifier`].
//!
//! # What the compiled definition changes
//!
//! Only the bound wire map and the builder that reads it. The compiled
//! definition covers the catalogue's allocation surface — the British
//! Standard series, the `PD` / `PAS` / `DD` / `TS` designation documents,
//! the `BSI Flex` version/month face, the index and test-method faces,
//! the addendum wrapper, the standalone `AMD` amendment, the adopted
//! European norms and international standards and the consolidated
//! editions; the coded flavor's wider catalogue faces stay outside this
//! corpus (the `_debt.yaml` fail-closed rejection ledger).
//!
//! - the **designation tokens** (`PAS`, `PD`, `DD`, `TS`) select the class
//!   AND carry the typed-stage trio (the declaration's designation stage
//!   rows), so the wire bears the `type` / `stage` / `typed_stage`
//!   blocks; the standalone `AMD` and `Flex` select their class with no
//!   stage entry; the token is a designation face, never a publisher —
//!   the publisher column keeps the organization default (`BS`);
//! - the **select leaves** pick a class by the presence of a capture:
//!   `index_format` selects the index face (the captured `:` / ` ` is
//!   value-mapped to the stored `colon` / `space` column) and `test_id`
//!   selects the test-method face, before the token lookup;
//! - the **addendum wrapper** (the definition's `wrapper:` surface): an
//!   `addendum_number` capture builds the base leaf from every other
//!   capture and wraps it as the addendum document — the wrapper carries
//!   `addendum_number` / `addendum_year` / `addendum_type` / `separator`
//!   plus the base under `base`;
//! - the **adopted-base dispatch** (the definition's coded escape hatch):
//!   the captured adopted run folds its spaced chain spellings
//!   (`ISO IEC` → `ISO/IEC`, `ISO IEC IEEE` → `ISO/IEC/IEEE`,
//!   `EN IEC IEEE` → `EN IEC/IEEE`) and parses with the lead token's
//!   owning flavor (`EN` / `CEN` / `CLC` / `HD` / `ENV` / `ES` / `CR` /
//!   `CWA` through the CEN/CENELEC flavor, `ISO` / `IWA` through ISO,
//!   `IEC` / `CISPR` through IEC), the wrapper class follows what came
//!   back (a CEN identifier is the adopted European norm, anything else
//!   the adopted international standard), the adopted document lands on
//!   `base`, the wrapper's glued edition face (`BS HD IEC 60364-8-81 ED1`)
//!   lifts out of the run onto the wrapper's `edition` column and the
//!   captured reaffirmation marker (`BS ISO 12640:1997 (R03)`) lands on
//!   the wrapper's `reaffirmation_year`. A run no flavor owns is a
//!   rejection (the parse-failure contract);
//! - the **supplement run** binds `supplement_kind` (`A` / `C`) with its
//!   ordinal and year per item: a `+`-joined run or a keyword-suffix run
//!   (`AMD1`, `AMD AA`) is the consolidated edition over its members (each
//!   member amending the bundle's base, the bundle carrying the base's
//!   typed stage and stating its `consolidates` edge toward the first
//!   member, pubid#806; a suffix member carries `amd_suffix_form`); a
//!   single slash item wraps the base as the standalone amendment or
//!   corrigendum, printed behind its slash with its `:amd:` / `:cor:` URN
//!   chain (the coded renderer's top-level supplement face);
//! - the **flat catalogue columns** — `edition` / `month` (a padded
//!   integer), `supplement_code`, the `print_code` / `print_code_sep`
//!   pair, `reaffirmation_year`, `index_format`, `issue_number`,
//!   `test_series`, `test_id` — read straight off the bound captures.
//!
//! # Routing
//!
//! The twin claims the coded flavor's prefixes, so detection keeps
//! resolving `BS …` / `PD …` / `DD …` to `bsi` (the crate's
//! leading-token vote names that flavor the owner and this module carries
//! no arm). The twin is reached through its own flavor name.

use serde_json::Value;

use crate::artifact::bsi_pfs_artifact;
use crate::bound::optional_at;
use crate::bsi::{BsiBase, BsiIdentifier, BsiKind, TYPED_STAGES};
use crate::conformance::Identifier;
use crate::error::{Error, Result};
use crate::relation::EqualityIgnored;

use BsiKind::*;

/// The type each declared token selects (the definition's type tokens:
/// the designation faces).
fn class_for_token(token: &str) -> Option<BsiKind> {
    match token {
        "PAS" => Some(PubliclyAvailableSpecification),
        "PD" => Some(PublishedDocument),
        "DD" => Some(DraftDocument),
        "TS" => Some(TechnicalSpecification),
        "AMD" => Some(StandaloneAmendment),
        "Flex" => Some(Flex),
        _ => None,
    }
}

/// The designation tokens: the token that selected the class never lands
/// on the publisher column (the column keeps the organization default).
const DESIGNATION_TOKENS: [&str; 6] = ["PAS", "PD", "DD", "TS", "AMD", "Flex"];

/// The designation stage rows: the typed-stage registry code each
/// designation token carries (the standalone `AMD` has no stage entry —
/// a face-only designation).
fn designation_stage(token: &str) -> Option<&'static crate::bsi::BsiStage> {
    let code = match token {
        "PAS" => "pubpas",
        "PD" => "pubpd",
        "DD" => "pubdd",
        "TS" => "pubts",
        _ => return None,
    };
    TYPED_STAGES.iter().find(|stage| stage.code == code)
}

/// The `bsi_pfs` flavor's parse entry: the compiled envelope's bound hash
/// through the twin's builder cast, returning the coded BSI identifier
/// (the scheme's single identity).
pub fn parse_entry(input: &str) -> Result<Identifier> {
    let artifact = bsi_pfs_artifact()?;
    let bound = artifact.parse_and_bind(crate::bsi::ENTRY, input)?;
    Ok(Identifier::Bsi(build(&bound)?))
}

/// The builder cast: the base document, then its supplement run.
fn build(bound: &Value) -> Result<BsiIdentifier> {
    let base = build_base_document(bound)?;
    wrap_supplements(base, bound)
}

/// The document the supplements apply to: the adopted-base dispatch, the
/// addendum wrapper, else the plain document cast.
fn build_base_document(bound: &Value) -> Result<BsiIdentifier> {
    if let Some(adopted) = optional_at(bound, "adopted") {
        return build_adopted(bound, adopted);
    }
    if optional_at(bound, "addendum_number").is_some() {
        return build_addendum_document(bound);
    }
    let kind = document_kind(bound);
    plain_fields(bound, kind)
}

// ---------------------------------------------------------------------------
// The plain document cast
// ---------------------------------------------------------------------------

/// The class a reference selects: the `select:` leaves first (`index_format`
/// → Index, `test_id` → TestMethod), then the type-position token
/// (`guide`, then `type`), then the publisher-position token (the
/// designation faces `PAS` / `PD` / `DD` / `TS` / `AMD` / `Flex`), else
/// the token-free default class.
fn document_kind(bound: &Value) -> BsiKind {
    if optional_at(bound, "index_format").is_some() {
        return Index;
    }
    if optional_at(bound, "test_id").is_some() {
        return TestMethod;
    }
    let token = optional_at(bound, "guide")
        .or_else(|| optional_at(bound, "type"))
        .or_else(|| optional_at(bound, "publisher").filter(|p| class_for_token(p).is_some()));
    token.and_then(class_for_token).unwrap_or(BritishStandard)
}

/// The captured `index_format` spelling → the stored column value (the
/// declared `map:`): `:` → `colon`, ` ` → `space`. An off-table capture
/// is an error, never a silent pass-through.
fn index_format_column(capture: &str) -> Result<String> {
    match capture {
        ":" => Ok("colon".to_string()),
        " " => Ok("space".to_string()),
        other => Err(Error::InvalidHash {
            detail: format!("unknown index_format capture {other:?}"),
        }),
    }
}

/// An integer capture (`addendum_year` binds as an integer; a span-wrapped
/// leaf or a string spelling are read the same).
fn bound_i64(bound: &Value, capture: &'static str) -> Result<Option<i64>> {
    let Some(value) = bound.get(capture) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let parsed = match value {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.parse::<i64>().ok(),
        Value::Object(map) => match map.get("value") {
            Some(Value::Number(number)) => number.as_i64(),
            Some(Value::String(text)) => text.parse::<i64>().ok(),
            _ => None,
        },
        _ => None,
    };
    parsed.map(Some).ok_or_else(|| Error::InvalidHash {
        detail: format!("{capture} is not a 64-bit integer: {value}"),
    })
}

/// The document columns off the flat bound map.
fn plain_fields(bound: &Value, kind: BsiKind) -> Result<BsiIdentifier> {
    let read = |key: &'static str| optional_at(bound, key).map(str::to_string);
    let publisher_token = optional_at(bound, "publisher");
    // A designation token selects the class but is not a publisher: the
    // column keeps the class default (only the captured publisher is
    // kept otherwise).
    let publisher = publisher_token
        .filter(|token| !DESIGNATION_TOKENS.contains(token))
        .map(str::to_string);
    let stage = publisher_token.and_then(designation_stage);
    let month = match optional_at(bound, "month") {
        Some(text) => Some(text.parse::<u32>().map_err(|_| Error::InvalidHash {
            detail: format!("month is not an unsigned integer: {text:?}"),
        })?),
        None => None,
    };
    let index_format = match optional_at(bound, "index_format") {
        Some(capture) => Some(index_format_column(capture)?),
        None => None,
    };
    Ok(BsiIdentifier {
        kind,
        publisher,
        number: read("number"),
        part: read("part"),
        date: read("year"),
        edition: read("edition"),
        month,
        supplement_code: read("supplement_code"),
        print_code_sep: read("print_code_sep"),
        print_code: read("print_code"),
        reaffirmation_year: read("reaffirmation_year"),
        separator: read("separator"),
        addendum_type: read("addendum_type"),
        addendum_number: read("addendum_number"),
        addendum_year: bound_i64(bound, "addendum_year")?,
        index_format,
        issue_number: read("issue_number"),
        test_series: read("test_series"),
        test_id: read("test_id"),
        stage,
        ..BsiIdentifier::empty(kind)
    })
}

// ---------------------------------------------------------------------------
// The addendum wrapper (the definition's `wrapper:` surface)
// ---------------------------------------------------------------------------

/// The addendum document wrapper's own columns (the declared
/// `wrapper.columns`): kept off the base leaf, set on the wrapper.
const WRAPPER_ADDENDUM_DOCUMENT_COLUMNS: [&str; 4] = [
    "addendum_number",
    "addendum_year",
    "addendum_type",
    "separator",
];

/// The addendum wrapper: the base leaf receives every capture BUT the
/// wrapper's own columns; the wrapper carries those plus the base under
/// `base`.
fn build_addendum_document(bound: &Value) -> Result<BsiIdentifier> {
    let mut base_bound = bound.clone();
    if let Some(object) = base_bound.as_object_mut() {
        for column in WRAPPER_ADDENDUM_DOCUMENT_COLUMNS {
            object.remove(column);
        }
    }
    let base_kind = document_kind(&base_bound);
    let base = plain_fields(&base_bound, base_kind)?;
    Ok(BsiIdentifier {
        kind: AddendumDocument,
        addendum_number: optional_at(bound, "addendum_number").map(str::to_string),
        addendum_year: bound_i64(bound, "addendum_year")?,
        addendum_type: optional_at(bound, "addendum_type").map(str::to_string),
        separator: optional_at(bound, "separator").map(str::to_string),
        base: Some(Box::new(BsiBase::Bsi(Box::new(base)))),
        ..BsiIdentifier::empty(AddendumDocument)
    })
}

// ---------------------------------------------------------------------------
// The adopted-base dispatch (the definition's coded escape hatch)
// ---------------------------------------------------------------------------

/// The wrapper class by what the owning flavor came back with: a CEN
/// identifier (including a CEN adoption of an ISO/IEC document) is the
/// adopted European norm; an ISO/IEC identifier is the adopted
/// international standard.
fn wrapper_kind(adopted: &Identifier) -> BsiKind {
    match adopted {
        Identifier::CenCenelec(_) => AdoptedEuropeanNorm,
        _ => AdoptedInternationalStandard,
    }
}

/// The captured adopted run: the wrapper's glued edition face lifts out
/// first, the run folds its spaced chain spellings and parses with the
/// lead token's owning flavor, and the wrapper takes the captured head
/// token as its publisher and the captured reaffirmation marker as its
/// `reaffirmation_year`.
fn build_adopted(bound: &Value, adopted: &str) -> Result<BsiIdentifier> {
    let adopted = adopted.trim();
    let (run, edition) = split_edition(adopted);
    let parsed = parse_adopted_run(&run)?;
    let kind = wrapper_kind(&parsed);
    Ok(BsiIdentifier {
        kind,
        publisher: optional_at(bound, "publisher").map(str::to_string),
        base: Some(Box::new(BsiBase::Foreign(Box::new(parsed)))),
        edition,
        reaffirmation_year: optional_at(bound, "reaffirmation_year").map(str::to_string),
        ..BsiIdentifier::empty(kind)
    })
}

/// The CEN-family lead tokens (the en.overlay routing).
const CEN_LEADS: [&str; 8] = ["EN", "CEN", "CLC", "HD", "ENV", "ES", "CR", "CWA"];

/// The spaced chain spellings the coded flavor folds before it delegates
/// (`BS ISO IEC 80079-34:2020`, `BS EN IEC IEEE 60534-1:2016`): the
/// owning flavor reads the slashed chain, so the fold runs before the
/// lead split. Longest first, so a three-member chain folds before its
/// two-member prefix does.
const CHAIN_FOLDS: [(&str, &str); 4] = [
    ("ISO IEC IEEE", "ISO/IEC/IEEE"),
    ("ISO/IEC IEEE", "ISO/IEC/IEEE"),
    ("EN IEC IEEE", "EN IEC/IEEE"),
    ("ISO IEC", "ISO/IEC"),
];

/// Apply the chain folds at the start of the adopted run, after an
/// optional CEN-family lead (`CLC ISO IEC 123` → `CLC ISO/IEC 123`).
fn fold_adopted_chains(run: &str) -> String {
    let mut current = run.to_string();
    for (spaced, slashed) in CHAIN_FOLDS {
        if let Some(rest) = current.strip_prefix(spaced) {
            current = format!("{slashed}{rest}");
            continue;
        }
        for lead in CEN_LEADS {
            let prefixed = format!("{lead} {spaced}");
            if let Some(rest) = current.strip_prefix(&prefixed) {
                current = format!("{lead} {slashed}{rest}");
                break;
            }
        }
    }
    current
}

/// The adopted run parses with the owning scheme's flavor: the lead token
/// (`EN`, `CEN`, `CLC`, `HD`, `ENV`, `ES`, `CR`, `CWA` → CEN/CENELEC;
/// `ISO`, `IWA` → ISO; `IEC`, `CISPR` → IEC). A run no flavor owns is a
/// rejection — never a silently empty wrapper.
///
/// An `EN`-published adoption of an ISO/IEC document strips the `EN` token
/// and parses with the documented scheme's flavor directly, wrapped in
/// the CEN adopted European norm — the coded bsi's own route for the
/// `EN ISO …` / `EN IEC …` faces (the CEN adopted-string cast is bounded
/// to the CEN corpus's own faces and cannot read an IEC fragment, a month
/// date or a copublished `IEC/IEEE` head).
fn parse_adopted_run(run: &str) -> Result<Identifier> {
    let folded = fold_adopted_chains(run);
    let run = folded.as_str();
    if let Some(rest) = run.strip_prefix("EN ") {
        let rest = rest.trim_start();
        if rest.starts_with("ISO") || rest.contains("ISO/IEC") {
            let parsed = crate::iso::IsoIdentifier::parse(rest)?;
            return crate::bsi::build::cen_adopted_european_norm(&Identifier::Iso(parsed));
        }
        if rest.starts_with("IEC") {
            let parsed = crate::iec::IecIdentifier::parse(rest)?;
            return crate::bsi::build::cen_adopted_european_norm(&Identifier::Iec(parsed));
        }
    }
    let lead = run
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or_default();
    match lead {
        "EN" | "CEN" | "CLC" | "HD" | "ENV" | "ES" | "CR" | "CWA" => Ok(Identifier::CenCenelec(
            crate::cen_cenelec::CenIdentifier::parse(run)?,
        )),
        "ISO" | "IWA" => Ok(Identifier::Iso(crate::iso::IsoIdentifier::parse(run)?)),
        "IEC" | "CISPR" => Ok(Identifier::Iec(crate::iec::IecIdentifier::parse(run)?)),
        _ => Err(Error::InvalidHash {
            detail: format!("no owning flavor parses the adopted run {run:?}"),
        }),
    }
}

/// The declared glued edition face, lifted off the run's tail
/// (`BS HD IEC 60364-8-81 ED1` — the ordinal glues to the face). Returns
/// the cleaned run and the ordinal; a run with no face passes through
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

// ---------------------------------------------------------------------------
// The supplement run
// ---------------------------------------------------------------------------

/// The supplement run's items, each unwrapped out of its `supplement` node.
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

/// The run's dispatch: a `+`-joined run or a keyword-suffix run (`AMD1`,
/// `AMD AA`) is the consolidated edition over its members (each member
/// amending the bundle's base, and the bundle stating its `consolidates`
/// edge toward the first, pubid#806); a single item wraps the base as that
/// amendment or corrigendum.
fn wrap_supplements(base: BsiIdentifier, bound: &Value) -> Result<BsiIdentifier> {
    let items = supplement_items(bound);
    if items.is_empty() {
        return Ok(base);
    }
    if items.iter().any(|item| {
        item.get("supplements_plus").is_some() || item.get("supplements_suffix").is_some()
    }) {
        // The bundle carries the base's typed stage (the consolidated
        // wrapper emits only the `type` block — the members carry the
        // full trio).
        let stage = base.stage;
        let mut identifiers = vec![base];
        for item in &items {
            identifiers.push(supplement_from(item, Some(&identifiers[0]))?);
        }
        let relations = identifiers
            .first()
            .map(|member| vec![crate::relation::Relation::consolidated(member.to_hash())])
            .unwrap_or_default();
        return Ok(BsiIdentifier {
            identifiers,
            relations: EqualityIgnored(relations),
            stage,
            ..BsiIdentifier::empty(ConsolidatedIdentifier)
        });
    }
    supplement_from(&items[0], Some(&base))
}

/// One supplement: the kind face selects the wrapper class, the ordinal
/// and year are its own columns, and the member carries the base it
/// amends. The keyword-suffix face (`AMD1`, `AMD AA`) marks the member
/// `amd_suffix_form`.
fn supplement_from(item: &Value, base: Option<&BsiIdentifier>) -> Result<BsiIdentifier> {
    let kind = match optional_at(item, "supplement_kind") {
        Some("A") => Amendment,
        Some("C") => Corrigendum,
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
    // The printed join is not a column: the standalone wrapper's slash
    // (and its `:amd:` / `:cor:` URN chain) is the coded renderer's
    // default for a top-level supplement, and the consolidated members
    // join behind the `+` their own render carries. Neither serializes a
    // separator the twin's hash does not carry.
    Ok(BsiIdentifier {
        number: optional_at(item, "supplement_number").map(str::to_string),
        year: optional_at(item, "supplements_year").map(str::to_string),
        amd_suffix_form: kind == Amendment && item.get("supplements_suffix").is_some(),
        base: base
            .cloned()
            .map(|base| Box::new(BsiBase::Bsi(Box::new(base)))),
        ..BsiIdentifier::empty(kind)
    })
}

/// The copublishers of an adopted run (`CEN/CLC` faces) live inside the
/// adopted document's own hash — the twin parses the run with the owning
/// flavor, which carries them, so the BSI wrapper adds no column.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::flavor_impl;

    /// The designation tokens select their class and carry the typed-stage
    /// trio; the standalone `AMD` has no stage entry.
    #[test]
    fn the_designation_tokens_select_the_class_and_stage() {
        let pd = parse_entry("PD 5730").unwrap().to_hash();
        assert_eq!(pd["_type"], "pubid:bsi:published-document");
        assert_eq!(pd["typed_stage"]["code"], "pubpd");
        assert_eq!(pd["number"], "5730");
        assert!(pd.get("publisher").is_none());

        let amd = parse_entry("AMD 11015").unwrap().to_hash();
        assert_eq!(amd["_type"], "pubid:bsi:standalone-amendment");
        assert!(amd.get("typed_stage").is_none());
    }

    /// The adopted-base dispatch: the owning flavor's parse decides the
    /// wrapper class, and the glued edition face lifts onto the wrapper.
    #[test]
    fn the_adopted_base_dispatch() {
        let en = parse_entry("BS EN 1073-2:2002").unwrap().to_hash();
        assert_eq!(en["_type"], "pubid:bsi:adopted-european-norm");
        assert_eq!(en["base"]["_type"], "pubid:cencenelec:european-norm");

        let iso = parse_entry("BS ISO 8601:2019").unwrap().to_hash();
        assert_eq!(iso["_type"], "pubid:bsi:adopted-international-standard");
        assert_eq!(iso["base"]["_type"], "pubid:iso:international-standard");

        let iec = parse_entry("BS IEC 60747-8:2000").unwrap().to_hash();
        assert_eq!(iec["_type"], "pubid:bsi:adopted-international-standard");
        assert_eq!(iec["base"]["_type"], "pubid:iec:international-standard");

        let edition = parse_entry("BS HD IEC 60364-8-81 ED1").unwrap().to_hash();
        assert_eq!(edition["edition"], "1");
        assert_eq!(edition["base"]["adopted"]["subpart"], "81");
    }

    /// The supplement run: a `+` run is the consolidated edition stating
    /// its `consolidates` edge; a `/` item wraps its base.
    #[test]
    fn the_supplement_run_dispatch() {
        let bundle = parse_entry("BS 10125:2014+A1:2016").unwrap().to_hash();
        assert_eq!(bundle["_type"], "pubid:bsi:consolidated-identifier");
        assert_eq!(bundle["identifiers"].as_array().unwrap().len(), 2);
        assert_eq!(bundle["relations"][0]["type"], "consolidates");
        assert_eq!(bundle["identifiers"][1]["number"], "1");

        let single = parse_entry("BS ISO 5593:1997/A1:2007").unwrap().to_hash();
        assert_eq!(single["_type"], "pubid:bsi:amendment");
        assert_eq!(single["number"], "1");
        assert_eq!(single["year"], "2007");
    }

    /// The `EN ISO …` / `EN IEC …` adoption route: the `EN` token strips
    /// and the owning scheme's flavor parses the run directly, wrapped in
    /// the CEN adopted European norm — the fragment, the month date, the
    /// copublished head and the `IEC/IEEE` chain all read through.
    #[test]
    fn the_en_iso_iec_adopted_route() {
        let month = parse_entry("BS EN ISO 10993-1:2009-06").unwrap().to_hash();
        assert_eq!(month["base"]["adopted"]["month"], "06");
        assert_eq!(month["base"]["adopted"]["year"], "2009");

        let copub = parse_entry("BS EN IEC/IEEE 63184:2025").unwrap().to_hash();
        assert_eq!(copub["base"]["adopted"]["copublishers"][0], "IEEE");

        let fragment = parse_entry("BS EN IEC 60601-1/FRAG1").unwrap().to_hash();
        assert_eq!(fragment["base"]["adopted"]["fragment_number"], "1");
        assert_eq!(
            fragment["base"]["adopted"]["_type"],
            "pubid:iec:fragment-identifier"
        );

        let isp = parse_entry("BS EN ISO/IEC ISP 10611-4:1996")
            .unwrap()
            .to_hash();
        assert_eq!(
            isp["base"]["adopted"]["_type"],
            "pubid:iso:international-standardized-profile"
        );
    }

    /// The standalone supplement prints behind its slash and carries its
    /// `:amd:` URN chain (the coded renderer's top-level supplement).
    #[test]
    fn the_standalone_supplement_face() {
        let id = parse_entry("BS ISO 5593:1997/A1:2007").unwrap();
        assert_eq!(id.to_human(), "BS ISO 5593:1997/A1:2007");
        assert_eq!(
            id.to_urn().as_deref(),
            Some("urn:bsi:bs:5593:1997:amd:1:2007")
        );
    }

    /// The consolidated bundle over a designation document carries the
    /// base's typed stage (the wrapper's `type` block).
    #[test]
    fn the_consolidated_bundle_carries_the_designation_stage() {
        let bundle = parse_entry("PAS 24:2022+A1:2024").unwrap().to_hash();
        assert_eq!(bundle["_type"], "pubid:bsi:consolidated-identifier");
        assert_eq!(bundle["type"]["abbr"], "PAS");
        assert_eq!(bundle["identifiers"][0]["typed_stage"]["code"], "pubpas");
    }

    /// The select leaves and the addendum wrapper: `index_format` selects
    /// the index face (value-mapped), `test_id` the test-method face, the
    /// `Flex` token the version/month face, and `addendum_number` wraps the
    /// base leaf as the addendum document.
    #[test]
    fn the_select_and_wrapper_faces() {
        let flex = parse_entry("BSI Flex 1886 v2.0:2024-09").unwrap();
        let flex_hash = flex.to_hash();
        assert_eq!(flex_hash["_type"], "pubid:bsi:flex");
        assert_eq!(flex_hash["edition"], "2.0");
        assert_eq!(flex_hash["month"], 9);
        assert!(flex_hash.get("publisher").is_none());
        assert_eq!(flex.to_human(), "BSI Flex 1886 v2.0:2024-09");
        assert_eq!(
            flex.to_urn().as_deref(),
            Some("urn:bsi:bs:1886:2024:09:v2.0")
        );

        let index = parse_entry("BS 5000 Index Issue 4:1980").unwrap().to_hash();
        assert_eq!(index["_type"], "pubid:bsi:index");
        assert_eq!(index["index_format"], "space");
        assert_eq!(index["issue_number"], "4");
        let colon = parse_entry("BS 5000:Index:1981").unwrap();
        assert_eq!(colon.to_hash()["index_format"], "colon");
        assert_eq!(colon.to_human(), "BS 5000:Index:1981");

        let method = parse_entry("BS 1006:B01C:LFS8:1987").unwrap();
        assert_eq!(method.to_hash()["_type"], "pubid:bsi:test-method");
        assert_eq!(method.to_hash()["test_series"], "B01C");
        assert_eq!(method.to_human(), "BS 1006:B01C:LFS8:1987");
        assert_eq!(method.to_urn().as_deref(), Some("urn:bsi:bs:1006:1987"));

        let addendum = parse_entry("BS 449-2:1969 Addendum No. 1:1975").unwrap();
        let addendum_hash = addendum.to_hash();
        assert_eq!(addendum_hash["_type"], "pubid:bsi:addendum-document");
        assert_eq!(addendum_hash["separator"], " ");
        assert_eq!(addendum_hash["addendum_number"], "1");
        assert_eq!(addendum_hash["addendum_year"], 1975);
        assert_eq!(addendum_hash["base"]["number"], "449");
        assert!(addendum_hash.get("addendum_type").is_none());
        assert_eq!(addendum.to_human(), "BS 449-2:1969 Addendum No. 1:1975");
        assert_eq!(addendum.to_urn().as_deref(), Some("urn:bsi:bs:449:-2:1969"));
    }

    /// The keyword-suffix supplement run (`AMD1`, `AMD AA`) is the
    /// marker-less consolidated bundle: the member carries
    /// `amd_suffix_form` and renders behind the base.
    #[test]
    fn the_amd_suffix_run_is_the_markerless_bundle() {
        let bundle = parse_entry("BS 6305:1992 AMD1").unwrap();
        let hash = bundle.to_hash();
        assert_eq!(hash["_type"], "pubid:bsi:consolidated-identifier");
        assert_eq!(hash["identifiers"][1]["amd_suffix_form"], true);
        assert_eq!(hash["relations"][0]["targets"][0]["number"], "6305");
        assert_eq!(bundle.to_human(), "BS 6305:1992 AMD1");
        assert_eq!(
            bundle.to_urn().as_deref(),
            Some("urn:bsi:bs:6305:1992:amd:1")
        );

        let spaced = parse_entry("BS EN 60335-2-53 AMD AA").unwrap();
        assert_eq!(spaced.to_human(), "BS EN 60335-2-53 AMD AA");
        assert_eq!(spaced.to_hash()["identifiers"][1]["number"], "AA");
        assert_eq!(
            spaced.to_urn().as_deref(),
            Some("urn:bsi:bs:60335:-2-53:amd:AA")
        );
    }

    /// The adopted-run chain folds (spaced `ISO IEC` / `ISO IEC IEEE` /
    /// `EN IEC IEEE` → the slashed chain) and the `IWA` lead; the
    /// reaffirmation marker lands on the wrapper, never on the adopted
    /// document.
    #[test]
    fn the_chain_folds_and_reaffirmation() {
        let chain = parse_entry("BS ISO IEC IEEE 70098-1:2016")
            .unwrap()
            .to_hash();
        assert_eq!(chain["base"]["_type"], "pubid:iso:international-standard");
        assert_eq!(chain["base"]["copublishers"][0], "IEC");
        assert_eq!(chain["base"]["copublishers"][1], "IEEE");

        let en = parse_entry("BS EN IEC IEEE 60534-1:2016")
            .unwrap()
            .to_hash();
        assert_eq!(
            en["base"]["_type"],
            "pubid:cencenelec:adopted-european-norm"
        );
        assert_eq!(en["base"]["adopted"]["copublishers"][0], "IEEE");

        let iwa = parse_entry("PD IWA 18:2016").unwrap();
        assert_eq!(
            iwa.to_hash()["base"]["_type"],
            "pubid:iso:international-workshop-agreement"
        );
        assert_eq!(iwa.to_human(), "PD IWA 18:2016");

        let reaffirmed = parse_entry("BS ISO 12640:1997 (R03)").unwrap();
        assert_eq!(reaffirmed.to_hash()["reaffirmation_year"], "03");
        assert_eq!(reaffirmed.to_human(), "BS ISO 12640:1997 (R03)");
        assert_eq!(
            reaffirmed.to_urn().as_deref(),
            Some("urn:bsi:bs:12640:1997")
        );
    }

    /// The flat catalogue columns: print code (with separator), supplement
    /// code and the plain-document reaffirmation marker.
    #[test]
    fn the_flat_catalogue_columns() {
        let print = parse_entry("BS 1006:A02:1978").unwrap();
        assert_eq!(print.to_hash()["print_code"], "A02");
        assert_eq!(print.to_hash()["print_code_sep"], ":");
        assert_eq!(print.to_human(), "BS 1006:A02:1978");

        let supplement = parse_entry("BS 1133/9C:1967").unwrap();
        assert_eq!(supplement.to_hash()["supplement_code"], "9C");
        assert_eq!(supplement.to_human(), "BS 1133/9C:1967");

        let reaffirmed = parse_entry("BS 499-2C:1999 (R12)").unwrap();
        assert_eq!(reaffirmed.to_hash()["reaffirmation_year"], "12");
        assert_eq!(reaffirmed.to_human(), "BS 499-2C:1999 (R12)");
    }

    /// The reference's rejection surface (the slice's `_negative.yaml`).
    #[test]
    fn rejects_the_reference_negatives() {
        for input in [
            "BS 2F 52:1959 January 2021",
            "BS EN 55011 Fragments 2-7",
            "BS EN 60601-1/FRAG10 ED4",
            "BS EN IEC 55011 Fragment 4",
        ] {
            assert!(parse_entry(input).is_err(), "{input} unexpectedly parsed");
        }
    }

    /// The flavor is wired under its own name, and detection keeps
    /// resolving the BS faces to the coded flavor.
    #[test]
    fn the_flavor_is_wired_and_detection_stays_with_the_coded_flavor() {
        assert_eq!(flavor_impl("bsi_pfs").unwrap().name(), "bsi_pfs");
        for input in ["BS 10005:1995", "PD 5730", "DD 136-2:1986"] {
            let (flavor, _) = crate::resolver::detect_identifier(input).unwrap();
            assert_eq!(flavor, "bsi", "{input}");
        }
    }
}
