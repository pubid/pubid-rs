//! The NIST builder: the artifact's bound capture tree → an identifier.
//!
//! Port of the gem's `lib/pubid/nist/{builder,caster,router,
//! parser_output_normalizer,circular_supplement_builder}.rb` (pubid-ts
//! `flavors/nist/implementation.ts` is the mirror). The pipeline is the
//! reference's, in its order: the pure shape corrections of the parser-output
//! normalizer, the circular-supplement sub-flow, the router's class dispatch,
//! then the caster's per-capture coercion folded into the identifier's
//! attributes and the compound-number construction.
//!
//! The capture wire is flat: every binding path in `artifacts/nist.json` is
//! the capture's own name, with `type: raw` marking the nested subtrees the
//! caster walks itself (`first_number_composite`, `base_portion`,
//! `supplement_date_range`, …).

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::re;

use super::model::{
    NistCode, NistEdition, NistIdentifier, NistKind, NistPart, NistStage, NistSupplement,
    NistUpdate,
};
use crate::error::Result;

/// The builder tree: a nested object of capture values.
pub type Tree = Map<String, Value>;

/// A failure the parse orchestration reports.
#[derive(Debug)]
pub enum NistFailure {
    /// The construction failed.
    Failed(crate::error::Error),
}

impl From<crate::error::Error> for NistFailure {
    fn from(error: crate::error::Error) -> Self {
        NistFailure::Failed(error)
    }
}

impl From<NistFailure> for crate::error::Error {
    fn from(failure: NistFailure) -> Self {
        match failure {
            NistFailure::Failed(error) => error,
        }
    }
}

// ---------------------------------------------------------------------------
// Capture readers
// ---------------------------------------------------------------------------

/// `Object#to_s` of a capture: the trimmed non-empty text. A nested subtree
/// has no plain text, so it reads as absent — every branch that needs one
/// walks it through [`node`] instead.
pub(super) fn s(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// A capture's nested subtree.
pub(super) fn node(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

/// A subtree member's text.
pub(super) fn at(node: &Map<String, Value>, key: &str) -> Option<String> {
    node.get(key).and_then(s)
}

/// A subtree member's text as captured, UNTRIMMED: the reference reads
/// `revision_prefix` this way, and the spelling keeps its surrounding
/// spaces (`" Rev. "` renders `199 Rev. 1`).
pub(super) fn raw_at(node: &Map<String, Value>, key: &str) -> Option<String> {
    node.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|text| !text.is_empty())
}

// ---------------------------------------------------------------------------
// The parser-output normalizer
// ---------------------------------------------------------------------------

/// The year range a dash-year is treated as a calendar year in.
const VALID_YEAR_MIN: u32 = 1901;
const VALID_YEAR_MAX: u32 = 2026;

/// The series whose dash-year is a year-only edition inside that range.
const DASH_YEAR_AS_EDITION_SERIES: &[&str] = &["HB", "CS", "FIPS"];

/// `ParserOutputNormalizer#normalize`: the pure, in-place shape corrections.
fn normalize_parsed_hash(hash: &mut Tree) {
    merge_edition_e_into_update(hash);
    extract_embedded_edition_with_year(hash);
    extract_embedded_edition_without_dash_year(hash);
    split_second_number_edition_year(hash);
    split_fips_month_year_after_part(hash);
    disambiguate_ir_compound_vs_edition(hash);
    disambiguate_dash_year(hash);
}

/// `merge_edition_e_into_update`: an edition captured beside an update is the
/// update's year (`800-53r4/Upd3-2015`).
fn merge_edition_e_into_update(hash: &mut Tree) {
    if !(hash.contains_key("update_prefix") && hash.contains_key("update")) {
        return;
    }
    let Some(edition_id) = hash
        .get("edition_e")
        .and_then(|value| node(value))
        .and_then(|node| node.get("edition_id"))
        .and_then(s)
    else {
        return;
    };
    if let Some(update) = hash.get_mut("update").and_then(Value::as_object_mut) {
        update.insert("update_year".to_string(), Value::String(edition_id));
    }
    hash.remove("edition_e");
}

/// An edition value stamped for a later assignment.
fn edition_value(kind: &str, id: &str, additional_text: Option<&str>) -> Value {
    let mut object = Map::new();
    object.insert("type".to_string(), Value::String(kind.to_string()));
    object.insert("id".to_string(), Value::String(id.to_string()));
    if let Some(text) = additional_text {
        object.insert(
            "additional_text".to_string(),
            Value::String(text.to_string()),
        );
    }
    Value::Object(object)
}

/// Read a stashed edition value.
fn edition_from_value(value: &Value) -> Option<NistEdition> {
    NistEdition::from_hash(value)
}

/// `extract_embedded_edition_with_year`: `44e2-1955` → number `44`, edition
/// `e2` with the year as its additional text.
fn extract_embedded_edition_with_year(hash: &mut Tree) {
    let Some(first) = hash.get("first_number").and_then(s) else {
        return;
    };
    let embedded = re(r"^(\d+)([a-zA-Z])(\d+)$");
    if !(embedded.is_match(&first) && hash.contains_key("edition_dash_year")) {
        // The same shape embedded in the SECOND number (`53e1988`).
        if let Some(second) = hash.get("second_number").and_then(s) {
            if let Some(captures) = embedded.captures(&second) {
                hash.insert("second_number".to_string(), captures[1].to_string().into());
                hash.insert(
                    "edition_with_year".to_string(),
                    edition_value(&captures[2].to_lowercase(), &captures[3], None),
                );
            }
        }
        return;
    }
    let Some(captures) = embedded.captures(&first) else {
        return;
    };
    let dash_year = hash
        .get("edition_dash_year")
        .and_then(|value| node(value))
        .and_then(|node| node.get("dash_year"))
        .and_then(s);
    hash.insert("first_number".to_string(), captures[1].to_string().into());
    hash.insert(
        "edition_with_year".to_string(),
        edition_value(
            &captures[2].to_lowercase(),
            &captures[3],
            dash_year.as_deref(),
        ),
    );
    hash.remove("edition_dash_year");
}

/// `extract_embedded_edition_without_dash_year`: `8115r1` → number `8115`,
/// edition `r1` — only when no second number is present.
fn extract_embedded_edition_without_dash_year(hash: &mut Tree) {
    if hash.contains_key("second_number") || hash.contains_key("edition_dash_year") {
        return;
    }
    let Some(first) = hash.get("first_number").and_then(s) else {
        return;
    };
    let embedded = re(r"^(\d+)([a-zA-Z])(\d+)$");
    let Some(captures) = embedded.captures(&first) else {
        return;
    };
    hash.insert("first_number".to_string(), captures[1].to_string().into());
    hash.insert(
        "edition_with_year".to_string(),
        edition_value(&captures[2].to_lowercase(), &captures[3], None),
    );
}

/// `split_second_number_edition_year`: `105-1-1990` → second number `1` plus
/// either a year-only edition (HB) or a dash-year for the later stages.
fn split_second_number_edition_year(hash: &mut Tree) {
    let Some(combined) = hash.get("second_number_edition_year").cloned() else {
        return;
    };
    let Some(combined) = node(&combined) else {
        return;
    };
    let second = at(combined, "second_number");
    let dash_year = at(combined, "dash_year");
    let is_handbook = hash.get("series").and_then(s).as_deref() == Some("HB");
    if let Some(second) = second {
        hash.insert("second_number".to_string(), second.into());
    }
    let four_digits = re(r"^\d{4}$");
    if is_handbook
        && dash_year
            .as_deref()
            .is_some_and(|y| four_digits.is_match(y))
    {
        hash.insert(
            "edition_from_year".to_string(),
            edition_value("e", dash_year.as_deref().unwrap_or_default(), None),
        );
    } else {
        let mut inner = Map::new();
        if let Some(dash_year) = dash_year {
            inner.insert("dash_year".to_string(), Value::String(dash_year));
        }
        hash.insert("edition_dash_year".to_string(), Value::Object(inner));
    }
    hash.remove("second_number_edition_year");
}

/// `split_fips_month_year_after_part`: `11-1-Sep1977` → second number `1`,
/// edition `e197709`.
fn split_fips_month_year_after_part(hash: &mut Tree) {
    let Some(combined) = hash.get("fips_month_year_after_part").cloned() else {
        return;
    };
    let Some(combined) = node(&combined) else {
        return;
    };
    if let Some(second) = at(combined, "second_number") {
        hash.insert("second_number".to_string(), second.into());
    }
    let month_str = at(combined, "edition_month").unwrap_or_default();
    let year_str = at(combined, "edition_year").unwrap_or_default();
    let edition_id = match month_number(&month_str) {
        Some(number) if number > 0 => format!("{year_str}{number:02}"),
        _ => year_str.clone(),
    };
    hash.insert(
        "edition_from_year".to_string(),
        edition_value("e", &edition_id, None),
    );
    hash.remove("fips_month_year_after_part");
}

/// `disambiguate_ir_compound_vs_edition`: `84-2946` on the IR series is a
/// year-only edition unless the number is clearly not a year.
fn disambiguate_ir_compound_vs_edition(hash: &mut Tree) {
    if hash.get("series").and_then(s).as_deref() != Some("IR") {
        return;
    }
    if !(hash.contains_key("first_number") && hash.contains_key("edition_dash_year")) {
        return;
    }
    let Some(first_num) = hash.get("first_number").and_then(s) else {
        return;
    };
    let Some(dash_year) = hash
        .get("edition_dash_year")
        .and_then(|value| node(value))
        .and_then(|node| node.get("dash_year"))
        .and_then(s)
    else {
        return;
    };
    let two_digits = re(r"^\d{2}$");
    let four_digits = re(r"^\d{4}$");
    if !(two_digits.is_match(&first_num) && four_digits.is_match(&dash_year)) {
        return;
    }
    let year: u32 = dash_year.parse().unwrap_or(0);
    let is_valid_year = (VALID_YEAR_MIN..=VALID_YEAR_MAX).contains(&year);
    let has_embedded_edition = hash.contains_key("edition_e");
    if is_valid_year && !has_embedded_edition {
        hash.insert("first_number".to_string(), Value::String(first_num.clone()));
        hash.insert("edition".to_string(), edition_value("e", &dash_year, None));
    } else {
        hash.insert(
            "first_number".to_string(),
            Value::String(format!("{first_num}-{dash_year}")),
        );
    }
    hash.remove("edition_dash_year");
}

/// `disambiguate_dash_year`: what a captured dash-year means per series.
fn disambiguate_dash_year(hash: &mut Tree) {
    if !(hash.contains_key("first_number") && hash.contains_key("edition_dash_year")) {
        return;
    }
    let Some(first) = hash.get("first_number").and_then(s) else {
        return;
    };
    if re(r"^[0-9]+[a-zA-Z]\d+$").is_match(&first) {
        return;
    }
    let Some(dash_year) = hash
        .get("edition_dash_year")
        .and_then(|value| node(value))
        .and_then(|node| node.get("dash_year"))
        .and_then(s)
    else {
        return;
    };
    let series = hash.get("series").and_then(s).unwrap_or_default();
    let year: u32 = dash_year.parse().unwrap_or(0);
    let is_valid_year = (VALID_YEAR_MIN..=VALID_YEAR_MAX).contains(&year);

    if series == "RPT" {
        // RPT date ranges stay a compound number.
        hash.insert(
            "first_number".to_string(),
            Value::String(format!("{first}-{dash_year}")),
        );
        hash.remove("edition_dash_year");
    } else if series == "GCR"
        || (series == "IR" && is_valid_year)
        || (DASH_YEAR_AS_EDITION_SERIES.contains(&series.as_str()) && is_valid_year)
    {
        hash.insert(
            "edition_from_year".to_string(),
            edition_value("e", &dash_year, None),
        );
        hash.remove("edition_dash_year");
    } else if year < 1900 {
        hash.insert("second_number".to_string(), Value::String(dash_year));
        hash.remove("edition_dash_year");
    }
    // Every other case leaves the keys alone for the builder's own logic.
}

/// `Date::ABBR_MONTHNAMES.index(month) || Date::MONTHNAMES.index(month) ||
/// month.to_i` — a 1-based month number, 0 when unrecognized.
pub(super) fn month_number(month: &str) -> Option<u32> {
    const ABBR: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const FULL: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    if let Some(index) = ABBR.iter().position(|name| *name == month) {
        return Some(index as u32 + 1);
    }
    if let Some(index) = FULL.iter().position(|name| *name == month) {
        return Some(index as u32 + 1);
    }
    Some(month.trim().parse().unwrap_or(0))
}

/// `Caster#month_name_to_number`: 1 when unrecognized.
fn month_name_to_number(month: &str) -> u32 {
    month_number(month)
        .filter(|number| *number > 0)
        .unwrap_or(1)
}

// ---------------------------------------------------------------------------
// The router
// ---------------------------------------------------------------------------

/// The series-token → class table (`Pubid::Nist.locate_stage` over every
/// class's `TYPED_STAGES`, then `locate_type`).
fn kind_for_series(series: &str) -> NistKind {
    match series {
        "SP" | "NIST SP" | "NBS SP" => NistKind::SpecialPublication,
        "FIPS" | "NIST FIPS" => NistKind::Fips,
        "IR" | "NIST IR" | "NBS IR" => NistKind::InteragencyReport,
        "HB" | "NIST HB" | "NBS HB" => NistKind::Handbook,
        "TN" | "NIST TN" | "NBS TN" => NistKind::TechnicalNote,
        "CIRC" | "NBS CIRC" | "LCIRC" => NistKind::Circular,
        "CRPL" | "NBS CRPL" | "CRPL-F-A" | "CRPL-F-B" | "NBS CRPL-F-A" | "NBS CRPL-F-B" => {
            NistKind::CrplReport
        }
        "RPT" | "NBS RPT" => NistKind::Report,
        "MONO" | "NBS MONO" | "NIST MONO" => NistKind::Monograph,
        "MP" | "NBS MP" => NistKind::MiscellaneousPublication,
        "GCR" | "NIST GCR" => NistKind::GrantContractorReport,
        "NCSTAR" | "NIST NCSTAR" => NistKind::Ncstar,
        "OWMWP" | "NIST OWMWP" => NistKind::Owmwp,
        "NSRDS" | "NBS NSRDS" | "NSRDS-NBS" => NistKind::Nsrds,
        "CS" | "NBS CS" => NistKind::CommercialStandard,
        "CS-E" | "NBS CS-E" => NistKind::CommercialStandardEmergency,
        "CSM" | "NBS CSM" => NistKind::CommercialStandardsMonthly,
        _ => NistKind::Base,
    }
}

/// Whether the parsed hash carries a supplement indicator (`Router
/// #has_supplement?`).
fn has_supplement(hash: &Tree) -> bool {
    [
        "supplement",
        "supplement_date_range",
        "supplement_date",
        "supplement_slash_year",
    ]
    .iter()
    .any(|key| hash.contains_key(*key))
}

/// `Router#locate_identifier_klass`.
fn locate_identifier_klass(hash: &Tree) -> NistKind {
    if hash.contains_key("dated_date") && hash.contains_key("dated_seq") {
        return NistKind::DatedDocument;
    }

    // The default-series plain-number branch: a series-less shape names an SP
    // document.
    let Some(mut series) = hash.get("series").and_then(s) else {
        return NistKind::SpecialPublication;
    };

    for separator in ["NBS ", "NBS.", "NIST."] {
        if let Some(simple) = series.strip_prefix(separator) {
            if simple == "LCIRC" || simple == "CIRC" {
                return if has_supplement(hash) {
                    NistKind::CircularSupplement
                } else if simple == "CIRC" {
                    NistKind::Circular
                } else {
                    NistKind::LetterCircular
                };
            }
            series = simple.to_string();
            break;
        }
    }

    if series == "CS" {
        let first = hash
            .get("first_number")
            .or_else(|| hash.get("first_number_composite"));
        if let Some(first) = first.and_then(node) {
            if first.contains_key("volume_number") && first.contains_key("issue_number") {
                return NistKind::CommercialStandardsMonthly;
            }
        }
        if let Some(first) = first.and_then(s) {
            if re(r"^e\d{3,}").is_match(&first) {
                return NistKind::CommercialStandardEmergency;
            }
        }
    }

    kind_for_series(&series)
}

// ---------------------------------------------------------------------------
// The series policies
// ---------------------------------------------------------------------------

/// `Series.for(parsed_hash)`: the per-series behavior policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SeriesPolicy {
    /// `Series::Base`.
    Base,
    /// `Series::LetterPreserving`.
    LetterPreserving,
    /// `Series::Crpl`.
    Crpl,
    /// `Series::Fips`.
    Fips,
    /// `Series::Ir`.
    Ir,
    /// `Series::Mono`.
    Mono,
    /// `Series::Ncstar`.
    Ncstar,
}

