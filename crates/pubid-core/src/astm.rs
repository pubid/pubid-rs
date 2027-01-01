//! The `astm` flavor: ASTM International designations (`lib/pubid/astm/`)
//! — the 9-class catalogue surface the gem's `Pubid::Astm` carries.
//!
//! ```text
//! ASTM A240/A240M                     a dual-unit standard, undated
//! ASTM A36/A36M-19                    the 2-digit year (rendered as printed)
//! ASTM E2938-15(2023)                 the parenthesised reapproval
//! ASTM C1028-07e1                     the e-notation edition
//! ASTM D4175-23a                      the sub-year letter
//! ASTM 52303-24e1                     the ISO/ASTM dual-published face
//! ASTM RR:A01-1001                    a research report (committee-scoped)
//! ASTM MNL1-9TH-EB                    a manual, the ordinal edition
//! ASTM MNLTP15-EB                     the technical-publications manual
//! ASTM MNL20-2ND-SUP-EB               the manual supplement
//! ASTM MONO12-4TH-EB                  a monograph
//! ASTM DS55S-S10-EB                   a data series (suffix + subseries)
//! ASTM DS51HOL-EB                     the HOL data series
//! ASTM WK91249                        a work item in progress
//! ASTM ADJD2148                       an adjunct (the designation is the number)
//! ADJF3504-EA                         the download adjunct (publisher-less)
//! TR1-EB                              a technical report (publisher-less)
//! ISO/ASTMTR52952-EB                  the no-separator ISO/ASTM Technical Report
//! ```
//!
//! The artifact is the contract: parse runs through the vendored
//! pubid-grammar envelope (`artifacts/astm.json`, byte-copied at the pinned
//! `grammar_ref` — see `/pins.yaml`), whose single `identifier` entry binds
//! a flat map of string captures. The builder is the gem's `builder.rb` cast
//! over those captures; the pubid-ts `src/model/` astm model is its closest
//! mirror.
//!
//! **Identity lives in `code`, which is NOT an attribute.** `Pubid::Astm`
//! keeps its document code as five flat index columns on every concrete
//! class (`Identifiers::CodeNumber`: `number`, `letter`, `suffix`,
//! `subseries`, `dual_m`) and re-derives the `Pubid::Astm::Components::Code`
//! component from them on demand — the renderer reads the component
//! field-by-field (`code.letter`, `code.number`, `code.dual_m`), so it keeps
//! its structure instead of collapsing to a string as ASME's `number` does,
//! while `number` alone is what relaton-index keys on. The columns are the
//! serialized surface; the composed code never is ([`AstmIdentifier::code`]).
//!
//! An adjunct carries no code at all: its designation (`ADJD2148`) is its
//! `number` directly.
//!
//! The `urn:astm:` URN is the reference's own invention and stays as it is
//! (`UrnGenerator`): the publisher slot, the constant `std` type segment
//! (`type` is a `Components::Type` no ASTM class ever sets), the composed
//! code, the 2-digit year and the reapproval / edition atoms. The format
//! suffix (`-EB`), the research-report committee, the `HOL` marker, the
//! manual supplement and the `TP` designation name different catalogue
//! records but never reach the URN — the reference's choice, mirrored.

use std::borrow::Cow;

use serde_json::{Map, Value};

use crate::artifact::astm_artifact;
use crate::bound::capture_str;
use crate::error::{Error, Result};

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The `_type` prefix every astm class tag carries (the conformance
/// router's dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:astm:";

/// The publisher every ASTM identifier defaults to, and therefore the one
/// `to_hash` never emits (a default never serializes).
pub const DEFAULT_PUBLISHER: &str = "ASTM";

/// The `ISO/ASTM` Technical Report face: the grammar binds the whole
/// `ISO/ASTMTR` token as the capture `type`, and the builder splits it into
/// the `ISO/ASTM` publisher plus the Technical Report class.
const ISO_ASTM_TR_TYPE: &str = "ISO/ASTMTR";

// ---------------------------------------------------------------------------
// The classes
// ---------------------------------------------------------------------------

/// One of the flavor's nine concrete identifier classes
/// (`Pubid::Astm::Identifiers::*`). The classes share one attribute table —
/// the flat code columns plus the `year` / `format_suffix` pair — and differ
/// only in the marker attributes they declare ([`AstmKind::own_strings`],
/// [`AstmKind::own_flags`]) and in how they render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AstmKind {
    /// `pubid:astm:standard` — the lettered (`A`–`G`) standards.
    Standard,
    /// `pubid:astm:iso-dual-published` — the digit-only `5xxxx` series
    /// ASTM publishes as its version of an ISO/ASTM joint standard
    /// (`ASTM 52303-24e1` against `ISO/ASTM 52303:2024`). A subclass of
    /// `Standard` in the reference: same columns, same render.
    IsoDualPublished,
    /// `pubid:astm:manual` — `MNL`, with the `TP` technical-publications
    /// designation and the `-SUP-` supplement.
    Manual,
    /// `pubid:astm:monograph` — `MONO`.
    Monograph,
    /// `pubid:astm:research-report` — `RR:<committee>-<number>`, whose
    /// numbering restarts per committee.
    ResearchReport,
    /// `pubid:astm:data-series` — `DS`, with the letter suffix, the `S`
    /// subseries and the `HOL` marker.
    DataSeries,
    /// `pubid:astm:technical-report` — `TR`, plus the `ISO/ASTMTR` face.
    TechnicalReport,
    /// `pubid:astm:adjunct` — `ADJ`, whose designation is its number.
    Adjunct,
    /// `pubid:astm:work-in-progress` — `WK`.
    WorkInProgress,
}

impl AstmKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            Self::Standard => "pubid:astm:standard",
            Self::IsoDualPublished => "pubid:astm:iso-dual-published",
            Self::Manual => "pubid:astm:manual",
            Self::Monograph => "pubid:astm:monograph",
            Self::ResearchReport => "pubid:astm:research-report",
            Self::DataSeries => "pubid:astm:data-series",
            Self::TechnicalReport => "pubid:astm:technical-report",
            Self::Adjunct => "pubid:astm:adjunct",
            Self::WorkInProgress => "pubid:astm:work-in-progress",
        }
    }

    /// The class a `_type` tag names; `None` for any other flavor's tag.
    pub fn from_type_tag(tag: &str) -> Option<Self> {
        [
            Self::Standard,
            Self::IsoDualPublished,
            Self::Manual,
            Self::Monograph,
            Self::ResearchReport,
            Self::DataSeries,
            Self::TechnicalReport,
            Self::Adjunct,
            Self::WorkInProgress,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// The class the bound captures name (`builder.rb`'s
    /// `determine_identifier_class`): the `type` token decides, except that
    /// a type-less digit-only code is an ISO/ASTM dual-published standard
    /// when it starts with `5` and an ordinary Standard otherwise.
    pub fn classify(bound_type: Option<&str>, number: Option<&str>, letter: Option<&str>) -> Self {
        if bound_type.is_none_or(str::is_empty) {
            if let Some(number) = number {
                if letter.is_none() {
                    return if number.starts_with('5') {
                        Self::IsoDualPublished
                    } else {
                        Self::Standard
                    };
                }
            }
        }
        match bound_type.unwrap_or_default() {
            "RR" => Self::ResearchReport,
            "MNL" => Self::Manual,
            "MONO" => Self::Monograph,
            "DS" => Self::DataSeries,
            "WK" => Self::WorkInProgress,
            "ADJ" => Self::Adjunct,
            // The `ISO/ASTMTR` face is the Technical Report class too — the
            // builder splits the token into the publisher and the class.
            "TR" | ISO_ASTM_TR_TYPE => Self::TechnicalReport,
            _ => Self::Standard,
        }
    }

    /// The string attributes the class declares beyond the flat code
    /// columns, the publisher and the `year` / `format_suffix` pair every
    /// ASTM class carries (the class's own `attribute …, :string` lines).
    /// Nothing else reaches `to_hash`, and `from_hash` reads nothing else.
    pub fn own_strings(self) -> &'static [&'static str] {
        match self {
            Self::Standard | Self::IsoDualPublished => &["sub_year", "reapproval", "edition"],
            Self::Manual => &["edition", "tp_designation"],
            Self::Monograph => &["edition"],
            Self::ResearchReport => &["committee"],
            Self::DataSeries | Self::TechnicalReport | Self::Adjunct | Self::WorkInProgress => &[],
        }
    }

    /// The boolean markers the class declares, same rule.
    pub fn own_flags(self) -> &'static [&'static str] {
        match self {
            Self::Manual => &["supplement"],
            Self::Adjunct => &["ea_suffix", "dvd_suffix"],
            Self::DataSeries => &["hol_suffix"],
            _ => &[],
        }
    }

    /// The class renders as a Standard (the renderer's first `when` is
    /// `Identifiers::Standard`, which `IsoDualPublished` inherits from — its
    /// own `when` arm below it is dead code).
    pub fn renders_as_standard(self) -> bool {
        matches!(self, Self::Standard | Self::IsoDualPublished)
    }
}

