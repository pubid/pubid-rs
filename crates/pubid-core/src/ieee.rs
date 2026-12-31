//! The `ieee` flavor: the Institute of Electrical and Electronics
//! Engineers' designations — the largest conformance-corpus flavor, the
//! 23-class surface the pubid gem's `Pubid::Ieee` carries
//! (`lib/pubid/ieee/`).
//!
//! ```text
//! IEEE Std 802.3-2022                        published standard
//! IEEE Std 802.11-2012/Amd 1-2015            amendment over its base
//! IEEE Std 802.3-2022/Cor. 1-2018            corrigendum (the dotted face)
//! IEEE Std 1904.1/Conformance01-2014         conformance document
//! IEEE Std 1003.1-1988/INT-1992              interpretation sheet
//! IEEE P802.11/D3.0, March 2012              project draft
//! IEEE P1310Rev3/D2-2011-02                  REV-carrying draft, glued date
//! ANSI C135.14-1979                          another publisher's number
//! ANSI/IEEE 802.3p and IEEE Std 802.3q       dual publication
//! IEEE Std 144-1971 (ANSI C37.24-1971)       adoption of another body's code
//! IEEE Std 844.1-2017/CSA C22.2 NO. 293.1-17 the IEEE/CSA dual publication
//! IEEE Std 1299/C62.22.1-1996                one document, two numbers
//! ISO/IEC/IEEE 8802-11:2012/Amd 1-2014       joint development, ISO-led
//! IEC/IEEE FDIS P60214.2:2018 (E)            joint development, stage draft
//! IEEE/ISO/IEC CD1 P42010-2020-04            joint development, D= designator
//! IEC/IEEE 60076-16 Edition 2.0 2018-09      IEC/IEEE copublished
//! IEEE/ASTM SI 10-2010, IEEE/ASTM PSI 10/D2  the SI family
//! AIEE No 1-1962, AIEE 15, May 1928          the AIEE historical series
//! 52 IRE 7.S2                                the IRE historical series
//! IEEE Std 2017 National Electrical Safety Code(R) (NESC(R))   NESC
//! ```
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/ieee.json`, byte-copied at the pinned
//! `grammar_ref` — see `/pins.yaml`). The envelope bakes the AIEE / IRE /
//! NESC sub-grammars beside the default `identifier` entry (their `use`
//! imports merge at bake time), so one artifact is the whole grammar.
//!
//! The parse orchestration is the reference's: the pre-parser's dispatch
//! (the AIEE sub-grammar, the IEC/IEEE copublished form, the dual
//! publication splits, the adoption wrapper), the update-codes table, the
//! parser's cleaning pipeline, then the builder over the bound capture
//! tree. The typed stage is the single source of truth for the stage AND
//! the document type (the gem's `Pubid::Components::TypedStage`); the
//! registry is [`stages::TYPED_STAGES`].

pub mod builder;
pub mod code;
pub mod draft;
pub mod model;
pub mod preprocessor;
pub mod stages;
pub mod update_codes;

use serde_json::Value;

use builder::{artifact_to_tree, as_hash, IeeeBuilder, IeeeFailure, IeeeResult};
pub use code::IeeeCode;
pub use draft::IeeeDraft;
pub use model::{
    trademark_symbol_for, AdoptedIdentifier, IeeeIdentifier, IeeeKind, IeeeRelationship,
};
pub use preprocessor::{pre_parse, preprocess_ieee, Dispatch, PreParseResult};
pub use stages::{locate_stage, IeeeTypedStage, TYPED_STAGES};
use update_codes::apply_update_codes;

use crate::artifact::ieee_artifact;
use crate::error::Result;

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The AIEE sub-grammar's named entry (the hand parse fallback's root).
const AIEE_ENTRY: &str = "aiee.aiee_identifier";

/// Parse an input spelling into an IEEE identifier.
pub fn parse(input: &str) -> Result<IeeeIdentifier> {
    IeeeIdentifier::parse(input)
}

impl IeeeIdentifier {
    /// Parse an input spelling into an IEEE identifier (the flavor's
    /// `FlavorImpl` entry).
    pub fn parse(input: &str) -> Result<Self> {
        parse_impl(input).map_err(crate::error::Error::from)
    }
}

/// `ieeeParseImpl`: the dispatched construction, the whole parse falling
/// back to the single-identifier lane on a retryable failure.
fn parse_impl(input: &str) -> IeeeResult<IeeeIdentifier> {
    match parse_dispatched(input) {
        Ok(identifier) => Ok(identifier),
        Err(IeeeFailure::Rejected(input)) => {
            Err(IeeeFailure::Failed(crate::error::Error::InvalidHash {
                detail: format!(
                    "the AIEE sub-grammar and the generic lane both rejected {input:?}"
                ),
            }))
        }
        Err(IeeeFailure::Failed(_)) => parse_single(input),
    }
}

/// `ieeeParseDispatched`: the pre-parser's route table.
fn parse_dispatched(input: &str) -> IeeeResult<IeeeIdentifier> {
    let result = pre_parse(input);
    match result.dispatch {
        Dispatch::AieeSimple => match parse_aiee_direct(&result.input) {
            Ok(identifier) => Ok(identifier),
            Err(_) => match parse_single_no_codes(input) {
                Ok(identifier) => Ok(identifier),
                Err(_) => Err(IeeeFailure::Rejected(input.to_string())),
            },
        },
        Dispatch::IecIeeeCopublished => {
            parse_single(&result.input).or_else(|_| parse_single(input))
        }
        Dispatch::DualSemicolon | Dispatch::DualSpaceSeparated => build_dual(&result.parts),
        Dispatch::DualReaffirmed => build_reaffirmed(&result.input, &result.reaffirmed),
        Dispatch::DualIre => build_dual_with_reaffirmed(&result.parts, &result.reaffirmed),
        Dispatch::DualAnd | Dispatch::DualAmpersand => build_dual(&result.parts),
        Dispatch::AieeAsaAdoption => {
            let ieee = parse_single(&result.parts[0])?;
            let asa = parse_single(&result.parts[1])?;
            let mut identifier = IeeeIdentifier::new(IeeeKind::AdoptedStandard);
            identifier.ieee_identifier = Some(Box::new(ieee));
            identifier.adopted_identifiers = vec![AdoptedIdentifier::Ieee(Box::new(asa))];
            Ok(identifier)
        }
        Dispatch::Adopted => build_adopted(&result),
        Dispatch::Standard => parse_single(&result.input).or_else(|_| parse_single(input)),
    }
}

/// `ieeeParseSingle`: the update codes, the cleaning pipeline, the
/// artifact, the builder.
fn parse_single(input: &str) -> IeeeResult<IeeeIdentifier> {
    let normalized = apply_update_codes(input);
    // The update codes may introduce the "; " double-label separator, but
    // the dispatch ran on the raw input: re-dispatch.
    if normalized != input && normalized.contains("; ") {
        let re = pre_parse(&normalized);
        if re.dispatch == Dispatch::DualSemicolon {
            return build_dual(&re.parts);
        }
    }
    let cleaned = preprocess_ieee(&normalized);
    let tree = parse_source(&cleaned)?;
    let builder = IeeeBuilder {
        original_input: input.to_string(),
        parser_input: cleaned,
    };
    builder.build(&tree)
}

/// The AIEE fallback parses WITHOUT the legacy update-codes table.
fn parse_single_no_codes(input: &str) -> IeeeResult<IeeeIdentifier> {
    let cleaned = preprocess_ieee(input);
    let tree = parse_source(&cleaned)?;
    let builder = IeeeBuilder {
        original_input: input.to_string(),
        parser_input: cleaned,
    };
    builder.build(&tree)
}

/// The AIEE sub-grammar's own entry (`parseAieeDirect`).
fn parse_aiee_direct(input: &str) -> IeeeResult<IeeeIdentifier> {
    let artifact = ieee_artifact().map_err(IeeeFailure::Failed)?;
    let bound = artifact
        .parse_and_bind(AIEE_ENTRY, input)
        .map_err(|error| IeeeFailure::Failed(crate::error::Error::Parse(Box::new(error))))?;
    let tree = artifact_to_tree(&bound);
    let builder = IeeeBuilder {
        original_input: input.to_string(),
        parser_input: String::new(),
    };
    builder.build_aiee(&as_hash(&Value::Object(tree)))
}

/// The bound capture tree of the default entry.
fn parse_source(cleaned: &str) -> IeeeResult<builder::Tree> {
    let artifact = ieee_artifact().map_err(IeeeFailure::Failed)?;
    let bound = artifact
        .parse_and_bind(ENTRY, cleaned)
        .map_err(|error| IeeeFailure::Failed(crate::error::Error::Parse(Box::new(error))))?;
    Ok(artifact_to_tree(&bound))
}

/// `normalizeIecAdoption`: the IEC adoption's edition phrase.
fn normalize_iec_adoption(part: &str) -> String {
    static EDITION_DATE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\s+Edition\s+([0-9.]+)\s+([0-9-]+)")
    });
    static EDITION_TAIL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\s+Edition\s+([0-9.]+)\s*$")
    });
    let rewritten = EDITION_DATE.replace_all(part, ":$2 ED$1").into_owned();
    EDITION_TAIL.replace_all(&rewritten, " ED$1").into_owned()
}

/// The dual publication of two designations.
fn build_dual(parts: &[String]) -> IeeeResult<IeeeIdentifier> {
    let first = parse_single(&parts[0])?;
    let second = parse_single(&parts[1])?;
    let mut identifier = IeeeIdentifier::new(IeeeKind::DualPublished);
    identifier.first_identifier = Some(Box::new(first));
    identifier.second_identifier = Some(Box::new(second));
    Ok(identifier)
}

/// The reaffirmation rides the identifier itself.
fn build_reaffirmed(input: &str, reaffirmed: &str) -> IeeeResult<IeeeIdentifier> {
    let mut identifier = parse_single(input)?;
    identifier.reaffirmed = Some(reaffirmed.to_string());
    Ok(identifier)
}

/// The IEEE/IRE dual with the reaffirmation on the IEEE half.
fn build_dual_with_reaffirmed(parts: &[String], reaffirmed: &str) -> IeeeResult<IeeeIdentifier> {
    let mut ieee = parse_single(&parts[0])?;
    ieee.reaffirmed = Some(reaffirmed.to_string());
    let ire = parse_single(&parts[1])?;
    let mut identifier = IeeeIdentifier::new(IeeeKind::DualPublished);
    identifier.first_identifier = Some(Box::new(ieee));
    identifier.second_identifier = Some(Box::new(ire));
    Ok(identifier)
}

/// One adopted designation: an IEC / ANSI part parses through its own
/// flavor, everything else through the IEEE lane.
fn parse_adopted_part(part: &str) -> IeeeResult<AdoptedIdentifier> {
    if part.starts_with("IEC") {
        let normalized = normalize_iec_adoption(part);
        return crate::iec::IecIdentifier::parse(&normalized)
            .map(|identifier| AdoptedIdentifier::Iec(Box::new(identifier)))
            .map_err(IeeeFailure::Failed);
    }
    if part.starts_with("ANSI") {
        return crate::ansi::AnsiIdentifier::parse(part)
            .map(AdoptedIdentifier::Ansi)
            .map_err(IeeeFailure::Failed);
    }
    parse_single(part).map(|identifier| AdoptedIdentifier::Ieee(Box::new(identifier)))
}

/// `buildAdopted`: the IEEE designation plus its adopted designations.
///
/// The tails after the adoption parenthetical (pubid#981) ride on the
/// result: a redline marker sets `redline`; a trailing parenthetical
/// (`(Revision of …)`, `(Revision to …)`, a printed `(IPCEA …)` token) is
/// read by the standard grammar and whatever it keeps (relationships,
/// revision_of, parenthetical_content) is attached — unreadable text is an
/// error rather than silently dropped.
fn build_adopted(result: &PreParseResult) -> IeeeResult<IeeeIdentifier> {
    let parts = &result.parts;
    let ieee = parse_single(&parts[0])?;
    let adopted = parts[1]
        .split(',')
        .map(str::trim)
        .map(parse_adopted_part)
        .collect::<IeeeResult<Vec<_>>>()?;
    let mut identifier = IeeeIdentifier::new(IeeeKind::AdoptedStandard);
    identifier.ieee_identifier = Some(Box::new(ieee));
    identifier.adopted_identifiers = adopted;
    if result.tail.redline {
        identifier.redline = true;
    }
    if let Some(trailing) = &result.tail.parenthetical {
        let residual = parse_single(&format!("{} {}", parts[0], trailing))?;
        let mut any = false;
        if !residual.relationships.is_empty() {
            identifier.relationships = residual.relationships;
            any = true;
        }
        if residual.revision_of.is_some() {
            identifier.revision_of = residual.revision_of;
            any = true;
        }
        if residual.parenthetical_content.is_some() {
            identifier.parenthetical_content = residual.parenthetical_content;
            any = true;
        }
        if !any {
            return Err(IeeeFailure::Failed(crate::error::Error::InvalidHash {
                detail: format!("unable to read text after adoption parenthetical: {trailing}"),
            }));
        }
    }
    Ok(identifier)
}

/// Parse an input through the default entry's bound tree (the maintenance
/// and test surface).
pub fn parse_tree(input: &str) -> Result<Value> {
    let cleaned = preprocess_ieee(&apply_update_codes(input));
    let artifact = ieee_artifact()?;
    let bound = artifact.parse_and_bind(ENTRY, &cleaned)?;
    Ok(bound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_the_published_standard() {
        let identifier = parse("IEEE Std 802.3-2022").expect("parse");
        assert_eq!(identifier.kind, IeeeKind::Standard);
        assert_eq!(identifier.to_human(), "IEEE Std 802.3-2022");
        assert_eq!(identifier.to_urn(), "urn:ieee:ieee:802.3:2022");
        assert_eq!(
            identifier.to_hash(),
            json!({
                "_type": "pubid:ieee:standard",
                "number": "802",
                "parts": ["3"],
                "separator": ".",
                "year": "2022",
                "stage": "Std",
            })
        );
        let rebuilt = IeeeIdentifier::from_hash(&identifier.to_hash()).expect("from_hash");
        assert_eq!(rebuilt.to_hash(), identifier.to_hash());
        assert_eq!(rebuilt.to_human(), identifier.to_human());
    }

    #[test]
    fn parses_an_amendment_over_its_base() {
        let identifier = parse("IEEE Std 802.11-2012/Amd 1-2015").expect("parse");
        assert_eq!(identifier.kind, IeeeKind::Amendment);
        assert_eq!(identifier.to_human(), "IEEE Std 802.11-2012/Amd 1-2015");
        assert_eq!(identifier.to_urn(), "urn:ieee:ieee:2015");
        let base = identifier.base.as_ref().expect("base");
        assert_eq!(base.kind, IeeeKind::Standard);
        assert_eq!(base.to_human(), "IEEE Std 802.11-2012");
    }

    #[test]
    fn parses_a_corrigendum_conformance_and_interpretation() {
        let corrigendum = parse("IEEE Std 802.3-2022/Cor. 1-2018").expect("corrigendum");
        assert_eq!(corrigendum.kind, IeeeKind::Corrigendum);
        assert_eq!(corrigendum.to_human(), "IEEE Std 802.3-2022/Cor. 1-2018");
        assert_eq!(corrigendum.to_urn(), "urn:ieee:ieee:2018");

        let conformance = parse("IEEE Std 1904.1/Conformance01-2014").expect("conformance");
        assert_eq!(conformance.kind, IeeeKind::ConformanceIdentifier);
        assert_eq!(conformance.to_urn(), "urn:ieee:ieee:conformance:2014");

        let interpretation = parse("IEEE Std 1003.1-1988/INT-1992").expect("interpretation");
        assert_eq!(interpretation.kind, IeeeKind::InterpretationIdentifier);
        assert_eq!(
            interpretation.to_urn(),
            "urn:ieee:ieee:interpretation:1003.1:1992"
        );
    }

    #[test]
    fn parses_a_project_draft() {
        let identifier = parse("IEEE P802.11/D3.0, March 2012").expect("parse");
        assert_eq!(identifier.kind, IeeeKind::ProjectDraftIdentifier);
        assert_eq!(identifier.to_human(), "IEEE P802.11/D3.0, Mar, 2012");
        assert_eq!(identifier.to_hash()["draft"], json!("D3.0, Mar 2012"));
    }

    #[test]
    fn keeps_another_publishers_head() {
        let identifier = parse("ANSI C135.14-1979").expect("parse");
        assert_eq!(identifier.publisher, "ANSI");
        assert_eq!(identifier.to_human(), "ANSI C135.14-1979");
        assert_eq!(identifier.to_urn(), "urn:ieee:ansi:C135.14:1979");
    }

    #[test]
    fn parses_the_multi_designation_wrappers() {
        let csa = parse("IEEE Std 844.1-2017/CSA C22.2 NO. 293.1-17").expect("csa dual");
        assert_eq!(csa.kind, IeeeKind::CsaDualPublished);
        assert_eq!(csa.to_urn(), "urn:ieee:ieee:844.1:2017");

        let multi = parse("IEEE Std 1299/C62.22.1-1996").expect("multi numbered");
        assert_eq!(multi.kind, IeeeKind::MultiNumberedIdentifier);
        assert_eq!(multi.to_human(), "IEEE Std 1299/C62.22.1-1996");
        assert_eq!(multi.to_urn(), "urn:ieee:ieee:1299");

        let adopted = parse("IEEE Std 144-1971 (ANSI C37.24-1971)").expect("adopted");
        assert_eq!(adopted.kind, IeeeKind::AdoptedStandard);
        assert_eq!(
            adopted.adopted_identifiers[0],
            AdoptedIdentifier::Ansi(
                crate::ansi::AnsiIdentifier::parse("ANSI C37.24-1971").expect("ansi")
            )
        );
    }

    #[test]
    fn parses_the_joint_development_faces() {
        let iso_led = parse("ISO/IEC/IEEE 8802-11:2012/Amd 1-2014").expect("amendment");
        assert_eq!(iso_led.kind, IeeeKind::Amendment);
        let base = iso_led.base.as_ref().expect("base");
        assert_eq!(base.kind, IeeeKind::JointDevelopment);
        assert_eq!(base.lead_party.as_deref(), Some("ISO"));
        assert_eq!(base.to_human(), "ISO/IEC/IEEE 8802-11:2012");

        let stage_draft = parse("IEC/IEEE CDV P60980.344/D1, June 2019").expect("stage draft");
        assert_eq!(stage_draft.kind, IeeeKind::JointDevelopment);
        assert_eq!(
            stage_draft.to_human(),
            "IEC/IEEE CDV P60980.344/D1, June 2019"
        );
        assert_eq!(stage_draft.iso_stage.as_deref(), Some("CDV"));
        assert_eq!(stage_draft.ieee_draft.as_deref(), Some("D1"));

        let designator = parse("IEEE P15026.2/D=FDIS-201008").expect("designator");
        assert_eq!(designator.ieee_draft.as_deref(), Some("D=FDIS-201008"));
        assert_eq!(
            designator.to_urn(),
            "urn:ieee:ieee:P15026.2:draft.D=FDIS-201008"
        );
    }

    #[test]
    fn parses_the_iec_ieee_copublished_form() {
        let identifier = parse("IEC/IEEE 60076-16 Edition 2.0 2018-09").expect("copublished");
        assert_eq!(identifier.kind, IeeeKind::IecIeeeCopublished);
        assert_eq!(
            identifier.to_human(),
            "IEC/IEEE 60076-16 Edition 2.0 2018-09"
        );
        assert_eq!(
            identifier.to_urn(),
            "urn:ieee:iec-ieee:60076-16 Edition 2.0 2018-09"
        );
    }

    #[test]
    fn parses_the_si_and_psi_standards() {
        let si = parse("IEEE/ASTM SI 10-2010").expect("si");
        assert_eq!(si.kind, IeeeKind::SiStandard);
        assert_eq!(si.to_human(), "IEEE/ASTM SI 10-2010");
        assert_eq!(si.to_urn(), "urn:ieee:ieee-astm:si:10:2010");

        let psi = parse("IEEE/ASTM PSI 10/D2, October 2015").expect("psi");
        assert_eq!(psi.to_human(), "IEEE/ASTM PSI 10/D2, October 2015");
        assert_eq!(
            psi.to_hash()["typed_stage"],
            json!({"abbr": ["PSI"], "stage_code": "draft", "type_code": "SI"})
        );
    }

    #[test]
    fn parses_the_historical_series() {
        let aiee = parse("AIEE No 1-1962").expect("aiee");
        assert_eq!(aiee.kind, IeeeKind::Aiee);
        assert_eq!(aiee.to_human(), "AIEE No 1-1962");
        assert_eq!(aiee.to_urn(), "urn:ieee:aiee:no:1:1962");

        let ire = parse("52 IRE 7.S2").expect("ire");
        assert_eq!(ire.kind, IeeeKind::Ire);
        assert_eq!(ire.to_human(), "52 IRE 7.S2");
        assert_eq!(ire.to_urn(), "urn:ieee:ire:7.S2:1952");

        let nesc = parse("IEEE Std 2017 National Electrical Safety Code(R) (NESC(R))")
            .expect("nesc edition");
        assert_eq!(nesc.kind, IeeeKind::NescEdition);
        assert_eq!(nesc.to_urn(), "urn:ieee:ieee:C2:2017");
    }

    #[test]
    fn keeps_or_rejects_the_adoption_tail() {
        // pubid#981: a trailing Redline marker stays on the AdoptedStandard.
        let redline = parse("IEEE Std C37.111-2013 (IEC 60255-24 Edition 2.0 2013-04) - Redline")
            .expect("redline adoption");
        assert_eq!(redline.kind, IeeeKind::AdoptedStandard);
        assert!(redline.redline);
        assert_eq!(
            redline.to_human(),
            "IEEE Std C37.111-2013 (IEC 60255-24:2013-04 ED2.0) - Redline"
        );
        assert_eq!(redline.to_urn(), "urn:ieee:ieee:C37.111:2013:redline");
        assert_eq!(redline.to_hash()["redline"], json!(true));

        // A trailing "(Revision of …)" relationship stays on the result.
        let revision = parse(
            "IEEE Std 588-1976 (ANSI C37.86-1975) (Revision of IEEE Std 288-1969 and IEEE Std 328-1971)",
        )
        .expect("revision adoption");
        assert_eq!(revision.kind, IeeeKind::AdoptedStandard);
        assert_eq!(revision.relationships.len(), 1);
        assert_eq!(revision.relationships[0].relationship_type, "revision_of");
        assert_eq!(revision.to_human(), "IEEE Std 588-1976 (ANSI C37.86-1975)");
        assert_eq!(
            revision.to_urn(),
            "urn:ieee:ieee:588:1976:rel.Revision of IEEE Std 288-1969 and IEEE Std 328-1971"
        );

        // A trailing printed parenthetical is kept and rendered back.
        let parenthetical = parse("IEEE Std 588-1976 (ANSI C37.86-1975) (IPCEA P46-426)")
            .expect("parenthetical adoption");
        assert_eq!(
            parenthetical.parenthetical_content.as_deref(),
            Some("IPCEA P46-426")
        );
        assert_eq!(
            parenthetical.to_human(),
            "IEEE Std 588-1976 (ANSI C37.86-1975) (IPCEA P46-426)"
        );

        // Unreadable trailing text raises instead of vanishing.
        assert!(parse("IEEE Unapproved P802.3-2008/D2.0-2009-07 (IEEE P802.3bb)/FOO").is_err());
    }

    #[test]
    fn rejects_the_negative_rows() {
        for input in [
            "3006HistoricalData-2012 Historical Reliability Data for IEEE 3006 Standards",
            "IEEE Approved Draft Std P1234 / D12, Feb 2007",
            "nothing like an identifier at all",
        ] {
            assert!(
                IeeeIdentifier::parse(input).is_err(),
                "{input:?} must be rejected"
            );
        }
    }

    #[test]
    fn the_corrigendum_survives_a_parenthetical_tagged_base() {
        // The parenthetical-project spellings are IEEE's Corrigendum 1, not
        // an adopted standard; the suffix re-spells before the paren so the
        // grammar binds it as the base's parenthetical_content (pubid#963).
        for (input, human) in [
            (
                "IEEE Unapproved P802.3-2008/D1.1-2009-01 (IEEE P802.3bb)/Cor. 1",
                "IEEE Unapproved P802.3-2008/D1.1-2009-01 (IEEE P802.3bb)/Cor. 1",
            ),
            (
                "IEEE Unapproved Draft Std P802.3-2008 (P802.3bb)/Cor 1/D1.1, Jan 2009",
                "IEEE Unapproved P802.3-2008/D1.1-2009-01 (IEEE P802.3bb)/Cor. 1",
            ),
            (
                "IEEE Unapproved P802.3-2008/D2.0-2009-07 (IEEE P802.3bb)/Cor. 1",
                "IEEE Unapproved P802.3-2008/D2.0-2009-07 (IEEE P802.3bb)/Cor. 1",
            ),
            (
                "IEEE Unapproved Draft Std P802.3-2008 (P802.3bb)/Cor 1/D2.0, Jul 2009",
                "IEEE Unapproved P802.3-2008/D2.0-2009-07 (IEEE P802.3bb)/Cor. 1",
            ),
        ] {
            let id = IeeeIdentifier::parse(input).expect(input);
            assert_eq!(id.kind, IeeeKind::Corrigendum, "{input}");
            assert_eq!(id.to_human(), human, "{input}");
            assert_eq!(id.to_urn(), "urn:ieee:ieee:2008", "{input}");
            let base = id.base.as_ref().expect("base");
            assert_eq!(
                base.parenthetical_content.as_deref(),
                Some("IEEE P802.3bb"),
                "{input}"
            );
            let rebuilt = IeeeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt.to_human(), human, "{input}");
            // The render re-parses to the same identity.
            let reparsed = IeeeIdentifier::parse(human).expect("reparse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }
    #[test]
    fn the_joint_development_edition_face_parses_and_renders() {
        for (input, human, urn) in [
            (
                "IEC/IEEE P63195.2/E-2-2020-02",
                "IEC/IEEE P63195.2/E-2-2020-02",
                "urn:ieee:iec-ieee:p:P63195.2:2020:ed.2.0",
            ),
            (
                "IEC/IEEE P63195.2/E-3-2021-02",
                "IEC/IEEE P63195.2/E-3-2021-02",
                "urn:ieee:iec-ieee:p:P63195.2:2021:ed.3.0",
            ),
            (
                "IEC/IEEE P80005.1/E-2-2018-10",
                "IEC/IEEE P80005.1/E-2-2018-10",
                "urn:ieee:iec-ieee:p:P80005.1:2018:ed.2.0",
            ),
            (
                "IEC/IEEE P80005.3/E-1-2024-02",
                "IEC/IEEE P80005.3/E-1-2024-02",
                "urn:ieee:iec-ieee:p:P80005.3:2024:ed.1.0",
            ),
            (
                "IEC/IEEE P63195.2 Edition 2.0 2020-02",
                "IEC/IEEE P63195.2/E-2-2020-02",
                "urn:ieee:iec-ieee:p:P63195.2:2020:ed.2.0",
            ),
            (
                "IEC/IEEE P63195.2/E-2-2020",
                "IEC/IEEE P63195.2/E-2-2020",
                "urn:ieee:iec-ieee:p:P63195.2:2020:ed.2.0",
            ),
            (
                "IEC/IEEE P63195.2/E-2",
                "IEC/IEEE P63195.2/E-2",
                "urn:ieee:iec-ieee:p:P63195.2:ed.2.0",
            ),
        ] {
            let id = IeeeIdentifier::parse(input).expect(input);
            assert_eq!(id.kind, IeeeKind::JointDevelopment, "{input}");
            assert_eq!(id.to_human(), human, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
            let rebuilt = IeeeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(rebuilt.to_human(), human, "{input}");
            let reparsed = IeeeIdentifier::parse(human).expect("reparse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }
}