impl SeriesPolicy {
    /// The registry, longest / most specific code first (`LCIRC` before `IR`,
    /// since `LCIRC` contains `IR`).
    fn for_series(series: Option<&str>) -> Self {
        let Some(series) = series else {
            return SeriesPolicy::Base;
        };
        let series = series.to_uppercase();
        for (code, policy) in [
            ("LCIRC", SeriesPolicy::LetterPreserving),
            ("FIPS", SeriesPolicy::Fips),
            ("CRPL", SeriesPolicy::Crpl),
            ("NCSTAR", SeriesPolicy::Ncstar),
            ("MONO", SeriesPolicy::Mono),
            ("IR", SeriesPolicy::Ir),
            ("MP", SeriesPolicy::LetterPreserving),
            ("RPT", SeriesPolicy::LetterPreserving),
            ("LC", SeriesPolicy::LetterPreserving),
        ] {
            if series.contains(code) {
                return policy;
            }
        }
        SeriesPolicy::Base
    }

    /// Whether an uppercase letter at the end of a number stays in it.
    fn preserve_letter_suffix(self, mr: bool) -> bool {
        match self {
            SeriesPolicy::LetterPreserving
            | SeriesPolicy::Crpl
            | SeriesPolicy::Fips
            | SeriesPolicy::Ir
            | SeriesPolicy::Mono => true,
            SeriesPolicy::Base | SeriesPolicy::Ncstar => mr,
        }
    }

    /// Whether the edition-year cast uses the modern numeric date format.
    fn modern_edition_date(self) -> bool {
        matches!(self, SeriesPolicy::Fips)
    }

    /// Whether a `part_number` beside a second number becomes a Part.
    fn part_num_as_component(self) -> bool {
        matches!(self, SeriesPolicy::Ir)
    }
}

/// `Series.combine_letter_suffix`.
fn combine_letter_suffix(value: &Map<String, Value>) -> String {
    let suffix = match value.get("letter_suffix") {
        // The n+UPPERCASE annex capture nests the extra inside the suffix
        // hash (pubid#555).
        Some(Value::Object(inner)) => at(inner, "letter_suffix_extra").unwrap_or_default(),
        Some(other) => s(other).unwrap_or_default(),
        None => String::new(),
    };
    let suffix = suffix.trim().to_string();
    let extra = at(value, "letter_suffix_extra")
        .map(|extra| extra.trim().to_string())
        .unwrap_or_default();
    if extra.is_empty() {
        suffix
    } else {
        format!("{suffix}{extra}")
    }
}

// ---------------------------------------------------------------------------
// The caster
// ---------------------------------------------------------------------------

/// A cast result: a single value for the capture's own attribute, or a hash
/// of related assignments.
#[derive(Debug, Default)]
pub(super) struct Cast {
    /// The assignments the cast produced, in order.
    pub assignments: Vec<(String, CastValue)>,
}

impl Cast {
    fn none() -> Option<Self> {
        None
    }

    fn pair(key: &str, value: CastValue) -> Option<Self> {
        Some(Cast {
            assignments: vec![(key.to_string(), value)],
        })
    }

    fn pairs(pairs: Vec<(&str, CastValue)>) -> Option<Self> {
        Some(Cast {
            assignments: pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        })
    }
}

/// One assigned value.
#[derive(Debug, Clone)]
pub(super) enum CastValue {
    /// A plain string attribute.
    Text(String),
    /// A `Components::Code` value.
    Code(String),
    /// A part component.
    Part(NistPart),
    /// An edition component.
    Edition(NistEdition),
    /// A volume component.
    Volume(String),
    /// An update component (assigned to both attributes).
    Update(NistUpdate),
    /// A stage component.
    Stage(NistStage),
    /// A translation code (the component plus the legacy attribute).
    Translation(String),
    /// A raw nested hash the builder tracks but never assigns.
    Raw(Value),
    /// The supplement's revision flag.
    HasRevision,
}

/// The translation normalization map (`Caster::TRANSLATION_MAP`).
fn normalize_translation(code: &str) -> String {
    match code {
        "es" | "sp" | "esp" => "spa".to_string(),
        "pt" | "port" => "por".to_string(),
        "id" => "ind".to_string(),
        "chi" => "zho".to_string(),
        "viet" => "vie".to_string(),
        other => other.to_string(),
    }
}