// ---------------------------------------------------------------------------
// The composed code
// ---------------------------------------------------------------------------

/// The composed document code (`Pubid::Astm::Components::Code`): the
/// five-field taxonomy the renderer and the URN generator read
/// field-by-field, rebuilt on demand off the flat columns and never
/// serialized itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code<'a> {
    /// The `A`–`G` standards letter.
    pub letter: Option<&'a str>,
    /// The main number.
    pub number: Option<&'a str>,
    /// The data-series letter suffix (`A`, `B`, `S`).
    pub suffix: Option<&'a str>,
    /// The data-series `S` subseries digits.
    pub subseries: Option<&'a str>,
    /// The metric flag of a dual-unit standard.
    pub dual_m: bool,
}

impl Code<'_> {
    /// `Components::Code#to_s` — every field renders, and the metric `M`
    /// only on the lettered branch.
    pub fn to_s(&self) -> String {
        let mut result = String::new();
        if let Some(letter) = self.letter {
            result.push_str(letter);
            result.push_str(self.number.unwrap_or_default());
            if let Some(suffix) = self.suffix {
                result.push_str(suffix);
            }
            if let Some(subseries) = self.subseries {
                result.push_str(&format!("-S{subseries}"));
            }
            if self.dual_m {
                result.push('M');
            }
            return result;
        }
        result.push_str(self.number.unwrap_or_default());
        if let Some(suffix) = self.suffix {
            result.push_str(suffix);
        }
        if let Some(subseries) = self.subseries {
            result.push_str(&format!("-S{subseries}"));
        }
        result
    }
}

// ---------------------------------------------------------------------------
// The identifier
// ---------------------------------------------------------------------------

/// An ASTM identifier: the nine concrete classes on their one shared
/// attribute table, tagged by [`AstmKind`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstmIdentifier {
    /// The concrete class.
    pub kind: AstmKind,
    /// The publisher column: `ASTM` (the default), or `ISO/ASTM` on the
    /// no-separator Technical Report face.
    pub publisher: String,
    /// The bare document number — the relaton-index key. On an adjunct this
    /// is the whole designation (`D2148`).
    pub number: Option<String>,
    /// The standards letter (`A`–`G`).
    pub letter: Option<String>,
    /// The data-series letter suffix.
    pub suffix: Option<String>,
    /// The data-series `S` subseries digits.
    pub subseries: Option<String>,
    /// The metric flag of a dual-unit standard (rare, so `false` is the
    /// default and never serializes).
    pub dual_m: bool,
    /// The publication year, 4 digits (the grammar binds 2).
    pub year: Option<String>,
    /// The format suffix, dash included (`-EB`).
    pub format_suffix: Option<String>,
    /// The sub-year letter (`a`, `b`, `c`).
    pub sub_year: Option<String>,
    /// The parenthesised reapproval year (`(2023)` on render).
    pub reapproval: Option<String>,
    /// The edition — `1` for the `e1` notation, `9TH`/`2ND` for the ordinal.
    pub edition: Option<String>,
    /// The research-report committee (`A01`, `C09`).
    pub committee: Option<String>,
    /// The manual `-SUP-` supplement marker.
    pub supplement: bool,
    /// The manual `TP` technical-publications designation.
    pub tp_designation: Option<String>,
    /// The data-series `HOL` marker.
    pub hol_suffix: bool,
    /// The adjunct `-EA` download marker.
    pub ea_suffix: bool,
    /// The adjunct `DVD` marker.
    pub dvd_suffix: bool,
}

/// The BSI catalogue's residual ASTM spellings (relaton-data-bsi#2,
/// pubid-grammar#226), folded onto a spelling the grammar reads:
///
/// - `ASTM AIIMASTM - BP-01-08` -> `ASTM BP01-08` (the AIIM/ASTM best
///   practice, printed with both publisher marks glued)
/// - `ASTM D7365 - 09A(2015` -> `ASTM D7365 - 09A(2015)` (an unbalanced
///   reapproval parenthesis in the catalogue's own string)
///
/// Plus the DOI-slug spellings of relaton-data-astm (relaton-data-astm#1,
/// pubid#1017): the ASTM Crossref deposit encodes the designation in its DOI
/// suffix, and the crawler read that suffix back verbatim. Each folds onto
/// the printed form the grammar reads.
fn preprocess_astm(input: &str) -> String {
    use std::sync::LazyLock;
    const AIIM_BP: &str = "ASTM AIIMASTM - BP-01-08";
    if input == AIIM_BP {
        return "ASTM BP01-08".to_string();
    }
    static UNBALANCED_REAPPROVAL: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\A(ASTM .+\(\d{4})\z"));
    let mut str = UNBALANCED_REAPPROVAL.replace(input, "${1})").into_owned();
    static DOI_PREFIX: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\AASTM (?:10\.1520/)+"));
    str = DOI_PREFIX.replace(&str, "ASTM ").into_owned();
    static ISO_ASTM_GLUED: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\AASTM ISOASTM(\d+)"));
    str = ISO_ASTM_GLUED
        .replace(&str, "ASTM ISO/ASTM ${1}")
        .into_owned();
    static ANSI_ASTM_ISO_GLUED: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\AASTM ANSIASTMISO(\d+)"));
    str = ANSI_ASTM_ISO_GLUED
        .replace(&str, "ASTM ANSI/ASTM/ISO ${1}")
        .into_owned();
    static NACE_ASTM_GLUED: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\AASTM NACEASTM([A-Z]\d+)"));
    str = NACE_ASTM_GLUED
        .replace(&str, "ASTM NACE/ASTM ${1}")
        .into_owned();
    static IEC_ASTM_PART_GLUED: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\AASTM IEC/ASTM(\d+)\.(\d+)"));
    str = IEC_ASTM_PART_GLUED
        .replace(&str, "ASTM IEC/ASTM ${1}-${2}")
        .into_owned();
    static DUAL_UNIT_GLUED: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\AASTM ([A-G])(\d{3,4})([A-G])(\d{3,4})M(-\d{2}.*)\z")
    });
    if let Some(caps) = DUAL_UNIT_GLUED.captures(&str) {
        let letter = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let number = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
        if caps.get(3).map(|m| m.as_str()) == Some(letter)
            && caps.get(4).map(|m| m.as_str()) == Some(number)
        {
            let suffix = caps.get(5).map(|m| m.as_str()).unwrap_or_default();
            str = format!("ASTM {letter}{number}/{letter}{number}M{suffix}");
        }
    }
    static DUAL_UNIT_MISSING_M: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\AASTM ([A-G])(\d{3,4})/([A-G])(\d{3,4})(-\d{2}.*)?\z")
    });
    if let Some(caps) = DUAL_UNIT_MISSING_M.captures(&str) {
        let letter = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let number = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
        if caps.get(3).map(|m| m.as_str()) == Some(letter)
            && caps.get(4).map(|m| m.as_str()) == Some(number)
        {
            let suffix = caps.get(5).map(|m| m.as_str()).unwrap_or_default();
            str = format!("ASTM {letter}{number}/{letter}{number}M{suffix}");
        }
    }
    static BARE_REAPPROVAL: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\AASTM ([A-G]\d{4}-\d{2})([A-E])(\d{2})E(\d+)\z")
    });
    if let Some(caps) = BARE_REAPPROVAL.captures(&str) {
        let base = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let letter = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
        let two = caps.get(3).map(|m| m.as_str()).unwrap_or_default();
        let edition = caps.get(4).map(|m| m.as_str()).unwrap_or_default();
        str = format!("ASTM {base}{letter}({})E{edition}", expand_year(two));
    }
    static REAPPROVAL_SUB_YEAR: LazyLock<regex::Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\AASTM ([A-G]\d{4}-\d{2})R(\d{2})([A-Za-z])\z")
    });
    if let Some(caps) = REAPPROVAL_SUB_YEAR.captures(&str) {
        let base = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let two = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
        let letter = caps.get(3).map(|m| m.as_str()).unwrap_or_default();
        str = format!("ASTM {base}({}{letter})", expand_year(two));
    }
    str
}