/// `Caster#cast`.
fn cast(key: &str, value: &Value, hash: &Tree, policy: SeriesPolicy, mr: bool) -> Option<Cast> {
    use CastValue::*;
    match key {
        "publisher" => s(value).map(|text| Cast::pair("publisher", Text(text)).unwrap()),
        "dated_date" => {
            let node = node(value)?;
            Cast::pairs(vec![
                ("date_year", Text(at(node, "date_year").unwrap_or_default())),
                (
                    "date_month",
                    Text(at(node, "date_month").unwrap_or_default()),
                ),
                ("date_day", Text(at(node, "date_day").unwrap_or_default())),
            ])
        }
        "dated_seq" => s(value).map(|text| Cast::pair("dated_seq", Text(text)).unwrap()),
        "year" => s(value).map(|text| Cast::pair("year", Text(text)).unwrap()),
        "series" => {
            let text = s(value)?;
            // The MR spelling of a compound series folds onto the spaced one.
            let folded = match text.as_str() {
                "NIST.NWIRP.GCR" => "NIST NWIRP GCR".to_string(),
                other => other.to_string(),
            };
            let compound = re(r"^(NBS|NIST) (.+)$");
            match compound.captures(&folded) {
                Some(captures) => Cast::pairs(vec![
                    ("publisher", Text(captures[1].to_string())),
                    ("series", Code(captures[2].to_string())),
                ]),
                None => Cast::pair("series", Code(folded)),
            }
        }
        "volume_number" => {
            s(value).map(|_| Cast::pair("volume", Volume(s(value).unwrap())).unwrap())
        }
        "issue_number" => {
            s(value).map(|text| Cast::pair("part", Part(NistPart::new("n", text))).unwrap())
        }
        "part_number" => s(value).map(|text| Cast::pair("part_number", Text(text)).unwrap()),
        "letter_number" => {
            let inner = node(value)?;
            cast_letter_number(inner, policy)
        }
        "fips_part" => {
            s(value).map(|text| Cast::pair("part", Part(NistPart::new("pt", text))).unwrap())
        }
        "owmwp_date_number" => {
            let outer = node(value)?;
            let inner = outer
                .get("owmwp_date_number")
                .and_then(node)
                .unwrap_or(outer);
            Cast::pairs(vec![
                (
                    "first_number",
                    Code(format!(
                        "{}-{}",
                        at(inner, "owmwp_month").unwrap_or_default(),
                        at(inner, "owmwp_day").unwrap_or_default()
                    )),
                ),
                (
                    "edition",
                    Edition(NistEdition::new(
                        "e",
                        at(inner, "owmwp_year").unwrap_or_default(),
                    )),
                ),
            ])
        }
        "first_number" | "first_number_composite" | "second_number" | "second_number_composite" => {
            let first = key.starts_with("first");
            cast_number(first, value, hash, policy, mr)
        }
        "crpl_range" => {
            let text = s(value)?;
            let with_supplement = re(r"^(\d+)_(\d+-\d+)([A-Z])$");
            let plain = re(r"^(\d+)_(\d+-\d+)$");
            if let Some(captures) = with_supplement.captures(&text) {
                return Cast::pairs(vec![
                    ("second_number", Code(captures[1].to_string())),
                    ("part", Part(NistPart::new("pt", &captures[2]))),
                    ("supplement", Text(captures[3].to_string())),
                ]);
            }
            if let Some(captures) = plain.captures(&text) {
                return Cast::pairs(vec![
                    ("second_number", Code(captures[1].to_string())),
                    ("part", Part(NistPart::new("pt", &captures[2]))),
                ]);
            }
            Cast::pair("second_number", Code(text))
        }
        "stage" => {
            let inner = node(value)?;
            let stage_id = at(inner, "stage_id").map(|id| id.to_lowercase());
            let stage_type = at(inner, "stage_type").map(|kind| kind.to_lowercase());
            match (stage_id, stage_type) {
                (Some(id), Some(kind)) if !id.is_empty() && !kind.is_empty() => {
                    Cast::pair("stage", Stage(NistStage { id, kind }))
                }
                _ => Cast::none(),
            }
        }
        "stage_id" | "stage_type" => Cast::none(),
        // `:short` is the render default, so only another format is stored.
        "parsed_format" => match s(value) {
            Some(text) if text != "short" => Cast::pair("parsed_format", Text(text)),
            _ => Cast::none(),
        },
        "translation" => {
            let text = s(value)?;
            let code = normalize_translation(text.trim().to_lowercase().as_str());
            Cast::pairs(vec![
                ("translation_component", Translation(code.clone())),
                ("translation", Text(format!("({code})"))),
            ])
        }
        "version" => s(value).map(|text| Cast::pair("version_component", Text(text)).unwrap()),
        "update" => {
            if let Some(inner) = node(value) {
                let prefix = at(inner, "update_prefix").unwrap_or_default();
                let prefix = if prefix.contains('-') || prefix == "-upd" {
                    "dash"
                } else {
                    "slash"
                };
                let update = NistUpdate::new(
                    at(inner, "update_number").unwrap_or_default(),
                    at(inner, "update_year").unwrap_or_default(),
                    prefix,
                )
                .with_month(at(inner, "update_month").unwrap_or_default());
                Cast::pairs(vec![
                    ("update", Update(update.clone())),
                    ("update_component", Update(update)),
                ])
            } else if s(value).is_none() {
                // A bare `-upd` / `/upd` with no details.
                let prefix = at(hash, "update_prefix").unwrap_or_default();
                let prefix = if prefix.contains('-') || prefix == "-upd" {
                    "dash"
                } else {
                    "slash"
                };
                let update = NistUpdate::new("1", "", prefix);
                Cast::pairs(vec![
                    ("update", Update(update.clone())),
                    ("update_component", Update(update)),
                ])
            } else {
                s(value).map(|text| Cast::pair("update", Text(text)).unwrap())
            }
        }
        "update_prefix" | "update_number" | "update_year" | "update_month" => Cast::none(),
        "volume" => s(value).map(|text| Cast::pair("volume", Volume(text)).unwrap()),
        "section" | "appendix" | "translation_component" => {
            s(value).map(|text| Cast::pair(key, Text(text)).unwrap())
        }
        "errata" => s(value).map(|text| Cast::pair("errata", Text(text)).unwrap()),
        // Both spellings parse; the component's value is the long form.
        "index" => s(value).map(|_| Cast::pair("index", Text("index".to_string())).unwrap()),
        "insert" => s(value).map(|text| Cast::pair("insert", Text(text)).unwrap()),
        "revision" => cast_revision(value),
        "revision_year" => {
            let year = s(value)?;
            if hash.contains_key("revision_month") {
                Cast::pair("revision_year", Text(year))
            } else {
                Cast::pair("edition", Edition(NistEdition::new("r", year)))
            }
        }
        "revision_month" => s(value).map(|text| Cast::pair("revision_month", Text(text)).unwrap()),
        "edition_year_separate" => {
            s(value).map(|text| Cast::pair("edition_year_separate", Text(text)).unwrap())
        }
        "historical_month" => {
            s(value).map(|text| Cast::pair("historical_month", Text(text)).unwrap())
        }
        "historical_year" => {
            s(value).map(|text| Cast::pair("historical_year", Text(text)).unwrap())
        }
        "supplement_year" => s(value).map(|text| Cast::pair("supplement", Text(text)).unwrap()),
        "supplement" => {
            if value.is_array() && value.as_array().is_some_and(Vec::is_empty) {
                // An empty capture array is the `supp` marker with no suffix.
                return Cast::pair("supplement", Text(String::new()));
            }
            let text = s(value)?;
            Cast::pair("supplement", Text(text))
        }
        "supplement_date_range" => {
            let inner = node(value)?;
            let start =
                fused_month_year(at(inner, "supp_month_start"), at(inner, "supp_year_start"));
            let end = fused_month_year(at(inner, "supp_month_end"), at(inner, "supp_year_end"));
            Cast::pairs(vec![
                ("supplement_date_range_start", Text(start)),
                ("supplement_date_range_end", Text(end)),
            ])
        }
        "supplement_date" => {
            let inner = node(value)?;
            let month = at(inner, "supp_month");
            let year = at(inner, "supp_year");
            match (month, year) {
                (Some(month), Some(year)) => {
                    Cast::pair("supplement", Text(format!("{month}{year}")))
                }
                _ => Cast::none(),
            }
        }
        "supplement_slash_year" => {
            let inner = node(value)?;
            let number = at(inner, "supp_number");
            let year = at(inner, "supp_year");
            match (number, year) {
                (Some(number), Some(year)) => {
                    Cast::pair("supplement", Text(format!("{number}/{year}")))
                }
                _ => Cast::none(),
            }
        }
        "supplement_with_rev" => Cast::pairs(vec![
            ("supplement", Text(String::new())),
            ("supplement_has_revision", HasRevision),
        ]),
        "supp_year" => s(value).map(|text| Cast::pair("supplement", Text(text)).unwrap()),
        "edition_e_date" => {
            let inner = node(value)?;
            Cast::pair(
                "edition",
                Edition(NistEdition::new("e", at(inner, "edition_date")?)),
            )
        }
        "edition_e" | "edition_r" | "edition_r_no_space" | "edition_rev" => {
            let inner = node(value)?;
            let id = at(inner, "edition_id")?;
            let kind = if key == "edition_e" { "e" } else { "r" };
            Cast::pair("edition", Edition(NistEdition::new(kind, id)))
        }
        "edition_r_letter" => {
            let inner = node(value)?;
            Cast::pair(
                "edition",
                Edition(
                    NistEdition::new("r", at(inner, "edition_id")?).with_additional_text(
                        at(inner, "edition_letter")
                            .unwrap_or_default()
                            .to_lowercase(),
                    ),
                ),
            )
        }
        "edition_r_letter_only" => {
            let inner = node(value)?;
            Cast::pair(
                "edition",
                Edition(NistEdition::new(
                    "r",
                    at(inner, "edition_letter")?.to_lowercase(),
                )),
            )
        }
        "edition_historical" => {
            let inner = node(value)?;
            Cast::pair(
                "edition",
                Edition(NistEdition::new("-", at(inner, "edition_id")?)),
            )
        }
        "edition_r_with_space_letter" | "edition_r_no_space_letter" => {
            let inner = node(value)?;
            let id = at(inner, "edition_id")?;
            let letter = at(inner, "edition_letter")
                .unwrap_or_default()
                .to_uppercase();
            let edition = NistEdition::new("r", id).with_additional_text(letter);
            Cast::pair("edition", Edition(attach_original_prefix(edition, hash)))
        }
        "edition_r_with_space" => {
            let inner = node(value)?;
            let edition = NistEdition::new("r", at(inner, "edition_id")?);
            Cast::pair("edition", Edition(attach_original_prefix(edition, hash)))
        }
        "edition_id" | "edition_date" | "edition_month" | "edition_day" | "legacy_edition" => {
            Cast::none()
        }
        "edition_year" => cast_edition_year(value, hash, policy),
        "part" => {
            let text = s(value)?;
            let with_edition = re(r"^(\d+)add(e\d+)$");
            let plain = re(r"^(\d+)add");
            if let Some(captures) = with_edition.captures(&text) {
                return Cast::pairs(vec![
                    ("part", Part(NistPart::new("pt", &captures[1]))),
                    ("addendum", Text("true".to_string())),
                ]);
            }
            if let Some(captures) = plain.captures(&text) {
                return Cast::pairs(vec![
                    ("part", Part(NistPart::new("pt", &captures[1]))),
                    ("addendum", Text("true".to_string())),
                ]);
            }
            Cast::pair("part", Part(NistPart::new("pt", text)))
        }
        "part_extracted" => Cast::none(),
        "edition_letter" => s(value).map(|text| Cast::pair("edition_letter", Text(text)).unwrap()),
        "public_draft" => s(value).map(|text| Cast::pair("public_draft", Text(text)).unwrap()),
        "draft" => {
            let text = s(value)?;
            let numbered = re(r"^\s*-draft\s+(\d+)$");
            let pd = re(r"^\s*(\d+)pd$");
            if let Some(captures) = numbered.captures(&text) {
                return Cast::pair("draft_number", Text(captures[1].to_string()));
            }
            if let Some(captures) = pd.captures(&text) {
                return Cast::pair("public_draft", Text(captures[1].to_string()));
            }
            Cast::pair("draft", Text(text))
        }
        "addendum" => {
            if let Some(inner) = node(value) {
                let number = at(inner, "addendum_number")
                    .map(|number| number.trim().to_string())
                    .unwrap_or_default();
                if !number.is_empty() {
                    return Cast::pair("addendum_number", Text(number));
                }
                return Cast::pair("addendum", Text("true".to_string()));
            }
            let text = s(value).unwrap_or_default().trim().to_string();
            if text.is_empty() {
                Cast::pair("addendum", Text("true".to_string()))
            } else {
                Cast::pair("addendum_number", Text(text))
            }
        }
        "addendum_number" => {
            s(value).map(|text| Cast::pair("addendum_number", Text(text)).unwrap())
        }
        "addendum_marker" => Cast::none(),
        "supplement_suffix" => s(value).map(|text| Cast::pair("supplement", Text(text)).unwrap()),
        "date" => {
            let inner = node(value)?;
            let month = at(inner, "date_month");
            let year = at(inner, "date_year");
            // A month word plus a year is the historical edition format.
            if let (Some(month), Some(year)) = (month, year) {
                if !inner.contains_key("date_day") && month.chars().all(|c| c.is_ascii_alphabetic())
                {
                    return Cast::pair(
                        "edition",
                        Edition(
                            NistEdition::new("-", "")
                                .with_additional_text(format!("{month}{year}")),
                        ),
                    );
                }
            }
            Cast::none()
        }
        // Unknown captures hand their raw subtree to the builder.
        _ => match node(value) {
            Some(_) => Some(Cast {
                assignments: vec![(key.to_string(), Raw(value.clone()))],
            }),
            None => Cast::none(),
        },
    }
}