/// A two-digit ASTM year: the 1900s from 51 (ASTM's 1951 floor) and the
/// 2000s below it.
fn expand_year(two: &str) -> String {
    let n: u32 = two.parse().unwrap_or(0);
    ((if n >= 51 { 1900 } else { 2000 }) + n).to_string()
}

impl AstmIdentifier {
    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = astm_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, &preprocess_astm(input))?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound map (`Pubid::Astm::Builder#build`):
    /// the class first, then the flat code columns, then the publisher, the
    /// year, the format suffix and the class's own markers.
    pub fn build(bound: &Value) -> Result<Self> {
        let text = |key: &str| bound.get(key).and_then(capture_str);
        let bound_type = text("type");
        let kind = AstmKind::classify(bound_type, text("number"), text("letter"));

        // The `ISO/ASTMTR` capture carries the publisher and the class in
        // one token; everywhere else the publisher is the optional `ASTM `
        // prefix, defaulting to the flavor's own.
        let publisher = if bound_type == Some(ISO_ASTM_TR_TYPE) {
            "ISO/ASTM".to_string()
        } else {
            text("publisher").unwrap_or(DEFAULT_PUBLISHER).to_string()
        };

        let mut identifier = Self {
            kind,
            publisher,
            number: None,
            letter: None,
            suffix: None,
            subseries: None,
            dual_m: false,
            year: None,
            format_suffix: None,
            sub_year: None,
            reapproval: None,
            edition: None,
            committee: None,
            supplement: false,
            tp_designation: None,
            hol_suffix: false,
            ea_suffix: false,
            dvd_suffix: false,
        };

        // The code columns are unpacked, not assigned (`builder.rb`'s
        // `build_code`). Its guard drops the `TR` of an ISO/ASTM-prefixed
        // technical report from the letter column — the type token, not a
        // code letter. The artifact binds no letter on that face at all, so
        // the guard is the reference's own shape, kept for a bound map that
        // does carry one.
        let letter_is_type_token = bound_type == Some("TR")
            && text("publisher").is_some_and(|publisher| publisher.starts_with("ISO/ASTM"));
        if text("letter").is_some() || text("number").is_some() {
            if let Some(letter) = text("letter").filter(|_| !letter_is_type_token) {
                identifier.letter = Some(letter.to_string());
            }
            identifier.number = text("number").map(str::to_string);
            identifier.suffix = text("suffix").map(str::to_string);
            identifier.subseries = text("subseries").map(str::to_string);
            identifier.dual_m = text("dual_m").is_some();
        }

        if let Some(year) = text("year") {
            identifier.year = Some(convert_year(year));
        }
        if let Some(suffix) = text("format_suffix") {
            identifier.format_suffix = Some(format!("-{suffix}"));
        }

        // The class's own attributes (`build_type_specific_attributes`).
        match kind {
            AstmKind::ResearchReport => {
                if let Some(committee) = text("committee") {
                    identifier.committee = Some(committee.to_string());
                }
            }
            AstmKind::Manual | AstmKind::Monograph => {
                // The ordinal outranks the e-notation on these two classes.
                identifier.edition = text("edition")
                    .or(text("edition_ordinal"))
                    .or(text("edition_number"))
                    .map(str::to_string);
                if kind == AstmKind::Manual {
                    identifier.supplement = text("supplement").is_some();
                    identifier.tp_designation = text("tp_designation").map(str::to_string);
                }
            }
            AstmKind::DataSeries => identifier.hol_suffix = text("hol_suffix").is_some(),
            // An adjunct carries no code: its designation IS its number.
            AstmKind::Adjunct => {
                if let Some(designation) = text("designation") {
                    identifier.number = Some(designation.to_string());
                }
                identifier.ea_suffix = text("ea_suffix").is_some();
                identifier.dvd_suffix = text("dvd_suffix").is_some();
            }
            AstmKind::Standard | AstmKind::IsoDualPublished => {
                identifier.sub_year = text("sub_year").map(str::to_string);
                identifier.reapproval = text("reapproval").map(str::to_string);
                identifier.edition = standard_edition(bound);
            }
            AstmKind::TechnicalReport | AstmKind::WorkInProgress => {}
        }

        Ok(identifier)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record): the
    /// tag names the class, and only that class's declared attributes are
    /// read.
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = AstmKind::from_type_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an astm class: {tag}"),
        })?;

        let mut identifier = Self {
            kind,
            publisher: hash
                .get("publisher")
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PUBLISHER)
                .to_string(),
            number: optional(hash, "number"),
            letter: optional(hash, "letter"),
            suffix: optional(hash, "suffix"),
            subseries: optional(hash, "subseries"),
            dual_m: flag(hash, "dual_m"),
            year: optional(hash, "year"),
            format_suffix: optional(hash, "format_suffix"),
            sub_year: None,
            reapproval: None,
            edition: None,
            committee: None,
            supplement: false,
            tp_designation: None,
            hol_suffix: false,
            ea_suffix: false,
            dvd_suffix: false,
        };

        for name in kind.own_strings() {
            let Some(value) = optional(hash, name) else {
                continue;
            };
            match *name {
                "sub_year" => identifier.sub_year = Some(value),
                "reapproval" => identifier.reapproval = Some(value),
                "edition" => identifier.edition = Some(value),
                "committee" => identifier.committee = Some(value),
                "tp_designation" => identifier.tp_designation = Some(value),
                other => unreachable!("own_strings named an unread column: {other}"),
            }
        }
        for name in kind.own_flags() {
            let value = flag(hash, name);
            match *name {
                "supplement" => identifier.supplement = value,
                "hol_suffix" => identifier.hol_suffix = value,
                "ea_suffix" => identifier.ea_suffix = value,
                "dvd_suffix" => identifier.dvd_suffix = value,
                other => unreachable!("own_flags named an unread column: {other}"),
            }
        }

        Ok(identifier)
    }

    /// The canonical hash: `_type` first, then the attributes the class
    /// declares. The `ASTM` publisher default, the `false` flag defaults and
    /// every absent optional drop out.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if self.publisher != DEFAULT_PUBLISHER {
            object.insert("publisher".into(), self.publisher.clone().into());
        }
        for (name, value) in [
            ("number", &self.number),
            ("letter", &self.letter),
            ("suffix", &self.suffix),
            ("subseries", &self.subseries),
        ] {
            if let Some(value) = value {
                object.insert(name.into(), value.clone().into());
            }
        }
        if self.dual_m {
            object.insert("dual_m".into(), Value::Bool(true));
        }
        for (name, value) in [("year", &self.year), ("format_suffix", &self.format_suffix)] {
            if let Some(value) = value {
                object.insert(name.into(), value.clone().into());
            }
        }

        // The class's own columns, in the order it declares them.
        for name in self.kind.own_strings() {
            if let Some(value) = self.own_string(name) {
                object.insert((*name).into(), value.clone().into());
            }
        }
        for name in self.kind.own_flags() {
            if self.own_flag(name) {
                object.insert((*name).into(), Value::Bool(true));
            }
        }

        Value::Object(object)
    }

    /// One of the class's own string columns, or `None` for a column the
    /// class does not declare.
    fn own_string(&self, name: &str) -> Option<&String> {
        match name {
            "sub_year" => self.sub_year.as_ref(),
            "reapproval" => self.reapproval.as_ref(),
            "edition" => self.edition.as_ref(),
            "committee" => self.committee.as_ref(),
            "tp_designation" => self.tp_designation.as_ref(),
            _ => None,
        }
    }

    /// One of the class's own boolean columns; a column the class does not
    /// declare reads `false`.
    fn own_flag(&self, name: &str) -> bool {
        match name {
            "supplement" => self.supplement,
            "hol_suffix" => self.hol_suffix,
            "ea_suffix" => self.ea_suffix,
            "dvd_suffix" => self.dvd_suffix,
            _ => false,
        }
    }

    /// The composed document code (`Identifiers::CodeNumber#code`): `None`
    /// when the identifier carries neither a letter nor a number — the
    /// branch the renderer and the URN generator both test.
    pub fn code(&self) -> Option<Code<'_>> {
        if self.number.is_none() && self.letter.is_none() {
            return None;
        }
        Some(Code {
            letter: self.letter.as_deref(),
            number: self.number.as_deref(),
            suffix: self.suffix.as_deref(),
            subseries: self.subseries.as_deref(),
            dual_m: self.dual_m,
        })
    }

    /// The canonical human representation (`Pubid::Astm::Renderer`), by
    /// class.
    pub fn to_human(&self) -> String {
        match self.kind {
            AstmKind::Standard | AstmKind::IsoDualPublished => self.render_standard(),
            AstmKind::ResearchReport => self.render_research_report(),
            AstmKind::DataSeries => self.render_data_series(),
            AstmKind::TechnicalReport => self.render_technical_report(),
            AstmKind::Monograph => self.render_monograph(),
            AstmKind::Adjunct => self.render_adjunct(),
            AstmKind::WorkInProgress => self.render_work_in_progress(),
            AstmKind::Manual => self.render_manual(),
        }
    }

    /// `render_standard` — a dual-unit standard prints both faces of its
    /// code (`A240/A240M`), the year as printed, then the sub-year, the
    /// parenthesised reapproval and the `e`-notation edition.
    fn render_standard(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        parts.push(self.publisher.clone());
        if let Some(code) = self.code() {
            let printed = if code.dual_m {
                let base = format!(
                    "{}{}",
                    code.letter.unwrap_or_default(),
                    code.number.unwrap_or_default()
                );
                format!("{base}/{base}M")
            } else {
                code.to_s()
            };
            parts.push(printed);
        }
        let mut result = parts.join(" ");
        if let Some(year) = &self.year {
            result.push('-');
            result.push_str(year_portion(year));
            if let Some(sub_year) = &self.sub_year {
                result.push_str(sub_year);
            }
        }
        if let Some(reapproval) = &self.reapproval {
            result.push_str(&format!("({reapproval})"));
        }
        if let Some(edition) = &self.edition {
            result.push_str(&format!("e{edition}"));
        }
        result
    }

    /// `render_research_report` — the committee is part of the identity, so
    /// it is printed.
    fn render_research_report(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        parts.push(self.publisher.clone());
        if let (Some(committee), Some(code)) = (&self.committee, self.code()) {
            parts.push(format!(
                "RR:{committee}-{}",
                code.number.unwrap_or_default()
            ));
        }
        parts.join(" ")
    }

    /// `render_data_series` — `DS` plus the WHOLE composed code (the letter
    /// suffix and the `S` subseries included), the `HOL` marker and the
    /// format suffix.
    fn render_data_series(&self) -> String {
        let mut result = lead(&self.publisher);
        result.push_str("DS");
        if let Some(code) = self.code() {
            result.push_str(&code.to_s());
        }
        if self.hol_suffix {
            result.push_str("HOL");
        }
        if let Some(suffix) = &self.format_suffix {
            result.push_str(suffix);
        }
        result
    }

    /// `render_technical_report` — the `ISO/ASTMTR` face is printed as one
    /// token with no separator; an ASTM technical report prints no publisher
    /// at all (the corpus's `ASTM TR1-EB` → `TR1-EB` normalization).
    fn render_technical_report(&self) -> String {
        let code = self.code();
        let mut result =
            if self.publisher == "ISO/ASTM" && code.is_none_or(|code| code.letter.is_none()) {
                ISO_ASTM_TR_TYPE.to_string()
            } else {
                let mut result = String::from("TR");
                if let Some(letter) = code.and_then(|code| code.letter) {
                    result.push_str(letter);
                }
                result
            };
        if let Some(number) = code.and_then(|code| code.number) {
            result.push_str(number);
        }
        if let Some(suffix) = &self.format_suffix {
            result.push_str(suffix);
        }
        result
    }

    /// `render_monograph` — `MONO` plus the bare number (the code's other
    /// fields are deliberately not printed), the edition and the format
    /// suffix.
    fn render_monograph(&self) -> String {
        let mut result = lead(&self.publisher);
        result.push_str("MONO");
        if let Some(number) = self.code().and_then(|code| code.number) {
            result.push_str(number);
        }
        if let Some(edition) = &self.edition {
            result.push_str(&format!("-{}", printed_edition(edition)));
        }
        if let Some(suffix) = &self.format_suffix {
            result.push_str(suffix);
        }
        result
    }

    /// `render_adjunct` — `ADJ` plus the designation; the publisher is
    /// printed only on the plain adjunct (a download or a DVD drops it).
    fn render_adjunct(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.ea_suffix && !self.dvd_suffix {
            parts.push(self.publisher.clone());
        }
        let mut designation = format!("ADJ{}", self.number.as_deref().unwrap_or_default());
        if self.ea_suffix {
            designation.push_str("-EA");
        }
        if self.dvd_suffix {
            designation.push_str("DVD");
        }
        parts.push(designation);
        parts.join(" ")
    }

    /// `render_work_in_progress` — `WK` plus the bare number.
    fn render_work_in_progress(&self) -> String {
        let mut result = lead(&self.publisher);
        result.push_str("WK");
        if let Some(number) = self.code().and_then(|code| code.number) {
            result.push_str(number);
        }
        result
    }

    /// `render_manual` — the publisher, `MNL`, the `TP` designation and the
    /// number are glued into one token, then the edition, the supplement and
    /// the format suffix follow as dash-joined tails.
    fn render_manual(&self) -> String {
        let mut glued = self.publisher.clone();
        glued.push_str("MNL");
        if self.tp_designation.is_some() {
            glued.push_str("TP");
        }
        if let Some(number) = self.code().and_then(|code| code.number) {
            glued.push_str(number);
        }
        // The publisher leads the glued token; the reference re-spaces it
        // back off the front (`"ASTM MNL15"`).
        let mut result = match glued.strip_prefix(&self.publisher) {
            Some(rest) => format!("{} {rest}", self.publisher),
            None => glued,
        };
        if let Some(edition) = &self.edition {
            result.push_str(&format!("-{}", printed_edition(edition)));
        }
        if self.supplement {
            result.push_str("-SUP");
        }
        if let Some(suffix) = &self.format_suffix {
            result.push_str(suffix);
        }
        result
    }

    /// The `urn:astm:…` URN (`Pubid::Astm::UrnGenerator`): the publisher
    /// slot (which the publisher replaces), the constant `std` type segment,
    /// the composed code, the 2-digit year, the sub-year, the reapproval and
    /// the edition.
    pub fn to_urn(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "astm".to_string(),
            // `type` is a `Components::Type` no ASTM class ever sets, so the
            // slot is always `std`.
            "std".to_string(),
        ];
        if let Some(code) = self.code() {
            parts.push(code.to_s());
        }
        // `number` is deliberately NOT emitted: `code` already renders it
        // along with the letter and the suffixes, so emitting both would
        // double the segment. `part` / `subpart` are declared by no ASTM
        // class, so they never append to the code either.
        if let Some(year) = self.year.as_deref().map(year_portion) {
            parts.push(year.to_string());
        }
        if let Some(sub_year) = &self.sub_year {
            parts.push(sub_year.clone());
        }
        if let Some(reapproval) = &self.reapproval {
            parts.push(format!("reapp.{reapproval}"));
        }
        if let Some(edition) = &self.edition {
            parts.push(format!("e{edition}"));
        }
        // `work_in_progress` / `wk` are declared by no ASTM class, and
        // neither `copublishers` nor `languages` ever reaches an ASTM
        // identifier — only the publisher replaces the namespace slot.
        parts[1] = self.publisher.to_lowercase();
        parts.join(":")
    }
}

// ---------------------------------------------------------------------------
// The builder's casts
// ---------------------------------------------------------------------------

/// `builder.rb`'s `convert_year`: a 2-digit year expands to 4 digits with
/// the reference's pivot (`<= 24` → `20xx`, else `19xx`); a year of any
/// other length passes through. The grammar's year is `2*digit` — TWO OR
/// MORE digits — so the corpus binds 2 digits and the expansion is what
/// every parsed identifier carries.
///
/// The reference passes through exactly the 4-digit length and prefixes a
/// century onto everything longer, which is not a fixed point: the render
/// prints such a year whole, and re-parsing it prefixes a SECOND century
/// (`ASTM E2938-152023` → year `19152023` → renders `…-19152023` → the
/// reference re-reads that as `1919152023`). The port keeps the pivot for
/// the length it was written for and leaves the rest alone, so the render
/// re-parses to the identifier it came from — the closure the property
/// suite and the fuzz round-trip gate. No corpus row carries a year of any
/// other length, so every row is byte-identical.
fn convert_year(year: &str) -> String {
    if year.chars().count() != 2 {
        return year.to_string();
    }
    // Ruby's `String#to_i`: a non-numeric lead reads 0, which takes the
    // `20xx` branch.
    let year_int: u64 = year.parse().unwrap_or(0);
    if year_int <= 24 {
        format!("20{year}")
    } else {
        format!("19{year}")
    }
}