/// Fuse a month and a year into the supplement range's `Jun1925` form.
fn fused_month_year(month: Option<String>, year: Option<String>) -> String {
    match (month, year) {
        (Some(month), Some(year)) => format!("{month}{year}"),
        _ => String::new(),
    }
}

/// Whether the parsed hash carries an update (`has_update`).
fn attach_original_prefix(edition: NistEdition, hash: &Tree) -> NistEdition {
    let has_update = hash.contains_key("update_prefix") || hash.contains_key("update");
    if has_update {
        edition
    } else {
        edition.with_original_prefix(" r")
    }
}

/// `Series#cast_letter_number`.
fn cast_letter_number(value: &Map<String, Value>, policy: SeriesPolicy) -> Option<Cast> {
    // The n+UPPERCASE annex capture (`800-85nB`) is the n-notation part.
    if let Some(Value::Object(inner)) = value.get("letter_suffix") {
        let letter = at(inner, "letter_suffix_extra").unwrap_or_default();
        if letter.is_empty() {
            return None;
        }
        return Cast::pair(
            "part",
            CastValue::Part(NistPart::new("n", letter.to_uppercase())),
        );
    }
    let full = combine_letter_suffix(value);
    if full.is_empty() {
        return None;
    }
    match policy {
        // IR keeps `R` / `Ur` for its compound-number handler; MONO and
        // NCSTAR keep any letter in the number.
        SeriesPolicy::Ir if full == "R" || full == "Ur" => Some(Cast {
            assignments: vec![(
                "letter_number".to_string(),
                CastValue::Raw(letter_number_with(value, &full)),
            )],
        }),
        SeriesPolicy::Ir => letter_part(&full),
        SeriesPolicy::Mono | SeriesPolicy::Ncstar => Some(Cast {
            assignments: vec![(
                "letter_number".to_string(),
                CastValue::Raw(letter_number_with(value, &full)),
            )],
        }),
        _ => letter_part(&full),
    }
}

/// A `letter_number` subtree with the combined suffix written back.
fn letter_number_with(value: &Map<String, Value>, suffix: &str) -> Value {
    let mut out = value.clone();
    out.insert(
        "letter_suffix".to_string(),
        Value::String(suffix.to_string()),
    );
    Value::Object(out)
}

fn letter_part(full: &str) -> Option<Cast> {
    Cast::pair(
        "part",
        CastValue::Part(NistPart::new("", full.to_uppercase())),
    )
}

/// `Caster#cast` for a `revision` capture.
fn cast_revision(value: &Value) -> Option<Cast> {
    if let Some(inner) = node(value) {
        if inner.contains_key("revision_prefix") {
            let prefix = raw_at(inner, "revision_prefix").unwrap_or_default();
            let mut id = at(inner, "revision_id")
                .unwrap_or_default()
                .trim()
                .to_string();
            let digits = re(r"^(\d+[a-z]?)$");
            if id.is_empty() || id == "r" || id == "R" {
                id = "1".to_string();
            } else if let Some(captures) = digits.captures(&id) {
                id = captures[1].to_string();
            }
            return Cast::pair(
                "edition",
                CastValue::Edition(NistEdition::new("r", id).with_original_prefix(prefix)),
            );
        }
    }
    let text = s(value).unwrap_or_default().trim().to_string();
    let digits = re(r"^[rR]?(\d+[a-z]?)$");
    let id = if text.is_empty() || text == "r" || text == "R" {
        "1".to_string()
    } else if let Some(captures) = digits.captures(&text) {
        captures[1].to_string()
    } else {
        text
    };
    Cast::pair("edition", CastValue::Edition(NistEdition::new("r", id)))
}

/// `Caster#cast` for an `edition_year` capture (the month and the day ride
/// along from their own captures).
fn cast_edition_year(value: &Value, hash: &Tree, policy: SeriesPolicy) -> Option<Cast> {
    let year_value = s(value)?;
    let month_str = at(hash, "edition_month");
    let Some(month_str) = month_str else {
        return Cast::pair(
            "edition",
            CastValue::Edition(NistEdition::new("e", year_value.clone())),
        );
    };
    let month_num = match month_number(&month_str) {
        Some(number) if number > 0 => number,
        _ => {
            return Cast::pair(
                "edition",
                CastValue::Edition(NistEdition::new("e", year_value.clone())),
            )
        }
    };
    let capitalized = re(r"^[A-Z][a-z]+");
    let four_digits = re(r"^\d{4}$");
    // Historical NBS keeps its month names; FIPS uses the numeric form.
    if !policy.modern_edition_date()
        && capitalized.is_match(&month_str)
        && four_digits.is_match(&year_value)
    {
        return Cast::pairs(vec![
            (
                "edition",
                CastValue::Edition(
                    NistEdition::new("-", "")
                        .with_additional_text(format!("{month_str}{year_value}")),
                ),
            ),
            ("edition_year", CastValue::Text(year_value)),
        ]);
    }
    let mut edition_id = format!("{year_value}{month_num:02}");
    if policy.modern_edition_date() {
        if let Some(day) = at(hash, "edition_day") {
            let day_num: u32 = day.parse().unwrap_or(0);
            if (1..=31).contains(&day_num) {
                edition_id = format!("{edition_id}{day_num:02}");
            }
        }
    }
    Cast::pairs(vec![
        (
            "edition",
            CastValue::Edition(NistEdition::new("e", edition_id)),
        ),
        ("edition_year", CastValue::Text(year_value)),
    ])
}

/// `Caster#cast` for the four number captures.
fn cast_number(
    first: bool,
    value: &Value,
    hash: &Tree,
    policy: SeriesPolicy,
    mr: bool,
) -> Option<Cast> {
    use CastValue::*;

    if let Some(inner) = node(value) {
        // The OWMWP date-based number.
        if let Some(owmwp) = inner.get("owmwp_date_number").and_then(node) {
            return Cast::pairs(vec![
                (
                    "first_number",
                    Code(format!(
                        "{}-{}",
                        at(owmwp, "owmwp_month").unwrap_or_default(),
                        at(owmwp, "owmwp_day").unwrap_or_default()
                    )),
                ),
                (
                    "edition",
                    Edition(NistEdition::new(
                        "e",
                        at(owmwp, "owmwp_year").unwrap_or_default(),
                    )),
                ),
            ]);
        }
        // `126r2013`: the edition rides in the second number.
        if !first && inner.contains_key("number_only") && inner.contains_key("edition_id") {
            return Cast::pair("second_number", Raw(value.clone()));
        }
        // The dotted revision spelling (`8278.r1`) folds to the edition.
        if !first {
            if let Some(simple) = inner.get("revision_simple").and_then(node) {
                return Cast::pair(
                    "edition",
                    Edition(NistEdition::new(
                        "r",
                        at(simple, "edition_id").unwrap_or_default(),
                    )),
                );
            }
            if let Some(revision) = inner.get("revision_letter").and_then(node) {
                let number_only = at(revision, "number_only").unwrap_or_default();
                let letter = at(revision, "letter").unwrap_or_default().to_uppercase();
                return Cast::pair("second_number", Code(format!("{number_only}r{letter}")));
            }
        }
        // The v#n# pattern of the CSM series.
        if inner.contains_key("volume_number") && inner.contains_key("issue_number") {
            return Cast::pairs(vec![
                ("volume", Volume(at(inner, "volume_number")?)),
                ("part", Part(NistPart::new("n", at(inner, "issue_number")?))),
            ]);
        }
        if first {
            if let Some(data) = inner.get("number_with_rev_year").and_then(node) {
                return Cast::pairs(vec![
                    ("first_number", Code(at(data, "number").unwrap_or_default())),
                    (
                        "edition",
                        Edition(NistEdition::new(
                            "rv",
                            at(data, "revision_year").unwrap_or_default(),
                        )),
                    ),
                ]);
            }
            if let Some(data) = inner.get("number_with_letter_revision").and_then(node) {
                return Cast::pairs(vec![
                    ("first_number", Code(at(data, "number").unwrap_or_default())),
                    (
                        "part",
                        Part(NistPart::new(
                            "",
                            at(data, "letter_suffix").unwrap_or_default().to_uppercase(),
                        )),
                    ),
                    (
                        "edition",
                        Edition(NistEdition::new(
                            "r",
                            at(data, "revision_id").unwrap_or_default(),
                        )),
                    ),
                ]);
            }
            if inner.contains_key("number") && inner.contains_key("language_code") {
                let language = at(inner, "language_code")
                    .unwrap_or_default()
                    .trim()
                    .to_lowercase();
                return Cast::pairs(vec![
                    (
                        "first_number",
                        Code(at(inner, "number").unwrap_or_default()),
                    ),
                    (
                        "translation_component",
                        Translation(normalize_translation(&language)),
                    ),
                ]);
            }
            if inner.contains_key("number")
                && inner.contains_key("part_number")
                && inner.contains_key("edition_year")
            {
                return Cast::pairs(vec![
                    (
                        "first_number",
                        Code(at(inner, "number").unwrap_or_default()),
                    ),
                    ("part", Part(NistPart::new("pt", at(inner, "part_number")?))),
                    (
                        "edition",
                        Edition(NistEdition::new("e", at(inner, "edition_year")?)),
                    ),
                ]);
            }
            if let Some(data) = inner.get("number_with_volume").and_then(node) {
                if let Some(volume) = at(data, "volume_suffix") {
                    return Cast::pairs(vec![
                        ("first_number", Code(at(data, "number").unwrap_or_default())),
                        ("volume", Volume(volume)),
                    ]);
                }
            }
        }
        // `800-57pt1r4`: a hash carrying its own first number.
        if !first && inner.contains_key("first_number") {
            return Cast::pairs(vec![
                (
                    "first_number",
                    Code(at(inner, "first_number").unwrap_or_default()),
                ),
                (
                    "part",
                    Part(NistPart::new(
                        "",
                        at(inner, "part_value").unwrap_or_default(),
                    )),
                ),
                (
                    "edition",
                    Edition(NistEdition::new(
                        "r",
                        at(inner, "revision_value").unwrap_or_default(),
                    )),
                ),
            ]);
        }
    }

    let text = s(value)?;

    if first {
        if let Some(realized) = first_number_cast(&text, hash) {
            return Some(realized);
        }
    }

    // A part suffix (`800-57pt1`), a part+revision (`800-57pt1r4`).
    let part_revision = re(r"^(.+?)pt(\d+)r(\d+[a-z]?)$");
    let part = re(r"^(.+?)pt(\d+)$");
    if let Some(captures) = part_revision.captures(&text) {
        let key = if first {
            "first_number"
        } else {
            "second_number"
        };
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            ("part", Part(NistPart::new("pt", &captures[2]))),
            ("edition", Edition(NistEdition::new("r", &captures[3]))),
        ]);
    }
    if let Some(captures) = part.captures(&text) {
        let key = if first {
            "first_number"
        } else {
            "second_number"
        };
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            ("part", Part(NistPart::new("pt", &captures[2]))),
        ]);
    }

    // A volume suffix (`539v10`).
    let volume = re(r"^(\d+)v(\d+)$");
    if let Some(captures) = volume.captures(&text) {
        let key = if first {
            "first_number"
        } else {
            "second_number"
        };
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            ("volume", Volume(captures[2].to_string())),
        ]);
    }

    let key = if first {
        "first_number"
    } else {
        "second_number"
    };
    // The revision patterns, in the reference's order.
    static REVISION_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        vec![
            crate::regex_cache::cached_regex(r"(?i)^(.+?)(r\d+/\d{4})$"),
            crate::regex_cache::cached_regex(r"(?i)^(.*\d)(r\d{4})$"),
            crate::regex_cache::cached_regex(r"(?i)^(.+?)(r[A-Za-z]{3,9}\d{4})$"),
            crate::regex_cache::cached_regex(r"(?i)^(.*\d)(r\d+[a-z]?)$"),
        ]
    });
    let slash_year = re(r"^r(\d+)/(\d{4})$");
    if let Some(captures) = REVISION_PATTERNS[0].captures(&text) {
        if let Some(inner) = slash_year.captures(&captures[2]) {
            return Cast::pairs(vec![
                (key, Code(captures[1].to_string())),
                (
                    "edition",
                    Edition(
                        NistEdition::new("r", &inner[1]).with_additional_text(inner[2].to_string()),
                    ),
                ),
            ]);
        }
    }
    if let Some(captures) = REVISION_PATTERNS[1].captures(&text) {
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            (
                "edition",
                Edition(NistEdition::new("r", captures[2][1..].to_string())),
            ),
        ]);
    }
    if let Some(captures) = REVISION_PATTERNS[2].captures(&text) {
        let month_year = re(r"^r([A-Za-z]{3,9})(\d{4})$");
        if let Some(inner) = month_year.captures(&captures[2]) {
            return Cast::pairs(vec![
                (key, Code(captures[1].to_string())),
                (
                    "edition",
                    Edition(NistEdition::new("r", format!("{}{}", &inner[1], &inner[2]))),
                ),
            ]);
        }
    }
    if let Some(captures) = REVISION_PATTERNS[3].captures(&text) {
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            (
                "edition",
                Edition(NistEdition::new("r", captures[2][1..].to_string())),
            ),
        ]);
    }
    // A bare trailing `r`, not preceded by a letter (so `Ur` never matches).
    let bare_r = re(r"(?i)^(.+?)(r)$");
    if let Some(captures) = bare_r.captures(&text) {
        let head = &captures[1];
        if !head
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphabetic())
        {
            return Cast::pairs(vec![
                (key, Code(head.to_string())),
                ("edition", Edition(NistEdition::new("r", "1"))),
            ]);
        }
    }

    // An uppercase letter suffix, optionally with a revision.
    let letter_revision = re(r"^(.+?)([A-Z])(r\d+[a-z]?)$");
    if let Some(captures) = letter_revision.captures(&text) {
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            ("part", Part(NistPart::new("", &captures[2]))),
            (
                "edition",
                Edition(NistEdition::new("r", captures[3][1..].to_string())),
            ),
        ]);
    }
    let letter_suffix = re(r"^(.+?)([A-Z])$");
    if let Some(captures) = letter_suffix.captures(&text) {
        if policy.preserve_letter_suffix(mr) {
            return Cast::pair(key, Code(text));
        }
        return Cast::pairs(vec![
            (key, Code(captures[1].to_string())),
            ("part", Part(NistPart::new("", &captures[2]))),
        ]);
    }

    Cast::pair(key, Code(text))
}

/// The first-number-only patterns (`Caster#cast`'s `type == :first_number`
/// branch), in the reference's order.
fn first_number_cast(text: &str, hash: &Tree) -> Option<Cast> {
    use CastValue::*;

    let edition_year_separate = at(hash, "edition_year_separate");
    let glued_edition = re(r"^(\d+)e(\d+)$");
    if edition_year_separate.is_some() {
        if let Some(captures) = glued_edition.captures(text) {
            return Cast::pairs(vec![
                ("first_number", Code(captures[1].to_string())),
                (
                    "edition",
                    Edition(
                        NistEdition::new("e", &captures[2])
                            .with_additional_text(edition_year_separate.unwrap_or_default()),
                    ),
                ),
            ]);
        }
    }

    // The historical month+year edition (`-April1909`).
    if let (Some(month), Some(year)) = (at(hash, "historical_month"), at(hash, "historical_year")) {
        let only_digits = re(r"^\d+$");
        let edition = NistEdition::new("-", "").with_additional_text(format!("{month}{year}"));
        if only_digits.is_match(text) {
            return Cast::pairs(vec![
                ("first_number", Code(text.to_string())),
                ("edition", Edition(edition)),
            ]);
        }
        return Cast::pair("edition", Edition(edition));
    }

    // `9350sup` / `5893supp`: the bare supplement marker.
    let bare_supplement = re(r"^(\d+)supp?$");
    if let Some(captures) = bare_supplement.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            ("supplement", Text(String::new())),
        ]);
    }

    // `154supprev`: the supplement with a revision.
    let sup_revision = re(r"^(\d+)supprev$");
    if let Some(captures) = sup_revision.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            ("supplement", Text(String::new())),
            ("supplement_has_revision", HasRevision),
        ]);
    }

    // `11e2-1915`: an edition with a separate year.
    let edition_with_year = re(r"^(\d+)e(\d+)-(\d{4})$");
    if let Some(captures) = edition_with_year.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            (
                "edition",
                Edition(
                    NistEdition::new("e", &captures[2])
                        .with_additional_text(captures[3].to_string()),
                ),
            ),
        ]);
    }
    // `-April1909`: the historical edition.
    let historical = re(r"^-([A-Za-z]{3,9})(\d{4})$");
    if let Some(captures) = historical.captures(text) {
        return Cast::pair(
            "edition",
            Edition(
                NistEdition::new("-", "")
                    .with_additional_text(format!("{}{}", &captures[1], &captures[2])),
            ),
        );
    }
    // The CS emergency number (`e104`).
    let emergency = re(r"^e(\d{3,})$");
    if let Some(captures) = emergency.captures(text) {
        // `e104-43`: with a second number present the prefix stays for the
        // compound branch; alone it is stripped to the number.
        if hash.contains_key("second_number") {
            return Cast::pair("first_number", Code(text.to_string()));
        }
        return Cast::pair("first_number", Code(captures[1].to_string()));
    }
    // A bare edition (`100e1`, `e2`).
    if !hash.contains_key("second_number") && !hash.contains_key("edition_dash_year") {
        if let Some(captures) = glued_edition.captures(text) {
            return Cast::pairs(vec![
                ("first_number", Code(captures[1].to_string())),
                ("edition", Edition(NistEdition::new("e", &captures[2]))),
            ]);
        }
    }
    let bare_edition = re(r"^e(\d{1,2})$");
    if let Some(captures) = bare_edition.captures(text) {
        return Cast::pair("edition", Edition(NistEdition::new("e", &captures[1])));
    }
    // `13e2rev1908` / `13e2revJune1908`.
    let revision_year = re(r"^(\d+)e(\d+)rev(\d{4})$");
    if let Some(captures) = revision_year.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            (
                "edition",
                Edition(
                    NistEdition::new("e", &captures[2])
                        .with_additional_text(captures[3].to_string()),
                ),
            ),
        ]);
    }
    let revision_month_year = re(r"^(\d+)e(\d+)(rev.+)$");
    if let Some(captures) = revision_month_year.captures(text) {
        let additional = captures[3][3..].to_string();
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            (
                "edition",
                Edition(NistEdition::new("e", &captures[2]).with_additional_text(additional)),
            ),
        ]);
    }
    // Supplements with a month+year, a year, or a dash-year.
    let supp_month_year = re(r"^(\d+)supp([A-Za-z]{3,9})(\d{4})$");
    if let Some(captures) = supp_month_year.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            (
                "supplement",
                Text(format!("{}{}", &captures[2], &captures[3])),
            ),
        ]);
    }
    let supp_year = re(r"^(\d+)supp(\d{4})$");
    if let Some(captures) = supp_year.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            ("supplement", Text(captures[2].to_string())),
        ]);
    }
    let supp_dash_year = re(r"^(\d+)supp-(\d{4})$");
    if let Some(captures) = supp_dash_year.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            ("supplement", Text(captures[2].to_string())),
        ]);
    }
    let edition_supp = re(r"^(\d+)e(\d+)supp$");
    if let Some(captures) = edition_supp.captures(text) {
        return Cast::pairs(vec![
            ("first_number", Code(captures[1].to_string())),
            ("edition", Edition(NistEdition::new("e", &captures[2]))),
            ("supplement", Text(String::new())),
        ]);
    }

    None
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// The supplement signals the casts accumulate, folded into one component at
/// the end of the construction.
#[derive(Debug, Default)]
struct SupplementSignals {
    value: Option<String>,
    has_revision: bool,
    range_start: Option<String>,
    range_end: Option<String>,
    present: bool,
}