/// The renderer's and the URN generator's `year_portion` /
/// `extract_year`: a 4-digit year prints its last two digits, anything
/// else prints as it is.
///
/// The reference prints the last two digits of a 4-digit year
/// unconditionally. The port prints them only when the pivot maps them back
/// to the same year — i.e. only for a year in `1925..=2024`, which is every
/// year the 2-digit binding can expand to, so the corpus is unaffected. A
/// 4-digit year outside that range (`ASTM A1-1870`) would otherwise render
/// `…-70` and re-parse as 1970: a different document.
fn year_portion(year: &str) -> &str {
    let mut indices = year.char_indices().map(|(index, _)| index);
    if let (Some(_), Some(_), Some(start), Some(_), None) = (
        indices.next(),
        indices.next(),
        indices.next(),
        indices.next(),
        indices.next(),
    ) {
        // The third character's index is where the last two digits start.
        let tail = &year[start..];
        if convert_year(tail) == year {
            return tail;
        }
    }
    year
}

/// The printed edition of a Manual / Monograph. The grammar spells a
/// series edition two ways — `e<digits>` (binding `edition_number`) and the
/// ordinals (`9TH`, `2ND`, …, binding `edition_ordinal`) — so a bare-digit
/// edition is the e-notation and prints with its `e`, and an ordinal prints
/// as itself.
///
/// The reference prints the stored string after the dash unconditionally,
/// so `ASTM MNL15-e1` renders `ASTM MNL15-1`, a string its own grammar
/// rejects: the render is not a fixed point. Every corpus edition is an
/// ordinal, so the rows are byte-identical either way.
fn printed_edition(edition: &str) -> Cow<'_, str> {
    if !edition.is_empty() && edition.bytes().all(|byte| byte.is_ascii_digit()) {
        Cow::Owned(format!("e{edition}"))
    } else {
        Cow::Borrowed(edition)
    }
}

/// `builder.rb`'s Standard edition resolution: the `e1` notation binds its
/// digits (`edition_number`) and the ordinals bind whole (`edition_ordinal`),
/// with the e-notation preferred — the reverse of the Manual / Monograph
/// order. A bound map that still carries the reference's legacy nested
/// `edition` tree (`{edition_number: "1"}`) or a whole `edition` scalar is
/// read here too.
fn standard_edition(bound: &Value) -> Option<String> {
    if let Some(edition) = bound.get("edition") {
        return edition
            .get("edition_number")
            .and_then(capture_str)
            .or_else(|| capture_str(edition))
            .map(str::to_string);
    }
    bound
        .get("edition_number")
        .or_else(|| bound.get("edition_ordinal"))
        .and_then(capture_str)
        .map(str::to_string)
}

/// An optional string member of a canonical hash.
fn optional(hash: &Value, field: &str) -> Option<String> {
    hash.get(field).and_then(Value::as_str).map(str::to_string)
}

/// A boolean member of a canonical hash; absent reads `false`.
fn flag(hash: &Value, field: &str) -> bool {
    hash.get(field).and_then(Value::as_bool).unwrap_or(false)
}

/// The publisher lead of the series classes (`render_data_series`,
/// `render_monograph`, `render_work_in_progress`): the publisher plus a
/// space, or nothing when it is empty.
fn lead(publisher: &str) -> String {
    if publisher.is_empty() {
        String::new()
    } else {
        format!("{publisher} ")
    }
}

#[cfg(test)]
mod tests {
    use super::{AstmIdentifier, AstmKind, DEFAULT_PUBLISHER};
    use serde_json::json;

    /// The `to_hash` shape and the URN of one row, asserted together so a
    /// drifting column fails the test that names it.
    fn assert_row(input: &str, kind: AstmKind, hash: serde_json::Value, human: &str, urn: &str) {
        let id = AstmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
        assert_eq!(id.kind, kind, "{input}");
        assert_eq!(id.to_hash(), hash, "{input} hash");
        assert_eq!(id.to_human(), human, "{input} human");
        assert_eq!(id.to_urn(), urn, "{input} urn");
    }