impl SupplementSignals {
    /// `capture_supplement`: fold one signal in; `false` when the key is not
    /// a supplement signal.
    fn capture(&mut self, key: &str, value: &CastValue) -> bool {
        match (key, value) {
            ("supplement", CastValue::Text(text)) => self.value = Some(text.clone()),
            ("supplement_has_revision", CastValue::HasRevision) => self.has_revision = true,
            ("supplement_date_range_start", CastValue::Text(text)) => {
                self.range_start = Some(text.clone())
            }
            ("supplement_date_range_end", CastValue::Text(text)) => {
                self.range_end = Some(text.clone())
            }
            _ => return false,
        }
        self.present = true;
        true
    }
}

/// The attributes the class declares (the reference's `identifier.class
/// .attributes.key?` gate — an undeclared key is silently skipped).
fn attribute_declared(key: &str) -> bool {
    match key {
        "publisher"
        | "series"
        | "subseries"
        | "number"
        | "edition"
        | "volume"
        | "part"
        | "stage"
        | "version_component"
        | "update_component"
        | "translation_component"
        | "issue_number"
        | "parsed_format"
        | "publisher_was_parsed"
        | "supplement"
        | "errata"
        | "index"
        | "insert"
        | "section"
        | "appendix"
        | "translation"
        | "draft"
        | "draft_number"
        | "edition_year"
        | "version"
        | "update"
        | "year"
        | "addendum"
        | "addendum_number"
        | "revised_date"
        | "range_notation"
        | "prefix"
        | "date_year"
        | "date_month"
        | "date_day"
        | "dated_seq"
        | "supplement_date_range_start"
        | "supplement_date_range_end"
        | "implicit_supplement"
        | "base"
        | "revision_year"
        | "revision_month" => true,
        other => {
            let _ = other;
            false
        }
    }
}

/// Assign one cast value to the identifier.
fn assign(identifier: &mut NistIdentifier, key: &str, value: &CastValue) {
    use CastValue::*;
    let declared = attribute_declared(key);
    if !declared {
        return;
    }
    match (key, value) {
        ("publisher", Text(text)) => identifier.publisher = Some(text.clone()),
        ("series", Code(text)) => identifier.series = Some(NistCode::new(text.clone())),
        ("subseries", Code(text)) => identifier.subseries = Some(NistCode::new(text.clone())),
        ("edition", Edition(edition)) => identifier.edition = Some(edition.clone()),
        ("volume", Volume(text)) => identifier.volume = Some(text.clone()),
        ("part", Part(part)) => identifier.part = Some(part.clone()),
        ("stage", Stage(stage)) => identifier.stage = Some(stage.clone()),
        ("version_component", Text(text)) => identifier.version_component = Some(text.clone()),
        ("update", Update(update)) => identifier.update = Some(update.clone()),
        ("update_component", Update(update)) => identifier.update_component = Some(update.clone()),
        ("translation_component", Translation(code)) => {
            identifier.translation_component = Some(code.clone());
            // The reference's `translation` reader returns the component, so
            // the wire carries its short string form beside it.
            identifier.translation = Some(format!("({code})"));
        }
        ("translation", Text(text)) => identifier.translation = Some(text.clone()),
        ("parsed_format", Text(text)) => identifier.parsed_format = Some(text.clone()),
        ("errata", Text(text)) => identifier.errata = Some(text.clone()),
        ("index", Text(_)) => identifier.index = Some("index".to_string()),
        ("insert", Text(text)) => identifier.insert = Some(text.clone()),
        ("section", Text(text)) => identifier.section = Some(text.clone()),
        ("appendix", Text(text)) => identifier.appendix = Some(text.clone()),
        ("addendum", Text(text)) => identifier.addendum = Some(text.clone()),
        ("addendum_number", Text(text)) => identifier.addendum_number = Some(text.clone()),
        ("edition_year", Text(text)) => identifier.edition_year = Some(text.clone()),
        ("version", Text(text)) => identifier.version = Some(text.clone()),
        ("draft", Text(text)) => identifier.draft = Some(text.clone()),
        ("draft_number", Text(text)) => identifier.draft_number = Some(text.clone()),
        ("year", Text(text)) => identifier.year = Some(text.clone()),
        ("revised_date", Text(text)) => identifier.revised_date = Some(text.clone()),
        ("range_notation", Text(text)) => identifier.range_notation = Some(text.clone()),
        ("prefix", Text(text)) => identifier.prefix = Some(text.clone()),
        ("date_year", Text(text)) => identifier.date_year = Some(text.clone()),
        ("date_month", Text(text)) => identifier.date_month = Some(text.clone()),
        ("date_day", Text(text)) => identifier.date_day = Some(text.clone()),
        ("dated_seq", Text(text)) => identifier.dated_seq = Some(text.clone()),
        ("supplement_date_range_start", Text(text)) => {
            identifier.supplement_date_range_start = Some(text.clone())
        }
        ("supplement_date_range_end", Text(text)) => {
            identifier.supplement_date_range_end = Some(text.clone())
        }
        ("implicit_supplement", _) => identifier.implicit_supplement = true,
        ("revision_year", Text(text)) => identifier.revision_year = Some(text.clone()),
        ("revision_month", Text(text)) => identifier.revision_month = Some(text.clone()),
        _ => {}
    }
}

/// The builder (`Builder#build`).
pub struct NistBuilder;

impl NistBuilder {
    /// Build an identifier from the bound capture tree.
    pub fn build(&self, tree: &Tree, mr: bool) -> Result<NistIdentifier> {
        let mut hash = tree.clone();
        // `parsed_format` is a construction input: `:short` is the default
        // and stays unset.
        if mr {
            hash.insert("parsed_format".to_string(), Value::String("mr".to_string()));
        }

        normalize_parsed_hash(&mut hash);

        // A letter suffix before a dash-year (`304a-2017`): the part and the
        // edition are surfaced here, never cast.
        let mut letter_suffix_part: Option<NistPart> = None;
        let mut edition_from_dash_year: Option<NistEdition> = None;
        if let Some(first) = hash.get("first_number").and_then(s) {
            if let Some(captures) = re(r"^([0-9]+)([a-zA-Z])$").captures(&first) {
                if let Some(dash_year) = hash
                    .get("edition_dash_year")
                    .and_then(|value| node(value))
                    .and_then(|node| node.get("dash_year"))
                    .and_then(s)
                {
                    letter_suffix_part = Some(NistPart::new("", captures[2].to_uppercase()));
                    edition_from_dash_year = Some(NistEdition::new("e", dash_year));
                    hash.insert("first_number".to_string(), captures[1].to_string().into());
                    hash.remove("edition_dash_year");
                }
            }
        }

        // An edition embedded in the second number (`53e5`).
        let mut edition_from_embedded: Option<NistEdition> = None;
        if let Some(second) = hash.get("second_number").and_then(s) {
            if let Some(captures) = re(r"^(\d+)([a-zA-Z])(\d+)$").captures(&second) {
                edition_from_embedded =
                    Some(NistEdition::new(&captures[2], captures[3].to_string()));
                hash.insert("second_number".to_string(), captures[1].to_string().into());
            }
        }

        // The circular-supplement sub-flow.
        if [
            "supplement_date_range",
            "supplement_slash_year",
            "supplement_month_year",
            "supplement_year",
            "supplement_empty",
            "circ_series",
            "supplement",
            "base_portion",
        ]
        .iter()
        .any(|key| hash.contains_key(*key))
        {
            return self.build_circular_supplement(&hash);
        }

        let kind = locate_identifier_klass(&hash);
        let mut identifier = NistIdentifier::new(kind);

        // The default-series plain-number branch: a series-less shape gains
        // the class's default series.
        if !hash.contains_key("series") {
            if let Some(default) = kind.default_series() {
                identifier.series = Some(NistCode::new(default));
            }
        }

        let series_token = hash.get("series").and_then(s).unwrap_or_default();
        let policy = SeriesPolicy::for_series(Some(series_token.as_str()));

        if let Some(part) = letter_suffix_part {
            identifier.part = Some(part);
        }
        // The n+UPPERCASE annex part (`NCSTAR 1nA`).
        if let Some(letter) = hash.get("n_letter_part").and_then(s) {
            let letter = letter.strip_prefix('n').unwrap_or(&letter).to_uppercase();
            identifier.part = Some(NistPart::new("n", letter));
        }
        if let Some(edition) = edition_from_dash_year {
            identifier.edition = Some(edition);
        }
        if let Some(edition) = edition_from_embedded {
            identifier.edition = Some(edition);
        }
        for key in [
            "edition_embedded_with_year",
            "edition_from_year",
            "edition_with_year",
            "edition",
        ] {
            if let Some(value) = hash.get(key) {
                if let Some(edition) = edition_from_value(value) {
                    identifier.edition = Some(edition);
                }
            }
        }

        let mut first_num: Option<String> = None;
        let mut second_num: Option<String> = None;
        let mut second_num_raw: Option<Map<String, Value>> = None;
        let mut decimal_num: Option<Map<String, Value>> = None;
        let mut letter_num: Option<Map<String, Value>> = None;
        let mut part_num: Option<String> = None;
        let mut extracted_revision: Option<String> = None;
        let mut supp = SupplementSignals::default();

        let keys: Vec<String> = hash.keys().cloned().collect();
        for key in keys {
            let Some(value) = hash.get(&key) else {
                continue;
            };
            let Some(realized) = cast(&key, value, &hash, policy, mr) else {
                continue;
            };

            // A one-assignment cast whose value is a plain string behaves as
            // the reference's non-Hash return.
            let single_text = realized
                .assignments
                .first()
                .filter(|_| realized.assignments.len() == 1)
                .and_then(|(name, value)| match value {
                    CastValue::Text(text) => Some((name.clone(), text.clone())),
                    _ => None,
                });
            if let Some((name, text)) = &single_text {
                if supp.capture(name, &CastValue::Text(text.clone())) {
                    continue;
                }
            }

            if key == "part_number" {
                if let Some(text) = s(value) {
                    part_num = Some(text);
                }
                continue;
            }
            if key == "decimal_number" {
                decimal_num = value.as_object().cloned();
                continue;
            }
            if key == "letter_number" {
                letter_num = value.as_object().cloned();
                for (name, assigned) in &realized.assignments {
                    if let CastValue::Part(part) = assigned {
                        if name == "part" {
                            identifier.part = Some(part.clone());
                        }
                    }
                }
                continue;
            }
            if key == "crpl_range" {
                for (name, assigned) in &realized.assignments {
                    match (name.as_str(), assigned) {
                        ("second_number", CastValue::Code(text)) => second_num = Some(text.clone()),
                        ("part", CastValue::Part(part)) => identifier.part = Some(part.clone()),
                        ("supplement", CastValue::Text(text)) => {
                            supp.capture("supplement", &CastValue::Text(text.clone()));
                        }
                        _ => {}
                    }
                }
                continue;
            }

            for (name, assigned) in &realized.assignments {
                match (name.as_str(), assigned) {
                    ("first_number", CastValue::Code(text)) => {
                        first_num = Some(text.clone());
                        continue;
                    }
                    ("second_number", CastValue::Code(text)) => {
                        second_num = Some(text.clone());
                        continue;
                    }
                    ("second_number", CastValue::Raw(raw)) => {
                        second_num_raw = raw.as_object().cloned();
                        extracted_revision = Some("r".to_string());
                        continue;
                    }
                    ("revision", CastValue::Text(text)) => {
                        extracted_revision = Some(text.clone());
                        continue;
                    }
                    _ => {}
                }
                if supp.capture(name, assigned) {
                    continue;
                }
                assign(&mut identifier, name, assigned);
            }
        }

        // The compound-number construction.
        if let Some(first) = first_num.clone() {
            if identifier.number.is_none() {
                if identifier.volume.is_some() && identifier.issue_number.is_some() {
                    // The v#n# pattern was already handled as a part.
                } else if let Some(decimal) = &decimal_num {
                    identifier.number = Some(format!(
                        "{}-{}.{}",
                        first,
                        at(decimal, "decimal_base").unwrap_or_default(),
                        at(decimal, "decimal_suffix").unwrap_or_default()
                    ));
                } else if let Some(letter) = &letter_num {
                    let letter_base = at(letter, "letter_base").unwrap_or_default();
                    let letter_suffix = combine_letter_suffix(letter);
                    if policy == SeriesPolicy::Ir && letter_suffix == "R" {
                        identifier.number = Some(format!("{first}-{letter_base}"));
                        identifier.edition = Some(NistEdition::new("r", "1"));
                    } else if identifier.part.is_some() {
                        identifier.number = Some(format!("{first}-{letter_base}"));
                    } else {
                        identifier.number = Some(format!("{first}-{letter_base}{letter_suffix}"));
                    }
                } else if let Some(raw) = &second_num_raw {
                    if raw.contains_key("number_only") && raw.contains_key("edition_id") {
                        identifier.number = Some(format!(
                            "{}-{}",
                            first,
                            at(raw, "number_only").unwrap_or_default()
                        ));
                        identifier.edition = Some(NistEdition::new(
                            "r",
                            at(raw, "edition_id").unwrap_or_default(),
                        ));
                    }
                } else if let Some(second) = second_num.clone() {
                    identifier = build_compound(
                        identifier,
                        first,
                        &second,
                        part_num.as_deref(),
                        policy,
                        &mut supp,
                    );
                } else {
                    identifier.number = Some(first);
                }
            }
        }

        if let (Some(revision), true) = (extracted_revision, identifier.edition.is_none()) {
            if revision != "r" {
                identifier.edition = Some(NistEdition::new("r", revision));
            }
        }

        // The SP subseries.
        if identifier.kind == NistKind::SpecialPublication {
            if let Some(first) = first_num.as_deref() {
                if let Some(code) = super::model::derive_subseries_code(first) {
                    identifier.subseries = Some(NistCode::new(code));
                }
            }
        }

        // `Series::Ir#finalize_identifier`: the preprocessing side effect is
        // reversed, so IR keeps the compound number form.
        if policy == SeriesPolicy::Ir {
            if let Some(number) = identifier.number.clone() {
                let glued = re(r"^(\d+)e(\d{4})$");
                if let Some(captures) = glued.captures(&number) {
                    identifier.number = Some(format!("{}-{}", &captures[1], &captures[2]));
                    identifier.edition = None;
                }
            }
        }

        if identifier.publisher.is_none() {
            identifier.publisher_was_parsed = false;
        }
        // `apply_series_default_publisher`.
        if identifier.publisher.is_none() && !identifier.publisher_was_parsed {
            identifier.publisher = identifier
                .kind
                .series_default_publisher()
                .map(str::to_string);
        }

        // A revision with a month and a year is a V1 update.
        if let (Some(month), Some(year)) = (
            hash.get("revision_month").and_then(s),
            hash.get("revision_year").and_then(s),
        ) {
            let update = NistUpdate::new("1", year, "slash")
                .with_month(format!("{:02}", month_name_to_number(&month)));
            identifier.update_component = Some(update.clone());
            identifier.update = Some(update);
        }

        // Fold the accumulated supplement signals into the one component.
        if supp.present || supp.has_revision {
            identifier.supplement =
                Some(if supp.range_start.is_some() || supp.range_end.is_some() {
                    let mut component = NistSupplement::default();
                    let fused = re(r"^([A-Za-z]{3,9})?(\d{4})$");
                    if let Some(start) = supp.range_start.as_deref() {
                        if let Some(captures) = fused.captures(start) {
                            component.month = captures
                                .get(1)
                                .map(|m| m.as_str())
                                .unwrap_or_default()
                                .to_string();
                            component.year = captures[2].to_string();
                        }
                    }
                    if let Some(end) = supp.range_end.as_deref() {
                        if let Some(captures) = fused.captures(end) {
                            component.month_end = captures
                                .get(1)
                                .map(|m| m.as_str())
                                .unwrap_or_default()
                                .to_string();
                            component.year_end = captures[2].to_string();
                        }
                    }
                    component
                } else {
                    NistSupplement::from_raw(
                        supp.value.as_deref().unwrap_or_default(),
                        supp.has_revision,
                    )
                });
        }

        // TN's dash-prefix update with no year takes the default Feb-2021
        // update (`TechnicalNote#update_component=`).
        if identifier.kind == NistKind::TechnicalNote {
            if let Some(update) = &identifier.update_component {
                if update.prefix == "dash" && update.year.is_empty() {
                    let defaulted =
                        NistUpdate::new(update.number.clone(), "2021", "slash").with_month("02");
                    identifier.update_component = Some(defaulted.clone());
                    identifier.update = Some(defaulted);
                }
            }
        }

        Ok(identifier)
    }

    /// The compound-number branch of the construction.
    /// The circular-supplement sub-flow (`CircularSupplementBuilder`).
    fn build_circular_supplement(&self, hash: &Tree) -> Result<NistIdentifier> {
        if hash
            .get("supplement_slash_year")
            .is_some_and(|value| value.is_object())
            || hash
                .get("implicit_supplement")
                .is_some_and(|value| value.is_object())
        {
            return self.build_circular_supplement_wrapper(hash);
        }

        let series_value = match hash.get("circ_series").and_then(node) {
            Some(inner) => at(inner, "series"),
            None => hash.get("series").and_then(s),
        };
        // The dotted series literal names its publisher in the first token.
        let series_publisher = series_value
            .as_deref()
            .filter(|series| series.starts_with("NBS"))
            .map(|_| "NBS".to_string());

        // A date-range supplement carries no base document.
        if let Some(range) = hash.get("supplement_date_range").and_then(node) {
            let mut base = Tree::new();
            if let Some(series) = &series_value {
                base.insert("series".to_string(), Value::String(series.clone()));
            }
            let mut identifier = self.build(&base, false)?;
            let mut component = NistSupplement::default();
            let fused = re(r"^([A-Za-z]{3,9})?(\d{4})$");
            let start =
                fused_month_year(at(range, "supp_month_start"), at(range, "supp_year_start"));
            let end = fused_month_year(at(range, "supp_month_end"), at(range, "supp_year_end"));
            if let Some(captures) = fused.captures(&start) {
                component.month = captures
                    .get(1)
                    .map(|m| m.as_str())
                    .unwrap_or_default()
                    .to_string();
                component.year = captures[2].to_string();
            }
            if let Some(captures) = fused.captures(&end) {
                component.month_end = captures
                    .get(1)
                    .map(|m| m.as_str())
                    .unwrap_or_default()
                    .to_string();
                component.year_end = captures[2].to_string();
            }
            identifier.supplement = Some(component);
            return Ok(identifier);
        }

        let mut identifier =
            self.build_circular_supplement_base(hash, series_value.as_deref(), series_publisher)?;
        let raw = hash
            .get("supplement_month_year")
            .and_then(s)
            .or_else(|| hash.get("supplement_year").and_then(s))
            .unwrap_or_default();
        identifier.supplement = Some(NistSupplement::from_raw(&raw, false));
        Ok(identifier)
    }