    #[test]
    fn a_standard_keeps_the_letter_and_the_number_as_index_columns() {
        // The composed code is never serialized: `number` alone is what
        // relaton-index keys on, and `letter` is a sibling column.
        assert_row(
            "ASTM A370-03",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "370",
                "letter": "A",
                "year": "2003",
            }),
            "ASTM A370-03",
            "urn:astm:std:A370:03",
        );
        let id = AstmIdentifier::parse("ASTM A370-03").expect("parse");
        assert_eq!(id.code().map(|code| code.to_s()), Some("A370".to_string()));
        assert!(id.to_hash().get("code").is_none());
        assert!(id.to_hash().get("publisher").is_none());
        assert_eq!(id.publisher, DEFAULT_PUBLISHER);
    }

    #[test]
    fn the_year_expands_at_the_reference_pivot_and_prints_two_digits() {
        // `87` → 1987, `03` → 2003, `24` → 2024 on the `20xx` branch.
        assert_row(
            "ASTM E11-87(1996)",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "11",
                "letter": "E",
                "year": "1987",
                "reapproval": "1996",
            }),
            "ASTM E11-87(1996)",
            "urn:astm:std:E11:87:reapp.1996",
        );
        assert_row(
            "ASTM F2299/F2299M-03(2017)",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "2299",
                "letter": "F",
                "year": "2003",
                "dual_m": true,
                "reapproval": "2017",
            }),
            "ASTM F2299/F2299M-03(2017)",
            "urn:astm:std:F2299M:03:reapp.2017",
        );
        // The grammar's year is `2*digit` — TWO OR MORE digits — so a
        // 4-digit year passes through `convert_year` untouched and still
        // prints its last two.
        let four_digit = AstmIdentifier::parse("ASTM B1-2024").expect("parse");
        assert_eq!(four_digit.year.as_deref(), Some("2024"));
        assert_eq!(four_digit.to_human(), "ASTM B1-24");
        assert_eq!(four_digit.to_urn(), "urn:astm:std:B1:24");
        // A longer digit run is passed through whole (the reference prefixes
        // a century onto it; see `the_render_is_a_fixed_point_where_the_
        // reference_is_not`).
        let long = AstmIdentifier::parse("ASTM E2938-152023").expect("parse");
        assert_eq!(long.year.as_deref(), Some("152023"));
        assert_eq!(long.to_human(), "ASTM E2938-152023");
        assert_eq!(long.to_urn(), "urn:astm:std:E2938:152023");
    }

    #[test]
    fn a_dual_unit_standard_prints_both_faces_of_its_own_code() {
        assert_row(
            "ASTM A240/A240M",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "240",
                "letter": "A",
                "dual_m": true,
            }),
            "ASTM A240/A240M",
            "urn:astm:std:A240M",
        );
        // Only the metric flag survives the parse: the second number of the
        // dual-unit face is not a column, so the render rebuilds both faces
        // off the one letter + number pair.
        let other = AstmIdentifier::parse("ASTM A240/A241M").expect("parse");
        assert_eq!(other.number.as_deref(), Some("240"));
        assert!(other.dual_m);
        assert_eq!(other.to_human(), "ASTM A240/A240M");
        assert_eq!(other.to_urn(), "urn:astm:std:A240M");
    }

    #[test]
    fn the_sub_year_the_reapproval_and_the_edition_reach_the_urn() {
        assert_row(
            "ASTM E2938-15a(2023)e1",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "2938",
                "letter": "E",
                "year": "2015",
                "sub_year": "a",
                "reapproval": "2023",
                "edition": "1",
            }),
            "ASTM E2938-15a(2023)e1",
            "urn:astm:std:E2938:15:a:reapp.2023:e1",
        );
        assert_row(
            "ASTM C1028-07e1",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "1028",
                "letter": "C",
                "year": "2007",
                "edition": "1",
            }),
            "ASTM C1028-07e1",
            "urn:astm:std:C1028:07:e1",
        );
    }

    #[test]
    fn the_digit_only_5xxxx_series_is_the_iso_astm_dual_published_class() {
        // No letter and no `type` token: a code starting with `5` is ASTM's
        // version of an ISO/ASTM joint standard, anything else a Standard.
        assert_row(
            "ASTM 52303-24e1",
            AstmKind::IsoDualPublished,
            json!({
                "_type": "pubid:astm:iso-dual-published",
                "number": "52303",
                "year": "2024",
                "edition": "1",
            }),
            "ASTM 52303-24e1",
            "urn:astm:std:52303:24:e1",
        );
        let other = AstmIdentifier::parse("ASTM 62303-24e1").expect("parse");
        assert_eq!(other.kind, AstmKind::Standard);
        assert_eq!(other.to_human(), "ASTM 62303-24e1");
        // The class renders as its parent (the renderer's first `when` is
        // `Identifiers::Standard`), so the two share one render.
        assert_row(
            "ASTM 51261-13(2020)e1",
            AstmKind::IsoDualPublished,
            json!({
                "_type": "pubid:astm:iso-dual-published",
                "number": "51261",
                "year": "2013",
                "edition": "1",
                "reapproval": "2020",
            }),
            "ASTM 51261-13(2020)e1",
            "urn:astm:std:51261:13:reapp.2020:e1",
        );
    }

    #[test]
    fn the_research_report_committee_is_identity_but_never_a_urn_segment() {
        // Research-report numbers restart per committee, so `RR:A01-1001` and
        // `RR:C09-1001` are two documents with one URN — the reference's own
        // choice.
        let a01 = AstmIdentifier::parse("ASTM RR:A01-1001").expect("parse");
        let c09 = AstmIdentifier::parse("ASTM RR:C09-1001").expect("parse");
        assert_ne!(a01, c09);
        assert_eq!(
            a01.to_hash(),
            json!({
                "_type": "pubid:astm:research-report",
                "number": "1001",
                "committee": "A01",
            })
        );
        assert_eq!(a01.to_human(), "ASTM RR:A01-1001");
        assert_eq!(a01.to_urn(), "urn:astm:std:1001");
        assert_eq!(c09.to_urn(), "urn:astm:std:1001");
    }

    #[test]
    fn the_manual_faces_carry_the_ordinal_the_tp_designation_and_the_supplement() {
        assert_row(
            "ASTM MNL1-9TH-EB",
            AstmKind::Manual,
            json!({
                "_type": "pubid:astm:manual",
                "number": "1",
                "edition": "9TH",
                "format_suffix": "-EB",
            }),
            "ASTM MNL1-9TH-EB",
            "urn:astm:std:1:e9TH",
        );
        // `MNL15-EB` and `MNLTP15-EB` are two documents; the `TP` marker
        // reaches the hash but not the URN.
        let tp = AstmIdentifier::parse("ASTM MNLTP15-EB").expect("parse");
        assert_eq!(tp.tp_designation.as_deref(), Some("TP"));
        assert_eq!(
            tp.to_hash(),
            json!({
                "_type": "pubid:astm:manual",
                "number": "15",
                "format_suffix": "-EB",
                "tp_designation": "TP",
            })
        );
        assert_eq!(tp.to_human(), "ASTM MNLTP15-EB");
        assert_eq!(tp.to_urn(), "urn:astm:std:15");
        // The supplement rides between the edition and the format suffix.
        let supplement = AstmIdentifier::parse("ASTM MNL20-2ND-SUP-EB").expect("parse");
        assert!(supplement.supplement);
        assert_eq!(supplement.to_human(), "ASTM MNL20-2ND-SUP-EB");
        assert_eq!(supplement.to_urn(), "urn:astm:std:20:e2ND");
        let bare = AstmIdentifier::parse("ASTM MNL15-SUP-EB").expect("parse");
        assert!(bare.supplement);
        assert_eq!(bare.to_human(), "ASTM MNL15-SUP-EB");
    }

    #[test]
    fn the_monograph_the_data_series_and_the_work_item_render_their_series() {
        assert_row(
            "ASTM MONO12-4TH-EB",
            AstmKind::Monograph,
            json!({
                "_type": "pubid:astm:monograph",
                "number": "12",
                "edition": "4TH",
                "format_suffix": "-EB",
            }),
            "ASTM MONO12-4TH-EB",
            "urn:astm:std:12:e4TH",
        );
        // A data series prints the WHOLE composed code — the letter suffix
        // and the `S` subseries included — while the `HOL` marker and the
        // format suffix stay out of the URN.
        assert_row(
            "ASTM DS55S-S1-EB",
            AstmKind::DataSeries,
            json!({
                "_type": "pubid:astm:data-series",
                "number": "55",
                "suffix": "S",
                "subseries": "1",
                "format_suffix": "-EB",
            }),
            "ASTM DS55S-S1-EB",
            "urn:astm:std:55S-S1",
        );
        let hol = AstmIdentifier::parse("ASTM DS51HOL-EB").expect("parse");
        assert!(hol.hol_suffix);
        assert_eq!(hol.to_human(), "ASTM DS51HOL-EB");
        assert_eq!(hol.to_urn(), "urn:astm:std:51");
        let subseries = AstmIdentifier::parse("ASTM DS55-S1").expect("parse");
        assert_eq!(subseries.to_human(), "ASTM DS55-S1");
        assert_eq!(subseries.to_urn(), "urn:astm:std:55-S1");
        assert_row(
            "ASTM WK91249",
            AstmKind::WorkInProgress,
            json!({
                "_type": "pubid:astm:work-in-progress",
                "number": "91249",
            }),
            "ASTM WK91249",
            "urn:astm:std:91249",
        );
    }

    #[test]
    fn an_adjunct_designation_is_its_number() {
        // No code at all: the designation lands in `number` directly, so it
        // is both the index key and the only URN segment.
        assert_row(
            "ASTM ADJD2148",
            AstmKind::Adjunct,
            json!({
                "_type": "pubid:astm:adjunct",
                "number": "D2148",
            }),
            "ASTM ADJD2148",
            "urn:astm:std:D2148",
        );
        // A download or a DVD adjunct prints no publisher at all.
        assert_row(
            "ADJF3504-EA",
            AstmKind::Adjunct,
            json!({
                "_type": "pubid:astm:adjunct",
                "number": "F3504",
                "ea_suffix": true,
            }),
            "ADJF3504-EA",
            "urn:astm:std:F3504",
        );
        assert_row(
            "ADJG0088DVD",
            AstmKind::Adjunct,
            json!({
                "_type": "pubid:astm:adjunct",
                "number": "G0088",
                "dvd_suffix": true,
            }),
            "ADJG0088DVD",
            "urn:astm:std:G0088",
        );
        // The publisher-less designations still carry the default publisher.
        assert_row(
            "ADJ12345",
            AstmKind::Adjunct,
            json!({
                "_type": "pubid:astm:adjunct",
                "number": "12345",
            }),
            "ASTM ADJ12345",
            "urn:astm:std:12345",
        );
        assert_row(
            "ADJABC",
            AstmKind::Adjunct,
            json!({
                "_type": "pubid:astm:adjunct",
                "number": "ABC",
            }),
            "ASTM ADJABC",
            "urn:astm:std:ABC",
        );
    }

    #[test]
    fn the_technical_report_faces() {
        // An ASTM technical report prints no publisher (the corpus's
        // `ASTM TR1-EB` → `TR1-EB` normalization), so the prefixed and the
        // bare spelling are ONE document.
        let bare = AstmIdentifier::parse("TR1-EB").expect("parse");
        let prefixed = AstmIdentifier::parse("ASTM TR1-EB").expect("parse");
        assert_eq!(bare, prefixed);
        assert_eq!(
            bare.to_hash(),
            json!({
                "_type": "pubid:astm:technical-report",
                "number": "1",
                "format_suffix": "-EB",
            })
        );
        assert_eq!(bare.to_human(), "TR1-EB");
        assert_eq!(bare.to_urn(), "urn:astm:std:1");

        // The no-separator `ISO/ASTMTR` face: one token carries the publisher
        // and the class, and the publisher replaces the URN's namespace slot.
        assert_row(
            "ISO/ASTMTR52952-EB",
            AstmKind::TechnicalReport,
            json!({
                "_type": "pubid:astm:technical-report",
                "number": "52952",
                "publisher": "ISO/ASTM",
                "format_suffix": "-EB",
            }),
            "ISO/ASTMTR52952-EB",
            "urn:iso/astm:std:52952",
        );
    }

    #[test]
    fn every_series_prefix_is_optional_and_defaults_the_publisher() {
        for (input, human) in [
            ("RR:A01-1001", "ASTM RR:A01-1001"),
            ("MNL15-EB", "ASTM MNL15-EB"),
            ("WK91249", "ASTM WK91249"),
            ("DS63", "ASTM DS63"),
            ("MONO1-EB", "ASTM MONO1-EB"),
        ] {
            let id = AstmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.publisher, DEFAULT_PUBLISHER, "{input}");
            assert_eq!(id.to_human(), human, "{input}");
            assert!(id.to_hash().get("publisher").is_none(), "{input}");
        }
    }

    #[test]
    fn the_trailing_comment_is_consumed_unbound() {
        // The corpus's `_normalization.yaml` attests this exact fold.
        assert_row(
            "ASTM C627-18(2024) # this is c0627-18r24",
            AstmKind::Standard,
            json!({
                "_type": "pubid:astm:standard",
                "number": "627",
                "letter": "C",
                "year": "2018",
                "reapproval": "2024",
            }),
            "ASTM C627-18(2024)",
            "urn:astm:std:C627:18:reapp.2024",
        );
        let iso_tr =
            AstmIdentifier::parse("ISO/ASTMTR52916-EB # or parse using ISO: ISO/ASTM TR 52916")
                .expect("parse");
        assert_eq!(iso_tr.to_human(), "ISO/ASTMTR52916-EB");
        assert_eq!(iso_tr.to_urn(), "urn:iso/astm:std:52916");
    }

    #[test]
    fn the_aliases_normalize_to_the_canonical_spelling() {
        // The corpus's twelve `non_normalized_aliases`.
        for (alias, canonical) in [
            ("ASTM ADJF3504-EA", "ADJF3504-EA"),
            ("ASTM ADJG0088DVD", "ADJG0088DVD"),
            ("ASTM DS55S1-EB", "ASTM DS55S-S1-EB"),
            ("ASTM DS55S4-EB", "ASTM DS55S-S4-EB"),
            ("ASTM DS55S10-EB", "ASTM DS55S-S10-EB"),
            ("ASTM TR1-EB", "TR1-EB"),
            ("ASTM TR2-EB", "TR2-EB"),
            ("ASTM TR3-EB", "TR3-EB"),
            ("ASTM TR4-EB", "TR4-EB"),
            ("ASTM TR5-EB", "TR5-EB"),
        ] {
            let id = AstmIdentifier::parse(alias).unwrap_or_else(|err| panic!("{alias}: {err}"));
            assert_eq!(id.to_human(), canonical, "{alias}");
        }
    }

    #[test]
    fn from_hash_reads_only_the_class_columns() {
        // The class's attribute table decides the wire: a column another
        // class declares is not read, so it cannot survive a round-trip.
        let standard = AstmIdentifier::from_hash(&json!({
            "_type": "pubid:astm:standard",
            "number": "1001",
            "letter": "A",
            "committee": "A01",
            "supplement": true,
        }))
        .expect("standard hash");
        assert!(standard.committee.is_none());
        assert!(!standard.supplement);
        assert!(standard.to_hash().get("committee").is_none());

        let manual = AstmIdentifier::from_hash(&json!({
            "_type": "pubid:astm:manual",
            "number": "15",
            "format_suffix": "-EB",
            "tp_designation": "TP",
        }))
        .expect("manual hash");
        assert_eq!(manual.tp_designation.as_deref(), Some("TP"));
        assert_eq!(manual.to_human(), "ASTM MNLTP15-EB");

        // The `ASTM` publisher is the default, so an absent column reads it.
        let bare = AstmIdentifier::from_hash(&json!({
            "_type": "pubid:astm:adjunct",
            "number": "F3504",
            "ea_suffix": true,
        }))
        .expect("adjunct hash");
        assert_eq!(bare.publisher, DEFAULT_PUBLISHER);
        assert_eq!(bare.to_human(), "ADJF3504-EA");

        // A foreign `_type` is not an astm class.
        assert!(AstmIdentifier::from_hash(&json!({"_type": "pubid:asme:standard"})).is_err());
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "ASTM A240/A240M",
            "ASTM E2938-15a(2023)e1",
            "ASTM 52303-24e1",
            "ASTM RR:C09-1001",
            "ASTM MNLTP15-EB",
            "ASTM MNL20-2ND-SUP-EB",
            "ASTM MONO12-4TH-EB",
            "ASTM DS51HOL-EB",
            "ASTM WK91249",
            "ADJD2148",
            "ISO/ASTMTR52952-EB",
        ] {
            let id = AstmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            let rebuilt = AstmIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_grammar_rejects() {
        for input in [
            "nonsense",
            "ASTM",
            "ISO 9001:2015",
            "IEEE Std 802.3-2022",
            // The publisher token is case-sensitive.
            "astm a370-03",
        ] {
            assert!(
                AstmIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn the_render_is_a_fixed_point_where_the_reference_is_not() {
        // Three faces the corpus never carries, where the reference's own
        // render does not re-parse to the identifier it came from. The port
        // keeps every corpus row byte-identical and closes these instead —
        // the parse -> render -> parse closure the property suite and the
        // fuzz round-trip gate.
        for input in [
            // A year longer than 4 digits: the reference prefixes a century
            // on every parse, so its render accumulates one per round.
            "ASTM E2938-152023",
            // A 4-digit year outside the pivot's image: the reference prints
            // `…-70`, which re-reads as 1970.
            "ASTM A1-1870",
            // The e-notation edition of a manual / monograph: the reference
            // prints `MNL15-1`, which its own grammar rejects.
            "ASTM MNL15-e1",
            "ASTM MONO1-e1",
        ] {
            let id = AstmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            let rendered = id.to_human();
            let reparsed = AstmIdentifier::parse(&rendered).unwrap_or_else(|err| {
                panic!("{input} renders {rendered:?}, which does not re-parse: {err}")
            });
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input} -> {rendered}");
        }
        // The printed spellings these close on.
        assert_eq!(
            AstmIdentifier::parse("ASTM E2938-152023")
                .expect("parse")
                .to_human(),
            "ASTM E2938-152023"
        );
        assert_eq!(
            AstmIdentifier::parse("ASTM A1-1870")
                .expect("parse")
                .to_human(),
            "ASTM A1-1870"
        );
        assert_eq!(
            AstmIdentifier::parse("ASTM MNL15-e1")
                .expect("parse")
                .to_human(),
            "ASTM MNL15-e1"
        );
        // Every year the 2-digit binding expands to still prints two digits.
        for (input, printed) in [
            ("ASTM E11-87(1996)", "ASTM E11-87(1996)"),
            ("ASTM C1028-07e1", "ASTM C1028-07e1"),
            ("ASTM B1-2024", "ASTM B1-24"),
        ] {
            let id = AstmIdentifier::parse(input).expect("parse");
            assert_eq!(id.to_human(), printed, "{input}");
            let reparsed = AstmIdentifier::parse(&id.to_human()).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }

    #[test]
    fn the_classifying_and_the_edition_helpers() {
        use super::{standard_edition, AstmKind};
        // The digit-only branch needs BOTH a type-less map and no letter.
        assert_eq!(
            AstmKind::classify(None, Some("52303"), None),
            AstmKind::IsoDualPublished
        );
        assert_eq!(
            AstmKind::classify(None, Some("62303"), None),
            AstmKind::Standard
        );
        assert_eq!(
            AstmKind::classify(None, Some("240"), Some("A")),
            AstmKind::Standard
        );
        assert_eq!(AstmKind::classify(None, None, None), AstmKind::Standard);
        assert_eq!(
            AstmKind::classify(Some("RR"), Some("1"), None),
            AstmKind::ResearchReport
        );
        assert_eq!(
            AstmKind::classify(Some("ISO/ASTMTR"), Some("1"), None),
            AstmKind::TechnicalReport
        );
        assert_eq!(
            AstmKind::classify(Some("MNL"), Some("1"), None),
            AstmKind::Manual
        );

        // The Standard edition resolution prefers the e-notation digits and
        // reads the reference's legacy nested `edition` tree.
        assert_eq!(
            standard_edition(&json!({"edition_number": "1"})),
            Some("1".to_string())
        );
        assert_eq!(
            standard_edition(&json!({"edition_ordinal": "9TH"})),
            Some("9TH".to_string())
        );
        assert_eq!(
            standard_edition(&json!({"edition_number": "1", "edition_ordinal": "9TH"})),
            Some("1".to_string())
        );
        assert_eq!(
            standard_edition(&json!({"edition": {"edition_number": "2"}})),
            Some("2".to_string())
        );
        assert_eq!(
            standard_edition(&json!({"edition": "3RD"})),
            Some("3RD".to_string())
        );
        assert_eq!(standard_edition(&json!({})), None);
    }

    #[test]
    fn the_catalogue_tranche_d_spellings_parse() {
        for (input, human) in [
            ("ASTM AIIMASTM - BP-01-08", "ASTM BP01-08"),
            ("ASTM D7365 - 09A(2015", "ASTM D7365-09A(2015)"),
        ] {
            let id = AstmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(id.to_human(), human, "{input}");
            let reparsed = AstmIdentifier::parse(human).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{input}");
        }
    }

    #[test]
    fn the_doi_slug_residuals_fold_to_the_printed_designations() {
        for (printed, grammar_form) in [
            ("ASTM A441A441M-85", "ASTM A441/A441M-85"),
            ("ASTM A680A680M-81E1", "ASTM A680/A680M-81E1"),
            ("ASTM A840A840M-91R96E1", "ASTM A840/A840M-91R96E1"),
            ("ASTM A0199/A0199", "ASTM A0199/A0199M"),
            ("ASTM ISOASTM51026-15", "ASTM ISO/ASTM 51026-15"),
            ("ASTM ISOASTM51310-04R12", "ASTM ISO/ASTM 51310-04R12"),
            ("ASTM ANSIASTMISO55000-24", "ASTM ANSI/ASTM/ISO 55000-24"),
            ("ASTM ANSIASTMISO55000", "ASTM ANSI/ASTM/ISO 55000"),
            ("ASTM NACEASTMG0031-12", "ASTM NACE/ASTM G0031-12"),
            ("ASTM NACEASTMG0031-72R04", "ASTM NACE/ASTM G0031-72R04"),
            ("ASTM IEC/ASTM62885.6-18", "ASTM IEC/ASTM 62885-6-18"),
            ("ASTM IEC/ASTM62885.7-20", "ASTM IEC/ASTM 62885-7-20"),
            (
                "ASTM 10.1520/IEC/ASTM62885.6-18",
                "ASTM IEC/ASTM 62885-6-18",
            ),
            ("ASTM A0695-90B95E01", "ASTM A0695-90B(1995)E01"),
            ("ASTM B0567-98R09A", "ASTM B0567-98(2009A)"),
        ] {
            assert_eq!(super::preprocess_astm(printed), grammar_form, "{printed}");
            let id =
                AstmIdentifier::parse(printed).unwrap_or_else(|err| panic!("{printed}: {err}"));
            let canonical = AstmIdentifier::parse(grammar_form).expect(grammar_form);
            assert_eq!(id.to_human(), canonical.to_human(), "{printed}");
            assert_eq!(id.to_hash(), canonical.to_hash(), "{printed}");
            let reparsed = AstmIdentifier::parse(&id.to_human()).expect("re-parse");
            assert_eq!(reparsed.to_hash(), id.to_hash(), "{printed}");
            let from_hash = AstmIdentifier::from_hash(&id.to_hash()).expect("from_hash");
            assert_eq!(from_hash.to_hash(), id.to_hash(), "{printed}");
        }
        for printed in [
            "ASTM A441/A441M-85",
            "ASTM ISO/ASTM 51026-15",
            "ASTM NACE/ASTM G0031-12",
            "ASTM A0695-90B(1995)E01",
            "ASTM A0001-00R05",
            "ASTM R0028",
        ] {
            assert_eq!(super::preprocess_astm(printed), printed, "{printed}");
        }
        assert_eq!(
            super::preprocess_astm("ASTM AIIMASTM - BP-01-08"),
            "ASTM BP01-08"
        );
        assert_eq!(
            super::preprocess_astm("ASTM D7365 - 09A(2015"),
            "ASTM D7365 - 09A(2015)"
        );
    }

    #[test]
    fn the_r_series_designations_parse() {
        for reference in [
            "ASTM R0028",
            "ASTM R0030",
            "ASTM R0069",
            "ASTM R0070",
            "ASTM R0143",
        ] {
            let id = AstmIdentifier::parse(reference).expect(reference);
            assert_eq!(id.to_human(), reference, "{reference}");
            let hash = id.to_hash();
            assert_eq!(hash.get("letter"), Some(&json!("R")), "{reference}");
            let number = reference.strip_prefix("ASTM R").unwrap_or_default();
            assert_eq!(hash.get("number"), Some(&json!(number)), "{reference}");
        }
    }

    #[test]
    fn the_non_designation_records_still_reject() {
        for reference in [
            "ASTM E0255-07R14-E010114",
            "ASTM E1361-02R14E01-E010114",
            "ASTM MNLDS67D2016FM",
        ] {
            assert_eq!(super::preprocess_astm(reference), reference, "{reference}");
            assert!(AstmIdentifier::parse(reference).is_err(), "{reference}");
        }
    }

    #[test]
    fn the_joint_families_render_the_catalogue_face() {
        for (printed, rendered) in [
            ("ASTM ISOASTM51026-15", "ISO/ASTM 51026-15"),
            ("ASTM ANSIASTMISO55000-24", "ANSI/ASTM/ISO 55000-24"),
            ("ASTM NACEASTMG0031-12", "NACE/ASTM G0031-12"),
            ("ASTM IEC/ASTM62885.6-18", "IEC/ASTM 62885-6-18"),
        ] {
            let id =
                AstmIdentifier::parse(printed).unwrap_or_else(|err| panic!("{printed}: {err}"));
            assert_eq!(id.to_human(), rendered, "{printed}");
            assert_eq!(
                id.to_hash(),
                AstmIdentifier::parse(rendered).expect(rendered).to_hash(),
                "{printed}"
            );
        }
    }
}