    /// The base document of a based CIRC/LCIRC supplement.
    fn build_circular_supplement_base(
        &self,
        hash: &Tree,
        series_value: Option<&str>,
        series_publisher: Option<String>,
    ) -> Result<NistIdentifier> {
        let Some(base_portion) = hash.get("base_portion").and_then(node) else {
            let mut base = Tree::new();
            if let Some(publisher) = hash.get("publisher").and_then(s) {
                base.insert("publisher".to_string(), Value::String(publisher));
            } else if let Some(publisher) = series_publisher {
                base.insert("publisher".to_string(), Value::String(publisher));
            }
            let series = series_value
                .map(str::to_string)
                .or_else(|| hash.get("series").and_then(s));
            if let Some(series) = series {
                base.insert("series".to_string(), Value::String(series));
            }
            if let Some(first) = hash.get("first_number").and_then(s) {
                base.insert("first_number".to_string(), Value::String(first));
            }
            let mr = hash.get("parsed_format").and_then(s).as_deref() == Some("mr");
            return self.build(&base, mr);
        };

        let base_number = at(base_portion, "simple_number")
            .or_else(|| at(base_portion, "base_number"))
            .unwrap_or_default();
        let letter_suffix = at(base_portion, "letter_suffix").map(|letter| letter.to_uppercase());
        let publisher_value = match hash.get("circ_series").and_then(node) {
            Some(inner) => at(inner, "series")
                .filter(|series| series.contains(' '))
                .and_then(|series| series.split(' ').next().map(str::to_string)),
            None => None,
        };
        let has_edition = base_portion.contains_key("edition_number");

        let mut base_number_with_suffix = base_number;
        if let Some(letter) = &letter_suffix {
            base_number_with_suffix.push_str(letter);
        }
        if has_edition {
            base_number_with_suffix.push_str(&format!(
                "e{}",
                at(base_portion, "edition_number").unwrap_or_default()
            ));
        }

        let mut base = Tree::new();
        if let Some(series) = series_value {
            base.insert("series".to_string(), Value::String(series.to_string()));
        }
        base.insert(
            "first_number".to_string(),
            Value::String(base_number_with_suffix),
        );
        if let Some(publisher) = publisher_value {
            base.insert("publisher".to_string(), Value::String(publisher));
        }
        if has_edition {
            let mut inner = Map::new();
            inner.insert(
                "edition_id".to_string(),
                Value::String(at(base_portion, "edition_number").unwrap_or_default()),
            );
            base.insert("edition_e".to_string(), Value::Object(inner));
        }
        let mr = hash.get("parsed_format").and_then(s).as_deref() == Some("mr");
        self.build(&base, mr)
    }

    /// The `CircularSupplement` wrapper (the V1-compat update forms).
    fn build_circular_supplement_wrapper(&self, hash: &Tree) -> Result<NistIdentifier> {
        let mut supplement = NistIdentifier::new(NistKind::CircularSupplement);

        let series_value = match hash.get("circ_series").and_then(node) {
            Some(inner) => at(inner, "series"),
            None => hash.get("series").and_then(s),
        };

        // A date-range supplement carries no base document.
        if let Some(range) = hash.get("supplement_date_range").and_then(node) {
            let start =
                fused_month_year(at(range, "supp_month_start"), at(range, "supp_year_start"));
            let end = fused_month_year(at(range, "supp_month_end"), at(range, "supp_year_end"));
            if !start.is_empty() {
                supplement.supplement_date_range_start = Some(start);
            }
            if !end.is_empty() {
                supplement.supplement_date_range_end = Some(end);
            }
            return Ok(supplement);
        }

        let mr = hash.get("parsed_format").and_then(s).as_deref() == Some("mr");
        if let Some(base_portion) = hash.get("base_portion").and_then(node) {
            let base_number = at(base_portion, "simple_number")
                .or_else(|| at(base_portion, "base_number"))
                .unwrap_or_default();
            let letter_suffix =
                at(base_portion, "letter_suffix").map(|letter| letter.to_uppercase());
            let publisher_value = match hash.get("circ_series").and_then(node) {
                Some(inner) => at(inner, "series")
                    .filter(|series| series.contains(' '))
                    .and_then(|series| series.split(' ').next().map(str::to_string)),
                None => None,
            };
            let has_revision = base_portion.contains_key("revision_letter")
                && base_portion.contains_key("revision_number");
            let has_edition = base_portion.contains_key("edition_number");

            let mut base_number_with_suffix = base_number;
            if let Some(letter) = &letter_suffix {
                base_number_with_suffix.push_str(letter);
            }
            if has_edition {
                base_number_with_suffix.push_str(&format!(
                    "e{}",
                    at(base_portion, "edition_number").unwrap_or_default()
                ));
            }

            let mut base = Tree::new();
            if let Some(series) = &series_value {
                base.insert("series".to_string(), Value::String(series.clone()));
            }
            base.insert(
                "first_number".to_string(),
                Value::String(base_number_with_suffix),
            );
            if let Some(publisher) = publisher_value {
                base.insert("publisher".to_string(), Value::String(publisher));
            }
            if has_edition {
                let mut inner = Map::new();
                inner.insert(
                    "edition_id".to_string(),
                    Value::String(at(base_portion, "edition_number").unwrap_or_default()),
                );
                base.insert("edition_e".to_string(), Value::Object(inner));
            }

            supplement.base = Some(Box::new(self.build(&base, mr)?));

            // `145r11/1925`: the revision and the supplement year fuse into an
            // update.
            if has_revision {
                if let Some(implicit) = hash.get("implicit_supplement").and_then(node) {
                    let revision_number = at(base_portion, "revision_number").unwrap_or_default();
                    let supplement_year =
                        at(implicit, "implicit_supplement_year").unwrap_or_default();
                    supplement.update = Some(NistUpdate::new(
                        "1",
                        format!("{supplement_year}{revision_number}"),
                        "slash",
                    ));
                    supplement.implicit_supplement = true;
                }
            }
        } else if let Some(first) = hash.get("first_number").and_then(s) {
            let mut base = Tree::new();
            if let Some(publisher) = hash.get("publisher").and_then(s) {
                base.insert("publisher".to_string(), Value::String(publisher));
            }
            let series = series_value
                .clone()
                .or_else(|| hash.get("series").and_then(s));
            if let Some(series) = series {
                base.insert("series".to_string(), Value::String(series));
            }
            base.insert("first_number".to_string(), Value::String(first));
            supplement.base = Some(Box::new(self.build(&base, mr)?));
        }

        if let Some(month_year) = hash.get("supplement_month_year").and_then(s) {
            supplement.edition = Some(NistEdition::new("s", month_year));
        } else if let Some(year) = hash.get("supplement_year").and_then(s) {
            supplement.edition = Some(NistEdition::new("s", year));
        } else if let Some(inner) = hash.get("supplement_slash_year").and_then(node) {
            // `sup12/1926`: the V1 `Upd1-192612` form, the number zero-padded.
            let number = at(inner, "supp_number").unwrap_or_default();
            let year = at(inner, "supp_year").unwrap_or_default();
            let padded = format!("{number:0>2}");
            supplement.update = Some(NistUpdate::new("1", format!("{year}{padded}"), "slash"));
        }

        Ok(supplement)
    }
}

/// The artifact's bound map → the builder tree: strip the span wrappers, fold
/// a top-level capture array, drop the null-valued members.
pub fn artifact_to_tree(bound: &Value) -> Tree {
    let normalized = normalize_shape(bound);
    match normalized {
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key.clone(), value);
                    }
                }
            }
            drop_nulls(&Value::Object(merged))
                .as_object()
                .cloned()
                .unwrap_or_default()
        }
        other => drop_nulls(&other).as_object().cloned().unwrap_or_default(),
    }
}

/// `normalizeShape`: the span-wrapped capture leaves scalarize.
fn normalize_shape(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(normalize_shape).collect()),
        Value::Object(object) => {
            let is_leaf =
                object.get("offset").is_some() && object.get("value").is_some_and(Value::is_string);
            if is_leaf {
                return object["value"].clone();
            }
            let mut out = Map::new();
            for (key, value) in object {
                out.insert(key.clone(), normalize_shape(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// `convert`: the null-valued members drop.
fn drop_nulls(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(drop_nulls).collect()),
        Value::Object(object) => {
            let mut out = Map::new();
            for (key, value) in object {
                if value.is_null() {
                    continue;
                }
                out.insert(key.clone(), drop_nulls(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// `Builder`'s compound-number branch (`Builder#build` after the cast loop).
fn build_compound(
    mut identifier: NistIdentifier,
    first: String,
    second: &str,
    part_num: Option<&str>,
    policy: SeriesPolicy,
    supp: &mut SupplementSignals,
) -> NistIdentifier {
    let emergency = re(r"^e(\d{3})$");
    let two_digits = re(r"^\d{2}$");
    let edition_head = re(r"^(\d+)e(\d+)$");
    let two_or_four = re(r"^\d{2,4}$");
    let supplement_head = re(r"^(\d+)supp?$");
    let four_digits = re(r"^\d{4}$");
    let supplement_tail = re(r"^(\d+)supp?$");
    let tn_year = re(r"^(19|20)\d{2}$");

    if let (Some(captures), true) = (emergency.captures(&first), two_digits.is_match(second)) {
        // `e104-43`: the emergency edition, the year from the tail.
        identifier.number = Some(captures[1].to_string());
        identifier.edition = Some(NistEdition::new("e", format!("19{second}")));
    } else if let (Some(captures), true) =
        (edition_head.captures(&first), two_or_four.is_match(second))
    {
        // `11e2-1915` / `123e2-50`: the year is the edition's additional text.
        let year = if second.len() == 2 {
            format!("19{second}")
        } else {
            second.to_string()
        };
        identifier.number = Some(captures[1].to_string());
        identifier.edition = Some(NistEdition::new("e", &captures[2]).with_additional_text(year));
    } else if let (Some(captures), true) = (
        supplement_head.captures(&first),
        four_digits.is_match(second),
    ) {
        // `25supp-1924`: the tail is the supplement's year.
        identifier.number = Some(captures[1].to_string());
        supp.value = Some(second.to_string());
        supp.present = true;
    } else if let Some(captures) = supplement_tail.captures(second) {
        // `800-53sup`: the bare marker on the compound's tail.
        identifier.number = Some(format!("{first}-{}", &captures[1]));
        supp.value = Some(String::new());
        supp.present = true;
    } else if identifier.kind == NistKind::TechnicalNote && tn_year.is_match(second) {
        // TN's "date IS edition" rule.
        identifier.number = Some(first.clone());
        identifier.edition = Some(NistEdition::new("e", second));
        identifier.edition_year = Some(second.to_string());
    } else if part_num.is_some() && policy.part_num_as_component() {
        // IR: the part number becomes a Part component, not part of the number.
        identifier.part = Some(NistPart::new("pt", part_num.unwrap_or_default()));
        identifier.number = Some(format!("{first}-{second}"));
    } else {
        let mut compound = format!("{first}-{second}");
        if let Some(part) = part_num {
            compound.push_str(&format!("-{part}"));
        }
        identifier.number = Some(compound);
    }
    identifier
}
